//! Examples that the Basel Committee calculated itself.

use capitallens::{book, evaluate::Run, language::Book};

fn number(book: &Book, deal: &str, result: &str) -> f64 {
    let deal = book.deal(deal).unwrap();
    Run::new(book, &deal).number(result).unwrap_or_else(|error| panic!("{error}: {deal:?}"))
}

/// Risk weights in percent, from CRE99.4 of the Basel Framework, "Illustrative IRB risk weights".
/// The columns: chance of default; companies with an LGD of 40% and 2.5 years, with sales of 50 and of
/// 5 million euro; homes with an LGD of 45% and 25%; other loans to people with 45% and 85%.
/// The last two columns of the table are for credit cards, which CapitalLens does not have.
const TABLE: [[f64; 7]; 18] = [
    [0.05, 17.47, 13.69, 6.23, 3.46, 6.63, 12.52],
    [0.10, 26.36, 20.71, 10.69, 5.94, 11.16, 21.08],
    [0.25, 43.97, 34.68, 21.30, 11.83, 21.15, 39.96],
    [0.40, 55.75, 43.99, 29.94, 16.64, 28.42, 53.69],
    [0.50, 61.88, 48.81, 35.08, 19.49, 32.36, 61.13],
    [0.75, 73.58, 57.91, 46.46, 25.81, 40.10, 75.74],
    [1.00, 82.06, 64.35, 56.40, 31.33, 45.77, 86.46],
    [1.30, 89.73, 70.02, 67.00, 37.22, 50.80, 95.95],
    [1.50, 93.86, 72.99, 73.45, 40.80, 53.37, 100.81],
    [2.00, 102.09, 78.71, 87.94, 48.85, 57.99, 109.53],
    [2.50, 108.58, 83.05, 100.64, 55.91, 60.90, 115.03],
    [3.00, 114.17, 86.74, 111.99, 62.22, 62.79, 118.61],
    [4.00, 124.07, 93.37, 131.63, 73.13, 65.01, 122.80],
    [5.00, 133.20, 99.79, 148.22, 82.35, 66.42, 125.45],
    [6.00, 141.88, 106.21, 162.52, 90.29, 67.73, 127.94],
    [10.00, 171.63, 130.23, 204.41, 113.56, 75.54, 142.69],
    [15.00, 196.92, 152.81, 235.72, 130.96, 88.60, 167.36],
    [20.00, 211.76, 167.48, 253.12, 140.62, 100.28, 189.41],
];

#[test]
fn own_model_weights() {
    let book = book();
    let company = "borrower = company\ndrawn = 100m\nmethod = foundation";
    let home = "borrower = person\nproperty = home\nproperty_value = 5m\ndrawn = 3m";
    let deals = [
        format!("{company}\nsales = 2bn"),
        format!("{company}\nsales = 55m\neuro = 11"),
        format!("{home}\nlgd = 45%"),
        format!("{home}\nlgd = 25%"),
        "borrower = person\ndrawn = 100k\nlgd = 45%".to_string(),
        "borrower = person\ndrawn = 100k\nlgd = 85%".to_string(),
    ];
    for row in TABLE {
        for (deal, expected) in deals.iter().zip(&row[1..]) {
            let weight = 100.0 * number(&book, &format!("{deal}\npd = {}%", row[0]), "own_weight");
            // The table has two decimals, some of them cut and not rounded.
            assert!((weight - expected).abs() < 0.01, "{expected} but {weight} for {deal} pd {}", row[0]);
        }
    }
}

const RATES: &str = "
trade
asset = interest
underlying = USD
notional = 10_000
ends = 10
position = up
market_value = 30
trade
asset = interest
underlying = USD
notional = 10_000
ends = 4
position = down
market_value = -20
trade
asset = interest
underlying = EUR
notional = 5_000
starts = 1
ends = 11
option = bought_put
price = 6
strike = 5
expiry = 1
market_value = 50
";
const CREDIT: &str = "
trade
asset = credit
underlying = \"Firm A\"
notional = 10_000
ends = 3
position = up
name_rating = step1
market_value = 20
trade
asset = credit
underlying = \"Firm B\"
notional = 10_000
ends = 6
position = down
name_rating = step3
market_value = -40
trade
asset = credit
underlying = \"CDX.IG\"
index = yes
notional = 10_000
ends = 5
position = up
market_value = 0
";
const COMMODITIES: &str = "
trade
asset = commodity
family = other_energy
underlying = \"Crude oil\"
notional = 10_000
ends = 0.75
position = up
market_value = -50
trade
asset = commodity
family = other_energy
underlying = \"Crude oil\"
notional = 20_000
ends = 2
position = down
market_value = -30
trade
asset = commodity
family = metals
underlying = Silver
notional = 10_000
ends = 5
position = up
market_value = 100
";

/// The five sample portfolios in Annex 4a of "The standardised approach for measuring counterparty
/// credit risk exposures" (BCBS 279), in thousand dollars.
#[test]
fn derivatives() {
    let book = book();
    let margin =
        "margined = yes\nminimum_transfer = 5\nindependent_amount = 150\nexchanged = 50\nmargin_days = 14";
    for (deal, results) in [
        (RATES.to_string(), [("replacement_cost", 60.0), ("add_on", 347.0), ("derivative_exposure", 569.0)]),
        (CREDIT.to_string(), [("multiplier", 0.965), ("add_on", 282.0), ("derivative_exposure", 381.0)]),
        (
            COMMODITIES.to_string(),
            [("replacement_cost", 20.0), ("add_on", 3841.0), ("derivative_exposure", 5406.0)],
        ),
        (
            format!("{RATES}{CREDIT}"),
            [("replacement_cost", 40.0), ("add_on", 629.0), ("derivative_exposure", 936.0)],
        ),
        (
            format!("{margin}{RATES}{COMMODITIES}"),
            [("multiplier", 0.958), ("add_on", 1401.0), ("derivative_exposure", 1879.0)],
        ),
    ] {
        for (result, expected) in results {
            let found = number(&book, &deal, result);
            // The Committee rounds in between, to whole thousands.
            let rounding = if expected < 1.0 { 0.0006 } else { 1.0 };
            assert!((found - expected).abs() <= rounding, "{result}: {expected} but {found}");
        }
    }
}

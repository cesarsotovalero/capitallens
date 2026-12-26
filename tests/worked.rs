//! Loans worked out by hand from the text of the law, without the rules.

use capitallens::{book, evaluate::Run};

fn number(deal: &str, result: &str) -> f64 {
    let book = book();
    let deal = book.deal(deal).unwrap();
    Run::new(&book, &deal).number(result).unwrap_or_else(|error| panic!("{error:#}"))
}

fn check(cases: &[(&str, f64)], result: &str) {
    for (deal, expected) in cases {
        let found = number(deal, result);
        assert!(
            (found / expected - 1.0).abs() < 1e-9 || found == *expected,
            "{expected} but {found}: {deal}"
        );
    }
}

#[test]
fn standard_weights() {
    let safe = 0.55 * 5.0 / 3.0; // the part of 3 m that is below 55% of 5 m
    check(
        &[
            // Articles 125(1) and 123(3): 20% up to 55% of the value, 75% for the rest.
            (
                "borrower = person\ndrawn = 3m\nproperty = home\nproperty_value = 5m",
                0.2 * safe + 0.75 * (1.0 - safe),
            ),
            // Article 123a: income in another currency.
            ("borrower = person\ndrawn = 100k\nforeign_currency = yes", 1.125),
            // Article 123(4): 12 million kronor is more than one million euro.
            ("borrower = person\ndrawn = 12m", 1.0),
            // Article 125(2): rented homes, 70% of the value.
            ("drawn = 70m\nproperty = home\nproperty_value = 100m\nrent_pays = yes", 0.45),
            // Article 126(1): own office, 80% of the value. The rest has the weight of the company.
            (
                "method = standard\ndrawn = 80m\nproperty = commercial\nproperty_value = 100m",
                (0.6 * 55.0 + 1.0 * 25.0) / 80.0,
            ),
            ("drawn = 65m\nproperty = commercial\nproperty_value = 100m\nrent_pays = yes", 0.9),
            ("drawn = 10m\nproperty = building_site\nproperty_value = 20m", 1.5),
            ("drawn = 10m\nproperty = building_site\nproperty_value = 20m\npresold = yes", 1.0),
            ("borrower = bank\ndrawn = 10m\nrating = step2", 0.3),
            ("borrower = bank\ndrawn = 10m\nbank_grade = b\nyears = 0.2", 0.5),
            ("borrower = region\ndrawn = 10m", 0.0),
            ("borrower = project\ndrawn = 10m", 1.3),
            ("drawn = 10m\nsubordinated = yes", 1.5),
            // Article 465(3): only banks with own models, only with a chance of default up to 0.5%.
            ("drawn = 10m\npd = 0.5%", 0.65),
            ("drawn = 10m\npd = 0.51%", 1.0),
            ("drawn = 10m\npd = 0.5%\nyear = 2033", 1.0),
            ("drawn = 10m\npd = 0.5%\nmethod = standard", 1.0),
        ],
        "standard_weight",
    );
}

#[test]
fn standard_amounts() {
    let eu = 11.0; // kronor for one euro
    check(
        &[
            // Annex I: 40% of a firm promise, nothing of one that can be cancelled, until 2029.
            ("method = standard\ndrawn = 60m\nundrawn = 40m", 76e6),
            ("method = standard\ndrawn = 60m\nundrawn = 40m\nundrawn_kind = cancellable", 60e6),
            ("method = standard\ndrawn = 60m\nundrawn = 40m\nundrawn_kind = cancellable\nyear = 2031", 62e6),
            // Article 501: a small company that owes 100 million kronor.
            (
                "method = standard\nsales = 300m\ndrawn = 100m",
                0.7619 * 2.5e6 * eu + 0.85 * (100e6 - 2.5e6 * eu),
            ),
            // A small company below one million euro: 75%, then the factor.
            ("method = standard\nsales = 300m\ndrawn = 10m", 10e6 * 0.75 * 0.7619),
            // Article 235: half guaranteed by a bank with 30%.
            ("method = standard\ndrawn = 100m\nguarantor = bank", 65e6),
            // Article 239: a guarantee of 3 years for a loan of 5, (3 − 0.25) / (5 − 0.25) of its value.
            (
                "method = standard\ndrawn = 100m\nguarantor = state\nguarantee_years = 3",
                100e6 * (1.0 - 0.5 * 2.75 / 4.75),
            ),
            // Article 224: 8% less for another currency.
            ("method = standard\ndrawn = 100m\nguarantor = state\nguarantee_currency = yes", 54e6),
            // A guarantee by a company without a rating does not help, and does not hurt.
            ("method = standard\ndrawn = 100m\nguarantor = company\nguarantor_rating = step5", 100e6),
            // Shares for 50 million, 28.284% cut.
            (
                "method = standard\ndrawn = 100m\ncollateral = shares\ncollateral_value = 50m",
                100e6 - 50e6 * (1.0 - 0.28284),
            ),
            ("method = standard\ndrawn = 100m\ncollateral = machines\ncollateral_value = 50m", 100e6),
        ],
        "standard_total",
    );
}

#[test]
fn losses_and_floors() {
    // Article 230: 40% where nothing is pledged, 20% for half of the loan, after a cut of 40%.
    let invoices = "drawn = 100m\ncollateral = receivables\ncollateral_value = 50m";
    check(&[(invoices, 0.4 * 0.7 + 0.2 * 0.3)], "loss");
    // Article 164(4a): at least 5% for homes.
    let home = "borrower = person\ndrawn = 3m\nproperty = home\nproperty_value = 9m\nlgd = 3%";
    check(&[(home, 0.05)], "loss");
    // Finansinspektionen: 25% for homes, 35% for offices that are let.
    check(
        &[
            (home, 0.25 * 3e6),
            ("drawn = 65m\nproperty = commercial\nproperty_value = 100m\nrent_pays = yes", 0.35 * 65e6),
        ],
        "deal_rwa",
    );
    // Without the Swedish floors, Handelsbanken is at the output floor in 2030.
    let later = "year = 2030\nfloors_go_on = no\ndrawn = 65m\nproperty = commercial\nproperty_value = 100m\nrent_pays = yes";
    let whole_bank = 0.725 * 980_433e6 - 525_741e6;
    let found = number(later, "bank_before") - 525_741e6;
    assert!((found / whole_bank - 1.0).abs() < 1e-9);
    let found = number(later, "deal_rwa");
    assert!((found - 0.725 * 0.9 * 65e6).abs() < 1.0, "{found}");
}

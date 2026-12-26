//! The numbers that two Swedish banks publish about 31 December 2025.
//!
//! `banks.csv` has rows of the table EU CR6 in their Pillar 3 reports: exposure in SEK million, average
//! chance of default and loss in percent, and risk-weighted assets.
//! Handelsbanken, pages 70 to 73: https://mb.cision.com/Public/3555/4313476/9a9e61c4ddfc389c.pdf
//! Swedbank, pages 59 to 62: https://mb.cision.com/Public/67/4309777/9c0364a36defa385.pdf

use capitallens::{answer::in_years, book, evaluate::Run, language::Value};

struct Row {
    bank: &'static str,
    loans: &'static str,
    band: &'static str,
    exposure: f64,
    pd: f64,
    lgd: f64,
    published: f64,
}

fn rows(bank: &str, loans: &str) -> Vec<Row> {
    let rows = include_str!("banks.csv").lines().skip(1).map(|line| {
        let cells: Vec<_> = line.split(',').collect();
        let number = |i: usize| cells[i].parse().unwrap();
        let (exposure, pd, lgd, published) = (number(3), number(4), number(5), number(6));
        Row { bank: cells[0], loans: cells[1], band: cells[2], exposure, pd, lgd, published }
    });
    rows.filter(|row| row.bank == bank && row.loans == loans).collect()
}

/// Risk-weighted assets of a row, from its averages.
fn ours(row: &Row, borrower: &str) -> f64 {
    let book = book();
    let deal = book.deal(&format!("{borrower}\npd = {}%\nlgd = {}%", row.pd, row.lgd)).unwrap();
    row.exposure * Run::new(&book, &deal).number("own_weight").unwrap()
}

const HOME: &str = "borrower = person\nproperty = home\nproperty_value = 5m\ndrawn = 3m";

#[test]
fn home_loans_of_the_banks() {
    for (bank, percent) in [("handelsbanken", 0.6), ("swedbank", -4.2)] {
        let rows = rows(bank, "homes");
        let ours: f64 = rows.iter().map(|row| ours(row, HOME)).sum();
        let published: f64 = rows.iter().map(|row| row.published).sum();
        let difference = 100.0 * (ours / published - 1.0);
        assert!((difference - percent).abs() < 0.05, "{bank}: {difference:.2}%");
    }
}

/// Where our weight is far above the published one, small companies are the reason: a factor of 0.7619.
#[test]
fn each_row_of_home_loans() {
    for row in rows("handelsbanken", "homes").iter().chain(&rows("swedbank", "homes")) {
        let ratio = row.published / ours(row, HOME);
        let small = (0.75..0.91).contains(&ratio) && row.exposure < 2_000.0;
        assert!(small || (0.97..1.11).contains(&ratio), "{} {}: {ratio}", row.bank, row.band);
    }
}

/// A row mixes small and large companies, so it has to be between the two.
#[test]
fn companies_of_swedbank() {
    let company = "borrower = company\nmethod = foundation\ndrawn = 10m\nsales = ";
    for row in rows("swedbank", "companies") {
        let large = ours(&row, &format!("{company}2bn"));
        let small = 0.7619 * ours(&row, &format!("{company}55m"));
        // The averages of a row are rounded, which matters most for a chance of default like 0.05%.
        let between = 0.92 * small <= row.published && row.published <= 1.08 * large;
        assert!(between, "{}: {} is not between {small} and {large}", row.band, row.published);
    }
}

/// The first year in which the output floor decides for the whole bank.
fn first_year(bank: &str, floors_go_on: &str) -> Option<u16> {
    let book = book();
    let deal = book.deal(&format!("bank = {bank}\nfloors_go_on = {floors_go_on}\ndrawn = 1m")).unwrap();
    let years: Vec<u16> = (2025..=2035).collect();
    let decides = in_years(&book, &deal, &years, &["decides"]).unwrap();
    years.into_iter().zip(decides).find(|(_, d)| d[0] == Value::Word("output".into())).map(|(year, _)| year)
}

/// The floors of Sweden keep the banks above the floor of the EU. Without them, it decides.
#[test]
fn the_output_floor_waits_behind_the_swedish_floors() {
    assert_eq!(first_year("handelsbanken", "yes"), None);
    assert_eq!(first_year("swedbank", "yes"), None);
    assert_eq!(first_year("handelsbanken", "no"), Some(2028));
    assert_eq!(first_year("swedbank", "no"), Some(2029));
}

/// `docs/test.md` shows these numbers.
#[test]
fn the_document_has_the_same_numbers() {
    let table = |bank: &str, name: &str| {
        let mut text = String::new();
        for row in rows(bank, "homes") {
            let (ours, published) =
                (100.0 * ours(&row, HOME) / row.exposure, 100.0 * row.published / row.exposure);
            text += &format!(
                "| {name} | {} | {}% | {}% | {ours:.1}% | {published:.1}% |\n",
                row.band, row.pd, row.lgd
            );
        }
        text
    };
    let tables = table("handelsbanken", "Handelsbanken") + &table("swedbank", "Swedbank");
    assert!(include_str!("../docs/test.md").contains(&tables), "docs/test.md needs these rows:\n{tables}");
}

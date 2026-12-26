//! Thousands of made-up deals.

use capitallens::{
    EXAMPLES,
    answer::{cheaper, in_years, price},
    book,
    evaluate::Run,
    language::{Book, Level, Unit},
};
use proptest::{prelude::*, sample::Index};
use std::sync::LazyLock;

static BOOK: LazyLock<Book> = LazyLock::new(book);

/// A value for each input, from numbers without a meaning.
fn deal(book: &Book, picks: &[(Index, f64)], trades: usize) -> String {
    let mut picks = picks.iter().cycle();
    let mut text = String::new();
    let write = |text: &mut String, level: Level, picks: &mut dyn Iterator<Item = &(Index, f64)>| {
        for name in book.names.iter().filter(|name| name.input && name.level == level) {
            let (pick, part) = picks.next().unwrap();
            let value = match name.unit {
                Unit::Choice => name.choices[pick.index(name.choices.len())].0.clone(),
                Unit::YesOrNo => ["yes", "no"][pick.index(2)].into(),
                Unit::Percent => format!("{}%", part * 99.0),
                Unit::Money if name.id == "drawn" || name.id == "property_value" => {
                    format!("{}", 1e5 + part * 1e9)
                }
                Unit::Money => format!("{}", part * 1e9),
                Unit::Years if name.id == "ends" => format!("{}", 10.1 + part * 20.0),
                Unit::Years => format!("{}", 0.01 + part * 10.0),
                Unit::Number if name.id == "year" => format!("{}", 2025 + pick.index(12)),
                Unit::Number => format!("{}", 0.1 + part * 30.0),
                Unit::Text => ["SEK", "EUR", "Copper"][pick.index(3)].into(),
            };
            // What belongs to a name can't differ between two derivatives on it.
            if !["index", "name_rating", "family"].contains(&name.id.as_str()) {
                text.push_str(&format!("{} = {value}\n", name.id));
            }
        }
    };
    write(&mut text, Level::Deal, &mut picks);
    for _ in 0..trades {
        text.push_str("trade\n");
        write(&mut text, Level::Trade, &mut picks);
    }
    text
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn every_deal_has_an_answer(picks in prop::collection::vec((any::<Index>(), 0.0..1.0), 97), trades in 0..4usize) {
        let book = &*BOOK;
        let text = deal(book, &picks, trades);
        let one = book.deal(&text).unwrap();
        let answer = price(book, &one).map_err(|error| TestCaseError::fail(format!("{error:#}\n{text}")))?;
        // Every number has a rule, and every rule the law or a reason.
        for step in &answer.steps {
            let input = book.names[step.name].input;
            prop_assert_eq!(input, step.rule.is_none());
            prop_assert!(step.rule.is_none_or(|rule| !book.rules[rule].law.is_empty() || !book.rules[rule].note.is_empty()));
        }
        // What is written can be read again, and means the same.
        let again = book.deal(&book.write(&one)).unwrap();
        let capital = |deal| Run::new(book, deal).number("standard_total").unwrap();
        let (before, after) = (capital(&one), capital(&again));
        prop_assert!((before - after).abs() <= 1e-6 * before.abs(), "{before} {after}");
    }

    /// Without its guarantee, no deal is cheaper. With a likelier default, none is either.
    #[test]
    fn risk_costs_and_guarantees_help(picks in prop::collection::vec((any::<Index>(), 0.0..1.0), 97), pd in 0.0..0.1f64) {
        let book = &*BOOK;
        let text = deal(book, &picks, 0) + &format!("pd = {pd}\n");
        let run = |more: &str, result: &str| {
            let deal = book.deal(&format!("{text}{more}")).unwrap();
            Run::new(book, &deal).number(result).unwrap()
        };
        for result in ["standard_total", "own_total", "deal_rwa"] {
            let (with, without) = (run("", result), run("guarantor = nobody", result));
            prop_assert!(with <= without + 1.0, "{result}: {with} with, {without} without\n{text}");
        }
        let (now, worse) = (run("", "own_total"), run(&format!("pd = {}", pd * 1.1 + 0.0001), "own_total"));
        prop_assert!(now <= worse + 1.0, "{now} {worse}\n{text}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn proposals_are_cheaper(picks in prop::collection::vec((any::<Index>(), 0.0..1.0), 97), trades in 0..3usize) {
        let book = &*BOOK;
        let one = book.deal(&deal(book, &picks, trades)).unwrap();
        let capital = Run::new(book, &one).number("capital").unwrap();
        for proposal in cheaper(book, &one).unwrap() {
            let changed = book.deal(&proposal.deal).unwrap();
            let found = Run::new(book, &changed).number("capital").unwrap();
            prop_assert!(found < capital && (found - proposal.capital).abs() < 1.0, "{found} {proposal:?}");
        }
    }
}

#[test]
fn examples_have_an_answer_in_every_year() {
    let book = &*BOOK;
    let years: Vec<u16> = (2025..=2040).collect();
    for (name, text) in EXAMPLES {
        let deal = book.deal(text).unwrap();
        assert!(!deal.title.is_empty(), "{name}");
        in_years(book, &deal, &years, &["capital", "return_on_capital"]).unwrap();
    }
}

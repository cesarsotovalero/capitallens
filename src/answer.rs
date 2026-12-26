//! What people ask about a deal: the numbers, why, the years to come, and cheaper structures.

use crate::{
    evaluate::{Run, Step, shown},
    language::*,
};
use anyhow::{Context, Result};
use serde::Serialize;
use std::{collections::BTreeMap, fmt::Write};

/// The results that every answer about a deal starts from.
pub const RESULTS: [&str; 24] = [
    "exposure",
    "derivative_exposure",
    "standard_weight",
    "own_weight",
    "swedish_weight",
    "floor_share",
    "method_used",
    "standard_total",
    "own_total",
    "swedish_total",
    "floor_total",
    "bank_before",
    "bank_after",
    "decides",
    "deal_rwa",
    "deal_weight",
    "capital",
    "capital_cost",
    "income",
    "expected_loss",
    "profit",
    "return_on_capital",
    "margin_needed",
    "requirement",
];

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Found {
    Step(usize),
    /// Why there is no value, such as a return on no capital.
    Missing {
        missing: String,
    },
}

#[derive(Debug, Serialize)]
pub struct Price {
    /// The step of each result.
    pub results: BTreeMap<String, Found>,
    pub steps: Vec<Step>,
    /// The inputs that the rules looked at. The others make no difference to this deal.
    pub inputs: Vec<Input>,
}

#[derive(Debug, Serialize)]
pub struct Input {
    pub name: usize,
    pub trade: Option<usize>,
    /// As it is written in a deal.
    pub value: String,
    /// Whether the deal has it. If not, the rules assume it.
    pub given: bool,
}

/// The value that decides about everything else has to exist. Others may be missing.
pub fn price(book: &Book, deal: &Deal) -> Result<Price> {
    let mut run = Run::new(book, deal);
    run.step("capital")?;
    let results = RESULTS.map(|id| {
        let found = match run.step(id) {
            Ok(step) => Found::Step(step),
            Err(error) => Found::Missing { missing: format!("{error:#}") },
        };
        (id.to_string(), found)
    });
    let mut inputs = vec![];
    for (trade, name) in run.read.clone() {
        let (value, given) = run.written(trade, name)?;
        inputs.push(Input { name, trade, value, given });
    }
    Ok(Price { results: results.into(), steps: run.steps, inputs })
}

/// The same deal in other years.
pub fn in_years(book: &Book, deal: &Deal, years: &[u16], names: &[&str]) -> Result<Vec<Vec<Value>>> {
    let year = book.find("year").expect("a test reads every deal in many years");
    let mut deal = deal.clone();
    years
        .iter()
        .map(|&y| {
            deal.values.insert(year, Value::Number(y.into()));
            let mut run = Run::new(book, &deal);
            names.iter().map(|name| run.value(name)).collect()
        })
        .collect()
}

#[derive(Debug, Serialize)]
pub struct Cheaper {
    /// The changes, by their place in the rules.
    pub moves: Vec<usize>,
    /// The deal after the changes.
    pub deal: String,
    pub capital: f64,
    /// What the saved capital costs in a year. A guarantee is worth at most this.
    pub worth: f64,
    /// What decides about the capital after the changes.
    pub decides: String,
}

/// Changes, and up to three changes together, that lower the capital. The best first.
/// Only changes of inputs that the rules read are tried.
pub fn cheaper(book: &Book, deal: &Deal) -> Result<Vec<Cheaper>> {
    let measure = |deal: &Deal| -> Result<_> {
        let mut run = Run::new(book, deal);
        let decides = run.step("decides")?;
        let decides = run.steps[decides].shown.clone();
        Ok((run.number("capital")?, run.number("capital_cost")?, decides, run.read))
    };
    let (capital_now, cost_now, ..) = measure(deal)?;
    let mut found: Vec<Cheaper> = vec![];
    let mut last: Vec<(Vec<usize>, Deal)> = vec![(vec![], deal.clone())];
    for _ in 0..3 {
        let mut next = vec![];
        for (before, deal) in &last {
            let (.., read) = measure(deal)?;
            for (i, change) in book.moves.iter().enumerate().skip(before.last().map_or(0, |last| last + 1)) {
                if !change.set.iter().any(|(name, _)| read.contains(&(None, *name))) {
                    continue;
                }
                let Some(changed) = Run::new(book, deal).moved(change)? else { continue };
                let (capital, cost, decides, _) = measure(&changed)?;
                let moves = [before.as_slice(), &[i]].concat();
                // Every change has to add something to the others.
                let without_one = found
                    .iter()
                    .filter(|part| part.moves.iter().all(|i| moves.contains(i)))
                    .fold(capital_now, |least, part| least.min(part.capital));
                if capital < without_one - 1e-6 * capital_now.abs() {
                    let (deal, worth) = (book.write(&changed), cost_now - cost);
                    found.push(Cheaper { moves: moves.clone(), deal, capital, worth, decides });
                }
                next.push((moves, changed));
            }
        }
        last = next;
    }
    found.sort_by(|a, b| a.capital.total_cmp(&b.capital).then(a.moves.len().cmp(&b.moves.len())));
    Ok(found)
}

/// The numbers of a deal, and what it costs in the years to come, as text.
pub fn summary(book: &Book, deal: &Deal) -> Result<String> {
    let price = price(book, deal)?;
    let shown = |id: &str| match &price.results[id] {
        Found::Step(step) => price.steps[*step].shown.as_str(),
        Found::Missing { .. } => "–",
    };
    let mut text = String::new();
    if !deal.title.is_empty() {
        writeln!(text, "{}\n", deal.title)?;
    }
    writeln!(text, "Risk-weighted assets, in kronor")?;
    for (label, id) in [
        ("  Under the standard rules", "standard_total"),
        ("  With the bank's own models", "own_total"),
        ("  With the Swedish floor", "swedish_total"),
        ("  At the output floor of the EU", "floor_total"),
    ] {
        writeln!(text, "{label:<40}{:>12}", shown(id))?;
    }
    writeln!(text, "\nWhat decides: {}\n", shown("decides"))?;
    for id in ["deal_rwa", "deal_weight", "capital", "return_on_capital", "margin_needed"] {
        writeln!(text, "{:<40}{:>12}", label(book, id)?, shown(id))?;
    }
    let names = ["standard_total", "swedish_total", "deal_rwa", "decides"];
    writeln!(
        text,
        "\n{:<6}{:>16}{:>16}{:>16}  What decides",
        "Year", "Standard rules", "Swedish floor", "The deal"
    )?;
    let years: Vec<u16> = (2026..=2033).collect();
    for (year, values) in years.iter().zip(in_years(book, deal, &years, &names)?) {
        let mut row = values.iter().zip(names).map(|(value, id)| shown_as(book, value, id));
        let mut next = || row.next().unwrap_or(Ok(String::new()));
        writeln!(text, "{year:<6}{:>16}{:>16}{:>16}  {}", next()?, next()?, next()?, next()?)?;
    }
    let assumed = price.inputs.iter().filter(|input| !input.given);
    let assumed: Vec<_> =
        assumed.map(|input| format!("{} = {}", book.names[input.name].id, input.value)).collect();
    if !assumed.is_empty() {
        writeln!(text, "\nAssumed, because the deal does not say it: {}", assumed.join(", "))?;
    }
    Ok(text)
}

fn label<'a>(book: &'a Book, id: &str) -> Result<&'a str> {
    let name = book.find(id).with_context(|| format!("the rules have no result {id}"))?;
    Ok(&book.names[name].label)
}

fn shown_as(book: &Book, value: &Value, id: &str) -> Result<String> {
    let name = book.find(id).with_context(|| format!("the rules have no result {id}"))?;
    Ok(shown(value, &book.names[name]))
}

/// The cheaper structures as text.
pub fn proposals(book: &Book, deal: &Deal, top: usize) -> Result<String> {
    let found = cheaper(book, deal)?;
    let money = |amount: f64| shown_as(book, &Value::Number(amount), "capital");
    let mut text = format!("Capital now: {}\n", money(Run::new(book, deal).number("capital")?)?);
    if found.is_empty() {
        writeln!(text, "None of the changes in the rules makes it cheaper.")?;
    }
    for proposal in found.iter().take(top) {
        let titles: Vec<_> = proposal.moves.iter().map(|&i| book.moves[i].title.as_str()).collect();
        let (capital, worth) = (money(proposal.capital)?, money(proposal.worth)?);
        writeln!(text, "\n{}\n  Capital {capital}, which saves {worth} a year", titles.join("\n"))?;
    }
    Ok(text)
}

/// The steps behind a result, each with its rule and the words of the law.
pub fn why(book: &Book, deal: &Deal, result: &str) -> Result<String> {
    let mut run = Run::new(book, deal);
    let step = run.step(result)?;
    let mut text = String::new();
    explain(book, &run.steps, step, 0, &mut vec![], &mut text);
    Ok(text)
}

fn explain(book: &Book, steps: &[Step], at: usize, depth: usize, told: &mut Vec<usize>, text: &mut String) {
    let step = &steps[at];
    let indent = "  ".repeat(depth);
    let of = if step.of.is_empty() { String::new() } else { format!(" ({})", step.of) };
    text.push_str(&format!("{indent}{}{of}: {}", book.names[step.name].label, step.shown));
    let Some(rule) = step.rule.map(|rule| &book.rules[rule]) else {
        text.push('\n');
        return;
    };
    if told.contains(&at) {
        text.push_str(" (see above)\n");
        return;
    }
    told.push(at);
    text.push_str(&format!("\n{indent}  | {}\n", rule.title));
    for law in &rule.law {
        text.push_str(&format!("{indent}  | {}: “{}”\n", law.place, law.quote));
    }
    if !rule.note.is_empty() {
        text.push_str(&format!("{indent}  | {}\n", rule.note));
    }
    for &used in &step.uses {
        explain(book, steps, used, depth + 1, told, text);
    }
}

/// Every line that a deal can have, as text.
pub fn inputs(book: &Book) -> String {
    let mut text = String::new();
    let mut section = "";
    for name in book.names.iter().filter(|name| name.input) {
        if name.section != section {
            section = &name.section;
            text.push_str(&format!(
                "\n{section}{}\n",
                if name.level == Level::Trade { ", after a line trade" } else { "" }
            ));
        }
        let choices: Vec<_> = name.choices.iter().map(|(key, label)| format!("{key} ({label})")).collect();
        let kind = match name.unit {
            Unit::Percent => "such as 1.5%".to_string(),
            Unit::Money => "kronor, such as 250m or 2bn".to_string(),
            Unit::Years => "years".to_string(),
            Unit::Number => "a number".to_string(),
            Unit::YesOrNo => "yes or no".to_string(),
            Unit::Text => "a text in quotes".to_string(),
            Unit::Choice => choices.join(", "),
        };
        text.push_str(&format!("  {} = {}: {kind}. {}\n", name.id, name.label, name.help));
    }
    text
}

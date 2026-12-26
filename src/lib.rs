//! What a loan or a derivative costs a bank in capital, with the law behind every number.
//!
//! ```
//! let book = capitallens::book();
//! let deal = book.deal("borrower = person\ndrawn = 3m\nproperty = home\nproperty_value = 5m")?;
//! let mut run = capitallens::evaluate::Run::new(&book, &deal);
//! assert_eq!((run.number("standard_weight")? * 1000.0).round(), 246.0);
//! # anyhow::Ok(())
//! ```

pub mod answer;
pub mod evaluate;
pub mod language;
pub mod law;
#[cfg(not(target_arch = "wasm32"))]
pub mod mcp;
#[cfg(target_arch = "wasm32")]
mod wasm;

/// The rules, in the order in which they are read.
pub const RULES: &str = concat!(
    include_str!("../rules/1-deal.rules"),
    "\n",
    include_str!("../rules/2-standard.rules"),
    "\n",
    include_str!("../rules/3-own-models.rules"),
    "\n",
    include_str!("../rules/4-floors.rules"),
    "\n",
    include_str!("../rules/5-derivatives.rules"),
    "\n",
    include_str!("../rules/6-return.rules"),
    "\n",
    include_str!("../rules/7-changes.rules"),
);

/// Deals to start from, with their short names.
pub const EXAMPLES: [(&str, &str); 5] = [
    ("home-loan", include_str!("../examples/home-loan.deal")),
    ("company-loan", include_str!("../examples/company-loan.deal")),
    ("housing-association", include_str!("../examples/housing-association.deal")),
    ("office-building", include_str!("../examples/office-building.deal")),
    ("loan-and-swap", include_str!("../examples/loan-and-swap.deal")),
];

pub fn book() -> language::Book {
    language::Book::parse(RULES).expect("a test reads these rules")
}

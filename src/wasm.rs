//! What the web page calls. Answers travel as JSON.

use crate::{EXAMPLES, RULES, answer, language::*, law};
use anyhow::Result;
use serde::Serialize;
use wasm_bindgen::prelude::*;

fn json(answer: Result<impl Serialize>) -> Result<String, JsError> {
    let answer = answer.map_err(|error| JsError::new(&format!("{error:#}")))?;
    Ok(serde_json::to_string(&answer)?)
}

/// The text of the rules, the deals to start from, and the articles of the law.
#[wasm_bindgen]
pub fn library() -> Result<String, JsError> {
    json(Ok((RULES, EXAMPLES, law::ARTICLES)))
}

#[wasm_bindgen]
pub struct Rules(Book);

#[wasm_bindgen]
impl Rules {
    #[wasm_bindgen(constructor)]
    pub fn new(text: &str) -> Result<Rules, JsError> {
        Book::parse(text).map(Rules).map_err(|error| JsError::new(&format!("{error:#}")))
    }

    /// The names, rules and changes.
    pub fn book(&self) -> Result<String, JsError> {
        json(Ok(&self.0))
    }

    pub fn price(&self, deal: &str) -> Result<String, JsError> {
        json(self.0.deal(deal).and_then(|deal| answer::price(&self.0, &deal)))
    }

    /// Results of a deal in each year. The names are separated by spaces.
    pub fn in_years(&self, deal: &str, years: &[u16], names: &str) -> Result<String, JsError> {
        let names: Vec<_> = names.split(' ').collect();
        json(self.0.deal(deal).and_then(|deal| answer::in_years(&self.0, &deal, years, &names)))
    }

    pub fn cheaper(&self, deal: &str) -> Result<String, JsError> {
        json(self.0.deal(deal).and_then(|deal| answer::cheaper(&self.0, &deal)))
    }
}

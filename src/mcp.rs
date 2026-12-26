//! Model Context Protocol server, so that an assistant can price a deal and cite the law.

use crate::{EXAMPLES, answer, language::*, law};
use anyhow::Result;
use rmcp::{
    ServerHandler, ServiceExt, handler::server::wrapper::Parameters, tool, tool_handler, tool_router,
    transport::stdio,
};
use schemars::JsonSchema;
use serde::Deserialize;

struct Server {
    book: Book,
}

#[derive(Deserialize, JsonSchema)]
struct DealArgs {
    /// The deal, one `name = value` on each line. `inputs` lists the names.
    deal: String,
}

#[derive(Deserialize, JsonSchema)]
struct WhyArgs {
    /// The deal, one `name = value` on each line. `inputs` lists the names.
    deal: String,
    /// The result to explain: deal_rwa, capital, standard_weight, own_weight, swedish_weight,
    /// floor_share, return_on_capital or any other result in the answer.
    result: String,
}

#[derive(Deserialize, JsonSchema)]
struct ArticleArgs {
    /// Such as `CRR 122`, or `FI 2025` for the Swedish floors.
    article: String,
}

/// Errors go back to the assistant as text, so that it can correct its call.
fn answer<T>(result: Result<T>) -> Result<T, String> {
    result.map_err(|error| format!("{error:#}"))
}

#[tool_router]
impl Server {
    #[tool(description = "The lines that a deal can have, with their choices, and an example of a deal.")]
    async fn inputs(&self) -> String {
        answer::inputs(&self.book) + "\nAn example:\n\n" + EXAMPLES[4].1
    }

    #[tool(
        description = "Risk-weighted assets, capital and return of a loan or derivative, under the standard rules, the bank's own models, the Swedish floor and the output floor, and in each year until 2033."
    )]
    async fn price(&self, Parameters(a): Parameters<DealArgs>) -> Result<String, String> {
        answer(self.book.deal(&a.deal).and_then(|deal| answer::summary(&self.book, &deal)))
    }

    #[tool(
        description = "Every step behind one result of a deal, each with the rule and the words of the law."
    )]
    async fn why(&self, Parameters(a): Parameters<WhyArgs>) -> Result<String, String> {
        answer(self.book.deal(&a.deal).and_then(|deal| answer::why(&self.book, &deal, &a.result)))
    }

    #[tool(
        description = "Changes to a deal that lower its capital, alone and up to three together, with what the saved capital is worth in a year."
    )]
    async fn cheaper(&self, Parameters(a): Parameters<DealArgs>) -> Result<String, String> {
        answer(self.book.deal(&a.deal).and_then(|deal| answer::proposals(&self.book, &deal, 10)))
    }

    #[tool(description = "The words of an article of the EU regulation (CRR), or of Finansinspektionen.")]
    async fn article(&self, Parameters(a): Parameters<ArticleArgs>) -> Result<String, String> {
        answer(law::text(&a.article).map(str::to_string))
    }
}

#[tool_handler(
    name = "capitallens",
    instructions = "The capital that a loan or a derivative costs a bank in Sweden under the EU rules (CRR3). Never calculate yourself: call price, and why for the reasons. Cite the article behind each number, and say that this is educational and not for regulatory reporting. Say which inputs you assumed."
)]
impl ServerHandler for Server {}

#[tokio::main(flavor = "current_thread")]
pub async fn serve(book: Book) -> Result<()> {
    Server { book }.serve(stdio()).await?.waiting().await?;
    Ok(())
}

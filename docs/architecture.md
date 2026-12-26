# Architecture

```mermaid
flowchart LR
    rules["Rules<br/>rules/*.rules"] --> language["Reader<br/>language.rs"]
    deal["Deal<br/>text or web page"] --> language
    language --> evaluate["Steps<br/>evaluate.rs"]
    evaluate --> answer["Price, why, years,<br/>cheaper structures<br/>answer.rs"]
    law["Articles<br/>law/*.txt"] --> why["Quotes behind<br/>each number"]
    answer --> why
    why --> cli["Command line<br/>main.rs"]
    why --> mcp["Assistant<br/>mcp.rs"]
    why --> wasm["Page in the browser<br/>wasm.rs, web"]
```

| File | What it does |
| --- | --- |
| `rules/*.rules` | The law as rules, the inputs of a deal, and the changes that can make it cheaper |
| `law/*.txt` | The articles that the rules quote |
| `src/language.rs` | Reads rules and deals, and explains mistakes with their line |
| `src/evaluate.rs` | Applies the rules to a deal, and remembers every step |
| `src/answer.rs` | What people ask: the price, the reasons, other years, cheaper structures |
| `src/mcp.rs`, `src/wasm.rs`, `src/main.rs` | The same answers for an assistant, for the browser and for a terminal |
| `web/src/Floors.tsx` | The chart with one column for each year, for a deal and for a bank |
| `web/src/Why.tsx` | The reasons, as a tree that opens |

## Decisions

### The rules are data

The program knows no risk weight and no article. It knows how to read rules and how to apply them. So a change of the law is
a change of text that a lawyer can review in a pull request, and everybody can try one on the page.

The alternative is a function for each article. That is shorter to write, but then the formula, its article, its dates and
its explanation live in different places, and nothing can check that they belong together. Here a test reads all of them:
every quote has to be in its article, and every number in a formula too.

### The first rule that fits

The rules of a result are tried in order. This is how the regulation itself is written: an exception, then the general case.
Dates work the same way. The 65% for companies without a rating is a rule that ends in 2032, above the one with 100%.

### Steps, and only those that are needed

A result is calculated when something asks for it, once, and it remembers which rule gave it and which steps it used. That
one structure answers three questions:

- **Why?** The steps below a number, with their quotes.
- **What does the form need to ask?** Only the inputs that were read. For a loan without a promise to lend more, nobody is
  asked what kind of promise it is.
- **What could make it cheaper?** Only changes of inputs that were read. A better rating is not proposed when the Swedish
  floor decides, because no rule looks at it.

### The whole bank, with and without the deal

The output floor counts for a bank and not for a loan. The risk-weighted assets of a deal are those of the bank with the
deal, minus those without it. When the bank is at the EU floor, a new loan costs a part of its standard weight, whatever the
bank's own model says. That needs four public numbers of the bank, and they are inputs like all others.

### A small search

There are 13 changes and at most three at a time, so at most 377 variants. All of them are tried, in a few milliseconds. A
combination is shown only when each of its parts adds something. Changes are written as rules too, so they can be edited.

### Numbers

Risk weights are floating point numbers, as in the formulas of the law, which use the normal distribution. Nothing is
rounded before it is shown.

### No server

The engine is compiled to WebAssembly, about 170 kB compressed with all rules and articles in it. What somebody types stays
in the browser, and any host of plain files can serve the page.

## Tests

See [How it is tested](test.md).

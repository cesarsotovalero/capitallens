# Contributing to CapitalLens

Bank capital rules as text that runs. The law is in `rules`, with the articles that it quotes in `law`. The engine is in
`src` (Rust) and knows no risk weight. The page is in `web` (React) and runs the engine in the browser, so there is no
server. Read `docs/language.md` before changing a rule and `docs/architecture.md` before changing the engine.

## Commands

```sh
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
PROPTEST_CASES=20000 cargo test --release --test deals      # more generated deals, after changing the engine
cargo run -- price examples/home-loan.deal
cargo run -- why examples/home-loan.deal standard_weight

# The page. The wasm-bindgen program must have the same version as the library.
cargo install wasm-bindgen-cli --locked --version "$(cargo pkgid wasm-bindgen | cut -d@ -f2)"
cd web && npm ci && npm run engine             # again after every change in src, rules, law or examples
npm run dev
npm run lint && npm test && npm run build
```

## Terms

- **Risk weight**: the part of a loan that counts. **Risk-weighted assets** (RWA): the loan times its weight.
- **Capital**: here always core capital (CET1), the money of the owners. The bank holds a percentage of its RWA.
- **Standard rules**: the standardised approach, with weights from the law. **Own model**: the internal ratings based
  approach (IRB), where the bank estimates the chance of default (PD) and the loss (LGD).
- **Output floor**: the EU's minimum for banks with own models, a part of what the standard rules give.
- **Swedish floors**: minimum average weights for loans on property in Sweden, from Finansinspektionen (Article 458).
- **Step**: one calculated value, with the rule that gave it. **Move**: a change that could make a deal cheaper.

## Rules

- A rule quotes the paragraph that it comes from, word for word. If the law has no words for it, the `note` says so. Two
  tests check quotes and numbers.
- An exception goes above the general rule. A rule that ends gets `until`, and the next one goes below it.
- A new article goes into `law` with the regulation that its text is from. Add it to the list in `src/law.rs`.
- A new rule needs a loan that is worked out by hand in `tests/worked.rs`.
- What is simplified goes into `docs/limits.md`.
- Numbers of banks come from their public reports only, with the address and the page.

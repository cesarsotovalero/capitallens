<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/logo-dark.svg">
    <img src="docs/images/logo.svg" alt="CapitalLens" height="72">
  </picture>
</p>

<h3 align="center">What a loan costs a bank in capital, with the law behind every number.</h3>

<p align="center">
  <a href="https://github.com/cesarsotovalero/capitallens/actions/workflows/ci.yml"><img src="https://github.com/cesarsotovalero/capitallens/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/rules%20with%20their%20article-184-0e3d30" alt="184 rules with their article">
  <img src="https://img.shields.io/badge/Basel%20examples-113%20of%20113-0e3d30" alt="113 of 113 Basel examples">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-0e3d30" alt="MIT licence"></a>
</p>

<p align="center">
  <a href="https://www.cesarsotovalero.net/capitallens/"><b>Try it in the browser</b></a> &nbsp;|&nbsp;
  <a href="#quick-start">Quick start</a> &nbsp;|&nbsp;
  <a href="docs/language.md">The rules</a> &nbsp;|&nbsp;
  <a href="docs/test.md">How it is tested</a>
</p>

For every loan, a bank has to hold capital of its owners. How much is in the Capital Requirements Regulation of the EU (CRR),
whose third version, CRR3, applies since 2025, and in Sweden also in floors of Finansinspektionen. CapitalLens has this law
as rules that people can read and a computer can run. It says what a loan or a derivative costs, which rule decides, and what
would make it cheaper.

![The weight of a home loan from 2026 to 2033. The Swedish floor decides in every year](docs/images/page.png)

## One home loan, four answers

Somebody borrows 3 million kronor for a home worth 5 million. The bank thinks that the chance of a default is 0.27% in a
year, and that it would then lose 14%. With the capital requirement of Handelsbanken, 14.2%:

| In 2026 | Weight | Capital |
| --- | ---: | ---: |
| The bank's own model | 7.0% | SEK 29,865 |
| The output floor of the EU, 55% of the standard rules | 13.5% | SEK 57,599 |
| The standard rules | 24.6% | SEK 104,725 |
| **The Swedish floor, which decides** | **25.0%** | **SEK 106,500** |

So the bank's own model doesn't matter for this loan, and neither does more security. Each of these numbers opens into its
reasons, here shortened:

```
Weight with the property: 24.58%
  | A home: 20% for the safe part, the borrower for the rest
  | CRR 125(1): “the part of the exposure up to 55 % of the property value shall be assigned a risk weight of 20 %”
  Part of the loan up to 55% of the value: 91.67%
  Weight of the borrower, without property: 75%
    | A person, up to one million euro
    | CRR 123(3): “Retail exposures as referred to in paragraph 1 shall be assigned a risk weight of 75 %”
```

### What if the Swedish floors end?

They are decided until the end of 2027. If nobody extends them, the floor of the EU takes over, because it has been rising in
the meantime. Homes would need less capital, and offices more:

![Risk-weighted assets of Handelsbanken and Swedbank by year, when the Swedish floors end in 2027](docs/images/banks.png)

| Weight of the same loan in 2030 | With the Swedish floors | Without them |
| --- | ---: | ---: |
| A home loan, 60% of the value | 25% | 17.8% |
| A small housing association, 30% of the value | 19% | 11.0% |
| An office building let to tenants, 65% of the value | 35% | 65.3% |

The amounts are from the public risk reports of the two banks for 2025, and their loans stay the same in all years.
[Where the numbers come from](docs/test.md#the-output-floor), and [what is simplified](docs/limits.md).

## Why trust it

| Question | How it is tested, on every change |
| --- | --- |
| Do the rules say what the law says? | Every quote is looked up in its article, word for word. Every number in a formula has to be there too, or be explained in a note |
| Is the calculation right? | It reaches 108 risk weights and 5 portfolios of derivatives that the Basel Committee published |
| Does it fit real banks? | From the public averages of Handelsbanken's home loans, it calculates their total weight again and is [0.6% away](docs/test.md#the-home-loans-of-two-banks) from the published one. For Swedbank, 4.2% |
| Does it hold for any deal? | 4,100 generated deals. A guarantee never makes one dearer, and a likelier default never makes it cheaper |

No bank and no supervisor has checked it. It is for learning, and not for regulatory reporting.

## What you can use it for

- **Look at a deal before the meeting.** Capital, return on it and the margin that it needs, in each year until 2033.
- **Find a cheaper structure.** It tries guarantees, security, maturity and other terms, alone and together, and says what
  each is worth in a year.
- **Answer "why".** Every number opens into its rule, its article and the numbers below it.
- **Try a change of the law.** Edit a rule on the page, and see what every loan costs then.
- **Learn how bank capital works**, with the text of the law next to each formula.

## Quick start

### In the browser

Open the [page](https://www.cesarsotovalero.net/capitallens/). There is nothing to install and no server, so what you type
stays in your browser.

### On the command line

You need [Rust](https://rustup.rs) 1.100.

```sh
cargo install --git https://github.com/cesarsotovalero/capitallens
capitallens example company-loan > my.deal       # a credit line, to change
capitallens price my.deal
```

| Command | What you get |
| --- | --- |
| `capitallens price my.deal` | Capital, return, and what decides in each year. With `--json`, every step for other programs |
| `capitallens why my.deal own_weight` | The steps behind a number, with the words of the law |
| `capitallens cheaper my.deal` | Changes that lower the capital, and what they are worth |
| `capitallens law "CRR 125"` | An article of the law |
| `capitallens rules` | All rules. Change them, and use yours with `--rules my.rules` |
| `capitallens example` | One of five deals: a home, a company, a housing association, an office building, a loan with derivatives |

A deal is a few lines of text:

```deal
deal "A credit line for a company in Västerås"

borrower = company
sales = 900m
drawn = 60m
undrawn = 40m
years = 5
pd = 0.8%
```

### With an assistant

`capitallens mcp` lets an assistant that speaks the [Model Context Protocol](https://modelcontextprotocol.io) price a deal,
explain it and quote the law, so that it doesn't make up numbers. In the settings of the assistant:

```json
{ "mcpServers": { "capitallens": { "command": "capitallens", "args": ["mcp"] } } }
```

Then ask, for example: *What does a loan of 200 million kronor to a company with sales of 3 billion cost in capital, and would
a guarantee from EKN pay off?*

To run the page on your computer, see [Contributing](CONTRIBUTING.md#commands).

## How it works

### Four measures of one loan

```mermaid
flowchart LR
    deal["A deal"] --> standard["Standard rules<br/>one weight for each kind of loan"]
    deal --> own["Own model of the bank<br/>chance of default, loss"]
    own --> sweden["Swedish floors<br/>25% homes, 35% offices"]
    standard --> output["Output floor of the EU<br/>55% in 2026, 72.5% from 2030"]
    sweden --> larger{"The larger one,<br/>for the whole bank"}
    output --> larger
    larger --> capital["Capital, return,<br/>margin that is needed"]
```

### A rule

```rules
rule property_weight "A home: 20% for the safe part, the borrower for the rest"
  law "CRR 125(1)" quote "the part of the exposure up to 55 % of the property value shall be assigned a risk weight of 20 %"
  law "CRR 125(1)" quote "The remaining part of the exposure referred to in the first subparagraph, if any, shall be risk weighted as an exposure to the counterparty that is not secured by residential property"
  when property is home
  value safe_part * 20% + (1 - safe_part) * borrower_weight
```

The program itself knows no risk weight. It reads the rules, applies them and remembers every step, so a new law is a change
of text.

```mermaid
flowchart LR
    rules["Rules<br/>as text"] --> engine["Engine<br/>in Rust"]
    deal["Deal<br/>as text"] --> engine
    engine --> steps["Steps, each with<br/>its rule and article"]
    steps --> page["Page in the browser"]
    steps --> cli["Command line"]
    steps --> assistant["Assistant"]
    steps -- "only inputs that<br/>the rules read" --> search["Search for<br/>cheaper structures"]
```

| Read more | |
| --- | --- |
| [The language](docs/language.md) | How to write a deal, a rule and a change |
| [How it is tested](docs/test.md) | The examples of the Basel Committee, and the loans of the two banks row by row |
| [Limits](docs/limits.md) | What is left out, and what is simplified |
| [Architecture](docs/architecture.md) | Files, and why it is built like this |
| [Contributing](CONTRIBUTING.md) | Commands, terms, rules |

## Limits

- One loan at a time, without loans in default, credit cards, shares, securitisations or covered bonds.
- Credit risk and derivatives only. No market risk, operational risk or CVA.
- The conditions for a lower weight are taken as met. A person has to check them.
- Finansinspektionen has not decided about the time after 2027. The page shows both ways. [The full list](docs/limits.md).

## Cite

GitHub shows the citation under *Cite this repository*. It comes from [CITATION.cff](CITATION.cff).

## Disclaimer

For research and education, not for regulatory reporting, and not legal, credit or investment advice. A personal project,
built only from public law and public reports. It is not affiliated with or endorsed by Handelsbanken, Swedbank,
Finansinspektionen, any EU institution or any employer.

## Licence

[MIT](LICENSE) for the program and the rules. The extracts of the law are [© European Union](law/README.md).

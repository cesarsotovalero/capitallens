# How it is tested

Four questions, each answered on every change by a test in [`tests`](../tests).

| Question | Test |
| --- | --- |
| Does a rule say what the law says? | Every quote is looked up in the article that it cites, word for word. Every number in a formula has to be in that article too, or in the note of the rule. `tests/rules.rs` |
| Is the calculation right? | 108 risk weights and 5 portfolios of derivatives that the Basel Committee calculated itself, in `tests/basel.rs`, and loans worked out by hand from the text of the law, in `tests/worked.rs` |
| Is it right about real banks? | The tables below, in `tests/banks.rs` |
| Does it hold for any deal? | 4,100 generated deals, in `tests/deals.rs`: every one has an answer, a guarantee never makes a loan dearer, a likelier default never makes it cheaper, every number has a rule, and every proposed change lowers the capital |

## The Basel Committee's own examples

- [CRE99](https://www.bis.org/basel_framework/chapter/CRE/99.htm) has a table with risk weights for 18 chances of default.
  CapitalLens has the same weights for large companies, small companies, homes and other loans to people: 108 numbers, each
  within 0.01 percentage points. The two columns for credit cards are left out, because CapitalLens has no credit cards.
- Annex 4a of [the standard for derivatives](https://www.bis.org/publ/bcbs279.pdf) has five portfolios with interest rate
  swaps, an option, credit derivatives and commodities, with and without daily exchange of money. All five exposures come
  out the same: 569, 381, 5,406, 936 and 1,879 thousand dollars.

## The home loans of two banks

Swedish banks publish their loans by chance of default, in the table EU CR6 of their risk reports. From the average chance
of default and the average loss of each row, CapitalLens calculates the weight again. The published one comes from hundreds of
thousands of single loans.

| Bank, 31 December 2025 | Risk-weighted assets, published | CapitalLens | Difference |
| --- | ---: | ---: | ---: |
| [Handelsbanken](https://mb.cision.com/Public/3555/4313476/9a9e61c4ddfc389c.pdf), pages 70 to 73 | SEK 69.2 bn | SEK 69.6 bn | +0.6% |
| [Swedbank](https://mb.cision.com/Public/67/4309777/9c0364a36defa385.pdf), pages 59 to 62 | SEK 94.8 bn | SEK 90.9 bn | −4.2% |

| Bank | Chance of default, % | Average | Loss after a default | CapitalLens | Published |
| --- | --- | ---: | ---: | ---: | ---: |
| Handelsbanken | 0.00 to 0.10 | 0.05% | 11.43% | 1.6% | 1.6% |
| Handelsbanken | 0.10 to 0.15 | 0.13% | 14.22% | 4.1% | 4.1% |
| Handelsbanken | 0.15 to 0.25 | 0.21% | 20.82% | 8.7% | 7.8% |
| Handelsbanken | 0.25 to 0.50 | 0.3% | 16.33% | 8.8% | 8.8% |
| Handelsbanken | 0.50 to 0.75 | 0.65% | 18.18% | 17.0% | 16.9% |
| Handelsbanken | 0.75 to 1.75 | 1.56% | 20.15% | 33.7% | 33.5% |
| Handelsbanken | 1.75 to 2.5 | 2.13% | 31.16% | 63.3% | 48.0% |
| Handelsbanken | 2.5 to 5 | 4.62% | 15.15% | 47.9% | 47.1% |
| Handelsbanken | 5 to 10 | 7.45% | 24.29% | 97.2% | 98.5% |
| Handelsbanken | 10 to 20 | 16.72% | 24.4% | 131.7% | 100.6% |
| Handelsbanken | 30 to 100 | 30.53% | 13.81% | 80.6% | 80.5% |
| Swedbank | 0.00 to 0.10 | 0.04% | 21.15% | 2.9% | 3.2% |
| Swedbank | 0.10 to 0.15 | 0.11% | 22.05% | 5.6% | 5.5% |
| Swedbank | 0.15 to 0.25 | 0.17% | 21.34% | 7.6% | 7.6% |
| Swedbank | 0.25 to 0.50 | 0.37% | 18.64% | 11.7% | 12.3% |
| Swedbank | 0.50 to 0.75 | 0.6% | 21.64% | 19.2% | 20.9% |
| Swedbank | 0.75 to 1.75 | 1.19% | 21.79% | 30.6% | 32.2% |
| Swedbank | 1.75 to 2.5 | 2.4% | 24.34% | 53.1% | 54.8% |
| Swedbank | 2.5 to 5 | 4.04% | 24.08% | 70.8% | 71.8% |
| Swedbank | 5 to 10 | 7.86% | 24.04% | 98.6% | 99.2% |
| Swedbank | 10 to 20 | 15.97% | 23.59% | 125.8% | 123.8% |
| Swedbank | 20 to 30 | 27.15% | 22.88% | 133.5% | 134.7% |
| Swedbank | 30 to 100 | 38.4% | 22.41% | 126.6% | 130.1% |

What explains the differences:

- **Small companies.** In three small rows of Handelsbanken, the published weight is about 0.76 of ours. That is the
  discount for small companies (Article 501), which the table does not show separately.
- **Averages.** A row has one average for loans that differ, and the averages are rounded. For Swedbank's best loans, 0.04%
  can be anything from 0.035% to 0.045%, and the law puts a minimum of 0.05% on each loan, not on the average.

For Swedbank's loans to companies with foundation models, only a range can be checked, because a row mixes small and large
companies. All twelve rows are between the weights of the two.

## The output floor

The amounts of the page about the two banks come from the table EU CMS1 in the same reports, which compares the bank's own
models with the standard rules. What the floors of Article 458 add is in the table EU OV1. CapitalLens applies the rising
share of Article 465 to them.

| SEK billion | Handelsbanken | Swedbank |
| --- | ---: | ---: |
| Risk-weighted assets with own models | 526 | 733 |
| Added by the floors of Sweden and Norway | 254 | 199 |
| **Together, as published** | **780** | **932** |
| Under the standard rules | 980 | 1,099 |
| 72.5% of that, the EU floor from 2030 | 711 | 797 |

The reports do not say which part of the floors is Norwegian. It does not change the conclusion that the EU floor takes over
at Handelsbanken in 2028 when the Swedish floors end. All its loans in Norway are SEK 318 billion. Even if the floors there
added 30% of that, its total would be 526 + 95 = 621 billion, and the EU floor of 2028 is 65% of 980, or 637 billion.

## What is not tested

- Nobody from a bank or a supervisor has checked the rules.
- There are no published examples for the standard weights, so those are only compared with loans that were worked out by
  hand from the same text.
- The return on capital is a simple textbook measure. No published number is compared with it.

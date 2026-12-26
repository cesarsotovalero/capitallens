# The language

Two kinds of text files: a deal says what is agreed, and the rules say what follows from it. Both are made to be read by
people who know banks and not programming.

## A deal

One `name = value` on each line. Every line `trade` starts a derivative, and the lines below it belong to it. What follows a
`#` is a comment.

```deal
deal "A loan with an interest rate swap"

borrower = company
sales = 7bn
drawn = 400m
years = 5
pd = 0.3%          # the bank's own estimate

trade
asset = interest
underlying = SEK
notional = 400m
ends = 5
position = down    # the bank gains when the rate goes down
```

Amounts are kronor and can end in `k`, `m` or `bn`. A percentage ends in `%`. What a deal leaves out is assumed, and
`capitallens price` lists what was assumed. All names are in [`rules/1-deal.rules`](../rules/1-deal.rules).

A mistake is explained with its line, such as `line 3: nothing is called borower`.

## A rule

```rules
input borrower "Borrower" one of person "A person", company "A company" default company
input rating "Credit rating" one of none "No rating", good "A or better" default none
input year "Year" number default 2026

result weight "Weight of the borrower" percent
rule weight "A person"
  law "CRR 123(3)" quote "shall be assigned a risk weight of 75 %"
  when borrower is person
  value 75%
rule weight "A company with a rating"
  law "CRR 122(1)" quote "Credit quality step"
  when rating is not none
  value by rating (good: 50%)
rule weight "A company without a rating, until 2032"
  law "CRR 465(3)" quote "assign a risk weight of 65 %"
  note "Only when the bank's own estimate of a default is at most 0.5%."
  until 2032-12-31
  value 65%
rule weight "A company without a rating"
  law "CRR 122(2)" quote "shall be assigned a risk weight of 100 %"
  value 100%
```

- `input` declares something that a deal can say. `default` can be a value or a formula with other names.
- `result` declares something that is calculated, and the `rule`s below it say how. **The first rule that is in force and
  whose `when` is true gives the value.** So exceptions come first, and the general rule last.
- `law` names the article, and `quote` has its exact words. `[…]` marks words that are left out. A test looks every quote up
  in [`law`](../law).
- `note` explains what the law doesn't say in words, such as a formula that is printed as a picture, or an assumption. A
  rule needs a `law` or a `note`.
- `from` and `until` are the first and the last day on which a rule is in force. The rules look at the middle of the year:
  what ends on 30 December 2027 counts for all of 2027.

A name has a unit: `percent`, `money`, `years`, `number`, `yes_or_no`, `text` or `one of` some choices. With `each trade` it
belongs to one derivative, and with `each group` to some derivatives together, such as all of one currency.

## Formulas

| Written | Meaning |
| --- | --- |
| `+ - * / ^` and `< <= > >= =` | As usual |
| `and`, `or`, `not` | |
| `borrower is person\|bank`, `rating is not none` | One of the choices |
| `if a then b else c` | |
| `by rating (step1: 20%, step2: 50%, else 100%)` | A table |
| `by loan_to_value (to 60%: 70%, to 80%: 90%, else 110%)` | A table with limits, each included |
| `min(a, b)`, `max(a, b)`, `abs`, `sqrt`, `exp`, `ln` | |
| `N(x)`, `G(p)` | The normal distribution and its inverse, as in Article 153 |
| `sum(risk_position where ends > 5)` | Over the derivatives |
| `sum(currency_risk by underlying)` | Over groups of derivatives that share a value |
| `own_weight with (property = none)` | The same rules, as if the deal had other inputs |

A rule can use any name, also one that comes later. A name that depends on itself is a mistake.

## A change that makes a deal cheaper

```rules
input years "Years until it is paid back" years default 5
result dear "A dear loan" yes_or_no
rule dear "Longer than three years"
  note "For this example."
  value years > 3

move "The loan lasts three years"
  when dear
  set years = 3
```

`capitallens cheaper` tries every `move` whose `when` is true and that changes an input which the rules read for this deal.
It tries them alone, and two and three together, and shows those that lower the capital.

## Your own rules

```sh
capitallens rules > my.rules                       # all rules in one file, to change
capitallens price my.deal --rules my.rules
```

On the [page](https://www.cesarsotovalero.net/capitallens/#rules), the button *Change this rule* does the same.

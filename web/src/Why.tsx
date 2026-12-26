import type { Book, Price, Rule } from './engine'
import { Quote } from './Law'

/** The formula of a rule with the values in it, such as "3 m × 40%". */
export function formula(rule: Rule, price: Price, book: Book, uses: number[]): string {
  const values = new Map(uses.map((at) => [book.names[price.steps[at]?.name ?? -1]?.id, price.steps[at]?.shown]))
  return rule.value_text
    .replace(/(?<![\w.])[a-z]\w*\b(?!\s*[(:=])/g, (word) => values.get(word) ?? word)
    .replaceAll(' * ', ' × ')
    .replaceAll(' - ', ' − ')
}

interface Props {
  book: Book
  price: Price
  /** The step to explain. */
  at: number
  /** How many levels to open, along the number with the most behind it. */
  open?: number
}

/** One number, the rule and the law behind it, and the numbers that it needs. */
export function Why({ book, price, at, open = 0 }: Props) {
  const step = price.steps[at]
  const name = step && book.names[step.name]
  if (!step || !name) return null
  const label = (
    <>
      <span>
        {name.label}
        {step.of && <small> {step.of}</small>}
      </span>
      <b>{step.shown}</b>
    </>
  )
  const rule = step.rule === null ? undefined : book.rules[step.rule]
  if (!rule) return <div className="step input">{label}</div>
  const most = step.uses.reduce((a, b) => ((price.steps[b]?.uses.length ?? 0) > (price.steps[a]?.uses.length ?? 0) ? b : a), step.uses[0] ?? -1)
  const worked = formula(rule, price, book, step.uses)
  return (
    <details className="step" open={open > 0}>
      <summary>{label}</summary>
      <div className="reason">
        <p className="title">{rule.title}</p>
        {step.uses.length > 0 && worked !== step.shown && <p className="formula">{worked}</p>}
        {rule.law.map((law, i) => (
          <Quote key={i} law={law} />
        ))}
        {rule.note && <p className="note">{rule.note}</p>}
        {step.uses.map((used) => (
          <Why key={used} book={book} price={price} at={used} open={used === most ? open - 1 : 0} />
        ))}
      </div>
    </details>
  )
}

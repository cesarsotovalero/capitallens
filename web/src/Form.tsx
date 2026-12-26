import { useState } from 'react'
import { type Deal, set } from './deal'
import type { Book, Input, Name } from './engine'

interface Props {
  book: Book
  deal: Deal
  /** What the rules read for this deal. Nothing else would change a number. */
  inputs: Input[]
  onChange: (deal: Deal) => void
}

const SHUT = ["The bank's own estimates", 'Price', 'Bank']

/** The deal as fields, only those that make a difference. */
export function Form({ book, deal, inputs, onChange }: Props) {
  const fields = (from: Input[]) =>
    from.map((input) => {
      const name = book.names[input.name]
      if (!name || name.id === 'year') return null
      return (
        <Field
          key={name.id}
          name={name}
          input={input}
          onChange={(value) => onChange(set(deal, input.trade, name.id, value))}
        />
      )
    })
  const whole = inputs.filter((input) => input.trade === null)
  const section = (input: Input) => book.names[input.name]?.section ?? ''
  return (
    <form className="deal" onSubmit={(event) => event.preventDefault()}>
      {[...new Set(whole.map(section))].map((title) => (
        <details key={title} open={!SHUT.includes(title)}>
          <summary>{title}</summary>
          {fields(whole.filter((input) => section(input) === title))}
        </details>
      ))}
      {deal.trades.map((_, i) => (
        <fieldset key={i}>
          <legend>Derivative {deal.trades.length > 1 && i + 1}</legend>
          {fields(inputs.filter((input) => input.trade === i))}
          <button type="button" onClick={() => onChange({ ...deal, trades: deal.trades.filter((_, j) => j !== i) })}>
            Remove this derivative
          </button>
        </fieldset>
      ))}
      <button
        type="button"
        onClick={() => onChange({ ...deal, trades: [...deal.trades, { asset: 'interest', notional: '100m', ends: '5' }] })}
      >
        Add a derivative
      </button>
    </form>
  )
}

/** A number in a deal, without the sign for percent. */
export const NUMBER = /^-?[\d_]*\.?\d+(k|m|bn)?$/
const UNITS: Partial<Record<Name['unit'], string>> = { percent: '%', years: 'years', money: 'kr' }

function Field({ name, input, onChange }: { name: Name; input: Input; onChange: (value: string) => void }) {
  // What is being typed, until the field is left.
  const [typed, setTyped] = useState<string | null>(null)
  const id = `${name.id}-${input.trade ?? ''}`
  const common = { id, className: input.given ? '' : 'assumed', 'aria-describedby': name.help ? `${id}-help` : undefined }
  const field = () => {
    if (name.unit === 'yes_or_no') {
      const change = (checked: boolean) => onChange(checked ? 'yes' : 'no')
      return <input {...common} type="checkbox" checked={input.value === 'yes'} onChange={(e) => change(e.target.checked)} />
    }
    if (name.unit === 'choice') {
      return (
        <select {...common} value={input.value} onChange={(event) => onChange(event.target.value)}>
          {name.choices.map(([key, label]) => (
            <option key={key} value={key}>
              {label}
            </option>
          ))}
        </select>
      )
    }
    const text = name.unit === 'text'
    const value = typed ?? input.value.replace(/[%"]/g, '')
    const right = text ? !value.includes('"') : value === '' || NUMBER.test(value.replaceAll(',', ''))
    const commit = (value: string) => {
      setTyped(value)
      if (text) onChange(value && !value.includes('"') ? `"${value}"` : '')
      else if (value === '') onChange('')
      else if (NUMBER.test(value.replaceAll(',', ''))) onChange(value.replaceAll(',', '') + (name.unit === 'percent' ? '%' : ''))
    }
    return (
      <span className={text ? 'amount words' : 'amount'}>
        <input
          {...common}
          type="text"
          inputMode={text ? 'text' : name.unit === 'money' ? 'text' : 'decimal'}
          autoComplete="off"
          value={value}
          aria-invalid={!right}
          onChange={(event) => commit(event.target.value.trim())}
          onBlur={() => setTyped(null)}
        />
        {UNITS[name.unit]}
      </span>
    )
  }
  return (
    <div className="field">
      <label htmlFor={id}>{name.label}</label>
      {field()}
      {name.help && <small id={`${id}-help`}>{name.help}</small>}
    </div>
  )
}

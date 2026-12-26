import init, * as wasm from './engine/capitallens'

export type Value = number | boolean | string
export type Unit = 'percent' | 'money' | 'years' | 'number' | 'yes_or_no' | 'text' | 'choice'
type Day = [number, number, number]

export interface Name {
  id: string
  label: string
  unit: Unit
  choices: [string, string][]
  level: 'deal' | 'trade' | 'group'
  help: string
  section: string
  input: boolean
}

export interface Rule {
  name: number
  title: string
  law: { place: string; quote: string }[]
  note: string
  from: Day | null
  until: Day | null
  when_text: string
  value_text: string
  line: number
}

export interface Step {
  name: number
  value: Value
  shown: string
  /** The derivative, the group or the other inputs that this step is about. */
  of: string
  rule: number | null
  uses: number[]
}

export interface Input {
  name: number
  trade: number | null
  value: string
  /** If not, the rules assume it. */
  given: boolean
}

export interface Price {
  results: Record<string, number | { missing: string }>
  steps: Step[]
  inputs: Input[]
}

export interface Cheaper {
  moves: number[]
  deal: string
  capital: number
  worth: number
  decides: string
}

export interface Book {
  names: Name[]
  rules: Rule[]
  moves: { title: string; note: string }[]
}

export const start = init

/** The text of the rules, the deals to start from, and the articles of the law. */
export const library = (): [string, [string, string][], [string, string][]] => JSON.parse(wasm.library())

/** Rules that can be applied. Every method throws an error with a message for the reader. */
export class Rules {
  private rules: wasm.Rules
  readonly book: Book

  constructor(readonly text: string) {
    this.rules = new wasm.Rules(text)
    this.book = JSON.parse(this.rules.book())
  }

  price(deal: string): Price {
    return JSON.parse(this.rules.price(deal))
  }

  cheaper(deal: string): Cheaper[] {
    return JSON.parse(this.rules.cheaper(deal))
  }

  /** For each year, the results by name. */
  inYears<Name extends string>(deal: string, years: number[], names: Name[]): Record<Name, Value>[] {
    const rows: Value[][] = JSON.parse(this.rules.in_years(deal, Uint16Array.from(years), names.join(' ')))
    return rows.map((row) => Object.fromEntries(names.map((name, i) => [name, row[i]])) as Record<Name, Value>)
  }
}

import { readFileSync } from 'node:fs'
import { beforeAll, expect, test } from 'vitest'
import { read, set, write } from './deal'
import { Rules, library, start } from './engine'
import { NUMBER } from './Form'
import { money, percent } from './format'
import { marked } from './Law'
import { source } from './RuleBook'
import { formula } from './Why'

let rules: Rules
let examples: Map<string, string>
let articles: Map<string, string>

beforeAll(async () => {
  await start({ module_or_path: readFileSync(new URL('./engine/capitallens_bg.wasm', import.meta.url)) })
  const [text, deals, law] = library()
  rules = new Rules(text)
  examples = new Map(deals)
  articles = new Map(law)
})

const example = (name: string) => read(examples.get(name) ?? '')
const shown = (deal: string, result: string) => {
  const price = rules.price(deal)
  return price.steps[price.results[result] as number]?.shown
}

test('the Swedish floor decides about a home loan, until it ends', () => {
  const deal = example('home-loan')
  expect(shown(write(deal), 'capital')).toBe('106,500')
  expect(shown(write(deal), 'decides')).toBe('The Swedish floor')
  const later = set(set(deal, null, 'floors_go_on', 'no'), null, 'year', '2030')
  expect(shown(write(later), 'decides')).toBe('The output floor of the EU')
  const [, second] = rules.inYears(write(later), [2027, 2030], ['deal_weight'])
  expect(second?.deal_weight).toBeCloseTo(0.725 * 0.24583, 4)
})

test('a deal is the same after it is read and written', () => {
  for (const text of examples.values()) {
    const written = write(read(text))
    expect(read(written)).toEqual(read(text))
    expect(rules.price(written).steps).toEqual(rules.price(text).steps)
  }
  expect(read('sales = 5m # of the group\ntrade\nunderlying = "A # B"').trades).toEqual([{ underlying: '"A # B"' }])
})

test('every field of the examples can be written again', () => {
  for (const text of examples.values()) {
    const { inputs, results, steps } = rules.price(text)
    let deal = read(text)
    for (const input of inputs) {
      const name = rules.book.names[input.name]
      if (!name) throw new Error('no such name')
      if (['money', 'years', 'percent', 'number'].includes(name.unit)) expect(input.value.replace('%', '')).toMatch(NUMBER)
      deal = set(deal, input.trade, name.id, input.value)
    }
    const again = rules.price(write(deal))
    expect(again.steps[again.results.capital as number]?.shown).toBe(steps[results.capital as number]?.shown)
  }
})

test('every quote is found in its article, and every rule in the text', () => {
  for (const rule of rules.book.rules) {
    for (const { place, quote } of rule.law) {
      const parts = quote.split('[…]').length
      expect(marked(articles.get(place.split('(')[0] ?? '') ?? '', quote), `${place}: ${quote}`).toHaveLength(2 * parts + 1)
    }
    const { text } = source(rules.text, rule.line)
    expect(text).toContain(`"${rule.title}"`)
    expect(text.match(/^ +value /gm), text).toHaveLength(1)
  }
})

test('a formula shows the values in it', () => {
  const price = rules.price('method = standard\ndrawn = 60m\nundrawn = 40m')
  const at = price.results.exposure as number
  const step = price.steps[at]
  const rule = rules.book.rules[step?.rule ?? -1]
  if (!step || !rule) throw new Error('no exposure')
  expect(formula(rule, price, rules.book, step.uses)).toBe('60 m + 40 m × 40%')
})

test('a changed rule changes the numbers, and a mistake is explained', () => {
  const changed = new Rules(rules.text.replace('value 25%\nrule swedish_weight "Commercial', 'value 30%\nrule swedish_weight "Commercial'))
  const price = changed.price(examples.get('home-loan') ?? '')
  expect(price.steps[price.results.deal_weight as number]?.shown).toBe('30%')
  expect(() => new Rules('rule nothing "x" note "y" value 1')).toThrow('line 1: nothing is called nothing')
  expect(() => rules.price('drawn = 3m\nborower = person')).toThrow('line 2: nothing is called borower')
})

test('cheaper structures of the credit line', () => {
  const found = rules.cheaper(examples.get('company-loan') ?? '')
  const single = found.filter((proposal) => proposal.moves.length === 1)
  expect(rules.book.moves[single[0]?.moves[0] ?? -1]?.title).toBe('The state guarantees half of the loan, for example through EKN')
})

test('numbers read well', () => {
  expect([money(106_500), money(57_360_000), money(779_729e6), money(-1e6)]).toEqual(['106,500', '57.4 m', '780 bn', '−1 m'])
  expect(percent(0.24583)).toBe('24.6%')
})

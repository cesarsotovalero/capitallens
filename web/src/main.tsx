import '@fontsource-variable/archivo/standard.css'
import '@fontsource-variable/stix-two-text/wght.css'
import './style.css'
import { StrictMode, useEffect, useMemo, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { Banks, Toggle } from './Banks'
import { Cheaper } from './Cheaper'
import { type Deal, read, set, write } from './deal'
import { type Price, Rules, library, start } from './engine'
import { Floors, type Level, tone } from './Floors'
import { Form } from './Form'
import { percent } from './format'
import { Article, OpenLaw, type Place } from './Law'
import { RuleBook } from './RuleBook'
import { Why } from './Why'

const YEARS = [2026, 2027, 2028, 2029, 2030, 2031, 2032, 2033]
const DECIDES: Record<string, string> = {
  standard: 'The standard rules decide.',
  own: 'The bank’s own model decides.',
  sweden: 'The Swedish floor decides.',
  output: 'The floor of the EU decides.',
  limit: 'The floor of the EU decides, up to its limit until 2029.',
}

const message = (error: unknown) => (error instanceof Error ? error.message : String(error))

function App() {
  const [text, examples, articles] = useMemo(library, [])
  const [rules, setRules] = useState(() => new Rules(text))
  const [deal, setDeal] = useState(() => read(examples[0]?.[1] ?? ''))
  const [law, setLaw] = useState<Place | null>(null)
  const [view, setView] = useState(location.hash)
  useEffect(() => {
    const change = () => {
      setView(location.hash)
      scrollTo(0, 0)
    }
    addEventListener('hashchange', change)
    return () => removeEventListener('hashchange', change)
  }, [])
  const link = (to: string, name: string) => (
    <a href={to || '#'} aria-current={view === to || (to === '#deal' && !view) ? 'page' : undefined}>
      {name}
    </a>
  )
  return (
    <OpenLaw value={setLaw}>
      <header className="top">
        <a className="brand" href="#deal">
          <img src="./mark.svg" alt="" width="34" height="34" />
          CapitalLens
        </a>
        <nav>
          {link('#deal', 'A deal')}
          {link('#banks', 'Two banks')}
          {link('#rules', 'The rules')}
          <a href="https://github.com/cesarsotovalero/capitallens">Code</a>
        </nav>
      </header>
      {rules.text !== text && (
        <p className="changed" role="status">
          You changed the rules, so these numbers do not follow the law.{' '}
          <button type="button" onClick={() => setRules(new Rules(text))}>
            Undo your changes
          </button>
        </p>
      )}
      {view === '#banks' ? (
        <Banks rules={rules} examples={examples} />
      ) : view === '#rules' ? (
        <RuleBook rules={rules} original={text} onChange={setRules} />
      ) : (
        <DealPage rules={rules} deal={deal} examples={examples} onChange={setDeal} />
      )}
      <footer>
        <p>
          CapitalLens is for learning, not for reports to a supervisor. It simplifies the law, and{' '}
          <a href="https://github.com/cesarsotovalero/capitallens/blob/main/docs/limits.md">a list says where</a>.
          Nothing that you type leaves this page.
        </p>
        <p>
          By <a href="https://www.cesarsotovalero.net">César Soto Valero</a>. Law: © European Union, EUR-Lex.
        </p>
      </footer>
      {law && <Article law={law} articles={new Map(articles)} onClose={() => setLaw(null)} />}
    </OpenLaw>
  )
}

interface DealProps {
  rules: Rules
  deal: Deal
  examples: [string, string][]
  onChange: (deal: Deal) => void
}

const NAMES = ['exposure', 'derivative_exposure', 'standard_total', 'own_total', 'swedish_total', 'swedish_weight', 'floor_total', 'deal_rwa', 'decides'] as const

function calculate(rules: Rules, text: string) {
  return { text, price: rules.price(text), years: rules.inYears(text, YEARS, [...NAMES]) }
}

function DealPage({ rules, deal, examples, onChange }: DealProps) {
  const text = write(deal)
  const now = useMemo(() => {
    try {
      return calculate(rules, text)
    } catch (error) {
      return message(error)
    }
  }, [rules, text])
  // While something is wrong, the last numbers stay.
  const [last, setLast] = useState(now)
  if (typeof now !== 'string' && now !== last) setLast(now)
  const shown = typeof now === 'string' ? last : now
  const error = typeof now === 'string' ? now : ''
  if (typeof shown === 'string') return <p className="error">{shown}</p>

  const { price, years } = shown
  const step = (id: string) => {
    const at = price.results[id]
    return typeof at === 'number' ? price.steps[at] : undefined
  }
  const year = Number(price.steps.find((step) => rules.book.names[step.name]?.id === 'year')?.value)
  const decides = String(step('decides')?.value)
  const change = (name: string, value: string) => onChange(set(deal, null, name, value))
  const own = step('method_used')?.value !== 'standard'
  const weights = (name: (typeof NAMES)[number]) =>
    years.map((row) => Number(row[name]) / (Number(row.exposure) + Number(row.derivative_exposure)) || 0)
  const floored = weights('swedish_total').map((weight, i) => (years[i]?.swedish_weight ? weight : null))
  const levels: Level[] = [
    { name: 'Standard rules', tone: 'standard', values: weights('standard_total') },
    ...(own ? [{ name: 'Own model', tone: 'own' as const, values: weights('own_total') }] : []),
    ...(floored.some((weight) => weight !== null) ? [{ name: 'Swedish floor', tone: 'sweden' as const, values: floored }] : []),
    { name: 'EU floor', tone: 'output', values: weights('floor_total') },
  ]
  return (
    <main className={error ? 'stale' : ''}>
      <div className="hall">
        <div className="pick">
          <label htmlFor="example">Start from</label>
          <select
            id="example"
            value={examples.find(([, text]) => read(text).title === deal.title)?.[0] ?? ''}
            onChange={(event) => onChange(read(examples.find(([id]) => id === event.target.value)?.[1] ?? ''))}
          >
            <option value="" hidden>
              Your own deal
            </option>
            {examples.map(([id, text]) => (
              <option key={id} value={id}>
                {read(text).title}
              </option>
            ))}
          </select>
        </div>
        <h1>
          {deal.title || 'This deal'} takes {step('capital')?.shown} kronor of the bank’s capital in {year}.{' '}
          {DECIDES[decides]}
        </h1>
        <div className="view">
          <Floors
            title={`Weight of the deal in each year, and what decides about it. In ${year}: ${step('deal_weight')?.shown}`}
            years={YEARS}
            columns={{ name: 'This deal', values: weights('deal_rwa'), decides: years.map((row) => tone(row.decides)) }}
            levels={levels}
            show={(weight) => percent(weight)}
            year={year}
            onYear={(year) => change('year', String(year))}
          >
            <Toggle on={deal.values.floors_go_on === 'no'} onChange={(ends) => change('floors_go_on', ends ? 'no' : '')} />
          </Floors>
          <dl>
            <Figure label="Capital" value={step('capital')?.shown} more={`${step('deal_rwa')?.shown ?? '–'} of risk-weighted assets × ${step('requirement')?.shown ?? '–'}`} />
            <Figure label="Return on that capital" value={step('return_on_capital')?.shown} more={`${step('profit')?.shown ?? '–'} of profit in a year, after tax`} />
            <Figure label="Margin that gives the wanted return" value={step('margin_needed')?.shown} more="All else stays the same" />
          </dl>
        </div>
      </div>
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      <div className="desk">
        <section>
          <h2>The deal</h2>
          <p className="quiet">Only what makes a difference is here. A dashed value is assumed until you change it.</p>
          <Form book={rules.book} deal={deal} inputs={price.inputs} onChange={(deal) => onChange({ ...deal, title: '' })} />
          <DealText text={text} onChange={onChange} />
        </section>
        <Reasons key={decides} rules={rules} price={price} decides={decides} own={own} />
      </div>
      {!error && (
        <Cheaper rules={rules} deal={text} capital={Number(step('capital')?.value)} floored={decides === 'sweden'} onUse={(deal) => onChange({ ...read(deal), title: '' })} />
      )}
    </main>
  )
}

function Figure({ label, value, more }: { label: string; value?: string; more: string }) {
  return (
    <div>
      <dt>{label}</dt>
      <dd>
        <b>{value ?? '–'}</b>
        <small>{more}</small>
      </dd>
    </div>
  )
}

function Reasons({ rules, price, decides, own }: { rules: Rules; price: Price; decides: string; own: boolean }) {
  const choices = [
    ['standard_total', 'Standard rules'],
    ...(own ? [['own_total', 'Own model']] : []),
    ...(decides === 'sweden' ? [['swedish_total', 'Swedish floor']] : []),
    ['floor_total', 'EU floor'],
    ['deal_rwa', 'The whole bank'],
    ['return_on_capital', 'Return'],
  ] as [string, string][]
  const [chosen, setChosen] = useState({ standard: 'standard_total', own: 'own_total', sweden: 'swedish_total' }[decides] ?? 'floor_total')
  const at = price.results[chosen]
  return (
    <section>
      <h2>Why</h2>
      <div className="choice" role="group" aria-label="What to explain">
        {choices.map(([id, name]) => (
          <button key={id} type="button" aria-pressed={chosen === id} onClick={() => setChosen(id)}>
            {name}
          </button>
        ))}
      </div>
      {typeof at === 'number' ? <Why key={chosen} book={rules.book} price={price} at={at} open={3} /> : <p>{at?.missing}</p>}
    </section>
  )
}

function DealText({ text, onChange }: { text: string; onChange: (deal: Deal) => void }) {
  const [typed, setTyped] = useState<string | null>(null)
  const value = typed ?? text
  return (
    <details className="text">
      <summary>The deal as text</summary>
      <p className="quiet">The command line and an assistant read the same text.</p>
      <textarea
        aria-label="The deal as text"
        spellCheck={false}
        rows={value.split('\n').length + 1}
        value={value}
        onChange={(event) => {
          setTyped(event.target.value)
          onChange(read(event.target.value))
        }}
        onBlur={() => setTyped(null)}
      />
    </details>
  )
}

await start()
createRoot(document.getElementById('root') as HTMLElement).render(
  <StrictMode>
    <App />
  </StrictMode>,
)

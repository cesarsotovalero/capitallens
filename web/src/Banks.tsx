import { useMemo, useState } from 'react'
import { read, set, write } from './deal'
import type { Rules } from './engine'
import { Floors, tone } from './Floors'
import { money, percent } from './format'

const YEARS = [2025, 2026, 2027, 2028, 2029, 2030, 2031, 2032]
const BANKS = [
  ['handelsbanken', 'Handelsbanken', 'https://mb.cision.com/Public/3555/4313476/9a9e61c4ddfc389c.pdf'],
  ['swedbank', 'Swedbank', 'https://mb.cision.com/Public/67/4309777/9c0364a36defa385.pdf'],
] as const

/** Which floor holds up each bank, and what that does to the price of a loan. */
export function Banks({ rules, examples }: { rules: Rules; examples: [string, string][] }) {
  const [floors, setFloors] = useState(false)
  const [year, setYear] = useState(2030)
  const end = floors ? 'yes' : 'no'
  return (
    <main>
      <h1>If the Swedish floors end in 2027, the floor of the EU takes over</h1>
      <p className="lead">
        Banks measure risk with their own models. Two floors keep the result up: the one of Finansinspektionen for loans
        on property in Sweden, decided until 2027, and the one of the EU, which rises every year until 2030. Until 2029, the EU floor adds at most a quarter.
      </p>
      <Toggle on={!floors} onChange={(ends) => setFloors(!ends)} />
      <div className="pair">
        {BANKS.map(([id, name, source]) => (
          <section key={id} className="hall">
            <h2>{name}</h2>
            <Bank rules={rules} bank={id} floors={end} year={year} onYear={setYear} />
            <p className="quiet">
              Risk-weighted assets in kronor, from its <a href={source}>report on 31 December 2025</a>. The loans of the
              bank stay the same in all years.
            </p>
          </section>
        ))}
      </div>
      <p className="quiet">
        The amounts of the Swedish floors include the similar floors for loans in Norway, because the reports do not split
        them. Here they end together, so the step after 2027 is somewhat too large.
      </p>
      <Loans rules={rules} examples={examples} />
    </main>
  )
}

export function Toggle({ on, onChange }: { on: boolean; onChange: (on: boolean) => void }) {
  return (
    <label className="toggle">
      <input type="checkbox" role="switch" checked={on} onChange={(event) => onChange(event.target.checked)} />
      The Swedish floors end in 2027
    </label>
  )
}

interface BankProps {
  rules: Rules
  bank: string
  floors: string
  year: number
  onYear: (year: number) => void
}

function Bank({ rules, bank, floors, year, onYear }: BankProps) {
  const rows = useMemo(() => {
    // A loan of one krona, to see what decides about homes.
    const deal = `bank = ${bank}\nfloors_go_on = ${floors}\nborrower = person\nproperty = home\nproperty_value = 2\ndrawn = 1`
    const names = ['bank_own', 'bank_unfloored', 'floors_in_force', 'floor_share', 'bank_standard', 'bank_before', 'decides'] as const
    return rules.inYears(deal, YEARS, [...names])
  }, [rules, bank, floors])
  const values = (name: keyof (typeof rows)[number]) => rows.map((row) => Number(row[name]))
  return (
    <Floors
      title="Risk-weighted assets of the bank by year, and what decides about them"
      years={YEARS}
      columns={{ name: 'The bank', values: values('bank_before'), decides: rows.map((row) => tone(row.decides)) }}
      levels={[
        { name: 'Standard rules', tone: 'standard', values: values('bank_standard') },
        { name: 'Own models', tone: 'own', values: values('bank_own') },
        { name: 'With the Swedish floors', tone: 'sweden', values: rows.map((row) => (row.floors_in_force ? Number(row.bank_unfloored) : null)) },
        { name: 'EU floor', tone: 'output', values: rows.map((row) => Number(row.floor_share) * Number(row.bank_standard)) },
      ]}
      show={money}
      year={year}
      onYear={onYear}
    />
  )
}

/** The same loans in 2030, with and without the Swedish floors. */
function Loans({ rules, examples }: { rules: Rules; examples: [string, string][] }) {
  const rows = useMemo(
    () =>
      examples.map(([id, text]) => {
        const weight = (bank: string, floors: string) => {
          const deal = set(set(read(text), null, 'floors_go_on', floors), null, 'bank', bank)
          return Number(rules.inYears(write(deal), [2030], ['deal_weight'])[0]?.deal_weight)
        }
        return { id, title: read(text).title, now: weight('handelsbanken', 'yes'), later: BANKS.map(([bank]) => weight(bank, 'no')) }
      }),
    [rules, examples],
  )
  return (
    <section>
      <h2>Homes would need less capital, offices more</h2>
      <p>
        The Swedish floors ask for 25% on homes and 35% on commercial property. The EU floor asks for 72.5% of the
        standard rules, which are strict on offices. These are the weights of the same loans in 2030.
      </p>
      <div className="scroll">
        <table>
          <thead>
            <tr>
              <th scope="col">Loan</th>
              <th scope="col">With the Swedish floors</th>
              {BANKS.map(([id, name]) => (
                <th key={id} scope="col">
                  Without, at {name}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={row.id}>
                <th scope="row">{row.title}</th>
                <td>{percent(row.now)}</td>
                {row.later.map((later, i) => (
                  <td key={i}>
                    {percent(later)} <Change by={later / row.now - 1} />
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  )
}

const Change = ({ by }: { by: number }) =>
  Math.abs(by) < 0.005 ? <span className="quiet">the same</span> : <span className="quiet">{(by > 0 ? '+' : '') + percent(by, 0)}</span>

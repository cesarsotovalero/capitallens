import { useMemo, useState } from 'react'
import type { Rules } from './engine'
import { money } from './format'

interface Props {
  rules: Rules
  deal: string
  capital: number
  /** A Swedish floor decides. */
  floored: boolean
  onUse: (deal: string) => void
}

/** Changes to the deal that lower its capital. */
export function Cheaper({ rules, deal, capital, floored, onUse }: Props) {
  const found = useMemo(() => rules.cheaper(deal), [rules, deal])
  const [together, setTogether] = useState(false)
  const single = found.filter((proposal) => proposal.moves.length === 1)
  const shown = together ? found.filter((proposal) => proposal.moves.length > 1).slice(0, 8) : single
  return (
    <section>
      <h2>What would make it cheaper</h2>
      {found.length === 0 ? (
        <p>
          None of the changes that CapitalLens knows lowers the capital of this deal.
          {floored &&
            ' When a Swedish floor decides, only the size of the loan counts: a better borrower or more security changes nothing.'}
        </p>
      ) : (
        <>
          <p>
            Each change is worth at most what the saved capital costs in a year. If a guarantee is cheaper than that, it
            pays off.
          </p>
          {single.length < found.length && (
            <div className="choice" role="group" aria-label="How many changes">
              <button type="button" aria-pressed={!together} onClick={() => setTogether(false)}>
                One change
              </button>
              <button type="button" aria-pressed={together} onClick={() => setTogether(true)}>
                Two or three together
              </button>
            </div>
          )}
          <ul className="cheaper">
            {shown.map((proposal) => (
              <li key={proposal.moves.join()}>
                <div className="what">
                  {proposal.moves.map((i) => (
                    <p key={i}>{rules.book.moves[i]?.title}</p>
                  ))}
                </div>
                <div className="bar" aria-hidden="true">
                  <i style={{ width: `${(100 * proposal.capital) / capital}%` }} />
                </div>
                <p className="left">
                  <b>{money(proposal.capital)}</b> of {money(capital)} left
                </p>
                <p className="worth">
                  Worth <b>{money(proposal.worth)}</b> a year
                </p>
                <button type="button" onClick={() => onUse(proposal.deal)}>
                  Change the deal
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  )
}

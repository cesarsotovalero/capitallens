import { useMemo, useState } from 'react'
import { type Rule, Rules } from './engine'
import { Quote } from './Law'

interface Props {
  rules: Rules
  /** The rules as they are in the law. */
  original: string
  onChange: (rules: Rules) => void
}

const DAY = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'long', year: 'numeric' })
const day = ([year, month, day]: NonNullable<Rule['from']>) => DAY.format(new Date(year, month - 1, day))

/** The lines of a rule in the text, from its first line to the next statement. */
export function source(text: string, line: number): { start: number; end: number; text: string } {
  const lines = text.split('\n')
  let end = line
  while (end < lines.length && /^\s/.test(lines[end] ?? '')) end++
  return { start: line - 1, end, text: lines.slice(line - 1, end).join('\n') }
}

/** All rules, to read, to search and to change. */
export function RuleBook({ rules, original, onChange }: Props) {
  const [search, setSearch] = useState('')
  const [edited, setEdited] = useState<number | null>(null)
  const { names, rules: all } = rules.book
  const words = search.toLowerCase().split(/\s+/).filter(Boolean)
  const found = all.map((rule, i) => ({ rule, i })).filter(({ rule }) => {
    const text = [names[rule.name]?.label, rule.title, rule.note, rule.value_text, ...rule.law.flatMap((law) => [law.place, law.quote])]
    const all = text.join(' ').toLowerCase()
    return words.every((word) => all.includes(word))
  })
  const changed = rules.text !== original
  return (
    <main>
      <h1>The law as {all.length} rules that you can read, run and change</h1>
      <p className="lead">
        Each rule quotes the paragraph that it comes from. For every number, the first rule that is in force and fits the
        deal is used. Change one, and every page uses your version.
      </p>
      <div className="tools">
        <label htmlFor="search">Find a rule</label>
        <input id="search" type="search" placeholder="home, CRR 125, guarantor" value={search} onChange={(e) => setSearch(e.target.value)} />
        <span className="quiet" role="status">
          {found.length} of {all.length}
        </span>
        <a href={`data:text/plain;charset=utf-8,${encodeURIComponent(rules.text)}`} download="capital.rules">
          Save the rules as a file
        </a>
        {changed && (
          <button type="button" onClick={() => onChange(new Rules(original))}>
            Undo your changes
          </button>
        )}
      </div>
      <ol className="rules">
        {found.map(({ rule, i }, at) => {
          const name = names[rule.name]
          const first = found[at - 1]?.rule.name !== rule.name
          return (
            <li key={i} className={first ? 'first' : ''}>
              {first && <h2>{name?.label}</h2>}
              {edited === i ? (
                <Editor rules={rules} line={rule.line} onChange={onChange} onClose={() => setEdited(null)} />
              ) : (
                <div className="rule">
                  <div>
                  <h3>{rule.title}</h3>
                  {(rule.from || rule.until) && (
                    <p className="note">
                      {rule.from && `From ${day(rule.from)}. `}
                      {rule.until && `Until ${day(rule.until)}.`}
                    </p>
                  )}
                  {rule.law.map((law, j) => (
                    <Quote key={j} law={law} />
                  ))}
                  {rule.note && <p className="note">{rule.note}</p>}
                  </div>
                  <div>
                  <pre>
                    {rule.when_text && `when ${rule.when_text}\n`}
                    {rule.value_text}
                  </pre>
                  <button type="button" onClick={() => setEdited(i)}>
                    Change this rule
                  </button>
                  </div>
                </div>
              )}
            </li>
          )
        })}
      </ol>
      {found.length === 0 && <p>No rule has these words. Try an article, such as CRR 125.</p>}
    </main>
  )
}

function Editor({ rules, line, onChange, onClose }: { rules: Rules; line: number; onChange: (rules: Rules) => void; onClose: () => void }) {
  const old = useMemo(() => source(rules.text, line), [rules, line])
  const [text, setText] = useState(old.text)
  const [error, setError] = useState('')
  const use = () => {
    const lines = rules.text.split('\n')
    lines.splice(old.start, old.end - old.start, ...text.trimEnd().split('\n'))
    try {
      onChange(new Rules(lines.join('\n')))
      onClose()
    } catch (error) {
      // Count from the first line of this rule, not of all the rules.
      const message = error instanceof Error ? error.message : String(error)
      setError(message.replace(/^line (\d+)/, (_, n) => `line ${Number(n) - old.start}`))
    }
  }
  return (
    <div className="editor">
      <textarea aria-label="The text of the rule" spellCheck={false} rows={text.split('\n').length + 1} value={text} onChange={(e) => setText(e.target.value)} />
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      <button type="button" className="main" onClick={use}>
        Use this rule
      </button>{' '}
      <button type="button" onClick={onClose}>
        Cancel
      </button>
    </div>
  )
}

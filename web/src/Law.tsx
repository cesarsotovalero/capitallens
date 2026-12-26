import { createContext, useContext, useEffect, useRef } from 'react'

export interface Place {
  place: string
  quote: string
}

/** Opens an article of the law, with a quote marked. */
export const OpenLaw = createContext<(place: Place) => void>(() => {})

export function Quote({ law }: { law: Place }) {
  const open = useContext(OpenLaw)
  return (
    <blockquote lang={/[åäö]/.test(law.quote) ? 'sv' : 'en'}>
      “{law.quote}”{' '}
      <button type="button" className="place" onClick={() => open(law)}>
        {law.place}
      </button>
    </blockquote>
  )
}

/** The text in pieces. Every second one is a part of the quote. */
export function marked(text: string, quote: string): string[] {
  const pieces: string[] = []
  let rest = text
  for (const part of quote.split('[…]').map((part) => part.trim()).filter(Boolean)) {
    const words = part.split(/\s+/).map((word) => word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'))
    const found = new RegExp(words.join('\\s+')).exec(rest)
    if (!found) break
    pieces.push(rest.slice(0, found.index), found[0])
    rest = rest.slice(found.index + found[0].length)
  }
  return [...pieces, rest]
}

export function Article({ law, articles, onClose }: { law: Place; articles: Map<string, string>; onClose: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null)
  const short = law.place.split('(')[0] ?? law.place
  const [title, source, ...lines] = (articles.get(short) ?? '').trim().split('\n')
  useEffect(() => {
    dialog.current?.showModal()
    dialog.current?.querySelector('mark')?.scrollIntoView({ block: 'center' })
  }, [])
  const swedish = short.startsWith('FI')
  return (
    <dialog ref={dialog} onClose={onClose} onClick={(event) => event.target === dialog.current && dialog.current.close()}>
      <div>
        <header>
          <h2>{title}</h2>
          <button type="button" onClick={() => dialog.current?.close()}>
            Close
          </button>
        </header>
        <p className="quiet">
          {source}. “[…]” marks what is left out.{' '}
          {swedish ? (
            <a href="https://www.fi.se/sv/publicerat/sarskilda-pm-beslut/2025/klart-fi-forlanger-riskviktsgolven-for-svenska-bolan-och-kommersiella-fastigheter/">
              The decision at Finansinspektionen
            </a>
          ) : (
            <a href="https://eur-lex.europa.eu/eli/reg/2013/575/oj">The whole regulation at EUR-Lex</a>
          )}
        </p>
        <div className="article">
          {marked(lines.join('\n').trim(), law.quote).map((piece, i) => (i % 2 ? <mark key={i}>{piece}</mark> : piece))}
        </div>
      </div>
    </dialog>
  )
}

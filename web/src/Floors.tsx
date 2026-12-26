import { type ReactNode, useEffect, useId, useRef, useState } from 'react'
import type { Value } from './engine'
import { step } from './format'

export type Tone = 'standard' | 'own' | 'sweden' | 'output'
/** The limit of the EU floor has the color of that floor. */
export const tone = (decides: Value) => (decides === 'limit' ? 'output' : decides) as Tone

export interface Level {
  name: string
  tone: Tone
  /** A level is not there in years without a number. */
  values: (number | null)[]
}

interface Props {
  title: string
  years: number[]
  levels: Level[]
  /** The columns, each as high as what counts in that year, and what decides about it. */
  columns: { name: string; values: number[]; decides: Tone[] }
  show: (value: number) => string
  year: number
  onYear: (year: number) => void
  /** Shown below the years. */
  children?: ReactNode
}

const [LEFT, RIGHT, ABOVE, HEIGHT] = [66, 4, 14, 300]

/** One column for each year. It stands as high as the level that decides, which colors its capital. */
export function Floors({ title, years, levels, columns, show, year, onYear, children }: Props) {
  const [width, setWidth] = useState(700)
  const [pointed, setPointed] = useState<number | null>(null)
  const box = useRef<HTMLDivElement>(null)
  const id = useId()
  useEffect(() => {
    if (!box.current) return
    const observer = new ResizeObserver(([entry]) => entry && setWidth(entry.contentRect.width))
    observer.observe(box.current)
    return () => observer.disconnect()
  }, [])

  const highest = Math.max(...columns.values, ...levels.flatMap((level) => level.values.map((value) => value ?? 0)))
  const unit = step(highest || 1)
  const top = Math.ceil((highest * 1.02) / unit) * unit || unit
  const marks = Array.from({ length: Math.round(top / unit) + 1 }, (_, i) => i * unit)
  const slot = (width - LEFT - RIGHT) / years.length
  const x = (i: number) => LEFT + i * slot
  const y = (value: number) => HEIGHT - (value / top) * (HEIGHT - ABOVE)
  const steps = (values: (number | null)[]) =>
    values
      .map((value, i) => {
        if (value === null) return ''
        return `${i > 0 && values[i - 1] !== null ? 'L' : 'M'}${x(i).toFixed(1)},${y(value).toFixed(1)} H${x(i + 1).toFixed(1)}`
      })
      .join(' ')

  const shown = pointed ?? Math.max(0, years.indexOf(year))
  const shaft = Math.min(slot - 14, 72)
  return (
    <figure className="floors">
      <figcaption id={id}>
        <span className="when">{years[shown]}</span>
        <span>
          {columns.name} <b>{show(columns.values[shown] ?? 0)}</b>
        </span>
        {levels.map((level) => {
          const value = level.values[shown]
          return (
            <span key={level.name} className={level.tone}>
              <i className="key" aria-hidden="true" />
              {level.name} <b>{value == null ? 'none' : show(value)}</b>
            </span>
          )
        })}
      </figcaption>
      <div ref={box}>
        <svg width={width} height={HEIGHT + 2} role="img" aria-label={title} aria-describedby={id}>
          {marks.map((mark) => (
            <g key={mark} className="grid">
              <line x1={LEFT} x2={width - RIGHT} y1={y(mark)} y2={y(mark)} />
              <text x={LEFT - 10} y={y(mark)} dy="0.35em" textAnchor="end">
                {show(mark)}
              </text>
            </g>
          ))}
          {years.map((each, i) => {
            const height = y(columns.values[i] ?? 0)
            const from = x(i) + (slot - shaft) / 2
            return (
              <g key={each} className={`column ${columns.decides[i]}${i === shown ? ' shown' : ''}`}>
                <rect className="shaft" x={from} y={height} width={shaft} height={HEIGHT - height} />
              </g>
            )
          })}
          {levels.map((level) => (
            <path key={level.name} className={`level ${level.tone}`} d={steps(level.values)} />
          ))}
          {years.map((each, i) => {
            const height = y(columns.values[i] ?? 0)
            return (
              <g key={each} className={columns.decides[i]}>
                <rect className="capital" x={x(i) + 3} y={height - 4} width={slot - 6} height={8} rx={2} />
                <rect
                  className="touch"
                  x={x(i)}
                  y={0}
                  width={slot}
                  height={HEIGHT}
                  onPointerEnter={() => setPointed(i)}
                  onPointerLeave={() => setPointed(null)}
                  onClick={() => onYear(each)}
                />
              </g>
            )
          })}
        </svg>
      </div>
      <div className="years" style={{ paddingLeft: LEFT, paddingRight: RIGHT }}>
        {years.map((each, i) => (
          <button
            key={each}
            type="button"
            aria-label={String(each)}
            aria-pressed={each === year}
            onClick={() => onYear(each)}
            onFocus={() => setPointed(i)}
            onBlur={() => setPointed(null)}
          >
            <span>20</span>{each - 2000}
          </button>
        ))}
      </div>
      {children}
      <details>
        <summary>Show as a table</summary>
        <div className="scroll">
          <table>
            <thead>
              <tr>
                <th scope="col">Year</th>
                <th scope="col">{columns.name}</th>
                {levels.map((level) => (
                  <th key={level.name} scope="col">
                    {level.name}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {years.map((each, i) => (
                <tr key={each}>
                  <th scope="row">{each}</th>
                  <td>{show(columns.values[i] ?? 0)}</td>
                  {levels.map((level) => (
                    <td key={level.name}>{level.values[i] == null ? '–' : show(level.values[i])}</td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </details>
    </figure>
  )
}

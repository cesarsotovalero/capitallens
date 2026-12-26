const MINUS = '−'

const plain = (value: number, digits: number) =>
  value.toLocaleString('en-US', { maximumFractionDigits: digits }).replace('-', MINUS)

/** Kronor: 106,500, then 57.4 m and 779.7 bn. */
export function money(kronor: number): string {
  const size = Math.abs(kronor)
  if (size >= 1e9) return `${plain(kronor / 1e9, size >= 1e11 ? 0 : 1)} bn`
  if (size >= 1e6) return `${plain(kronor / 1e6, size >= 1e8 ? 0 : 1)} m`
  return plain(kronor, 0)
}

export const percent = (part: number, digits = 1) => `${plain(part * 100, digits)}%`

/** A round step for about `count` marks on an axis. */
export function step(range: number, count = 4): number {
  const rough = range / count
  const power = 10 ** Math.floor(Math.log10(rough))
  const factor = [1, 2, 2.5, 5, 10].find((factor) => factor * power >= rough) ?? 10
  return factor * power
}

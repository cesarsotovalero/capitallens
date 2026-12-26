/** The lines of a deal, by name. The engine checks them. */
export interface Deal {
  title: string
  values: Record<string, string>
  trades: Record<string, string>[]
}

export function read(text: string): Deal {
  const deal: Deal = { title: '', values: {}, trades: [] }
  for (const full of text.split('\n')) {
    const line = full.replace(/("[^"]*")|#.*/g, '$1').trim()
    const [name, value] = line.split(/\s*=\s*(.*)/)
    const title = line.match(/^deal\s+"(.*)"$/)
    if (title) deal.title = title[1] ?? ''
    else if (line === 'trade') deal.trades.push({})
    else if (name) (deal.trades.at(-1) ?? deal.values)[name] = value ?? ''
  }
  return deal
}

export function write(deal: Deal): string {
  const lines = (values: Record<string, string>) =>
    Object.entries(values).map(([name, value]) => (value ? `${name} = ${value}\n` : `${name}\n`)).join('')
  const title = deal.title ? `deal "${deal.title}"\n\n` : ''
  return title + lines(deal.values) + deal.trades.map((trade) => `\ntrade\n${lines(trade)}`).join('')
}

/** The deal with another value, or without it, so that the rules assume one. */
export function set(deal: Deal, trade: number | null, name: string, value: string): Deal {
  const change = (values: Record<string, string>) => {
    const { [name]: _, ...others } = values
    return value ? { ...values, [name]: value } : others
  }
  return trade === null
    ? { ...deal, values: change(deal.values) }
    : { ...deal, trades: deal.trades.map((old, i) => (i === trade ? change(old) : old)) }
}

// The guides for providers that take a password. They come from the list that the app uses, so
// that both name the same servers. The top of the list explains its columns.
import { readFile } from 'node:fs/promises'
import { esc } from './page.mjs'
import { fill } from './words.mjs'

export const host = (server) => server.split(':')[0]
export const code = (name) => `<code dir="ltr">${esc(name)}</code>`

const file = await readFile(new URL('../../crates/core/src/providers/listed.tsv', import.meta.url), 'utf8')
const [names, ...lines] = file.trimEnd().split('\n').filter((line) => !line.startsWith('#')).map((line) => line.split('\t'))
const rows = lines.map((cells) => Object.fromEntries(names.map((name, i) => [name, cells[i] ?? ''])))

/** One per provider. Those with other servers for some domains have several lines. */
export const LISTED = [...new Set(rows.map(({ id }) => id))].map((id) => {
  const sets = rows.filter((row) => row.id === id)
  return {
    ...sets[0],
    first: sets[0].name.split(', ')[0],
    how: sets[0].how.split(' '),
    servers: sets.map(({ imap, smtp, domains }) => ({ imap, smtp, domains: domains.split(' ').filter((domain) => domain && !domain.startsWith('.')) })),
  }
})

function steps({ first, how, term, path, domains }, text) {
  const has = (word) => how.includes(word)
  const where = path ? `<small dir="ltr">${esc(path)}</small>` : ''
  const called = term && !/^app password$/i.test(term) ? ` ${fill(text.called, `<bdi>${esc(term)}</bdi>`)}` : ''
  const found = domains ? text.findsServers : text.enterServers
  return [
    has('rules') && text.rules,
    has('plan') && text.plan,
    has('switch') && `${fill(text.mailSettings, esc(first))} ${text.turnOn}${has('app') ? '' : where}`,
    has('app') && `${text.nameIt}${called}${where}`,
    has('2fa') && `${text.anyApp}${called}${has('switch') ? '' : where}`,
    has('bridge') && text.bridge,
    has('app') || has('bridge') ? text.paste : `${text.typePassword}${has('2fa') ? '' : called}${has('switch') || has('2fa') ? '' : where}`,
    !has('bridge') && found,
  ].filter(Boolean)
}

/** Written like the guides in guides.mjs. */
export const listed = (one) => ({
  name: one.name,
  title: `Add ${one.name} to Barre: IMAP and SMTP settings`,
  description: `How to read ${one.name} in Barre on Windows, Mac and Linux: ${host(one.servers[0].imap)}, ${host(one.servers[0].smtp)}, and which password to use.`,
  servers: one.servers,
  help: one.help,
  steps: (text) => steps(one, text),
  open: (text) => (one.action ? [[fill(text.open, esc(one.first)), one.action]] : []),
})

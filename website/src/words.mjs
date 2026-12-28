// The words of the site. words.tsv has the front page, one language per line, English first.
// pages/ has the guides and the privacy page, one file per language.
import { readFile } from 'node:fs/promises'

const RTL = ['ar', 'fa', 'he']
const [head, ...lines] = (await readFile(new URL('words.tsv', import.meta.url), 'utf8')).trimEnd().split('\n').map((line) => line.split('\t'))

const pairs = async (code) => (await readFile(new URL(`pages/${code}.tsv`, import.meta.url), 'utf8')).trimEnd().split('\n').map((line) => line.split('\t'))
const KEYS = (await pairs('en')).map(([key]) => key)

async function text(code) {
  const words = Object.fromEntries(await pairs(code))
  const missing = KEYS.filter((key) => !words[key]?.trim())
  if (missing.length) throw new Error(`pages/${code}.tsv: ${missing.join(', ')} missing`)
  return words
}

/** Puts `value` in the place of {0}. */
export const fill = (words, value) => words.replace('{0}', () => value)

export const LANGUAGES = await Promise.all(lines.map(async (cells) => {
  if (cells.length !== head.length || cells.some((cell) => !cell.trim())) throw new Error(`words.tsv: "${cells[0]}" needs ${head.length} filled cells`)
  const words = Object.fromEntries(head.map((name, i) => [name, cells[i]]))
  return { ...words, text: await text(words.code), dir: RTL.includes(words.code) ? 'rtl' : 'ltr', path: words.code === 'en' ? '' : `${words.code.toLowerCase()}/` }
}))
export const EN = LANGUAGES[0]

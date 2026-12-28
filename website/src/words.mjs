// Every word of the front page, one language per line in words.tsv. English comes first.
import { readFile } from 'node:fs/promises'

const RTL = ['ar', 'fa', 'he']
const [head, ...lines] = (await readFile(new URL('words.tsv', import.meta.url), 'utf8')).trimEnd().split('\n').map((line) => line.split('\t'))

export const LANGUAGES = lines.map((cells) => {
  if (cells.length !== head.length || cells.some((cell) => !cell.trim())) throw new Error(`words.tsv: "${cells[0]}" needs ${head.length} filled cells`)
  const words = Object.fromEntries(head.map((name, i) => [name, cells[i]]))
  return { ...words, dir: RTL.includes(words.code) ? 'rtl' : 'ltr', path: words.code === 'en' ? '' : `${words.code.toLowerCase()}/` }
})
export const EN = LANGUAGES[0]

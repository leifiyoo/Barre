import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { runInNewContext } from 'node:vm'

const src = (name) => readFileSync(new URL(name, import.meta.url), 'utf8')
const script = src('src/language.js')
const paths = { en: 'en/', de: 'de/', nb: 'nb/', 'zh-hant': 'zh-hant/' }

test('only a real site language can be selected', () => {
  const language = (...languages) => runInNewContext(script + '\npick()', { PATHS: paths, navigator: { languages } })
  assert.equal(language('de-AT'), 'de')
  assert.equal(language('nn-NO'), 'nb')
  assert.equal(language('zh-TW'), 'zh-hant')
  assert.equal(language('constructor', '__proto__'), 'en')
})

test('an unknown 404 address shows the localised message and working links', () => {
  const links = Object.create(null)
  const document = { documentElement: {}, querySelector: (q) => links[q] ??= {} }
  const context = {
    PATHS: paths, BASE: '/Barre/', WORDS: { de: ['de', 'ltr', 'Nicht gefunden', 'Hilfe', 'Datenschutz'] },
    navigator: { languages: ['de'] }, location: { pathname: '/Barre/constructor' }, document,
  }
  runInNewContext(script + '\n' + src('src/missing.js'), context)
  assert.equal(document.title, 'Nicht gefunden | Barre')
  assert.equal(links['.links a'].href, '/Barre/de/')
})

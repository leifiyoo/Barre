// Runs first on the English front page: sends people to the page in the language of their device,
// or to the one they picked. PATHS comes from build.mjs.
;(() => {
  const paths = PATHS
  const OLD = { no: 'nb', nn: 'nb', tl: 'fil', iw: 'he', in: 'id' }
  const find = (tag) => {
    const [first, ...rest] = tag.toLowerCase().split('-')
    if (first === 'zh') return rest.some((part) => ['hant', 'tw', 'hk', 'mo'].includes(part)) ? 'zh-hant' : 'zh-hans'
    return OLD[first] ?? first
  }
  let picked
  try { picked = localStorage.getItem('language') } catch { /* Storage can be off. */ }
  const code = (picked ? [picked] : navigator.languages ?? []).map(find).find((one) => one in paths)
  if (code && paths[code]) location.replace(paths[code])
})()

// Runs on the bare address: sends people to the front page in the language of their device.
// PATHS comes from build.mjs.
;(() => {
  const paths = PATHS
  const OLD = { no: 'nb', nn: 'nb', tl: 'fil', iw: 'he', in: 'id' }
  const find = (tag) => {
    const [first, ...rest] = tag.toLowerCase().split('-')
    if (first === 'zh') return rest.some((part) => ['hant', 'tw', 'hk', 'mo'].includes(part)) ? 'zh-hant' : 'zh-hans'
    return OLD[first] ?? first
  }
  const code = (navigator.languages ?? []).map(find).find((one) => one in paths)
  location.replace(paths[code ?? 'en'])
})()

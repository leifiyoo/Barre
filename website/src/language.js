// Finds the language of the device. build.mjs puts PATHS in, and adds what to do with `pick`.
const paths = PATHS
const OLD = { no: 'nb', nn: 'nb', tl: 'fil', iw: 'he', in: 'id' }
const find = (tag) => {
  const [first, ...rest] = tag.toLowerCase().split('-')
  if (first === 'zh') return rest.some((part) => ['hant', 'tw', 'hk', 'mo'].includes(part)) ? 'zh-hant' : 'zh-hans'
  return Object.hasOwn(OLD, first) ? OLD[first] : first
}
const pick = () => (navigator.languages ?? []).map(find).find((one) => Object.hasOwn(paths, one)) ?? 'en'

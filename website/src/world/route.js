// What waits along the way. The way is a ring: after ROUND meters it starts again.
import { apple, casement, circle, cloud, glyph, jelly, letter, panel, penguin, pillar, plane, sea, snail } from './forms.js'

export const ROUND = 2048
const { sin, cos } = Math

/** Turns around y, then x, then z. */
export const spin = (y = 0, x = 0, z = 0) => {
  const [a, b, c, d, e, f] = [sin(y), cos(y), sin(x), cos(x), sin(z), cos(z)]
  return [b * f + a * c * e, d * e, b * c * e - a * f, a * c * f - b * e, d * f, a * e + b * c * f, a * d, -c, b * d]
}

export function load(press, glyphs) {
  for (const [name, mesh] of Object.entries({ sea: sea(), snail: snail(), letter: letter(), pillar: pillar(), plane: plane(), jelly: jelly(), cloud: cloud(), panel: panel(), apple: apple(), penguin: penguin(), casement: casement(), circle: circle() })) press.keep(name, mesh)
  for (const [sign, shape] of Object.entries(glyphs)) press.keep(sign, glyph(shape, 0.34))
}

const still = (form, x, y, z, scale = 1, turn = [0], more = {}) => ({ form, x, y, z, scale, turn, ...more })
/** `bob` is how much a thing rides on the swell. */
export const ROUTE = [
  still('snail', -31, 0, 128, 1.15, [2.35], { bob: 1 }),
  still('pillar', 28, -3, 104, 1.25, [-0.5, 0.05, -0.2], { bob: 1.4 }),
  still('pillar', 56, -5, 200, 2.1, [-0.3, 0, 0.16], { bob: 1.4 }),
  still('jelly', -52, 50, 270, 2, [0], { kind: 3, bob: 2 }),
  still('panel', 0, 31, 430, 84, [0, -0.03], { kind: 2, bob: 0.4 }),
  still('jelly', 46, 44, 520, 1.7, [0], { kind: 3, bob: 2 }),
  still('pillar', -33, -4, 560, 1.6, [0.6, 0, 0.24], { bob: 1.4 }),
  still('@', 0, 3, 680, 46, [0], { bob: 0.6, roll: 0.12 }),
  ...[...'BARRE'].map((sign, i) => still(sign, -92 + i * 46, -7, 900 + (i % 2) * 34, 44, [[0.16, -0.1, 0.05, -0.2, -0.12][i], 0, [0.05, -0.09, 0.03, -0.05, 0.1][i]], { bob: 0.8 })),
  still('penguin', 34, -2, 1040, 2.4, [-0.4, 0, 0.06], { bob: 1.4 }),
  still('casement', -36, -1, 1120, 2.4, [0.45, 0, -0.08], { bob: 1.4 }),
  still('apple', 40, -3, 1210, 2.2, [-0.3, 0, 0.14], { bob: 1.4 }),
  still('circle', -34, -2, 1290, 2.2, [0.3, 0, 0.1], { bob: 1.4 }),
  still('snail', 44, -2, 1420, 1.9, [-2.3], { bob: 1 }),
  ...Array.from({ length: 6 }, (_, i) => still('jelly', [-40, 38, -14, 60, -70, 22][i], 38 + (i % 3) * 14, 1500 + i * 40, 1.2 + (i % 3) * 0.7, [i], { kind: 3, bob: 2 })),
  ...Array.from({ length: 8 }, (_, i) => still('pillar', (i % 2 ? 1 : -1) * (26 + (i % 3) * 17), -4, 1740 + i * 32, 1.2 + (i % 4) * 0.4, [i, 0, sin(i * 9) * 0.3], { bob: 1.4 })),
  ...Array.from({ length: 16 }, (_, i) => still('cloud', (i % 2 ? 1 : -1) * (76 + ((i * 53) % 110)), 48 + ((i * 29) % 44), i * 128 + 60, 2.2 + (i % 3), [i * 0.3])),
]

/** Letters that wait to be picked up, as [x, y, z]. */
export const LETTERS = Array.from({ length: 24 }, (_, i) => [sin(i * 2.4 + 0.6) * 13, 13 + cos(i * 1.7) * 6, 60 + i * 84])

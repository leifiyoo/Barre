// The little maths the bars need: easing, turning and mixing two figures.
import { COUNT } from './shapes.js'

export const clamp = (x, low = 0, high = 1) => Math.min(high, Math.max(low, x))
export const mix = (a, b, t) => a + (b - a) * t
export const ease = (t) => (t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2)
export const part = (x, from, to) => clamp((x - from) / (to - from))

/** Looks at the figure from above (x) and from the side (y). */
export const look = (x, y) => {
  const [a, b, c, d] = [Math.sin(x / 2), Math.cos(x / 2), Math.sin(y / 2), Math.cos(y / 2)]
  return [a * d, b * c, a * c, b * d]
}

export const times = ([a, b, c, d], [e, f, g, h]) => [
  d * e + a * h + b * g - c * f,
  d * f - a * g + b * h + c * e,
  d * g + a * f - b * e + c * h,
  d * h - a * e - b * f - c * g,
]

export const rotate = ([x, y, z, w], [a, b, c]) => {
  const [i, j, k] = [2 * (y * c - z * b), 2 * (z * a - x * c), 2 * (x * b - y * a)]
  return [a + w * i + y * k - z * j, b + w * j + z * i - x * k, c + w * k + x * j - y * i]
}

/** Mixes two turns. `far` takes the long way when the short one would undo a flip. */
function turnMix(a, b, t) {
  const same = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] < 0 ? -1 : 1
  const q = a.map((v, i) => mix(v, b[i] * same, t))
  const size = Math.hypot(...q) || 1
  return q.map((v) => v / size)
}

/** Bar `i` on its way from one figure to the next. Bars leave one after the other. */
export function between(from, to, i, t, { lag = 0.5, lift = 0, strips = false } = {}) {
  const order = strips ? Math.floor(i / 4) / (COUNT / 4) : ((i * 0.618) % 1) * 0.25 + (i / COUNT) * 0.75
  const e = ease(clamp(t * (1 + lag) - lag * order))
  const [a, b] = [from[i], to[i]]
  const hop = Math.sin(e * Math.PI)
  return {
    p: [mix(a.p[0], b.p[0], e), mix(a.p[1], b.p[1], e), mix(a.p[2], b.p[2], e) + hop * lift * (0.4 + ((i * 0.38) % 1))],
    q: turnMix(a.q, b.q, e),
    s: a.s.map((v, k) => mix(v, b.s[k], e)),
    hop,
    done: e,
  }
}

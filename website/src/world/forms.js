// Everything that stands, swims or flies in the world, as triangles.
// A corner is: place (3), normal (3), two hatch directions (2), color (1: spot, 2: ink), wing weight (1).
export const SIZE = 10
const { sin, cos, PI, exp, hypot, max, min, abs } = Math

const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
const unit = (a) => { const l = hypot(...a) || 1; return a.map((v) => v / l) }

/** A curved surface over u and v. `hatch` gives the directions of the engraved lines. */
export function surface(nu, nv, at, { hatch = (u, v) => [v, u], spot = 0, wing = 0, flip = 1 } = {}) {
  const out = []
  const of = (f, ...x) => (typeof f === 'function' ? f(...x) : f)
  const corner = (i, j) => {
    const [u, v, e] = [i / nu, j / nv, 1e-3]
    const p = at(u, v)
    const du = sub(at(min(1, u + e), v), at(max(0, u - e), v))
    const dv = sub(at(u, min(1, v + e)), at(u, max(0, v - e)))
    const n = unit(cross(du, dv)).map((x) => x * flip)
    return [...p, ...n, ...hatch(u, v, p), of(spot, u, v), of(wing, u, v)]
  }
  for (let i = 0; i < nu; i++)
    for (let j = 0; j < nv; j++) {
      const [a, b, c, d] = [corner(i, j), corner(i + 1, j), corner(i + 1, j + 1), corner(i, j + 1)]
      out.push(...a, ...b, ...c, ...a, ...c, ...d)
    }
  return out
}

/** Flat triangles. Lines run along x, so paper looks ruled. */
export function flat(points, { spot = 0, wing = 0, along = [0, 0, 1] } = {}) {
  const out = []
  for (let i = 0; i < points.length; i += 3) {
    const [a, b, c] = points.slice(i, i + 3)
    const n = unit(cross(sub(b, a), sub(c, a)))
    for (const p of [a, b, c]) out.push(...p, ...n, p[0] * along[0] + p[1] * along[1] + p[2] * along[2], p[0], spot, wing)
  }
  return out
}

const ball = (r, [x, y, z] = [0, 0, 0], how = {}, squash = 1) =>
  surface(20, 14, (u, v) => [x + r * sin(v * PI) * cos(u * 2 * PI), y - r * cos(v * PI) * squash, z - r * sin(v * PI) * sin(u * 2 * PI)], { hatch: (u, v, p) => [p[1], u * 6 * r], ...how })

/** A softer profile, for things that have grown and were not built. */
const grown = (profile) => {
  const out = []
  for (let i = 0; i < profile.length - 1; i++) {
    const [a, b, c, d] = [profile[i - 1] ?? profile[i], profile[i], profile[i + 1], profile[i + 2] ?? profile[i + 1]]
    for (let t = 0; t < 1; t += 0.25) out.push([0, 1].map((k) => max(0, (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3) / 2)))
  }
  return [...out, profile.at(-1)]
}

/** Turned on a lathe: `profile` is a list of [radius, height]. */
const lathe = (profile, how = {}, sides = 40) => {
  const n = profile.length - 1
  const at = (v) => {
    const i = min(n - 1, Math.floor(v * n))
    const t = v * n - i
    return [0, 1].map((k) => profile[i][k] + (profile[i + 1][k] - profile[i][k]) * t)
  }
  return surface(sides, n * 2, (u, v) => { const [r, y] = at(v); return [r * cos(u * 2 * PI), y, -r * sin(u * 2 * PI)] }, { hatch: (u, v, p) => [p[1], u * 5], ...how })
}

/** A tube along a line. */
const tube = (line, radius, how = {}, [nu, nv] = [40, 14], [wide, high] = [1, 1]) =>
  surface(nu, nv, (u, v) => {
    const p = line(u)
    const d = unit(sub(line(min(1, u + 1e-3)), line(max(0, u - 1e-3))))
    const side = unit(cross(d, [0, 1, 0.001]))
    const up = cross(side, d)
    const a = v * 2 * PI
    const r = radius(u)
    return p.map((x, k) => x + (side[k] * cos(a) * wide + up[k] * sin(a) * high) * r)
  }, { hatch: (u, v) => [u * 30, v * 6], ...how })

const box = ([x, y, z], [w, h, d], how) => {
  const c = (i, j, k) => [x + (i * w) / 2, y + (j * h) / 2, z + (k * d) / 2]
  const f = (a, b, e, g) => [a, b, e, a, e, g]
  return flat([
    ...f(c(-1, -1, 1), c(1, -1, 1), c(1, 1, 1), c(-1, 1, 1)), ...f(c(1, -1, -1), c(-1, -1, -1), c(-1, 1, -1), c(1, 1, -1)),
    ...f(c(1, -1, 1), c(1, -1, -1), c(1, 1, -1), c(1, 1, 1)), ...f(c(-1, -1, -1), c(-1, -1, 1), c(-1, 1, 1), c(-1, 1, -1)),
    ...f(c(-1, 1, 1), c(1, 1, 1), c(1, 1, -1), c(-1, 1, -1)), ...f(c(-1, -1, -1), c(1, -1, -1), c(1, -1, 1), c(-1, -1, 1)),
  ], { along: [0, 1, 0.6], ...how })
}

/** A letter with wings. It flies towards -z and flaps in the shader. */
export function letter() {
  const body = box([0, 0, 0], [2.6, 0.16, 1.8])
  const lid = flat([[-1.3, 0.1, -0.9], [0, 0.3, 0.25], [1.3, 0.1, -0.9]], { along: [0.4, 0, 1] })
  const seal = lathe([[0.26, 0.24], [0.26, 0.36], [0, 0.38]], { spot: 1 }, 14)
  const wing = (side) =>
    [0, 1, 2, 3].flatMap((k) => surface(14, 4, (u, v) => {
      const reach = 4.4 - k * 0.8
      const chord = 1.15 * Math.sqrt(1 - u ** 3 * 0.96)
      return [side * (1.15 + u * reach), 0.1 + k * 0.05 + sin(u * PI) * 0.3, -0.75 + k * 0.42 + u * u * (0.9 + k * 0.35) + (v - 0.3) * chord]
    }, { hatch: (u, v) => [v * 1.6 + k, u * 5], wing: (u) => u, flip: -side, spot: k === 3 ? 1 : 0 }))
  return [...body, ...lid, ...seal, ...wing(1), ...wing(-1)]
}

/** The paper plane the visitor steers. */
export const plane = () => flat([
  [0, 0, -3], [-2.2, 0.5, 1.6], [-0.22, 0.3, 1.6], [0, 0, -3], [0.22, 0.3, 1.6], [2.2, 0.5, 1.6],
], { along: [1, 0, 0] }).concat(flat([
  [0, 0, -3], [-0.22, 0.3, 1.6], [0, -0.9, 1.4], [0, 0, -3], [0, -0.9, 1.4], [0.22, 0.3, 1.6],
], { along: [0, 1, 0], spot: 1 }))

/** Snail mail, some fifty meters long. */
export function snail() {
  const turns = 3.3 * 2 * PI
  const shell = surface(190, 26, (u, v) => {
    const t = u * turns
    const grow = exp(0.155 * (t - turns))
    const [far, r, a] = [11 * grow, 8 * grow, v * 2 * PI]
    const ring = far + r * cos(a) * 0.98
    return [r * sin(a) * 1.08 + (1 - grow) * -4.3, 17 + ring * sin(-t + 0.5), 3 + ring * cos(-t + 0.5)]
  }, { hatch: (u, v) => [u * 90, v * 12], spot: (u, v) => (abs(v - 0.5) > 0.36 ? 1 : 0), flip: 1 })
  const spine = (u) => {
    const z = 24 - u * 46
    const lift = max(0, (u - 0.72) / 0.28)
    return [sin(u * 5) * 0.8, 1.4 + lift * lift * 8.5, z + lift * lift * 2]
  }
  const body = tube(spine, (u) => 0.3 + 3.1 * sin(min(1, u * 1.25 + 0.05) * PI * 0.62) * (u > 0.94 ? Math.sqrt(max(0, 1 - ((u - 0.94) / 0.06) ** 2)) : 1), {}, [80, 22], [1.35, 0.95])
  const horn = (side, long) => {
    const line = (u) => [side * (0.9 + u * 2), 9.4 + u * long, -18.6 - u * 2.4 + sin(u * 3) * 0.7]
    return [...tube(line, (u) => 0.55 - u * 0.25, {}, [10, 10]), ...ball(0.85, line(1), { spot: 1 })]
  }
  return [...shell, ...body, ...horn(1, 6), ...horn(-1, 6.8)]
}

/** A pillar box, sunk in the sea. */
export const pillar = () => [
  ...lathe([[3.6, -8], [3.6, 0], [3.2, 0.4], [3.2, 13], [3.7, 13.4], [3.9, 14.2], [3.9, 14.8], [3.3, 15.8], [1.8, 16.8], [0, 17.2]], { spot: 1 }),
  ...box([0, 11.3, 3.1], [3.6, 0.7, 0.9], { spot: 0 }),
  ...box([0, 8, 3.05], [2.4, 3, 0.5], { spot: 0 }),
]

/** One of the three that stand for the systems Barre runs on. */
export const apple = () => [
  ...lathe(grown([[0.3, 1.2], [2.4, 0.2], [4.4, 0.8], [6.2, 3.4], [7, 6.6], [6.8, 9.4], [5.4, 11.8], [3.2, 12.4], [1.2, 11.4], [0.2, 10.2]]), { spot: 1, hatch: (u, v) => [u * 40, v * 14] }, 48),
  ...tube((u) => [u * u * 1.6, 10 + u * 5.4, 0], (u) => 0.45 - u * 0.12, {}, [10, 10]),
  ...surface(12, 6, (u, v) => [1.2 + u * 5.4, 14.4 + sin(u * PI) * 1.2 + u, (v - 0.5) * 3.2 * sin(u * PI)], { hatch: (u, v) => [v * 5, u * 6] }),
]

export const penguin = () => [
  ...lathe(grown([[0, 0], [3.6, 0.2], [5, 2.4], [5.2, 5.6], [4.4, 9], [3.2, 11.4], [3, 13], [2.9, 14.6], [2, 16.2], [0, 16.9]]), { spot: (u, v) => (sin(u * 2 * PI) < -0.45 && v < 0.74 ? 0 : 2) }, 48),
  ...ball(0.55, [-1.3, 14.3, 2.4]), ...ball(0.55, [1.3, 14.3, 2.4]), ...ball(0.26, [-1.35, 14.35, 2.85], { spot: 2 }), ...ball(0.26, [1.35, 14.35, 2.85], { spot: 2 }),
  ...surface(12, 6, (u, v) => { const r = 1.15 * (1 - v); return [r * cos(u * 2 * PI) * 1.2, 13.2 + r * sin(u * 2 * PI) * 0.6, 2.6 + v * 2.6] }, { spot: 1 }),
  ...[-1, 1].flatMap((side) => [
    ...surface(12, 8, (u, v) => [side * (4.4 + sin(u * PI) * 1.5 + u * 1.4), 10.4 - u * 7.4, (v - 0.5) * 3.6 * Math.sqrt(1 - u ** 3 * 0.9)], { hatch: (u, v) => [v * 8, u * 8], spot: 2 }),
    ...ball(1.9, [side * 2.2, 0.2, 2.6], { spot: 1 }, 0.35),
  ]),
]

/** A sash window without a house. */
export const casement = () => [
  ...[[-5.6, 0, 1, 16], [5.6, 0, 1, 16], [0, 7.6, 12.2, 1], [0, -7.6, 13.4, 1.2], [0, 0, 0.7, 15], [0, 0.4, 11, 0.7]].flatMap(([x, y, w, h]) => box([x, y + 8, 0], [w, h, 1.4], { spot: 0 })),
  ...[-1, 1].flatMap((side) => surface(26, 8, (u, v) => [side * (5 - u * 2.6 * (1 - 0.55 * sin(v * PI))), 15 - v * 14, -0.9 + sin(u * 16) * 0.35], { spot: 1, hatch: (u, v) => [u * 12, v * 8] })),
]

/** Three heads around a ring, all of them round. */
export const circle = () => [
  ...tube((u) => [cos(u * 2 * PI) * 5.6, 8.4 + sin(u * 2 * PI) * 5.6, 0], () => 1.5, { spot: 1, hatch: (u, v) => [v * 9, u * 40] }, [60, 16]),
  ...[0, 1, 2].flatMap((i) => ball(2.2, [cos(i * 2.0944 + 3.1416) * 7.6, 8.4 + sin(i * 2.0944 + 3.1416) * 7.6, 0])),
]

export function jelly() {
  const bell = lathe([[0, 5], [1.6, 4.8], [3.2, 4], [4.4, 2.6], [5, 1], [5.1, 0], [4.6, -0.6], [3.2, -0.1], [0, 0.6]], { hatch: (u, v) => [u * 16, v * 10] }, 48)
  const strands = Array.from({ length: 9 }, (_, i) => {
    const a = (i / 9) * 2 * PI
    const long = 9 + (i % 3) * 4
    return tube((u) => [cos(a) * (3.4 - u * 1.4) + sin(u * 7 + i) * 0.7, -u * long, sin(a) * (3.4 - u * 1.4) + cos(u * 6 + i) * 0.7], (u) => 0.3 * (1 - u * 0.75), { spot: i % 2 }, [26, 6])
  })
  return [...bell, ...strands.flat()]
}

export const cloud = () => [[0, 0, 0, 5], [5, -0.8, 1, 4], [-5.4, -1, 0.6, 3.8], [9, -1.8, 0, 2.6], [-9.4, -2, 0, 2.4], [2.4, 2.6, -1, 3.6], [-2.6, 2, 0, 3.5]]
  .flatMap(([x, y, z, r]) => ball(r, [x, y, z], {}, 0.8))

/** The sea: rows are close where the eye is and far apart at the horizon. */
export const sea = () => surface(190, 200, (u, v) => {
  const z = 40 - 940 * v ** 2.1
  const side = u * 2 - 1
  return [side * (0.45 + 0.55 * abs(side)) * (75 + (40 - z) * 1.3), 0, z]
}, { flip: 1 })

export const panel = () => flat([[-1, -1], [1, -1], [1, 1], [-1, -1], [1, 1], [-1, 1]].map(([x, y]) => [x * 0.5, y * 0.325, 0]))

/** A letter of the name or the @, cut from the outlines in glyphs.json. */
export function glyph({ faces, edges }, depth) {
  const front = faces.map(([x, y]) => [x, y, depth / 2])
  const back = []
  for (let i = 0; i < faces.length; i += 3) for (const k of [0, 2, 1]) back.push([...faces[i + k], -depth / 2])
  const sides = edges.flatMap(([a, b, c, d]) => {
    const [p, q, r, s] = [[a, b, depth / 2], [c, d, depth / 2], [c, d, -depth / 2], [a, b, -depth / 2]]
    return [p, s, r, p, r, q]
  })
  return [...flat([...front, ...back], { along: [0, 1, 0] }), ...flat(sides, { along: [0, 0, 1], spot: 1 })]
}

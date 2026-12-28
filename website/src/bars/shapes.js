// Where every bar stands in each figure. Lengths are CSS pixels, the middle of the screen is 0.
export const COUNT = 384
const COLUMNS = 96
const ROWS = COUNT / COLUMNS

/** Turns around z, then y, as a quaternion. */
const turn = (z, y = 0) => {
  const [a, b, c, d] = [Math.sin(z / 2), Math.cos(z / 2), Math.sin(y / 2), Math.cos(y / 2)]
  return [c * a, c * b, d * a, d * b]
}

const smooth = (points, steps) => {
  const out = []
  for (let i = 0; i < points.length - 1; i++) {
    const [a, b, c, d] = [points[i - 1] ?? points[i], points[i], points[i + 1], points[i + 2] ?? points[i + 1]]
    for (let n = 0; n < steps; n++) {
      const t = n / steps
      out.push([0, 1].map((k) => 0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t * t * t)))
    }
  }
  return out
}

const arc = (x, y, rx, ry, from, to, steps) =>
  Array.from({ length: steps + 1 }, (_, i) => {
    const a = ((from + ((to - from) * i) / steps) * Math.PI) / 180
    return [x + rx * Math.cos(a), y + ry * Math.sin(a)]
  })

/** The @ as one line: around the a, down its stem and once around the outside. */
function atLine() {
  const line = smooth([
    ...arc(-0.03, 0, 0.36, 0.42, 38, 322, 14),
    [0.33, -0.02], [0.37, 0.3], [0.4, 0.44], [0.37, 0.2], [0.34, -0.12], [0.38, -0.36], [0.56, -0.44], [0.78, -0.33], [0.93, -0.1],
    ...arc(0, 0, 1, 1, 8, 304, 18),
  ], 24)
  const far = [0]
  for (let i = 1; i < line.length; i++) far.push(far[i - 1] + Math.hypot(line[i][0] - line[i - 1][0], line[i][1] - line[i - 1][1]))
  let at = 0
  return Array.from({ length: COUNT }, (_, i) => {
    const goal = (far.at(-1) * i) / (COUNT - 1)
    while (at < line.length - 2 && far[at + 1] < goal) at++
    const [a, b] = [line[at], line[at + 1]]
    const t = (goal - far[at]) / (far[at + 1] - far[at] || 1)
    return { x: a[0] + (b[0] - a[0]) * t, y: a[1] + (b[1] - a[1]) * t, angle: Math.atan2(b[1] - a[1], b[0] - a[0]), pitch: far.at(-1) / COUNT }
  })
}

export function at(width, height) {
  const r = Math.min(width * 0.42, height * 0.34)
  return atLine().map(({ x, y, angle, pitch }, i) => {
    const s = i / (COUNT - 1)
    return { p: [x * r, y * r + height * 0.03, (s - 0.5) * r * -0.9], q: turn(angle), s: [pitch * r * 0.62, r * 0.17, r * (0.45 + 0.6 * Math.sin(s * Math.PI))] }
  })
}

/** All bars as one window, cut into upright strips. `side` 1 shows the picture on their backs. */
export function pane(w, h, x, side) {
  return Array.from({ length: COUNT }, (_, i) => {
    const [c, r] = [Math.floor(i / ROWS), i % ROWS]
    return {
      p: [x + ((c + 0.5) / COLUMNS - 0.5) * w, (0.5 - (r + 0.5) / ROWS) * h, 0],
      q: turn(0, side * Math.PI),
      s: [w / COLUMNS, h / ROWS, 0],
      uv: [c / COLUMNS, r / ROWS, 1 / COLUMNS, 1 / ROWS],
    }
  })
}

/** The name, stretched over the screen and read as upright runs of ink. */
export function name(width, height, font) {
  const canvas = document.createElement('canvas')
  const ink = canvas.getContext('2d', { willReadFrequently: true })
  const runs = (columns) => {
    canvas.width = columns
    canvas.height = 300
    ink.font = `200px ${font}`
    const box = ink.measureText('BARRE')
    const [left, wide, tall] = [box.actualBoundingBoxLeft, box.actualBoundingBoxLeft + box.actualBoundingBoxRight, box.actualBoundingBoxAscent]
    ink.setTransform(columns / wide, 0, 0, 300 / tall, 0, 0)
    ink.fillText('BARRE', left, tall)
    const data = ink.getImageData(0, 0, columns, 300).data
    const out = []
    for (let x = 0; x < columns; x++) {
      let start = -1
      for (let y = 0; y <= 300; y++) {
        const on = y < 300 && data[(y * columns + x) * 4 + 3] > 127
        if (on && start < 0) start = y
        if (!on && start >= 0) {
          if (y - start > 3) out.push([x, start / 300, y / 300])
          start = -1
        }
      }
    }
    return out
  }
  let columns = 230
  let all = runs(columns)
  while (all.length > COUNT) all = runs((columns -= 2))
  // Bars that are left over share the longest runs.
  while (all.length < COUNT) {
    const n = all.reduce((best, run, i) => (run[2] - run[1] > all[best][2] - all[best][1] ? i : best), 0)
    const [x, a, b] = all[n]
    all.splice(n, 1, [x, a, (a + b) / 2], [x, (a + b) / 2, b])
  }
  return all.map(([x, a, b]) => ({
    p: [((x + 0.5) / columns - 0.5) * width, (0.5 - (a + b) / 2) * height, 0],
    q: turn(0),
    s: [(width / columns) * 0.66, (b - a) * height, Math.min(width, height) * 0.09],
  }))
}

/** A thin line of ink. Everything starts from it. */
export const line = (width) =>
  Array.from({ length: COUNT }, (_, i) => ({ p: [((i + 0.5) / COUNT - 0.5) * width * 1.1, 0, 0], q: turn(0), s: [((width * 1.1) / COUNT) * 0.6, 3, 3] }))

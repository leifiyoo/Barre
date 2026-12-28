// The flight: a paper plane that follows the pointer, or finds its own way when nobody steers.
import { LETTERS, ROUND, ROUTE, load, spin } from './route.js'
import { press } from './press.js'

const { sin, cos, exp, hypot, max, min } = Math
const clamp = (x, low, high) => min(high, max(low, x))
const AHEAD = -15
const FLOCK = 16

/** The same swell as in the shader, so that things ride on the waves. */
const swell = (x, z, t) => {
  const k = (2 * Math.PI) / ROUND
  return 2.6 * sin(k * (9 * x + 21 * z) + t * 0.5) + 1.5 * sin(k * (-31 * x + 38 * z) + t * 0.8)
}

export async function flight(canvas, { glyphs, shot, plate, still, onLetter, onWindow }) {
  const machine = press(canvas)
  if (!machine) return null
  load(machine, await glyphs)
  shot.decode().then(() => { machine.picture(shot); wake() }).catch(() => {})

  const me = { x: 0, y: 15, vx: 0, vy: 0, way: 0, speed: 34 }
  const wish = { x: 0, y: 0, until: 0, push: 0 }
  const taken = new Map()
  const flock = []
  let inks = plate
  let thump = [0, 0, 0]
  let sharp = devicePixelRatio >= 1.5 ? min(devicePixelRatio, 2) : 1.5
  let slow = 0
  let last = 0
  let frame = 0
  let time = 3

  /** How far something at `z` still is, from the camera on. */
  const reach = (z) => {
    const d = (((z - me.way) % ROUND) + ROUND) % ROUND
    return d > ROUND - 120 ? d - ROUND : d
  }

  function steer(step, now) {
    let [x, y] = [wish.x * 21, 15 + wish.y * 13]
    if (now > wish.until) {
      const next = LETTERS.map(([a, b, z], i) => [reach(z), a, b, i]).filter(([d, , , i]) => d > 18 && !taken.has(i)).sort((a, b) => a[0] - b[0])[0]
      ;[x, y] = [next[1], next[2] + sin(now / 1900)]
    }
    me.vx += ((x - me.x) * 1.5 - me.vx * 2.1) * step
    me.vy += ((y - me.y) * 1.7 - me.vy * 2.3) * step
    me.x += me.vx * step
    me.y += me.vy * step
    const view = reach(430)
    // Slower in front of the window, so that there is time to read.
    const calm = view > 40 && view < 190 ? 0.5 : 1
    wish.push *= exp(-step * 1.1)
    me.speed += (34 * calm + wish.push - me.speed) * min(1, step * 2)
    const before = reach(430)
    me.way = (me.way + me.speed * step) % ROUND
    if (before > -AHEAD && reach(430) <= -AHEAD) onWindow()
    LETTERS.forEach(([a, b, z], i) => {
      const d = reach(z)
      if (d < -40) taken.delete(i)
      if (taken.has(i) || Math.abs(d + AHEAD) > 5 || hypot(a - me.x, b - me.y) > 6.5) return
      taken.set(i, true)
      flock.push({ x: a, y: b, z: AHEAD, seed: i * 1.3 + flock.length })
      if (flock.length > FLOCK) flock.shift()
      onLetter()
    })
    flock.forEach((bird, i) => {
      const row = 1 + (i >> 1)
      const side = i % 2 ? 1 : -1
      const goal = [me.x + side * (3.6 + row * 2.4) + sin(time * 0.9 + bird.seed) * 1.6, me.y + 0.8 + row * 0.5 + sin(time * 1.3 + bird.seed * 2) * 1.3, AHEAD - 5 - row * 2.6]
      ;['x', 'y', 'z'].forEach((k, n) => (bird[k] += (goal[n] - bird[k]) * min(1, step * (1.9 - n * 0.2))))
    })
  }

  function cast() {
    const bank = clamp(-me.vx * 0.05, -0.8, 0.8)
    const list = [
      { form: 'sea', at: [0, 0, 0], turn: spin(), kind: 1 },
      { form: 'plane', at: [me.x, me.y, AHEAD], turn: spin(-me.vx * 0.016, 0.22 + me.vy * 0.025, bank), scale: 1.1 },
    ]
    for (const it of ROUTE) {
      const d = reach(it.z)
      if (d > 930 || d < -30) continue
      const lift = it.bob ? it.bob * (it.kind === 3 ? sin(time * 0.8 + it.z) * 1.5 : swell(it.x, -it.z, time)) : 0
      const [y, x = 0, z = 0] = it.turn
      list.push({ form: it.form, at: [it.x, it.y + lift, -d], turn: spin(y, x, z + (it.bob ? sin(time * 0.6 + it.z) * 0.03 * it.bob : 0) + sin(time * 0.5) * (it.roll ?? 0)), scale: it.scale, kind: it.kind })
    }
    LETTERS.forEach(([x, y, z], i) => {
      const d = reach(z)
      if (!taken.has(i) && d < 500 && d > 0) list.push({ form: 'letter', at: [x, y + sin(time + i) * 0.8, -d], turn: spin(sin(time * 0.4 + i) * 0.5, 0.5, sin(time * 0.7 + i) * 0.2), scale: 1.25, flap: time * 5 + i })
    })
    for (const { x, y, z, seed } of flock) list.push({ form: 'letter', at: [x, y, z], turn: spin(sin(time * 0.6 + seed) * 0.25, 0.42, bank * 0.7 + sin(time + seed) * 0.12), scale: 0.62, flap: time * 9 + seed })
    return list
  }

  function draw(now) {
    frame = 0
    const gone = now - last
    last = now
    const step = min(0.05, gone / 1000 || 0.016)
    // A slow computer gets a coarser plate.
    if (gone < 1000) slow = clamp(slow + (gone > 30 ? 1 : -1), 0, 24)
    if (slow === 24 && sharp > 1) [sharp, slow] = [sharp * 0.72, 0]
    if (!still()) {
      time += step
      steer(step, now)
    }
    thump[2] = max(0, thump[2] - step * 1.5)
    const { clientWidth: w, clientHeight: h } = canvas
    const s = min(sharp, Math.sqrt(4.2e6 / (w * h)))
    machine.size(Math.round(w * s), Math.round(h * s))
    const long = w > h ? 1.72 : 1.5
    const lens = w > h ? [(long * h) / w, long] : [long * 1.12, (long * 1.12 * w) / h]
    const eye = spin(-me.vx * 0.006, 0.05 + me.vy * 0.006, clamp(-me.vx * 0.012, -0.16, 0.16))
    machine.pull({
      cast: cast(), eye, from: [me.x * 0.86, max(5, me.y * 0.92 + 4.2), 0], lens, time, far: me.way, plate: inks,
      gap: (w < 700 ? 4.8 : 6) * s, px: max(1, s), slip: [2.6 * s, 1.6 * s], thump: [thump[0] * s, thump[1] * s, thump[2]],
    })
    if (!still() || thump[2] > 0) wake()
  }

  function wake() {
    if (!frame && !document.hidden) frame = requestAnimationFrame(draw)
  }
  document.addEventListener('visibilitychange', wake)
  addEventListener('resize', wake)
  if (still()) me.way = 22
  wake()

  return {
    wake,
    /** x and y from -1 to 1. After some seconds without a wish the plane flies by itself. */
    steer(x, y) { Object.assign(wish, { x: clamp(x, -1, 1), y: clamp(y, -1, 1), until: performance.now() + 5000 }) },
    push(more) { wish.push = clamp(wish.push + more, 0, 150) },
    /** Prints with other inks, spreading from x and y in CSS pixels. */
    ink(next, x, y) {
      inks = next
      thump = [x, canvas.clientHeight - y, still() ? 0.001 : 1]
      wake()
    },
  }
}

// The front page: 384 bars that scrolling rearranges and the pointer plucks.
import { at, COUNT, line, name, pane } from './bars/shapes.js'
import { stage, STRIDE } from './bars/gl.js'
import { between, clamp, ease, look, mix, part, rotate, times } from './bars/motion.js'

const hex = (text) => [1, 3, 5].map((i) => parseInt(text.slice(i, i + 2), 16) / 255)
const INKS = ['#5a0a2e', '#ff3b1f', '#ffb000', '#ffe3c2', '#1b2bff'].flatMap(hex)
/** Where on the way each ground is reached, as [screens scrolled, color]. */
const GROUNDS = [[0, '#f7a8d8'], [0.9, '#f7a8d8'], [1.8, '#ff6a3d'], [2.6, '#ff6a3d'], [3.3, '#1b2bff'], [4.1, '#1b2bff'], [5, '#b9f0cf']].map(([p, c]) => [p, hex(c)])

const canvas = document.querySelector('canvas')
const bars = stage(canvas)
const still = matchMedia('(prefers-reduced-motion: reduce)')
const shots = document.querySelectorAll('.track img')
const dock = document.querySelector('.dock')
/** Scrolled screens at which a figure stands still. */
const STOPS = [0, 2.2, 3.7, 5]

if (bars) start()
else document.documentElement.classList.remove('live')

async function start() {
  const font = '200px Gothic'
  await document.fonts.load(font, 'BARRE').catch(() => {})
  let width, height, scale, figures, size, slide, rise
  const kick = new Float32Array(COUNT)
  const speed = new Float32Array(COUNT)
  const pointer = { x: 0, y: 0, dx: 0, near: false, tiltX: 0, tiltY: 0 }
  let progress = 0
  let born = null
  let frame = 0
  let last = 0
  let slow = 0

  function measure() {
    if (width === innerWidth && height === canvas.clientHeight) return
    width = innerWidth
    height = canvas.clientHeight
    scale = slow === Infinity ? 1 : Math.min(devicePixelRatio, 2)
    const tall = height > width
    // The bars stand in the middle between the name above and the links below.
    rise = (dock.offsetHeight - 40) / 2
    const w = tall ? Math.min(height * 0.62, 640) * 1.5385 : Math.min(1200, width - 96, (height - 190) * 1.5385)
    // Whole pixels keep the text in the picture sharp.
    size = [Math.round(w), Math.round(w * 0.65)]
    slide = Math.max(0, (size[0] - width) / 2 + 16)
    figures = {
      line: line(width),
      at: at(width, height),
      light: pane(...size, 0, 0),
      dark: pane(...size, 0, 1),
      name: name(width * (tall ? 0.9 : 0.94), height * (tall ? 0.6 : 0.66), 'Gothic'),
    }
    wake()
  }

  const goal = () => {
    const p = clamp(scrollY / height, 0, 5)
    return still.matches ? STOPS.reduce((a, b) => (Math.abs(b - p) < Math.abs(a - p) ? b : a)) : p
  }

  /** Which two figures the bars are between, and how far. */
  function pose(p, time) {
    if (born === null) born = still.matches ? -1e9 : time
    const birth = clamp((time - born) / 1900)
    if (p < 0.8 && birth < 1) return ['line', 'at', birth, { lag: 1.2, lift: height * 0.3 }]
    if (p < 1.9) return ['at', 'light', part(p, 0.8, 1.9), { lag: 0.7, lift: height * 0.5 }]
    if (p < 3.4) return ['light', 'dark', part(p, 2.5, 3.4), { lag: 1.4, strips: true }]
    return ['dark', 'name', part(p, 4, 5), { lag: 0.7, lift: height * 0.45 }]
  }

  function view(p, time) {
    const sway = still.matches ? 0 : Math.sin(time / 2600)
    const open = 1 - ease(part(p, 0.05, 0.85))
    const end = ease(part(p, 4.2, 5))
    const loose = Math.max(1 - ease(part(p, 0.9, 1.8)), end)
    const x = -0.62 * open - 0.16 * end + pointer.tiltY * 0.22 * loose
    const y = (0.66 + sway * 0.12) * open + (0.26 + sway * 0.05) * end + pointer.tiltX * 0.3 * loose
    return look(x, y)
  }

  function ground(p) {
    const n = Math.max(1, GROUNDS.findIndex(([at]) => at >= p))
    const [[a, from], [b, to]] = [GROUNDS[n - 1], GROUNDS[n]]
    const t = part(p, a, b)
    document.body.style.backgroundColor = `rgb(${from.map((v, i) => Math.round(mix(v, to[i], t) * 255)).join()})`
    document.body.classList.toggle('deep', p > 2.95 && p < 4.55)
    document.body.classList.toggle('named', p > 4.4)
  }

  function draw(time) {
    frame = 0
    // A computer that cannot keep up gets a coarser picture, and bars that rest when nobody moves them.
    if (slow < 12 && time - last < 1000) slow = clamp(slow + (time - last > 40 ? 1 : -1), 0, 12)
    if (slow === 12) [scale, slow] = [1, Infinity]
    const step = Math.min(32, time - last || 16) / 16.7
    last = time
    const to = goal()
    progress = still.matches ? to : mix(progress, to, 1 - 0.86 ** step)
    if (Math.abs(to - progress) < 0.0004) progress = to
    pointer.tiltX = mix(pointer.tiltX, (pointer.x / width) * 2, 0.06 * step)
    pointer.tiltY = mix(pointer.tiltY, (-pointer.y / height) * 2, 0.06 * step)
    const [from, next, t, how] = pose(progress, time)
    const turned = view(progress, time)
    const flat = next === 'dark' || (from === 'at' && next === 'light') || from === 'dark'
    const pan = slide * (progress < 2.9 ? mix(1, -1, ease(part(progress, 1.9, 2.5))) : mix(-1, 1, ease(part(progress, 3.35, 3.7)))) * (from === 'at' ? ease(t) : from === 'dark' ? 1 - ease(t) : 1)
    let moving = Math.abs(kickAll(step)) > 0.002
    const reach = Math.min(130, width * 0.16)
    for (let i = 0; i < COUNT; i++) {
      const bar = between(figures[from], figures[next], i, t, how)
      bar.p[0] += next === 'at' ? 0 : pan
      bar.p[1] += rise
      if (pointer.near && pointer.dx) {
        const [x, y, z] = rotate(turned, bar.p)
        const near = (width * 1.7) / (width * 1.7 - z)
        const away = Math.hypot(x * near - pointer.x, (y * near - pointer.y) * (flat ? 0.25 : 1))
        if (away < reach) speed[i] += pointer.dx * (1 - away / reach) * 0.0024
      }
      const k = kick[i]
      if (flat) bar.q = times(bar.q, look(0, k))
      else bar.p[2] += k * height * 0.22
      if (flat) bar.s[2] = Math.max(bar.s[2], Math.min(8, (Math.abs(k) * 3 + bar.hop) * 8))
      const picture = next === 'light' ? part(bar.done, 0.8, 1) : from === 'light' ? 1 : from === 'dark' ? 1 - part(bar.done, 0, 0.2) : 0
      const cut = figures.light[i].uv
      // Without its palest end, the name stands out from the green.
      const tone = (i / (COUNT - 1)) * (next === 'name' ? 1 - 0.3 * bar.done : 1)
      bars.bars.set([...bar.p, ...bar.q, ...bar.s, ...cut, tone, picture], i * STRIDE)
    }
    pointer.dx = 0
    ground(progress)
    bars.draw({ width, height, scale, view: turned, pane: size, inks: INKS })
    const swaying = !still.matches && slow !== Infinity && (progress < 0.85 || progress > 4.2)
    moving ||= progress !== to || t < 1 && from === 'line'
    if (moving || swaying) wake()
  }

  /** Every bar is a string: it swings back and pulls its neighbours along a little. */
  function kickAll(step) {
    let most = 0
    for (let i = 0; i < COUNT; i++) {
      speed[i] = (speed[i] - kick[i] * 0.035 * step) * 0.93 ** step
      kick[i] = clamp(kick[i] + speed[i] * step, -1.4, 1.4)
      most = Math.max(most, Math.abs(kick[i]), Math.abs(speed[i]))
    }
    return most
  }

  function wake() {
    if (!frame && !document.hidden) frame = requestAnimationFrame(draw)
  }

  shots.forEach(async (image, n) => {
    await image.decode()
    bars.picture(n, image)
    wake()
  })
  addEventListener('resize', measure)
  addEventListener('scroll', wake, { passive: true })
  document.addEventListener('visibilitychange', wake)
  still.addEventListener('change', wake)
  addEventListener('pointermove', (event) => {
    if (still.matches) return
    const [x, y] = [event.clientX - width / 2, height / 2 - event.clientY]
    pointer.dx = clamp(pointer.dx + (pointer.near ? x - pointer.x : 0) + (pointer.near ? pointer.y - y : 0) * 0.5, -60, 60)
    Object.assign(pointer, { x, y, near: true })
    wake()
  }, { passive: true })
  document.documentElement.addEventListener('pointerleave', () => (pointer.near = false))
  canvas.addEventListener('click', () => {
    const next = STOPS.find((stop) => stop > scrollY / height + 0.1) ?? 0
    scrollTo({ top: next * height, behavior: still.matches ? 'instant' : 'smooth' })
  })
  measure()
  progress = goal()
}

// Windows and macOS stop programs they do not know. The way around it shows once it is needed.
const note = document.querySelector('.note')
for (const link of document.querySelectorAll('[data-note]')) link.addEventListener('click', () => (note.textContent = link.dataset.note))

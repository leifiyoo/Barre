// The front page: fly through the stamp, postmark it, tear a small one off.
import { flight } from './world/flight.js'

const hex = (text) => [1, 3, 5].map((i) => parseInt(text.slice(i, i + 2), 16) / 255)
/** Paper, ink and spot color of each printing. */
const PLATES = [
  ['#f3efdf', '#1b1b7a', '#ff5a36'],
  ['#ffd23c', '#1a1a86', '#ff4d5e'],
  ['#ffd9e4', '#8a0f35', '#ffb400'],
  ['#dff0d8', '#0c4a35', '#ff7db4'],
  ['#ffb59e', '#3d0f5c', '#ffe45c'],
  ['#bfe3ff', '#7a1020', '#ff9a3d'],
]
const still = matchMedia('(prefers-reduced-motion: reduce)')
const root = document.documentElement
const [canvas, shot, marks, value] = ['canvas', '.shot', '.marks', 'output'].map((q) => document.querySelector(q))
let plate = 0
let caught = 0
let sound = null

function dye(n) {
  plate = n % PLATES.length
  ;['paper', 'ink', 'spot'].forEach((name, i) => root.style.setProperty(`--${name}`, PLATES[plate][i]))
  return PLATES[plate].map(hex)
}

/** A short sound, only after the first click: browsers and people both want it that way. */
function play(from, to, long, loud) {
  if (!sound) return
  const [tone, volume, now] = [sound.createOscillator(), sound.createGain(), sound.currentTime]
  tone.frequency.setValueAtTime(from, now)
  tone.frequency.exponentialRampToValueAtTime(to, now + long)
  volume.gain.setValueAtTime(loud, now)
  volume.gain.exponentialRampToValueAtTime(0.0001, now + long)
  tone.connect(volume).connect(sound.destination)
  tone.start()
  tone.stop(now + long)
}

const today = new Date().toLocaleDateString(root.lang, { day: '2-digit', month: '2-digit', year: 'numeric' })
function postmark(x, y) {
  const mark = document.createElement('div')
  mark.className = 'mark'
  mark.style.cssText = `left:${x}px;top:${y}px;--turn:${Math.random() * 70 - 35}deg`
  mark.innerHTML = `<svg viewBox="-75 -75 330 150"><g fill="none" stroke="currentColor" stroke-width="4"><circle r="70"/><circle r="45"/>
${[-42, -21, 0, 21, 42].map((h) => `<path d="M${Math.sqrt(4900 - h * h) + 6} ${h}q12 -14 24 0t24 0 24 0 24 0 24 0 24 0"/>`).join('')}</g>
<path id="ring" fill="none" d="M-52 0a52 52 0 0 1 104 0"/><text font-size="17" text-anchor="middle"><textPath href="#ring" startOffset="50%">BARRE</textPath></text><text y="5" font-size="11.5" text-anchor="middle">${today}</text></svg>`
  marks.append(mark)
  while (marks.children.length > 7) marks.firstChild.remove()
}

dye(0)
const trip = await flight(canvas, {
  glyphs: fetch(new URL('world/glyphs.json', import.meta.url)).then((answer) => answer.json()),
  shot,
  plate: PLATES[0].map(hex),
  still: () => still.matches,
  onLetter() {
    value.textContent = ++caught
    play(520 + (caught % 5) * 90, 900 + (caught % 5) * 140, 0.16, 0.05)
  },
  onWindow: () => trip.ink(dye(plate + 1), canvas.clientWidth / 2, canvas.clientHeight / 2),
}).catch((error) => console.warn(error.message))

if (trip) {
  const picture = document.querySelector('.picture')
  picture.addEventListener('pointermove', (event) => {
    const box = canvas.getBoundingClientRect()
    trip.steer(((event.clientX - box.left) / box.width) * 2 - 1, 1 - ((event.clientY - box.top) / box.height) * 2)
  })
  picture.addEventListener('click', (event) => {
    const box = canvas.getBoundingClientRect()
    const [x, y] = [event.clientX - box.left, event.clientY - box.top]
    sound ??= new AudioContext()
    play(150, 38, 0.16, 0.5)
    postmark(x, y)
    trip.ink(dye(plate + 1), x, y)
  })
  addEventListener('wheel', (event) => trip.push(Math.abs(event.deltaY) * 0.25), { passive: true })
  const keys = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }
  addEventListener('keydown', (event) => keys[event.key] && trip.steer(...keys[event.key]))
  still.addEventListener('change', trip.wake)
} else {
  const poster = Object.assign(new Image(), { className: 'poster', src: shot.dataset.world, alt: '' })
  canvas.replaceWith(poster)
}

for (const small of document.querySelectorAll('.small')) small.addEventListener('click', () => {
  document.querySelector('.told')?.classList.remove('told')
  small.parentElement.classList.add('torn', 'told')
})

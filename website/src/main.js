// The front page: the light, the visitor's own system, the hint after a download, the languages.
import { silk } from './silk.js'

silk(document.querySelector('canvas'))

const agent = `${navigator.userAgentData?.platform ?? ''} ${navigator.userAgent}`
const phone = /Android|iPhone|iPad/.test(agent) || (/Mac/.test(agent) && navigator.maxTouchPoints > 1)
const own = !phone && [['mac', /Mac/], ['windows', /Win/], ['deb', /Ubuntu|Debian/], ['tar', /Linux/]].find(([, name]) => name.test(agent))?.[0]
document.querySelector(`.get [data-system="${own}"]`)?.classList.add('own')

const hint = document.querySelector('.hint')
for (const link of document.querySelectorAll('.get a')) {
  link.addEventListener('click', () => { hint.textContent = link.dataset.hint ?? '' })
}

const menu = document.querySelector('.languages')
for (const link of menu.querySelectorAll('a')) {
  link.addEventListener('click', () => {
    try { localStorage.setItem('language', link.lang) } catch { /* Then the device decides next time. */ }
  })
}
addEventListener('click', (event) => { if (!menu.contains(event.target)) menu.open = false })
addEventListener('keydown', (event) => {
  if (event.key !== 'Escape' || !menu.open) return
  menu.open = false
  menu.querySelector('summary').focus()
})

// The front page: the light and the visitor's own system.
import { silk } from './silk.js'

silk(document.querySelector('canvas'))

const agent = `${navigator.userAgentData?.platform ?? ''} ${navigator.userAgent}`
const phone = /Android|iPhone|iPad/.test(agent) || (/Mac/.test(agent) && navigator.maxTouchPoints > 1)
const own = !phone && [['mac', /Mac/], ['windows', /Win/], ['deb', /Ubuntu|Debian/], ['tar', /Linux/]].find(([, name]) => name.test(agent))?.[0]
document.querySelector(`.get [data-system="${own}"]`)?.classList.add('own')

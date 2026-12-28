// The page works without this file. It picks the visitor's system and keeps one feature open.
const agent = navigator.userAgent
const system = /iPhone|iPad|Android/.test(agent) ? null : /Mac/.test(agent) ? 'mac' : /Ubuntu|Debian/.test(agent) ? 'deb' : /Linux|X11/.test(agent) ? 'tar' : 'windows'

const button = document.querySelector('[data-download]')
const choice = system && document.querySelector(`input[name=system][value=${system}]`)
if (choice) {
  choice.checked = true
  const name = system === 'tar' ? 'Linux' : choice.nextElementSibling.textContent
  button.textContent = button.dataset.label.replace('{os}', name)
  button.href = document.querySelector(`[data-system=${system}] a`).href
}
// On Linux the kind of package is a choice, and a phone cannot run Barre at all.
if (system === null) button.textContent = button.dataset.any
if (system === null || system === 'tar') button.href = '#setup'

// Beside each other, the picture belongs to the open feature, so one always stays open.
const wide = matchMedia('(min-width: 901px)')
for (const summary of document.querySelectorAll('.stage summary')) {
  summary.addEventListener('click', (event) => {
    if (wide.matches && summary.parentElement.open) event.preventDefault()
  })
}

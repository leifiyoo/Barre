// The privacy page in six lines. docs/privacy.md has the whole text: keep both true.
import { REPO } from './page.mjs'

const FACTS = ['mail', 'passwords', 'images', 'logos', 'ai', 'updates']

export const privacy = ({ text }) => `<h1>${text.noServer}</h1>
<div class="pane"><dl class="facts">
${FACTS.map((fact) => `<div><dt>${text[fact]}</dt><dd>${text[`${fact}Text`]}</dd></div>`).join('\n')}
</dl>
<div class="end"><a href="${REPO}/blob/main/docs/privacy.md" hreflang="en">${text.more}</a></div></div>`

export const privacyHead = ({ code, privacy, text }) => code === 'en'
  ? { title: 'Privacy: what Barre connects to, and when', description: 'Barre has no server and receives nothing: no mail, no passwords, no usage data. What it connects to, in six lines.' }
  : { title: `${privacy}: ${text.noServer}`, description: `${text.noServer}. ${text.mail}: ${text.mailText} ${text.passwords}: ${text.passwordsText}` }

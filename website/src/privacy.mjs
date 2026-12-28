// The privacy page in a few lines. docs/privacy.md has the whole text: keep both true.
import { REPO } from './page.mjs'

const FACTS = ['mail', 'passwords', 'images', 'logos', 'ai', 'updates', 'liability']

export const privacy = ({ privacy: title, text }) => `<h1>${title}</h1>
<p class="lead">${text.noServer}</p>
<dl>
${FACTS.map((fact) => `<dt>${text[fact]}</dt><dd>${text[`${fact}Text`]}</dd>`).join('\n')}
</dl>
<p class="links"><a href="${REPO}/blob/main/docs/privacy.md" hreflang="en">${text.more}</a></p>`

export const privacyHead = ({ code, privacy, text }) => code === 'en'
  ? { title: 'Privacy: what Barre connects to, and when', description: 'Barre has no server and receives nothing: no mail, no passwords, no usage data. What it connects to, in a few lines.' }
  : { title: `${privacy}: ${text.noServer}`, description: `${text.noServer}. ${text.mail}: ${text.mailText} ${text.passwords}: ${text.passwordsText}` }

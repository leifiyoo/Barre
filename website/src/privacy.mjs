// The privacy page in six lines. docs/privacy.md has the whole text: keep both true.
import { REPO } from './page.mjs'

const FACTS = {
  'Your mail': 'Encrypted on your computer. It never passes through us.',
  Passwords: 'Stay on your computer. Only your provider gets them.',
  Images: 'Barre asks first, because the sender can see it.',
  Logos: 'Some come from company websites. You can turn them off.',
  AI: 'Off until you connect one. It gets a mail only when you click.',
  Updates: 'Come from GitHub. Nothing about your mail goes there.',
}

export const privacy = () => `<h1>Barre has no server</h1>
<div class="pane"><dl class="facts">
${Object.entries(FACTS).map(([name, text]) => `<div><dt>${name}</dt><dd>${text}</dd></div>`).join('\n')}
</dl>
<div class="end"><a href="${REPO}/blob/main/docs/privacy.md">Every detail</a></div></div>`

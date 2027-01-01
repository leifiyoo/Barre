# Privacy

Barre is an email app that runs on your computer. It has no user accounts, your mail never passes through a server of ours, and we receive nothing from the app unless you agree to anonymous statistics. This page describes in detail what the app and this website do with data, who else is involved and what you can decide yourself.

Last changed on 1 January 2027.

## Your mail

Barre connects directly to the servers of your mail provider. It receives mail over IMAP
and sends it over SMTP. These connections are always encrypted, and Barre refuses servers
without encryption. No mail ever passes through a server of ours.

Barre keeps a copy on your computer so that you can read and search quickly, by default the
mail of the last year. You can change this period for each account. The database and the
attachments are encrypted. Whoever can use
your computer while you are signed in can open Barre too, unless you turn on the app lock
with a passphrase.

Your provider also stores your mail. For that, its own privacy policy counts. What you do in
Barre, such as archiving, deleting or marking as read, happens at the provider too.

## Attachments, printing and saved files

Barre shows pictures, PDFs and text files itself, in a separate process without network
access. If you open an attachment in another program, Barre writes an unencrypted copy into
its own folder. It deletes this copy when it locks, ends or starts again. Files that you save
yourself or print as a PDF are not encrypted and stay until you delete them.

## Passwords and sign-in

Passwords are in the encrypted database on your computer. The key to it is in the password
store of your system: the Credential Manager on Windows, the Keychain on macOS, and GNOME
Keyring or KWallet on Linux. Barre shows a password only to the mail servers of that account.

If you sign in with Google or Microsoft, this happens in your browser, on their page. Barre
never sees that password. It receives tokens, which it uses only to read, send and organize
your mail. The lasting token is in the encrypted database. If you remove the account, Barre
deletes the tokens and tells Google that they no longer count. This also signs out Barre on
your other computers. Microsoft offers no such way. You can remove Barre in the settings of
your Microsoft account.

Barre's use of data from Google APIs follows the
[Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy),
including the Limited Use requirements.

## Finding the servers

Barre knows the servers of many providers. If it does not know the domain of your address, it
asks that domain and Mozilla's public list at autoconfig.thunderbird.net. Both learn the
domain and your IP address, but not your mail address or your password.

## Images in mail

Opening a mail loads nothing from the internet. Many mails contain images that lie on a
server of the sender. If they are loaded, the sender learns your IP address and that you
opened the mail, and from a newsletter also how large your window is and how sharp your
screen. So Barre asks first. You can allow images for a single sender or always. Barre sends
no cookies and does not say which page you came from.

Links open in your browser only when you click. Barre removes known tracking parameters
first. "Unsubscribe" also runs only when you click. The sender of the newsletter then learns
that you unsubscribed.

## Company logos

Barre shows logos only for senders that your provider has checked. Many come with Barre, and
showing them asks nobody. Barre gets the others from the companies' own websites, about once a
month each. By default these are only well-known companies and senders you trust. The website
sees your IP address and that a mail app is asking. It does not learn which mail you have or
your address.

If you choose logos for all companies, Barre asks right away for up to 200 companies whose
mail you have. You can also turn logos off under Privacy.

## AI

AI is off until you connect a service yourself. After that, Barre sends something only when
you click, or for the summaries that you turn on yourself:

- "Summarize" sends the text of that mail, its subject and the name of the sender. A question
  about it sends the same again, with your question and the answers so far.
- "Write with AI" sends what you ask for, your text and the mail you are answering.
- The summaries in the list are off until you turn them on. Then Barre sends new unread mail of
  the inbox on its own, no newsletters: the text, the subject and the name of the sender.
  You choose how many a day, or no limit.
  If you choose "All", it sends every mail of the inbox, also read, old and list mail.
  If you turn on summaries for opened mail, each mail that you open is sent.

The data goes directly from your computer to the service you chose: Anthropic, OpenAI,
OpenRouter or Google. Its privacy policy and the settings of your account there count. Barre
tells OpenAI not to store the answer. It tells OpenRouter to use only companies that do not
collect what they receive. With Ollama everything stays on your computer.

For a Claude subscription, Barre starts the Claude Code that is installed on your computer. It
gets the text and nothing else from Barre, and may not use any tools. By itself it tells
Anthropic some things about your computer, such as the version of the system and the name of
the folder it runs in.

Keys and sign-ins are in the encrypted database. "Disconnect" deletes them and tells ChatGPT
that its sign-in no longer counts. ChatGPT knows Barre on this computer by a random number,
which stays until you reset Barre.

## Updates

Barre looks for a new version when it starts, when you close or reopen the window, when it
ends and every four hours. For this it asks GitHub or the update server of your build. On
Windows a task of the installer can also do this while Barre is closed. You can untick that in
the installer. The server sees your IP address and that Barre is asking. Barre sends no
version, no identifier of yours and nothing about your mail.

## Anonymous statistics

Some versions of Barre ask once whether you want to be counted. Nothing is sent unless you say yes, and you can turn it off under Privacy. Then Barre sends at most once a day its version, your system, its language and whether this is your first report ever, this week or this month. It sends no identifier, no address and nothing about your mail.

The report goes to a small counter of ours at Cloudflare in the USA. Cloudflare sees your IP address and derives the country from it. The counter only keeps sums, neither the address nor the report. [Cloudflare's privacy policy](https://www.cloudflare.com/privacypolicy/).

## Notifications and spelling

A notification shows the sender, the subject and how the mail starts. Your system may show it
on the lock screen. You can limit or turn this off under Notifications. Barre takes
notifications back when it locks or ends.

Spelling is checked on your computer: by Windows, by macOS, or on Linux by Barre itself. A word
that you add goes into the dictionary of your system, on Linux into a file of Barre. Neither
is encrypted.

## Logs and crashes

Barre writes a log on your computer. It contains no mail content, no addresses and no
passwords. Barre sends no crash reports.

## This website

This website sets no cookies, counts no visitors and loads nothing from other companies. The
fonts and pictures come with it. On the front page a small script reads the language of your
device and opens the matching page. It stores and sends nothing.

The website is hosted by GitHub Pages, a service of GitHub, Inc. in the USA. GitHub logs the IP
address of visitors and stores it for security purposes. The downloads also come from GitHub.
We do not get to see these IP addresses. More about this is in the
[GitHub Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

If you write to us on GitHub, for example in an issue, what you write is public. Please do not
post passwords or private mails there.

## Deleting your data

If you remove an account in Barre, its mail and its sign-in disappear from this computer. "Reset
Barre" removes the database, all files, keys and tokens. Your mail at the provider stays in both
cases. When you uninstall Barre on Windows, it asks whether to delete the mail as well.

We hold no data from the app about you, so there is nothing that we could give you, correct or
delete. For data at your mail provider, at GitHub or at an AI service, please ask them.

## Liability

Barre is free open source software. You get it as it is, without warranty of any kind, neither
express nor implied. Nobody promises that it has no errors, is secure, is always available or
suits a purpose. No independent body has checked its security. Nobody has a right to support,
bug fixes, updates or the continued existence of Barre or this website.

You use Barre and this website only at your own risk. You alone are responsible for backups of
your mail, for the security of your computer and your passwords, and for checking whether an
important mail was really sent or received. Do not rely on Barre alone where a mistake could cause
damage.

As far as the law allows, all liability of the operator and of everyone who works on Barre is
excluded, whatever the legal reason. This applies in particular to:

- lost, damaged, late, wrongly sent or unsent mail, and lost data,
- missed deadlines, lost profit, interrupted work and other indirect damage,
- attacks, malware, forged mail and access by others,
- wrong or incomplete answers of an AI, and errors in guides, translations and other content,
- failures, changes, costs and rules of mail providers, GitHub, AI services and others,
- websites of others that Barre or this website links to or connects to.

Only liability that the law does not allow anyone to exclude remains, for example for intent,
gross negligence, or injury to life, body or health. If one part of this section is not valid, the
other parts still apply. The full terms are in the licenses, [MIT](../LICENSE-MIT) and
[Apache-2.0](../LICENSE-APACHE).

## Contact

The operator of this website can be reached by mail, but only for important matters: privacy,
legal matters and security problems. Requests about privacy are answered. All other messages are
not answered. There is no support by mail, no help with setting up or using Barre, and no answer
to advertising, offers or wishes.

If you write, the operator receives your address and your message. Apple transports and stores
them, because the address is at iCloud. They are used only to deal with your request. The address
is at the very end of the [privacy page of the website](https://leifiyoo.github.io/Barre/en/privacy/).

## Changes and technical details

If Barre changes, this page changes too. All earlier versions are public on
[GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Every connection that
Barre makes and how it is protected is listed in [security.md](security.md). The source code is
open, so anyone can check this.

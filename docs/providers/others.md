# Other providers

Type your address into Barre. It knows the servers of these.

| Provider | What to do first |
| --- | --- |
| Fastmail | [Create an app password](https://www.fastmail.com/help/security/security-basics/app-passwords/): Settings, "Privacy & Security", "New app password" |
| T-Online, Magenta | [Create the e-mail password](https://www.telekom.de/hilfe/apps-dienste/e-mail/programm-passwort-verwalten) for mail programs. It is not your Telekom password |
| Zoho | [Switch on IMAP](https://www.zoho.com/mail/help/imap-access.html). With two-factor authentication you need an [app password](https://www.zoho.com/mail/help/adminconsole/two-factor-authentication.html). New free accounts have no IMAP |
| Proton | Install and start [Proton Mail Bridge](https://proton.me/mail/bridge), which needs a paid plan. Use the password that Bridge shows, and confirm its certificate |
| mailbox.org | Nothing. Use your password. [Help](https://kb.mailbox.org/en/private/e-mail/e-mail-configuration/) |
| freenet, Posteo, mail.de, Vodafone and Arcor, 1&1 | Nothing. Use your password |

## Your provider is not here

1. Look for IMAP in the help of your provider. Barre works with every provider that offers IMAP
   and SMTP. Some only allow their own app, then no other app can read the mail.
2. If IMAP has a switch in the settings, turn it on.
3. If you sign in there in two steps, create an app password. It is usually under "Security".
4. In Barre, type your address and your password or the app password. Barre finds the servers
   by itself.
5. If it does not, open "Server settings" and enter what the help of your provider says, see
   [your own server](own-server.md).

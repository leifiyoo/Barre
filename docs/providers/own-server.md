# Your own server or domain

1. In Barre, type your address.
2. Type your password, or an app password if your provider asks for one.

Barre looks for the servers itself. It asks your domain and Mozilla's public
list of providers. Both only get the domain, never your address or password.

If it finds nothing, or finds the wrong thing, open "Server settings" and enter
for receiving (IMAP) and sending (SMTP):

- the server's name,
- the port: usually 993 for IMAP and 465 for SMTP,
- TLS, or STARTTLS (often with port 587),
- the user name, if it is not your address.

Barre never connects without encryption. For a certificate that nobody vouches
for, such as a self-signed one, Barre shows its fingerprint. Compare it with the
one on your server before you trust it.

If your mail is at Google or Microsoft under your own domain, see
[Gmail](gmail.md) or [Outlook](outlook.md).

## Free Custom Domain Email

For mailboxes at [Free Custom Domain Email](https://freecustomdomain.email/),
a service of Auralion Labs. Create an app password under "Mail apps", then
enter in "Server settings":

| | Server | Port |
| --- | --- | --- |
| IMAP | `mail.freecustomdomain.email` | 993, TLS |
| SMTP | `mail.freecustomdomain.email` | 465, TLS |

The user name is the full address. These settings come from the service and are
not tested with Barre.

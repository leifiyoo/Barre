# Outlook and Microsoft 365

For outlook.com, hotmail, live and msn addresses, and for mail at a company or
school that uses Microsoft 365.

Microsoft takes no passwords from mail apps, not even app passwords. You sign in
on Microsoft's page instead. For that Barre needs a "client ID": the number of
an app that you register for yourself. You do it once. It is free and there is
no secret to keep.

Barre's Microsoft sign-in has been tested against a stand-in, not yet against
Microsoft itself. If a step fails, please report it.

## 1. Get into Microsoft's portal

Registering an app needs an Azure account. A free one is enough, at
<https://azure.microsoft.com/free>. Microsoft usually asks for a payment card to
check who you are. Registering an app costs nothing.

## 2. Register the app

1. Open <https://entra.microsoft.com>, "App registrations", "New registration".
2. Name: for example "Barre".
3. Supported account types: the choice that includes any organization and
   personal Microsoft accounts. Then "Register".
4. "Authentication": add the redirect URI `http://localhost` under the platform
   "Mobile and desktop applications".
5. "API permissions", "Add a permission", "Microsoft Graph", "Delegated
   permissions": add `IMAP.AccessAsUser.All`, `SMTP.Send`, `offline_access`,
   `openid` and `email`.
6. "Overview": copy the "Application (client) ID".

Do not create a client secret. Barre does not use one.

## 3. Switch on IMAP (outlook.com)

On outlook.com: Settings, "Mail", "Forwarding and IMAP", allow "Let devices and
apps use IMAP". It is off until you do this.

## 4. Sign in with Barre

1. Type your address.
2. Paste the client ID and choose "Sign in with Microsoft".
3. Allow the access on Microsoft's page. It opens in your browser.

Barre keeps the ID in its encrypted database. For a company or school address
that Barre does not recognize, enter the ID with an outlook.com address first,
or set `BARRE_MICROSOFT_CLIENT_ID` before building. After that "Sign in with
Microsoft" shows for every address.

## If it does not work

- Your company or school may have to allow the app first. Ask your admin.
- If receiving works and sending fails, sending with SMTP may be switched off
  for your mailbox. Ask your admin. Some newer outlook.com mailboxes have the
  same limit.

## Microsoft's help

- [Register an app](https://learn.microsoft.com/en-us/entra/identity-platform/quickstart-register-app)
- [Add a redirect URI](https://learn.microsoft.com/en-us/entra/identity-platform/how-to-add-redirect-uri)
- [IMAP and SMTP with OAuth](https://learn.microsoft.com/en-us/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth)
- [Server settings of outlook.com](https://support.microsoft.com/en-us/outlook/pop-imap-and-smtp-settings-for-outlook-com)

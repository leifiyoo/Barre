# Set up "Sign in with Google"

Done once by the person who builds Barre. Users only click the button. Check
the steps against Google's console when we build this; its menus change.

1. Create a project at <https://console.cloud.google.com>.
2. Google Auth Platform, Branding: app name and support address.
3. Audience: "External". Press "Publish app" so the status is "In production".
4. Data access: add the scopes `https://mail.google.com/`, `openid` and `email`.
5. Clients: create a client of type "Desktop app".
6. Set the values before building. They are not committed.

```powershell
$env:BARRE_GOOGLE_CLIENT_ID = "<client id>"
```

```powershell
$env:BARRE_GOOGLE_CLIENT_SECRET = "<client secret>"
```

Google does not treat a desktop client secret as confidential. PKCE protects
the sign-in.

Without these values Barre hides the button and offers the app password.

Do not send the app for verification until more than 100 people need it.

# Set up "Sign in with Microsoft"

Also done once. Outlook.com and Microsoft 365 take no passwords from mail apps,
so this is the only way in. Checked against Microsoft's pages on 25.12.2026.

It needs an Azure account. A free one is enough, registering an app costs
nothing: <https://azure.microsoft.com/free>.

1. Open <https://entra.microsoft.com>, "App registrations", "New registration".
2. Supported accounts: any organization and personal Microsoft accounts.
3. Authentication: add the platform "Mobile and desktop applications" with the
   address `http://localhost`. No client secret.
4. API permissions, delegated: `IMAP.AccessAsUser.All`, `SMTP.Send`,
   `offline_access`, `openid`, `email`.
5. Set the value before building.

```powershell
$env:BARRE_MICROSOFT_CLIENT_ID = "<application id>"
```

Without it Barre does not offer the sign-in. Some companies have to allow an app
before their people can use it. For releases, set the same value as the
repository variable `BARRE_MICROSOFT_CLIENT_ID` on GitHub. It is not a secret.

On outlook.com, IMAP is off until the user turns it on: Settings, Mail,
Forwarding and IMAP.

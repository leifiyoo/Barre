# Gmail

## With an app password

1. Switch on 2-Step Verification for your Google account. Google offers app
   passwords only then.
2. Open <https://myaccount.google.com/apppasswords>, give it a name such as
   "Barre" and create it.
3. In Barre, type your address, choose "Use an app password" if you see it, and
   paste the password.

Google deletes app passwords when you change your password. Then create a new
one. Work and school accounts may not allow them.

Google's help: <https://support.google.com/accounts/answer/185833>

## With "Sign in with Google" (optional)

Only if you build Barre yourself and do not want an app password. You register
your own client once. Google's menus change, so names may differ a little.

1. Create a project at <https://console.cloud.google.com>.
2. Google Auth Platform, Branding: an app name and your address.
3. Audience: "External". Press "Publish app" so that the status is "In
   production". In "Testing" the sign-in runs out after 7 days.
4. Data access: add the scopes `https://mail.google.com/`, `openid` and `email`.
5. Clients: create a client of type "Desktop app".
6. Set both values, then build Barre as in the [README](../../README.md).

```powershell
$env:BARRE_GOOGLE_CLIENT_ID = "<client id>"
$env:BARRE_GOOGLE_CLIENT_SECRET = "<client secret>"
```

Google shows a warning because it has not checked your app. It is yours. Google
does not treat the secret of a desktop client as confidential. Do not commit it
anyway.

Google's help: <https://developers.google.com/identity/protocols/oauth2>

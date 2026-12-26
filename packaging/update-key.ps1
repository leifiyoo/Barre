# Makes the key that signs the updates of Barre, once. Run it in your copy of the
# repository: powershell -ExecutionPolicy Bypass -File packaging\update-key.ps1
#
# The public half goes into packaging\update.pub and into Barre. The secret half
# stays on this computer, and a copy goes to GitHub, which signs the releases.

$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

$secret = Join-Path $env:USERPROFILE 'barre-update-key.txt'
$public = 'packaging\update.pub'
$repository = 'leifiyoo/Barre'

if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
    winget install --exact --id jedisct1.minisign --accept-source-agreements --accept-package-agreements
    # winget changes the path for new windows only.
    $env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' +
        [Environment]::GetEnvironmentVariable('Path', 'User')
}

# A second key would shut out every Barre that knows the first one.
if (-not (Test-Path $secret)) {
    if ((Get-Item $public).Length -gt 0) {
        throw "There is a key already, but $secret is gone. Put your copy there."
    }
    minisign -G -W -p $public -s $secret
    if ($LASTEXITCODE -ne 0) { throw 'minisign failed.' }
}

Get-Content -Raw $secret | Set-Clipboard
Start-Process "https://github.com/$repository/settings/environments"
Write-Host @"

The secret key is in your clipboard. In the page that opened:
  1. "New environment", name it: release
  2. Turn on "Required reviewers", add yourself, save.
  3. "Add environment secret", name it BARRE_UPDATE_SECRET_KEY, paste, save.

Keep a copy of $secret somewhere safe, such as a password
manager. Without it, no installed Barre takes an update again.

"@
Read-Host 'Press Enter when the secret is saved'
# Nothing secret stays in the clipboard.
Set-Clipboard -Value ' '

git add $public
git commit -m 'Add the public key of the updates' -- $public
git push

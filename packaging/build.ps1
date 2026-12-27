# Builds the installer and the signed list that a release consists of, in dist\.
#
# From the environment, all optional:
#   BARRE_UPDATE_ADDRESS, BARRE_UPDATE_KEY   where this build looks for updates,
#                if not at the releases of Barre with the key in packaging\update.pub
#   BARRE_GOOGLE_CLIENT_ID and others        see docs\providers\
#   BARRE_SIGN   a program that signs the file it is given with the certificate
#   BACH_FEED_KEY   signs dist\latest.json right away, see packaging\feed.sh

$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

function Invoke-Checked([string] $Program, [string[]] $Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed with $LASTEXITCODE." }
}

function Add-Signature([string] $File) {
    if ($env:BARRE_SIGN) { Invoke-Checked $env:BARRE_SIGN @($File) }
}

$target = 'x86_64-pc-windows-msvc'
# A clean Windows does not have the C runtime of Visual Studio. The paths of this
# computer are nobody's business.
$home_ = $env:USERPROFILE
# Separated by a character that no path has.
$flags = '-C', 'target-feature=+crt-static', "--remap-path-prefix=$home_=~", "--remap-path-prefix=$PWD=barre"
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
Invoke-Checked cargo @('build', '--release', '--locked', '--target', $target, '-p', 'barre', '-p', 'barre-worker')

$data = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
$version = ($data.packages | Where-Object name -eq 'barre').version
$from = Join-Path $data.target_directory "$target\release"
$dist = Join-Path $PWD 'dist'
New-Item -ItemType Directory -Force $dist | Out-Null
$name = "barre-$version-setup.exe"
$installer = Join-Path $dist $name

$licenses = Join-Path $dist 'licenses.txt'
Invoke-Checked cargo @('about', 'generate', '--locked', '--fail', '--workspace', '-c', 'packaging\about.toml', '-o', $licenses, 'packaging\licenses.hbs')
# The tool does not see the C code inside of these two.
$graph = cargo metadata --locked --format-version 1
foreach ($part in @('sqlcipher-src', 'sqlcipher\LICENSE-sqlcipher', 'SQLCipher'), @('openssl-src', 'openssl\LICENSE.txt', 'OpenSSL')) {
    $found = [regex]::Match($graph, '"manifest_path":"([^"]*[\\/]' + $part[0] + '-\d[^"\\/]*)[\\/]+Cargo\.toml"')
    if (-not $found.Success) { throw "$($part[0]) is not in the graph." }
    $text = Get-Content -Raw (Join-Path $found.Groups[1].Value.Replace('\\', '\') $part[1])
    Add-Content -Encoding utf8 $licenses ("`n" + '=' * 80 + "`n$($part[2])`n`n$text")
}

# Bach installs whatever lies in this folder, see packaging\bach.toml.
$files = Join-Path $dist 'files'
if (Test-Path $files) { Remove-Item -Recurse -Force $files }
New-Item -ItemType Directory $files | Out-Null
Copy-Item "$from\barre.exe", "$from\barre-worker.exe", $licenses $files
Add-Signature "$files\barre.exe"
Add-Signature "$files\barre-worker.exe"
# With a key the installed Barre updates itself. It takes only what that key
# signed. Without one the installer is built without updates.
$config = 'packaging\bach.toml'
$key = $env:BARRE_UPDATE_KEY
if (-not $key) { $key = Get-Content packaging\update.pub | Select-Object -Last 1 }
if ($key) {
    # The end of a public key of minisign is the key itself.
    $public = -join ([Convert]::FromBase64String($key.Trim())[10..41] | ForEach-Object { $_.ToString('x2') })
    $updates = "`n[updates]`n"
    if ($env:BARRE_UPDATE_ADDRESS) {
        $address = $env:BARRE_UPDATE_ADDRESS.TrimEnd('/')
        $updates += "feed = `"$address/latest.json`"`ndownload_url = `"$address/{file}`"`n"
    } else {
        $updates += "github = `"leifiyoo/Barre`"`n"
    }
    $updates += "public_key = `"$public`"`n"
    $config = 'packaging\bach-updates.toml'
    [IO.File]::WriteAllText((Join-Path $PWD $config), (Get-Content -Raw packaging\bach.toml) + $updates)
}
Invoke-Checked bach @('build', '--strict', '--platform', 'windows', '--app-version', $version, '--out', $installer, $config)
Invoke-Checked bach @('verify', $installer)
Add-Signature $installer

Get-ChildItem $dist | Select-Object Name, Length

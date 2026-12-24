# Builds the installer and the signed list that a release consists of, in dist\.
#
# From the environment, all optional:
#   BARRE_UPDATE_ADDRESS, BARRE_UPDATE_KEY   where this build looks for updates
#   BARRE_GOOGLE_CLIENT_ID and others        see docs\google-login.md
#   BARRE_SIGN   a program that signs the file it is given with the certificate
#   BARRE_MINISIGN_KEY   the file with the secret half of BARRE_UPDATE_KEY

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
Invoke-Checked bach @('build', '--strict', '--app-version', $version, '--out', $installer, 'packaging\bach.toml')
Invoke-Checked bach @('verify', $installer)
Add-Signature $installer

# Barre reads exactly these three lines, see crates\core\src\update\release.rs.
$sum = (Get-FileHash $installer -Algorithm SHA256).Hash.ToLower()
$list = Join-Path $dist 'release.txt'
[IO.File]::WriteAllText($list, "version $version`nfile $name`nsha256 $sum`n")
if ($env:BARRE_MINISIGN_KEY) {
    Invoke-Checked minisign @('-S', '-s', $env:BARRE_MINISIGN_KEY, '-m', $list)
}
Get-ChildItem $dist | Select-Object Name, Length

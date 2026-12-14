# Installs padalshik on Windows: irm <release>/install.ps1 | iex
# Remove it again with: powershell -ExecutionPolicy Bypass -File install.ps1 -Uninstall
param([switch]$Uninstall)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$Repo = 'M4elstr0m/padalshik'
$Base = if ($env:PADALSHIK_BASE_URL) { $env:PADALSHIK_BASE_URL } else { "https://github.com/$Repo/releases" }
$Dir = Join-Path $env:LOCALAPPDATA 'Programs\padalshik'
$Exe = Join-Path $Dir 'padalshik.exe'
$Link = Join-Path ([Environment]::GetFolderPath('Programs')) 'padalshik.lnk'

function Say([string]$Mark, [string]$Color, [string]$Text) {
    Write-Host " $Mark " -ForegroundColor $Color -NoNewline
    Write-Host $Text
}

function Set-UserPath([string]$Value) {
    [Environment]::SetEnvironmentVariable('Path', $Value, 'User')
}
function Get-UserPath { [Environment]::GetEnvironmentVariable('Path', 'User') }

if ($Uninstall) {
    Remove-Item $Exe, $Link -ErrorAction SilentlyContinue
    $kept = (Get-UserPath -split ';') | Where-Object { $_ -and $_ -ne $Dir }
    Set-UserPath ($kept -join ';')
    Say "+" Green "removed padalshik, its Start menu entry and its PATH entry"
    Say ">" Cyan "kept: the data in the cache directory"
    return
}

if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw "no build for $env:PROCESSOR_ARCHITECTURE" }
$Version = $env:PADALSHIK_VERSION
if (-not $Version) {
    $tag = (Invoke-RestMethod "https://api.github.com/repos/$Repo/releases/latest").tag_name
    $Version = $tag.TrimStart('v')
}
$Asset = "padalshik_${Version}_windows_x86_64.zip"
$Url = "$Base/download/v$Version"

$Work = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory $Work | Out-Null
try {
    Say ">" Cyan "downloading padalshik $Version for windows x86_64"
    Invoke-WebRequest "$Url/$Asset" -OutFile (Join-Path $Work $Asset)
    Invoke-WebRequest "$Url/checksums.txt" -OutFile (Join-Path $Work 'checksums.txt')
    $line = Get-Content (Join-Path $Work 'checksums.txt') | Where-Object { ($_ -split '\s+')[1] -eq $Asset }
    if (-not $line) { throw "no checksum for $Asset" }
    $got = (Get-FileHash (Join-Path $Work $Asset) -Algorithm SHA256).Hash
    if ($got -ne ($line -split '\s+')[0]) { throw 'checksum mismatch, nothing was installed' }

    Say ">" Cyan 'checksum verified'
    Expand-Archive (Join-Path $Work $Asset) -DestinationPath $Work
    New-Item -ItemType Directory $Dir -Force | Out-Null
    $new = Get-ChildItem $Work -Recurse -Filter padalshik.exe | Select-Object -First 1
    Copy-Item $new.FullName $Exe -Force
    Say "+" Green "installed $Exe"
} finally {
    Remove-Item $Work -Recurse -Force -ErrorAction SilentlyContinue
}

$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($Link)
$shortcut.TargetPath = $Exe
$shortcut.Arguments = 'server --open'
$shortcut.WorkingDirectory = $Dir
$shortcut.Description = 'CVE scanner: opens the local web UI'
$shortcut.Save()
Say '+' Green 'added the Start menu entry'

if (((Get-UserPath) -split ';') -notcontains $Dir) {
    Set-UserPath ("$(Get-UserPath);$Dir".TrimStart(';'))
    Say "+" Green "added $Dir to your PATH: open a new terminal"
}
Say '>' Cyan 'next: padalshik update-db; padalshik scan'

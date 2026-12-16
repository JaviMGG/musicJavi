# ─────────────────────────────────────────────────────────────────────────────
# musicJavi · instalador para Windows
# Uso: .\install.ps1                 → compila e instala para el usuario actual
#      .\install.ps1 -Uninstall      → elimina la app
# ─────────────────────────────────────────────────────────────────────────────
param([switch]$Uninstall)

$ErrorActionPreference = "Stop"

$AppName    = "musicJavi"
$Root       = $PSScriptRoot
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\$AppName"
$ExePath    = Join-Path $InstallDir "$AppName.exe"
$StartMenu  = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$Shortcut   = Join-Path $StartMenu "$AppName.lnk"
$IconSrc    = Join-Path $Root "assets\icon\musicjavi.ico"
$IconPath   = Join-Path $InstallDir "$AppName.ico"

function Info($msg) { Write-Host "▸ $msg" -ForegroundColor Magenta }
function Ok($msg)   { Write-Host "✔ $msg" -ForegroundColor Green }
function Warn($msg) { Write-Host "! $msg" -ForegroundColor Yellow }
function Ask($msg)  { return ((Read-Host "$msg [s/N]") -match '^[sSyY]') }

Write-Host ""
Write-Host "  musicJavi · conversor MP3 / M4A / MP4" -ForegroundColor Magenta
Write-Host ""

# ── desinstalación ───────────────────────────────────────────────────────────
if ($Uninstall) {
    Info "Desinstalando musicJavi..."
    Get-Process -Name $AppName -ErrorAction SilentlyContinue | Stop-Process -Force
    Remove-Item -Force -ErrorAction SilentlyContinue $Shortcut
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $InstallDir
    Ok "musicJavi desinstalado."
    exit 0
}

# ── requisitos ───────────────────────────────────────────────────────────────
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "Falta Rust/cargo. Instálalo desde https://rustup.rs"
}
Ok "Rust $((cargo --version) -replace '^cargo ', '' -replace ' .*$', '')"

if (Get-Command ffmpeg -ErrorAction SilentlyContinue) {
    $encoders = (ffmpeg -hide_banner -encoders 2>$null) -join "`n"
    if ($encoders -notmatch "libmp3lame") {
        Warn "ffmpeg no incluye libmp3lame: la conversión a MP3 no funcionará."
    }
    if ($encoders -notmatch "libfdk_aac") {
        Warn "ffmpeg sin libfdk_aac: se usará el encoder AAC nativo (320 kbps) en «Máxima»."
    }
    Ok "ffmpeg encontrado"
} else {
    Warn "ffmpeg no encontrado. musicJavi lo necesita para convertir."
    if ((Get-Command winget -ErrorAction SilentlyContinue) -and (Ask "¿Instalarlo ahora con winget (Gyan.FFmpeg)?")) {
        winget install --id Gyan.FFmpeg -e --accept-package-agreements --accept-source-agreements
        Warn "Si acabas de instalar ffmpeg, cierra y vuelve a abrir esta terminal para que esté en el PATH."
    } else {
        Warn "Descárgalo de https://ffmpeg.org y añade su carpeta bin al PATH."
    }
}

# ── compilación ──────────────────────────────────────────────────────────────
Info "Compilando musicJavi (release, puede tardar un poco la primera vez)..."
Push-Location $Root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "La compilación falló." }
} finally {
    Pop-Location
}
Ok "Compilación completada"

# ── instalación ──────────────────────────────────────────────────────────────
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Get-Process -Name $AppName -ErrorAction SilentlyContinue | Stop-Process -Force
Copy-Item -Force (Join-Path $Root "target\release\$AppName.exe") $ExePath
Ok "Programa instalado: $ExePath"
Copy-Item -Force $IconSrc $IconPath

$shell = New-Object -ComObject WScript.Shell
$lnk = $shell.CreateShortcut($Shortcut)
$lnk.TargetPath = $ExePath
$lnk.WorkingDirectory = $InstallDir
$lnk.Description = "Conversor de audio MP3 / M4A / MP4"
$lnk.IconLocation = "$IconPath,0"
$lnk.Save()
Ok "Acceso directo en el menú Inicio: $AppName"

Write-Host ""
Ok "musicJavi instalado. Búscalo en el menú Inicio."
if (Ask "¿Abrir musicJavi ahora?") {
    Start-Process -FilePath $ExePath
    Ok "musicJavi abierto"
}

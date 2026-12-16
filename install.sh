#!/usr/bin/env bash
# ─────────────────────────────────────────────────────────────────────────────
# musicJavi · instalador (Linux y macOS)
# Uso: ./install.sh             → instala la app para el usuario actual
#      ./install.sh --uninstall → elimina la app
# En Windows usa install.ps1.
# ─────────────────────────────────────────────────────────────────────────────
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_NAME="musicJavi"
BIN_DIR="$HOME/.local/bin"
OS="$(uname -s)"

# Rutas específicas de Linux (lanzador de escritorio)
APPS_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
DESKTOP_FILE="$APPS_DIR/musicjavi.desktop"
ICON_FILE="$ICON_DIR/musicjavi.svg"

# Rutas específicas de macOS (bundle de aplicación)
MAC_APP="$HOME/Applications/$APP_NAME.app"

BOLD=$'\033[1m'; DIM=$'\033[2m'; ACCENT=$'\033[35m'; OK=$'\033[32m'; WARN=$'\033[33m'; ERR=$'\033[31m'; RESET=$'\033[0m'
info() { echo "${ACCENT}▸${RESET} $*"; }
ok()   { echo "${OK}✔${RESET} $*"; }
warn() { echo "${WARN}!${RESET} $*"; }
die()  { echo "${ERR}✘${RESET} $*" >&2; exit 1; }
ask()  { local r; read -rp "$1 [s/N] " r || true; [[ "$r" =~ ^[sSyY] ]]; }

case "$OS" in
    Linux|Darwin) ;;
    *) die "Sistema no soportado: $OS. En Windows usa install.ps1." ;;
esac

echo
echo "${BOLD}  musicJavi${RESET} ${DIM}· conversor MP3 / M4A / MP4${RESET}"
echo

# ── desinstalación ───────────────────────────────────────────────────────────
if [[ "${1:-}" == "--uninstall" ]]; then
    info "Desinstalando musicJavi…"
    pkill -x "$APP_NAME" 2>/dev/null || true
    rm -f "$BIN_DIR/$APP_NAME"
    if [[ "$OS" == "Linux" ]]; then
        rm -f "$DESKTOP_FILE" "$ICON_FILE"
        command -v update-desktop-database >/dev/null && update-desktop-database "$APPS_DIR" 2>/dev/null || true
        command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -f "$HOME/.local/share/icons/hicolor" 2>/dev/null || true
    else
        rm -rf "$MAC_APP"
    fi
    ok "musicJavi desinstalado."
    exit 0
fi

# ── requisitos ───────────────────────────────────────────────────────────────
command -v cargo >/dev/null || die "Falta Rust/cargo. Instálalo desde https://rustup.rs"

if command -v ffmpeg >/dev/null; then
    if ffmpeg -hide_banner -encoders 2>/dev/null | grep -q libmp3lame; then
        ok "ffmpeg encontrado (con codificador MP3)"
    else
        warn "ffmpeg no incluye libmp3lame: la conversión a MP3 no funcionará."
    fi
    if ! ffmpeg -hide_banner -encoders 2>/dev/null | grep -q libfdk_aac; then
        warn "ffmpeg sin libfdk_aac: se usará el encoder AAC nativo (320 kbps) en «Máxima»."
    fi
else
    warn "ffmpeg no encontrado. musicJavi lo necesita para convertir."
    cmd=""
    if [[ "$OS" == "Darwin" ]]; then
        command -v brew >/dev/null && cmd="brew install ffmpeg"
    elif command -v pacman >/dev/null; then
        cmd="sudo pacman -S --needed ffmpeg"
    elif command -v apt-get >/dev/null; then
        cmd="sudo apt-get install -y ffmpeg"
    elif command -v dnf >/dev/null; then
        cmd="sudo dnf install -y ffmpeg"
    fi
    if [[ -n "$cmd" ]] && ask "¿Instalarlo ahora? ($cmd)"; then
        eval "$cmd"
    else
        warn "Continuando sin ffmpeg (la app avisará al abrirse). Descárgalo de https://ffmpeg.org"
    fi
fi

if [[ "$OS" == "Linux" ]] && command -v pkg-config >/dev/null; then
    missing=0
    for lib in fontconfig xkbcommon-x11; do
        pkg-config --exists "$lib" 2>/dev/null || missing=1
    done
    if [[ $missing -ne 0 ]]; then
        warn "Pueden faltar dependencias de compilación (fontconfig, libxkbcommon)."
        cmd=""
        if command -v pacman >/dev/null; then
            cmd="sudo pacman -S --needed fontconfig libxkbcommon pkgconf"
        elif command -v apt-get >/dev/null; then
            cmd="sudo apt-get install -y pkg-config libfontconfig1-dev libxkbcommon-x11-dev"
        elif command -v dnf >/dev/null; then
            cmd="sudo dnf install -y pkgconf-pkg-config fontconfig-devel libxkbcommon-x11-devel"
        fi
        if [[ -n "$cmd" ]] && ask "¿Instalarlas ahora? ($cmd)"; then
            eval "$cmd"
        else
            warn "Continuando de todos modos (si ya compiló antes, puede funcionar)."
        fi
    fi
fi

ok "Rust $(cargo --version | cut -d' ' -f2)"

# ── compilación ──────────────────────────────────────────────────────────────
info "Compilando musicJavi (release, puede tardar un poco la primera vez)…"
(cd "$ROOT" && cargo build --release)
ok "Compilación completada"

# ── instalación del binario ──────────────────────────────────────────────────
mkdir -p "$BIN_DIR"
cp "$ROOT/target/release/$APP_NAME" "$BIN_DIR/$APP_NAME.new"
mv -f "$BIN_DIR/$APP_NAME.new" "$BIN_DIR/$APP_NAME"
chmod +x "$BIN_DIR/$APP_NAME"
ok "Binario instalado: $BIN_DIR/$APP_NAME"

if [[ "$OS" == "Linux" ]]; then
    mkdir -p "$APPS_DIR" "$ICON_DIR"

    # icono SVG simple (nota musical morada)
    cat > "$ICON_FILE" <<'SVG'
<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#3a2a4e"/>
      <stop offset="100%" stop-color="#161c24"/>
    </linearGradient>
  </defs>
  <rect x="16" y="16" width="224" height="224" rx="48" fill="url(#bg)"/>
  <path d="M104 168 V84 L184 64 V148" fill="none" stroke="#3a2a4e" stroke-width="14" stroke-linejoin="round"/>
  <path d="M104 168 V84 L184 64 V148" fill="none" stroke="#b080f5" stroke-width="10" stroke-linejoin="round"/>
  <circle cx="88" cy="172" r="22" fill="#b080f5"/>
  <circle cx="168" cy="152" r="22" fill="#b080f5"/>
  <text x="128" y="224" font-family="monospace" font-size="22" font-weight="700" fill="#9aa3ae" text-anchor="middle" letter-spacing="3">MUSICJAVI</text>
</svg>
SVG
    ok "Icono instalado: $ICON_FILE"

    cat > "$DESKTOP_FILE" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=musicJavi
GenericName=Conversor de audio y vídeo
Comment=Convierte entre MP3, M4A y MP4 con calidad ajustable
Exec=$BIN_DIR/$APP_NAME
Icon=musicjavi
Terminal=false
Categories=AudioVideo;Audio;Utility;
Keywords=mp3;m4a;mp4;audio;video;convertir;conversor;ffmpeg;
StartupNotify=true
EOF
    ok "Acceso directo creado: $DESKTOP_FILE"

    command -v update-desktop-database >/dev/null && update-desktop-database "$APPS_DIR" 2>/dev/null || true
    command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -f "$HOME/.local/share/icons/hicolor" 2>/dev/null || true
else
    # macOS: bundle mínimo en ~/Applications (aparece en Launchpad y Spotlight)
    rm -rf "$MAC_APP"
    mkdir -p "$MAC_APP/Contents/MacOS"
    cp "$BIN_DIR/$APP_NAME" "$MAC_APP/Contents/MacOS/$APP_NAME"
    cat > "$MAC_APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>musicJavi</string>
    <key>CFBundleDisplayName</key><string>musicJavi</string>
    <key>CFBundleIdentifier</key><string>com.musicjavi.app</string>
    <key>CFBundleVersion</key><string>0.1.0</string>
    <key>CFBundleShortVersionString</key><string>0.1.0</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleExecutable</key><string>$APP_NAME</string>
    <key>LSMinimumSystemVersion</key><string>11.0</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
    ok "Aplicación instalada: $MAC_APP"
fi

# ── PATH ─────────────────────────────────────────────────────────────────────
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) warn "$BIN_DIR no está en tu PATH. Añade esto a tu shell:"
       echo "   ${DIM}export PATH=\"\$HOME/.local/bin:\$PATH\"${RESET}" ;;
esac

echo
if [[ "$OS" == "Linux" ]]; then
    ok "musicJavi instalado. Búscalo en tu lanzador como «musicJavi»."
else
    ok "musicJavi instalado. Ábrelo desde Launchpad o desde ~/Applications."
fi
echo "   ${DIM}Binario: $BIN_DIR/$APP_NAME${RESET}"

if ask "¿Abrir musicJavi ahora?"; then
    if [[ "$OS" == "Darwin" ]]; then
        open "$MAC_APP"
    else
        nohup "$BIN_DIR/$APP_NAME" >/dev/null 2>&1 &
        disown || true
    fi
    ok "musicJavi abierto"
fi

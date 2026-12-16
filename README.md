# musicJavi

Conversor de audio y vídeo (MP4 → MP3/M4A, M4A → MP3, MP3 → M4A) con interfaz gráfica.
Funciona en Windows, macOS y Linux. Las releases incluyen **ffmpeg**, así que no hay que instalar nada más.

## Instalación

- **Windows:** descarga `musicJavi-<versión>-windows-installer.exe` de la última release, ábrelo y sigue el asistente (instala la app y FFmpeg, crea accesos y desinstalador). También hay un `.zip` portable por si prefieres no instalar.
- **macOS:** descarga el `.tar.gz`, descomprímelo y arrastra `musicJavi.app` a Aplicaciones.
- **Linux:** descarga el `.tar.gz`, descomprímelo y ejecuta `musicJavi` con `ffmpeg` junto a él. Para que aparezca el logo en el lanzador, usa `./install.sh` desde el código fuente (o crea un `.desktop` que apunte a `musicjavi.png`).

## Instalación desde el código

- **Linux / macOS:** `./install.sh` (con `./install.sh --uninstall` para quitarlo).
- **Windows (PowerShell):** `.\install.ps1` (con `-Uninstall` para quitarlo).

Requisito: [Rust](https://rustup.rs) y **ffmpeg en el PATH** (los binarios de las releases ya lo incluyen; compilando desde código debes instalarlo tú).

## Calidad

- **Máxima (sin pérdida cuando es posible):** MP4→M4A copia directa (sin recodificar). M4A/MP4 se codifican en ALAC (sin pérdida). MP3 usa LAME VBR `-q:a 0` (máxima calidad; MP3 es con pérdida por definición).
- **Alta / Media / Baja:** bitrates fijos (MP3: 256/192/128 kbps; AAC: 192/128/96 kbps).

## Atajos

`↑/↓` elegir conversión · `O` abrir archivo · `1-4` calidad · `Enter` convertir · `T` modo claro/oscuro

## Releases

Al crear un tag `v*` (o lanzando el workflow manualmente), GitHub Actions compila para Windows x64, macOS arm64 y x64, y Linux x64. Publica un instalador de Windows, un `.zip` portable para Windows y `.tar.gz` para macOS/Linux, todos con `musicJavi`, `ffmpeg` y la licencia de FFmpeg.

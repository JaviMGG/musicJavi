# musicJavi

Conversor de audio y vídeo (MP4 → MP3/M4A, M4A → MP3, MP3 → M4A) con interfaz gráfica.
Funciona en Windows, macOS y Linux. Los paquetes de release incluyen **ffmpeg**, así que no hay que instalar nada más: descomprime, ejecuta `musicJavi` (o `musicJavi.exe`) y deja `ffmpeg` (`ffmpeg.exe` en Windows) junto a él.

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

Al crear un tag `v*` (o lanzando el workflow manualmente), GitHub Actions compila para Windows x64, macOS arm64 y x64, y Linux x64, y publica en la página de releases un paquete por plataforma con `musicJavi`, `ffmpeg` y la licencia de FFmpeg.

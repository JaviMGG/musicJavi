# musicJavi

Conversor de audio y vídeo (MP4 → MP3/M4A, M4A → MP3, MP3 → M4A) con interfaz gráfica.
Funciona en Windows, macOS y Linux. Necesita **ffmpeg** en el PATH.

## Instalación desde el código

- **Linux / macOS:** `./install.sh` (con `./install.sh --uninstall` para quitarlo).
- **Windows (PowerShell):** `.\install.ps1` (con `-Uninstall` para quitarlo).

Requisito: [Rust](https://rustup.rs). El instalador comprueba también ffmpeg.

## Calidad

- **Máxima:** MP3 con LAME VBR `-q:a 0`; AAC con `libfdk_aac` VBR 5 si está disponible, si no AAC a 320 kbps. Si se pasa de M4A a MP4 o de MP4 a M4A, el audio se copia sin recodificar.
- **Alta / Media / Baja:** bitrates fijos (MP3: 256/192/128 kbps; AAC: 192/128/96 kbps).

## Atajos

`↑/↓` elegir conversión · `O` abrir archivo · `1-4` calidad · `Enter` convertir · `T` modo claro/oscuro

## Releases

Al crear un tag `v*` (o lanzando el workflow manualmente), GitHub Actions compila para Windows x64, macOS arm64 y x64, y Linux x64, y publica los binarios en la página de releases.

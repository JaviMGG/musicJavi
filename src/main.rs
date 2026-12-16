// En Windows, la versión de release no abre una ventana de consola extra
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Stroke, Vec2};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;

// Color fijo de la casilla seleccionada (idéntico en modo claro y oscuro)
const CARD_SELECTED_BG: Color32 = Color32::from_rgb(229, 228, 215);
const MINI_THUMB_BG: Color32 = Color32::from_rgb(20, 24, 30);
const MINI_PURPLE: Color32 = Color32::from_rgb(168, 112, 240);

#[derive(Clone, Copy)]
struct Theme {
    bg_main: Color32,
    bg_panel: Color32,
    bg_card_idle: Color32,
    bg_card_hover: Color32,
    bg_chart_box: Color32,
    bg_top_bar: Color32,
    top_bar_text: Color32,
    top_bar_muted: Color32,
    selected_border: Color32,
    selected_border_inner: Color32,
    selected_text: Color32,
    selected_subtext: Color32,
    text_primary: Color32,
    text_muted: Color32,
    border_dim: Color32,
    accent: Color32,
    accent_deep: Color32,
    alert: Color32,
}

impl Theme {
    fn dark() -> Self {
        Self {
            bg_main: Color32::from_rgb(22, 26, 32),
            bg_panel: Color32::from_rgb(30, 36, 44),
            bg_card_idle: Color32::from_rgb(36, 43, 53),
            bg_card_hover: Color32::from_rgb(44, 53, 65),
            bg_chart_box: Color32::from_rgb(18, 22, 28),
            bg_top_bar: Color32::from_rgb(208, 214, 222),
            top_bar_text: Color32::from_rgb(22, 26, 32),
            top_bar_muted: Color32::from_rgb(72, 80, 92),
            // En fondo oscuro -> reborde BLANCO estilo MGS3
            selected_border: Color32::WHITE,
            selected_border_inner: Color32::from_rgba_unmultiplied(255, 255, 255, 175),
            selected_text: Color32::from_rgb(22, 26, 32),
            selected_subtext: Color32::from_rgb(72, 80, 92),
            text_primary: Color32::from_rgba_unmultiplied(234, 238, 244, 200),
            text_muted: Color32::from_rgb(150, 160, 174),
            border_dim: Color32::from_rgb(54, 64, 76),
            accent: Color32::from_rgb(176, 128, 245),
            accent_deep: Color32::from_rgb(124, 72, 196),
            alert: Color32::from_rgb(217, 107, 67),
        }
    }

    fn light() -> Self {
        Self {
            bg_main: Color32::from_rgb(228, 232, 238),
            bg_panel: Color32::from_rgb(218, 223, 231),
            bg_card_idle: Color32::from_rgb(208, 214, 224),
            bg_card_hover: Color32::from_rgb(215, 221, 230),
            bg_chart_box: Color32::from_rgb(238, 241, 246),
            bg_top_bar: Color32::from_rgb(192, 200, 212),
            top_bar_text: Color32::from_rgb(20, 24, 30),
            top_bar_muted: Color32::from_rgb(68, 76, 88),
            // En fondo claro -> reborde NEGRO estilo MGS3
            selected_border: Color32::from_rgb(15, 17, 20),
            selected_border_inner: Color32::from_rgba_unmultiplied(15, 17, 20, 155),
            selected_text: Color32::from_rgb(18, 21, 26),
            selected_subtext: Color32::from_rgb(64, 72, 84),
            text_primary: Color32::from_rgb(22, 26, 32),
            text_muted: Color32::from_rgb(84, 94, 108),
            border_dim: Color32::from_rgb(166, 175, 188),
            accent: Color32::from_rgb(126, 70, 206),
            accent_deep: Color32::from_rgb(92, 44, 162),
            alert: Color32::from_rgb(204, 86, 46),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Mp3,
    M4a,
    Mp4,
}

impl Format {
    fn label(self) -> &'static str {
        match self {
            Format::Mp3 => "MP3",
            Format::M4a => "M4A",
            Format::Mp4 => "MP4",
        }
    }

    fn ext(self) -> &'static str {
        match self {
            Format::Mp3 => "mp3",
            Format::M4a => "m4a",
            Format::Mp4 => "mp4",
        }
    }

    // MP4 y M4A contienen AAC; MP3 usa LAME
    fn is_aac(self) -> bool {
        matches!(self, Format::M4a | Format::Mp4)
    }

    fn codec_name(self) -> &'static str {
        if self == Format::Mp3 { "MP3 (LAME)" } else { "AAC" }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Conversion {
    from: Format,
    to: Format,
}

impl Conversion {
    const ALL: [Conversion; 4] = [
        Conversion { from: Format::Mp4, to: Format::Mp3 },
        Conversion { from: Format::Mp4, to: Format::M4a },
        Conversion { from: Format::Mp3, to: Format::M4a },
        Conversion { from: Format::M4a, to: Format::Mp3 },
    ];

    fn title(self) -> String {
        format!("{} -> {}", self.from.label(), self.to.label())
    }

    fn category(self) -> &'static str {
        if self.from == Format::Mp4 {
            "VÍDEO -> AUDIO"
        } else {
            "AUDIO -> AUDIO"
        }
    }

    fn description(self) -> &'static str {
        match self.from {
            Format::Mp4 => "Extrae la pista de audio del vídeo",
            _ => "Recodifica el audio al nuevo formato",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Quality {
    Max,
    High,
    Medium,
    Low,
}

impl Quality {
    const ALL: [Quality; 4] = [Quality::Max, Quality::High, Quality::Medium, Quality::Low];

    fn label(self) -> &'static str {
        match self {
            Quality::Max => "Máxima",
            Quality::High => "Alta",
            Quality::Medium => "Media",
            Quality::Low => "Baja",
        }
    }

    fn kbps(self, to: Format) -> u32 {
        let mp3 = to == Format::Mp3;
        match self {
            Quality::Max => if mp3 { 320 } else { 256 },
            Quality::High => if mp3 { 256 } else { 192 },
            Quality::Medium => if mp3 { 192 } else { 128 },
            Quality::Low => if mp3 { 128 } else { 96 },
        }
    }
}

enum BgMessage {
    FilePicked(PathBuf),
    Done(Result<PathBuf, String>),
}

fn format_of(path: &Path) -> Option<Format> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "mp3" => Some(Format::Mp3),
        "m4a" => Some(Format::M4a),
        "mp4" => Some(Format::Mp4),
        _ => None,
    }
}

// Ruta de salida en la misma carpeta, sin sobrescribir archivos existentes
fn output_path(input: &Path, to: Format) -> PathBuf {
    let dir = input.parent().unwrap_or(Path::new("."));
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "salida".to_string());
    let mut n = 0;
    loop {
        let name = if n == 0 {
            format!("{}.{}", stem, to.ext())
        } else {
            format!("{} ({}).{}", stem, n, to.ext())
        };
        let p = dir.join(name);
        if !p.exists() {
            return p;
        }
        n += 1;
    }
}

// Comando ffmpeg (usa el incluido junto al ejecutable o busca en el PATH). En Windows evita que aparezca una consola.
fn ffmpeg_program() -> PathBuf {
    #[cfg(target_os = "windows")]
    let name = "ffmpeg.exe";
    #[cfg(not(target_os = "windows"))]
    let name = "ffmpeg";

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundled = dir.join(name);
            if bundled.is_file() {
                return bundled;
            }
            if let Some(resources) = dir.parent().map(|p| p.join("Resources").join(name)) {
                if resources.is_file() {
                    return resources;
                }
            }
        }
    }
    PathBuf::from(name)
}

fn ffmpeg_cmd() -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(ffmpeg_program());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn ffmpeg_available() -> bool {
    ffmpeg_cmd()
        .arg("-version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn run_ffmpeg(input: &Path, output: &Path, codec_args: &[String]) -> Result<(), String> {
    let out = ffmpeg_cmd()
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-n", "-i"])
        .arg(input)
        // Solo la primera pista de audio (evita carátulas incrustadas como vídeo)
        .args(["-map", "0:a:0", "-vn", "-map_metadata", "0"])
        .args(codec_args)
        .arg(output)
        .output()
        .map_err(|e| format!("No se pudo ejecutar ffmpeg: {}", e))?;

    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() {
            "ffmpeg terminó con un error desconocido".to_string()
        } else {
            err
        })
    }
}

// ¿ffmpeg incluye el encoder AAC de máxima calidad (libfdk_aac)? Se comprueba una vez al iniciar.
fn has_fdk_aac() -> bool {
    ffmpeg_cmd()
        .args(["-hide_banner", "-encoders"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("libfdk_aac"))
        .unwrap_or(false)
}

// Conversiones que se pueden hacer copiando el audio sin recodificar (solo en "Máxima")
fn can_copy(conv: Conversion) -> bool {
    matches!(
        (conv.from, conv.to),
        (Format::Mp4, Format::M4a)
    )
}

// Faststart en contenedores AAC para que se puedan reproducir mientras se descargan
fn container_args(to: Format) -> Vec<String> {
    if to.is_aac() {
        vec!["-movflags".to_string(), "+faststart".to_string()]
    } else {
        Vec::new()
    }
}

fn encode_args(to: Format, quality: Quality, _has_fdk: bool) -> Vec<String> {
    let s = |v: &str| v.to_string();
    let mut args = match (to, quality) {
        (Format::Mp3, Quality::Max) => vec![s("-c:a"), s("libmp3lame"), s("-q:a"), s("0")],
        (Format::Mp3, _) => vec![
            s("-c:a"),
            s("libmp3lame"),
            s("-b:a"),
            format!("{}k", quality.kbps(to)),
        ],
        (Format::M4a | Format::Mp4, Quality::Max) => vec![s("-c:a"), s("alac")],
        _ => vec![
            s("-c:a"),
            s("aac"),
            s("-b:a"),
            format!("{}k", quality.kbps(to)),
        ],
    };
    args.extend(container_args(to));
    args
}

fn execute_conversion(
    input: &Path,
    output: &Path,
    conv: Conversion,
    quality: Quality,
    has_fdk: bool,
) -> Result<(), String> {
    if quality == Quality::Max && can_copy(conv) {
        let mut args = vec!["-c:a".to_string(), "copy".to_string()];
        args.extend(container_args(conv.to));
        if run_ffmpeg(input, output, &args).is_ok() {
            return Ok(());
        }
        // El códec original no cabe en el contenedor destino: se recodifica
        let _ = std::fs::remove_file(output);
    }

    run_ffmpeg(input, output, &encode_args(conv.to, quality, has_fdk))
}

// Descripción de lo que se va a hacer con el perfil elegido
fn quality_info(conv: Conversion, quality: Quality, _has_fdk: bool) -> String {
    if quality == Quality::Max {
        if can_copy(conv) {
            return "Copia directa, sin pérdida".to_string();
        }
        return match conv.to {
            Format::Mp3 => "VBR máxima calidad · LAME (MP3 con pérdida)".to_string(),
            _ => "ALAC · sin pérdida".to_string(),
        };
    }
    format!("{} kbps · {}", quality.kbps(conv.to), conv.to.codec_name())
}

// Diálogo nativo de apertura (GTK en Linux, Explorador en Windows, Finder en macOS)
fn pick_media_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Elige un archivo")
        .add_filter("Audio y vídeo", &["mp3", "m4a", "mp4", "MP3", "M4A", "MP4"])
        .pick_file()
}

struct MusicJaviApp {
    conv_idx: usize,
    quality: Quality,
    input_file: Option<PathBuf>,
    dark_mode: bool,
    ffmpeg_ok: bool,
    has_fdk: bool,
    is_converting: bool,
    status_banner: Option<(bool, String)>,
    rx: mpsc::Receiver<BgMessage>,
    tx: mpsc::Sender<BgMessage>,
}

impl MusicJaviApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            conv_idx: 0,
            quality: Quality::Max,
            input_file: None,
            dark_mode: true,
            ffmpeg_ok: ffmpeg_available(),
            has_fdk: has_fdk_aac(),
            is_converting: false,
            status_banner: None,
            rx,
            tx,
        };
        if !app.ffmpeg_ok {
            app.status_banner = Some((
                false,
                "No se encontró ffmpeg. Instálalo y asegúrate de que está en el PATH.".to_string(),
            ));
        }
        app.apply_egui_visuals(&cc.egui_ctx);
        app
    }

    fn theme(&self) -> Theme {
        if self.dark_mode {
            Theme::dark()
        } else {
            Theme::light()
        }
    }

    fn apply_egui_visuals(&self, ctx: &egui::Context) {
        let t = self.theme();
        let mut visuals = if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = t.bg_main;
        visuals.window_fill = t.bg_panel;
        visuals.override_text_color = Some(t.text_primary);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, t.border_dim);
        visuals.selection.bg_fill = t.accent;
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(16, 20, 26));
        ctx.set_visuals(visuals);
    }

    fn current(&self) -> Conversion {
        Conversion::ALL[self.conv_idx]
    }

    // ¿El archivo cargado es del tipo que espera la conversión seleccionada?
    fn input_matches(&self) -> bool {
        self.input_file
            .as_deref()
            .and_then(format_of)
            .is_some_and(|f| f == self.current().from)
    }

    fn select_conversion(&mut self, idx: usize) {
        self.conv_idx = idx;
        self.status_banner = None;
        if let Some(path) = &self.input_file {
            if !self.input_matches() {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.status_banner = Some((
                    false,
                    format!(
                        "«{}» no coincide con esta conversión. Elige un archivo .{}.",
                        name,
                        self.current().from.ext()
                    ),
                ));
            }
        }
    }

    // Carga un archivo y, si hace falta, cambia a una conversión que empiece por su formato
    fn set_input(&mut self, path: PathBuf) {
        let Some(fmt) = format_of(&path) else {
            self.status_banner = Some((
                false,
                "Formato no compatible. Usa un archivo MP3, M4A o MP4.".to_string(),
            ));
            return;
        };

        let cur = self.current();
        if cur.from != fmt {
            self.conv_idx = Conversion::ALL
                .iter()
                .position(|c| c.from == fmt && c.to == cur.to)
                .or_else(|| Conversion::ALL.iter().position(|c| c.from == fmt))
                .unwrap_or(self.conv_idx);
        }

        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.input_file = Some(path);
        self.status_banner = Some((true, format!("Archivo cargado: {}", name)));
    }

    fn open_file_dialog(&self, ctx: &egui::Context) {
        let tx = self.tx.clone();
        let ctx_clone = ctx.clone();
        thread::spawn(move || {
            if let Some(path) = pick_media_file() {
                let _ = tx.send(BgMessage::FilePicked(path));
                ctx_clone.request_repaint();
            }
        });
    }

    fn start_conversion(&mut self, ctx: &egui::Context) {
        if self.is_converting {
            return;
        }
        if !self.ffmpeg_ok {
            self.status_banner = Some((false, "ffmpeg no está disponible.".to_string()));
            return;
        }
        let conv = self.current();
        let Some(input) = self.input_file.clone() else {
            self.status_banner = Some((false, "Primero elige un archivo de origen.".to_string()));
            return;
        };
        if !self.input_matches() {
            self.status_banner = Some((
                false,
                format!("El archivo debe ser .{} para esta conversión.", conv.from.ext()),
            ));
            return;
        }

        let output = output_path(&input, conv.to);
        let quality = self.quality;
        let has_fdk = self.has_fdk;
        self.is_converting = true;
        self.status_banner = Some((true, "Convirtiendo...".to_string()));

        let tx = self.tx.clone();
        let ctx_clone = ctx.clone();
        thread::spawn(move || {
            let result =
                execute_conversion(&input, &output, conv, quality, has_fdk).map(|_| output);
            let _ = tx.send(BgMessage::Done(result));
            ctx_clone.request_repaint();
        });
    }

    fn poll_background(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                BgMessage::FilePicked(path) => self.set_input(path),
                BgMessage::Done(Ok(path)) => {
                    self.is_converting = false;
                    let dir = path
                        .parent()
                        .map(|d| d.display().to_string())
                        .unwrap_or_default();
                    self.status_banner =
                        Some((true, format!("Descargado correctamente en {}", dir)));
                }
                BgMessage::Done(Err(e)) => {
                    self.is_converting = false;
                    self.status_banner = Some((false, format!("Error al convertir: {}", e)));
                }
            }
        }
    }

    // --- MINIATURA DE LA CONVERSIÓN EN LA COLUMNA IZQUIERDA ---
    fn draw_format_thumb(painter: &egui::Painter, rect: Rect, conv: Conversion) {
        painter.rect_filled(rect, Rounding::same(2.0), MINI_THUMB_BG);
        painter.rect_stroke(
            rect,
            Rounding::same(2.0),
            Stroke::new(1.0_f32, Color32::from_rgb(54, 64, 76)),
        );

        // Origen a la izquierda, destino a la derecha, flecha de izquierda a derecha
        let w = rect.width();
        let cy = rect.center().y;
        let x_from = rect.left() + w * 0.2;
        let x_to = rect.left() + w * 0.8;
        painter.text(
            Pos2::new(x_from, cy),
            Align2::CENTER_CENTER,
            conv.from.label(),
            FontId::monospace(11.0),
            Color32::from_rgb(200, 206, 214),
        );

        // Flecha horizontal dibujada a mano (las fuentes por defecto no incluyen el glifo "→")
        // Flecha corta, centrada entre las dos etiquetas
        let half = w * 0.1;
        let start = rect.center().x - half;
        let end = rect.center().x + half;
        let arrow = Stroke::new(1.0_f32, Color32::from_rgb(120, 130, 144));
        painter.line_segment([Pos2::new(start, cy), Pos2::new(end, cy)], arrow);
        painter.line_segment([Pos2::new(end - 3.0, cy - 2.5), Pos2::new(end, cy)], arrow);
        painter.line_segment([Pos2::new(end - 3.0, cy + 2.5), Pos2::new(end, cy)], arrow);

        painter.text(
            Pos2::new(x_to, cy),
            Align2::CENTER_CENTER,
            conv.to.label(),
            FontId::monospace(11.0),
            MINI_PURPLE,
        );
    }
}

impl eframe::App for MusicJaviApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_background();

        // Atajos de teclado. No hay campos de texto, así que no hay conflicto con la escritura.
        let mut theme_changed = false;
        let mut open_requested = false;
        let mut convert_requested = false;
        let mut nav: i32 = 0;
        let mut quality_pick: Option<Quality> = None;
        let mut dropped: Option<PathBuf> = None;
        ctx.input(|i| {
            if i.key_pressed(egui::Key::ArrowDown) {
                nav = 1;
            }
            if i.key_pressed(egui::Key::ArrowUp) {
                nav = -1;
            }
            if i.key_pressed(egui::Key::T) {
                theme_changed = true;
            }
            if i.key_pressed(egui::Key::O) {
                open_requested = true;
            }
            if i.key_pressed(egui::Key::Enter) {
                convert_requested = true;
            }
            if i.key_pressed(egui::Key::Num1) {
                quality_pick = Some(Quality::Max);
            }
            if i.key_pressed(egui::Key::Num2) {
                quality_pick = Some(Quality::High);
            }
            if i.key_pressed(egui::Key::Num3) {
                quality_pick = Some(Quality::Medium);
            }
            if i.key_pressed(egui::Key::Num4) {
                quality_pick = Some(Quality::Low);
            }
            dropped = i.raw.dropped_files.iter().find_map(|f| f.path.clone());
        });

        if nav != 0 && !self.is_converting {
            let len = Conversion::ALL.len();
            let next = (self.conv_idx as i32 + nav).rem_euclid(len as i32) as usize;
            self.select_conversion(next);
        }
        if theme_changed {
            self.dark_mode = !self.dark_mode;
            self.apply_egui_visuals(ctx);
        }
        if let Some(q) = quality_pick {
            self.quality = q;
        }
        if open_requested && !self.is_converting {
            self.open_file_dialog(ctx);
        }
        if let Some(path) = dropped {
            if !self.is_converting {
                self.set_input(path);
            }
        }
        if convert_requested {
            self.start_conversion(ctx);
        }

        let t = self.theme();
        let conv = self.current();

        // --- 1. BARRA SUPERIOR ---
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::none()
                    .fill(t.bg_top_bar)
                    .inner_margin(egui::Margin::symmetric(22.0, 12.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter().circle_filled(
                        dot_rect.center(),
                        4.5,
                        if self.ffmpeg_ok { t.accent_deep } else { t.alert },
                    );
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("musicJavi")
                            .font(FontId::proportional(18.0))
                            .strong()
                            .color(t.top_bar_text),
                    );
                    if ctx.screen_rect().width() >= 820.0 {
                        ui.add_space(8.0);
                        let subtitle = if self.ffmpeg_ok {
                            "· Conversor MP3 / M4A / MP4"
                        } else {
                            "· ffmpeg no encontrado"
                        };
                        ui.label(
                            egui::RichText::new(subtitle)
                                .font(FontId::proportional(12.5))
                                .color(t.top_bar_muted),
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Botón Modo Claro / Oscuro
                        let theme_label = if self.dark_mode {
                            "☀ Modo Claro"
                        } else {
                            "🌙 Modo Oscuro"
                        };
                        let theme_btn = egui::Button::new(
                            egui::RichText::new(theme_label)
                                .font(FontId::proportional(12.0))
                                .strong()
                                .color(if self.dark_mode {
                                    Color32::from_rgb(22, 26, 32)
                                } else {
                                    Color32::WHITE
                                }),
                        )
                        .fill(if self.dark_mode {
                            CARD_SELECTED_BG
                        } else {
                            Color32::from_rgb(24, 30, 38)
                        })
                        .stroke(Stroke::new(1.0_f32, t.top_bar_muted))
                        .rounding(Rounding::same(3.0));

                        if ui.add(theme_btn).clicked() {
                            self.dark_mode = !self.dark_mode;
                            self.apply_egui_visuals(ctx);
                        }

                        ui.add_space(8.0);

                        // Botón Abrir archivo
                        let open_btn = egui::Button::new(
                            egui::RichText::new("+ Abrir archivo")
                                .font(FontId::proportional(12.0))
                                .strong()
                                .color(t.top_bar_text),
                        )
                        .fill(CARD_SELECTED_BG)
                        .stroke(Stroke::new(1.0_f32, t.top_bar_muted))
                        .rounding(Rounding::same(3.0));

                        if ui.add_enabled(!self.is_converting, open_btn).clicked() {
                            self.open_file_dialog(ctx);
                        }
                    });
                });
            });

        // --- 2. BARRA INFERIOR (ATAJOS) ---
        egui::TopBottomPanel::bottom("bottom_bar")
            .frame(
                egui::Frame::none()
                    .fill(t.bg_main)
                    .inner_margin(egui::Margin::symmetric(22.0, 10.0)),
            )
            .show(ctx, |ui| {
                let r = ui.max_rect();
                ui.painter().line_segment(
                    [
                        Pos2::new(r.left() - 22.0, r.top() - 10.0),
                        Pos2::new(r.right() + 22.0, r.top() - 10.0),
                    ],
                    Stroke::new(1.0_f32, t.border_dim),
                );

                ui.horizontal(|ui| {
                    let hints = [
                        ("[Arriba/Abajo]", "Elegir conversión"),
                        ("[O]", "Abrir archivo"),
                        ("[1-4]", "Calidad"),
                        ("[Enter]", "Convertir"),
                        ("[T]", "Modo claro / oscuro"),
                    ];
                    for (i, (key, text)) in hints.iter().enumerate() {
                        if i > 0 {
                            ui.add_space(16.0);
                        }
                        ui.label(
                            egui::RichText::new(*key)
                                .font(FontId::monospace(11.5))
                                .strong()
                                .color(t.accent_deep),
                        );
                        ui.label(
                            egui::RichText::new(*text)
                                .font(FontId::proportional(12.0))
                                .color(t.text_muted),
                        );
                    }
                });
            });

        // --- 3. COLUMNA IZQUIERDA (CONVERSIONES) ---
        let side_w = (ctx.screen_rect().width() * 0.42).clamp(300.0, 405.0);
        egui::SidePanel::left("left_conversions")
            .exact_width(side_w)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(t.bg_main)
                    .inner_margin(egui::Margin::same(18.0)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("CONVERSIONES")
                        .font(FontId::proportional(11.5))
                        .strong()
                        .color(t.text_muted),
                );
                ui.add_space(10.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for idx in 0..Conversion::ALL.len() {
                            let c = Conversion::ALL[idx];
                            let is_sel = self.conv_idx == idx;
                            let card_size = Vec2::new(ui.available_width(), 86.0);
                            let (rect, resp) = ui.allocate_exact_size(card_size, Sense::click());

                            if resp.clicked() {
                                self.select_conversion(idx);
                            }

                            let bg = if is_sel {
                                CARD_SELECTED_BG
                            } else if resp.hovered() {
                                t.bg_card_hover
                            } else {
                                t.bg_card_idle
                            };
                            let title_col = if is_sel { t.selected_text } else { t.text_primary };
                            let sub_col = if is_sel { t.selected_subtext } else { t.text_muted };

                            let p = ui.painter();
                            p.rect_filled(rect, Rounding::same(2.0), bg);

                            if is_sel {
                                // Reborde doble estilo MGS3: negro en modo claro, blanco en modo oscuro
                                p.rect_stroke(
                                    rect,
                                    Rounding::same(1.5),
                                    Stroke::new(2.2_f32, t.selected_border),
                                );
                                p.rect_stroke(
                                    rect.shrink(3.5),
                                    Rounding::same(0.5),
                                    Stroke::new(1.0_f32, t.selected_border_inner),
                                );
                            } else {
                                p.rect_stroke(
                                    rect,
                                    Rounding::same(2.0),
                                    Stroke::new(1.0_f32, t.border_dim),
                                );
                            }

                            let compact = rect.width() < 330.0;
                            let (thumb_pad, thumb_size) = if compact {
                                (10.0, Vec2::new(56.0, 42.0))
                            } else {
                                (14.0, Vec2::new(78.0, 58.0))
                            };
                            let thumb_rect = Rect::from_min_size(
                                Pos2::new(rect.left() + thumb_pad, rect.top() + thumb_pad),
                                thumb_size,
                            );
                            Self::draw_format_thumb(p, thumb_rect, c);

                            // Número de la conversión
                            let badge_rect = Rect::from_min_size(
                                Pos2::new(thumb_rect.left() + 4.0, thumb_rect.top() + 4.0),
                                Vec2::new(24.0, 15.0),
                            );
                            p.rect_filled(badge_rect, Rounding::same(1.5), MINI_PURPLE);
                            p.text(
                                badge_rect.center(),
                                Align2::CENTER_CENTER,
                                format!("{:02}", idx + 1),
                                FontId::monospace(10.0),
                                Color32::from_rgb(16, 20, 26),
                            );

                            let text_x = thumb_rect.right() + 14.0;
                            p.text(
                                Pos2::new(text_x, rect.top() + 20.0),
                                Align2::LEFT_CENTER,
                                c.category(),
                                FontId::monospace(10.5),
                                if is_sel { t.accent_deep } else { t.accent },
                            );
                            p.text(
                                Pos2::new(text_x, rect.top() + 42.0),
                                Align2::LEFT_CENTER,
                                c.title(),
                                FontId::proportional(if compact { 13.5 } else { 15.5 }),
                                title_col,
                            );
                            if !compact {
                                p.text(
                                    Pos2::new(text_x, rect.top() + 64.0),
                                    Align2::LEFT_CENTER,
                                    c.description(),
                                    FontId::proportional(11.5),
                                    sub_col,
                                );
                            }

                            ui.add_space(10.0);
                        }
                    });
            });

        // --- 4. PANEL CENTRAL (ARCHIVO, CALIDAD, CONVERTIR) ---
        let can_convert = !self.is_converting && self.ffmpeg_ok && self.input_matches();
        let input_info = self.input_file.as_ref().map(|p| {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let dir = p
                .parent()
                .map(|d| d.display().to_string())
                .unwrap_or_default();
            (name, dir)
        });
        let preview_name = input_info.as_ref().map(|(name, _)| {
            let stem = Path::new(name)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            format!("{}.{}", stem, conv.to.ext())
        });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(t.bg_main)
                    .inner_margin(egui::Margin {
                        left: 4.0,
                        right: 18.0,
                        top: 18.0,
                        bottom: 18.0,
                    }),
            )
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(t.bg_panel)
                    .stroke(Stroke::new(1.0_f32, t.border_dim))
                    .inner_margin(egui::Margin::same(22.0))
                    .rounding(Rounding::same(3.0))
                    .show(ui, |ui| {
                        ui.set_min_height(ui.available_height());

                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(conv.title())
                                        .font(FontId::proportional(24.0))
                                        .strong()
                                        .color(t.text_primary),
                                );
                                ui.add_space(6.0);

                                ui.horizontal_wrapped(|ui| {
                                    let (pill_text, pill_bg) = if self.is_converting {
                                        ("CONVIRTIENDO", t.accent)
                                    } else if !self.ffmpeg_ok {
                                        ("FFMPEG NO DISPONIBLE", t.alert)
                                    } else if self.input_file.is_none() {
                                        ("SIN ARCHIVO", t.accent)
                                    } else if self.input_matches() {
                                        ("LISTO", t.accent)
                                    } else {
                                        ("FORMATO NO VÁLIDO", t.alert)
                                    };
                                    egui::Frame::none()
                                        .fill(pill_bg)
                                        .inner_margin(egui::Margin::symmetric(10.0, 3.0))
                                        .rounding(Rounding::same(2.0))
                                        .show(ui, |ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{}   {:02}",
                                                    pill_text,
                                                    self.conv_idx + 1
                                                ))
                                                .font(FontId::monospace(11.0))
                                                .strong()
                                                .color(Color32::from_rgb(16, 20, 26)),
                                            );
                                        });
                                });
                                ui.add_space(8.0);

                                ui.label(
                                    egui::RichText::new(conv.description())
                                        .font(FontId::proportional(12.5))
                                        .color(t.text_muted),
                                );
                                ui.add_space(14.0);

                                // Caja: archivo de origen
                                egui::Frame::none()
                                    .fill(t.bg_chart_box)
                                    .stroke(Stroke::new(1.0_f32, t.border_dim))
                                    .inner_margin(egui::Margin::same(14.0))
                                    .rounding(Rounding::same(3.0))
                                    .show(ui, |ui| {
                                        // Mismo ancho que la caja de calidad
                                        ui.set_min_width(ui.available_width());
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "ARCHIVO DE ORIGEN (.{})",
                                                conv.from.ext()
                                            ))
                                            .font(FontId::proportional(11.5))
                                            .strong()
                                            .color(t.text_muted),
                                        );
                                        ui.add_space(8.0);

                                        ui.horizontal(|ui| {
                                            let pick_btn = egui::Button::new(
                                                egui::RichText::new("Elegir archivo...")
                                                    .font(FontId::proportional(13.0))
                                                    .strong()
                                                    .color(Color32::from_rgb(16, 20, 26)),
                                            )
                                            .fill(t.accent)
                                            .min_size(Vec2::new(150.0, 30.0))
                                            .rounding(Rounding::same(3.0));
                                            if ui.add_enabled(!self.is_converting, pick_btn).clicked() {
                                                self.open_file_dialog(ctx);
                                            }

                                            if self.input_file.is_some() && !self.is_converting {
                                                ui.add_space(6.0);
                                                let clear_btn = egui::Button::new(
                                                    egui::RichText::new("Quitar")
                                                        .font(FontId::proportional(12.0))
                                                        .color(t.text_muted),
                                                )
                                                .fill(t.bg_panel)
                                                .stroke(Stroke::new(1.0_f32, t.border_dim))
                                                .min_size(Vec2::new(80.0, 30.0))
                                                .rounding(Rounding::same(3.0));
                                                if ui.add(clear_btn).clicked() {
                                                    self.input_file = None;
                                                    self.status_banner = None;
                                                }
                                            }
                                        });
                                        ui.add_space(8.0);

                                        match &input_info {
                                            Some((name, dir)) => {
                                                ui.label(
                                                    egui::RichText::new(name)
                                                        .font(FontId::proportional(14.0))
                                                        .strong()
                                                        .color(t.text_primary),
                                                );
                                                ui.label(
                                                    egui::RichText::new(dir)
                                                        .font(FontId::monospace(11.0))
                                                        .color(t.text_muted),
                                                );
                                            }
                                            None => {
                                                ui.label(
                                                    egui::RichText::new(
                                                        "Arrastra un archivo .mp3, .m4a o .mp4 a esta ventana, o pulsa «Elegir archivo».",
                                                    )
                                                    .font(FontId::proportional(12.5))
                                                    .color(t.text_muted),
                                                );
                                            }
                                        }
                                    });

                                ui.add_space(12.0);

                                // Caja: calidad
                                egui::Frame::none()
                                    .fill(t.bg_chart_box)
                                    .stroke(Stroke::new(1.0_f32, t.border_dim))
                                    .inner_margin(egui::Margin::same(14.0))
                                    .rounding(Rounding::same(3.0))
                                    .show(ui, |ui| {
                                        // Mismo ancho que la caja de archivo de origen
                                        ui.set_min_width(ui.available_width());
                                        ui.label(
                                            egui::RichText::new("CALIDAD DE SALIDA")
                                                .font(FontId::proportional(11.5))
                                                .strong()
                                                .color(t.text_muted),
                                        );
                                        ui.add_space(8.0);

                                        ui.horizontal_wrapped(|ui| {
                                            for q in Quality::ALL {
                                                ui.selectable_value(&mut self.quality, q, q.label());
                                            }
                                        });
                                        ui.add_space(6.0);

                                        let info = quality_info(conv, self.quality, self.has_fdk);
                                        ui.label(
                                            egui::RichText::new(info)
                                                .font(FontId::proportional(12.0))
                                                .color(t.text_muted),
                                        );
                                    });

                                ui.add_space(14.0);

                                // Botón convertir
                                ui.horizontal_wrapped(|ui| {
                                    let convert_btn = egui::Button::new(
                                        egui::RichText::new(if self.is_converting {
                                            "Convirtiendo..."
                                        } else {
                                            "Convertir"
                                        })
                                        .font(FontId::proportional(13.0))
                                        .strong()
                                        .color(Color32::from_rgb(16, 20, 26)),
                                    )
                                    .fill(t.accent)
                                    .min_size(Vec2::new(180.0, 30.0))
                                    .rounding(Rounding::same(3.0));

                                    if ui.add_enabled(can_convert, convert_btn).clicked() {
                                        self.start_conversion(ctx);
                                    }

                                    if self.is_converting {
                                        ui.add_space(8.0);
                                        ui.add(egui::Spinner::new());
                                    }
                                });

                                if let Some(name) = &preview_name {
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Se guardará en la misma carpeta como: {}",
                                            name
                                        ))
                                        .font(FontId::proportional(12.0))
                                        .color(t.text_muted),
                                    );
                                }

                                if let Some((ok, msg)) = &self.status_banner {
                                    ui.add_space(8.0);
                                    ui.label(
                                        egui::RichText::new(msg)
                                            .font(FontId::proportional(12.5))
                                            .strong()
                                            .color(if *ok { t.accent_deep } else { t.alert }),
                                    );
                                }
                            });
                    });
            });

        if self.is_converting {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

// Logo de la app, incrustado en el binario. Se usa como icono de la ventana (barra de tareas en Windows y Linux/X11).
fn app_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../assets/icon/musicjavi.png"))
        .ok()?
        .into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1100.0, 690.0])
        .with_min_inner_size([900.0, 590.0])
        .with_title("musicJavi — Conversor de audio y vídeo")
        // Debe coincidir con el nombre del .desktop (Wayland lo usa para asociar la ventana con el lanzador)
        .with_app_id("musicjavi");
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        // Sin vsync para evitar bloqueos en compositores Wayland al cambiar de escritorio virtual
        vsync: false,
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "musicJavi",
        options,
        Box::new(|cc| Ok(Box::new(MusicJaviApp::new(cc)))),
    )
}

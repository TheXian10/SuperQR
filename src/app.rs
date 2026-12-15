//! La ventana del programa.
//!
//! Distribución en pantallas anchas (escritorio):
//! ```text
//! ┌──────────────────────── barra superior ────────────────────────┐
//! │ menú │ panel de opciones │          vista previa del QR         │
//! │ (ico)│ (tarjetas)        │   información  ·  botones de guardar │
//! └──────┴───────────────────┴──────────────────────────────────────┘
//! ```
//! En pantallas estrechas (teléfonos) todo va en una sola columna que se desplaza:
//! vista previa arriba, después las pestañas y las opciones.
//!
//! Todo el texto visible pasa por `tr()` / `trf()` (módulo `i18n`) para poder mostrarse en
//! español, inglés, portugués o francés.

use crate::content::{Content, Kind, WifiSec};
use crate::i18n::{self, tr, trf, Lang};
use crate::camera;
use crate::picker;
use crate::platform::{self, FileKind};
use crate::qr::{self, QrError, QrResult};
use crate::render;
use crate::safety;
use crate::style::*;
use eframe::egui::{self, Color32, FontFamily, FontId, RichText, Stroke, Vec2};
use image::RgbaImage;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Ancho en píxeles con el que se dibuja la vista previa.
const PREVIEW_PX: u32 = 720;
/// Color principal de la interfaz (violeta azulado).
const ACCENT: Color32 = Color32::from_rgb(99, 91, 255);
/// Por debajo de este ancho (en puntos) se usa la distribución de una columna.
const COMPACT_WIDTH: f32 = 900.0;

// ───────────────────────────────────────────────────────────── tema claro / oscuro

/// Modo oscuro activo (se lee desde las funciones de dibujo sin pasar el estado).
static DARK: AtomicBool = AtomicBool::new(false);

/// Solo para pruebas: abrir la primera ventana de color que se dibuje.
static FORCE_COLOR_OPEN: AtomicBool = AtomicBool::new(false);
/// `--escribir`: pone el cursor en el primer campo de texto (para probar el teclado).
static FORCE_FOCUS: AtomicBool = AtomicBool::new(false);

/// Colores de la interfaz para el tema activo.
struct Pal {
    /// Fondo de los paneles laterales y la barra superior.
    panel: Color32,
    /// Fondo de la zona de la vista previa.
    canvas: Color32,
    /// Fondo de las tarjetas.
    card: Color32,
    /// Borde de las tarjetas.
    card_stroke: Color32,
    /// Fondo de los botones "pastilla" y de las fichas sin elegir.
    field: Color32,
    /// Fondo al pasar el ratón.
    hover: Color32,
    /// Fondo de lo elegido.
    sel_fill: Color32,
    /// Texto principal y títulos.
    text: Color32,
    /// Texto secundario.
    hint: Color32,
    /// Color de los iconos sin elegir.
    icon: Color32,
    warn: Color32,
    good: Color32,
    bad: Color32,
    /// Cuadros del tablero que se ve detrás de un QR transparente.
    checker: Color32,
    shadow: Color32,
}

fn pal() -> Pal {
    if DARK.load(Ordering::Relaxed) {
        Pal {
            panel: Color32::from_rgb(24, 25, 33),
            canvas: Color32::from_rgb(16, 17, 23),
            card: Color32::from_rgb(32, 34, 45),
            card_stroke: Color32::from_rgb(48, 51, 66),
            field: Color32::from_rgb(42, 44, 58),
            hover: Color32::from_rgb(54, 57, 75),
            sel_fill: Color32::from_rgb(48, 46, 96),
            text: Color32::from_rgb(232, 233, 245),
            hint: Color32::from_rgb(146, 149, 172),
            icon: Color32::from_rgb(190, 193, 215),
            warn: Color32::from_rgb(245, 185, 80),
            good: Color32::from_rgb(92, 214, 140),
            bad: Color32::from_rgb(255, 125, 105),
            checker: Color32::from_rgb(218, 218, 226),
            shadow: Color32::from_black_alpha(110),
        }
    } else {
        Pal {
            panel: Color32::WHITE,
            canvas: Color32::from_rgb(243, 244, 249),
            card: Color32::WHITE,
            card_stroke: Color32::from_rgb(230, 231, 240),
            field: Color32::from_rgb(244, 245, 250),
            hover: Color32::from_rgb(234, 235, 247),
            sel_fill: Color32::from_rgb(238, 237, 255),
            text: Color32::from_rgb(28, 30, 48),
            hint: Color32::from_rgb(112, 116, 138),
            icon: Color32::from_rgb(70, 74, 98),
            warn: Color32::from_rgb(185, 110, 0),
            good: Color32::from_rgb(22, 140, 76),
            bad: Color32::from_rgb(205, 64, 44),
            checker: Color32::from_rgb(236, 237, 242),
            shadow: Color32::from_black_alpha(22),
        }
    }
}

/// Aplica el tema (colores, esquinas, espacios) a toda la interfaz.
fn apply_theme(ctx: &egui::Context, dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
    let p = pal();
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0f32, Color32::WHITE);
    v.hyperlink_color = if dark { Color32::from_rgb(160, 155, 255) } else { ACCENT };
    v.panel_fill = p.panel;
    v.window_fill = p.card;
    v.window_stroke = Stroke::new(1.0f32, p.card_stroke);
    v.extreme_bg_color = p.field;
    v.faint_bg_color = p.field;
    v.override_text_color = Some(p.text);
    let radius = egui::CornerRadius::same(8);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = radius;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0f32, p.card_stroke);
    v.widgets.inactive.weak_bg_fill = p.field;
    v.widgets.inactive.bg_fill = p.field;
    // Borde fino en botones y campos de texto: se ven definidos sin pesar.
    v.widgets.inactive.bg_stroke = Stroke::new(1.0f32, p.card_stroke);
    v.widgets.hovered.weak_bg_fill = p.hover;
    v.widgets.hovered.bg_fill = p.hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0f32, ACCENT.gamma_multiply(0.55));
    v.widgets.active.weak_bg_fill = p.sel_fill;
    v.widgets.active.bg_stroke = Stroke::new(1.0f32, ACCENT);
    v.widgets.open.weak_bg_fill = p.sel_fill;
    v.widgets.open.bg_stroke = Stroke::new(1.0f32, ACCENT);
    // Campo de texto con el foco: borde del color de acento.
    v.selection.stroke = Stroke::new(1.5f32, ACCENT);
    v.text_cursor.stroke = Stroke::new(2.0f32, ACCENT);
    v.window_corner_radius = egui::CornerRadius::same(14);
    v.menu_corner_radius = egui::CornerRadius::same(10);
    v.window_shadow = egui::Shadow { offset: [0, 10], blur: 30, spread: 0, color: p.shadow };
    v.popup_shadow = egui::Shadow { offset: [0, 6], blur: 18, spread: 0, color: p.shadow };
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.striped = false;
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.animation_time = 0.12;
        s.interaction.tooltip_delay = 0.35;
        // Barras de desplazamiento finas que flotan sobre el contenido.
        s.spacing.scroll = egui::style::ScrollStyle::floating();
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.button_padding = Vec2::new(12.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.slider_width = 180.0;
        s.spacing.slider_rail_height = 6.0;
        s.spacing.combo_width = 200.0;
        s.spacing.menu_margin = egui::Margin::same(8);
        s.text_styles.insert(egui::TextStyle::Body, FontId::proportional(14.5));
        s.text_styles.insert(egui::TextStyle::Button, FontId::proportional(14.5));
        s.text_styles.insert(egui::TextStyle::Small, FontId::proportional(12.0));
        s.text_styles.insert(egui::TextStyle::Heading, FontId::new(20.0, bold()));
    });
}

/// Familia de letra gruesa (se registra en `install_fonts`).
fn bold() -> FontFamily {
    FontFamily::Name("negrita".into())
}

/// Carga la letra del sistema para la interfaz (más legible que la de serie) y una variante
/// gruesa para los títulos. Los iconos siguen saliendo de las fuentes de egui.
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // Las letras de serie de egui quedan detrás como respaldo (símbolos e iconos).
    let defaults = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    fonts.font_data.insert("inter".into(), Arc::new(egui::FontData::from_static(platform::FONT_REGULAR)));
    fonts.font_data.insert("inter-semi".into(), Arc::new(egui::FontData::from_static(platform::FONT_SEMIBOLD)));
    if let Some(f) = fonts.families.get_mut(&FontFamily::Proportional) {
        f.insert(0, "inter".into());
    }
    let mut bold_list = defaults;
    bold_list.insert(0, "inter-semi".into());
    fonts.families.insert(bold(), bold_list);
    ctx.set_fonts(fonts);
}

// ───────────────────────────────────────────────────────────── ajustes guardados

/// Preferencias que se recuerdan entre usos (tema e idioma).
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Settings {
    modo_oscuro: bool,
    idioma: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self { modo_oscuro: false, idioma: Lang::from_locale(&platform::system_locale()).code().into() }
    }
}

fn settings_path() -> PathBuf {
    platform::data_dir().join("ajustes.json")
}

fn load_settings() -> Settings {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_settings(s: &Settings) {
    let p = settings_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(txt) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(p, txt);
    }
}

// ───────────────────────────────────────────────────────────── estado

/// Las secciones de opciones.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Gallery,
    Content,
    Shapes,
    Colors,
    Logo,
    Frame,
    /// Leer un código QR desde una foto o imagen.
    Scan,
    Rules,
    /// Exportar y datos del código (sección del teléfono; en el escritorio es el panel derecho).
    Export,
}

impl Tab {
    const ALL: [Tab; 8] = [Tab::Gallery, Tab::Content, Tab::Shapes, Tab::Colors, Tab::Logo, Tab::Frame, Tab::Scan, Tab::Rules];
    fn icon(self) -> &'static str {
        match self {
            Tab::Gallery => "✨",
            Tab::Content => "📝",
            Tab::Shapes => "◼",
            Tab::Colors => "🎨",
            Tab::Logo => "🖼",
            Tab::Frame => "🏷",
            Tab::Rules => "⚙",
            Tab::Scan => "📷",
            Tab::Export => "⬇",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Tab::Gallery => tr("Diseños"),
            Tab::Content => tr("Contenido"),
            Tab::Shapes => tr("Formas"),
            Tab::Colors => tr("Colores"),
            Tab::Logo => tr("Logo"),
            Tab::Frame => tr("Marco"),
            Tab::Rules => tr("Reglas"),
            Tab::Scan => tr("Leer QR"),
            Tab::Export => tr("Guardar"),
        }
    }
    fn subtitle(self) -> &'static str {
        match self {
            Tab::Gallery => tr("Elige un diseño listo y luego personalízalo"),
            Tab::Content => tr("Lo que se abrirá al escanear el código"),
            Tab::Shapes => tr("La forma de los puntos y de las esquinas"),
            Tab::Colors => tr("Colores sólidos o degradados"),
            Tab::Logo => tr("Tu imagen en el centro del código"),
            Tab::Frame => tr("Una etiqueta que invite a escanear"),
            Tab::Rules => tr("Ajustes técnicos de la norma QR"),
            Tab::Scan => tr("Lee el contenido de un código desde una foto o imagen"),
            Tab::Export => tr("Descarga o comparte tu código"),
        }
    }
}

/// Resultado de comprobar si el QR se puede leer.
enum Check {
    Pending(Instant),
    Ok(render::ReadKind),
    Fail(render::ReadError),
    None,
}

/// Captura de pantalla pedida con `--screenshot` (para las comprobaciones automáticas).
struct Shot {
    path: PathBuf,
    frames: u32,
    requested: bool,
}

/// Mensaje breve que aparece abajo a la derecha.
struct Toast {
    text: String,
    ok: bool,
    since: Instant,
}

/// Iconos dibujados por el propio programa (blancos; se tiñen al pintarlos).
struct Icons {
    modules: Vec<egui::TextureHandle>,
    frames: Vec<egui::TextureHandle>,
    balls: Vec<egui::TextureHandle>,
    /// Iconos listos para el centro del QR.
    logos: Vec<egui::TextureHandle>,
}

/// Dibuja todos los iconos de la interfaz con tantos píxeles como se ven en pantalla
/// (`ppp` = píxeles por punto), para que salgan nítidos y sin bordes rotos.
fn build_icons(ctx: &egui::Context, font: &ab_glyph::FontArc, ppp: f32) -> Icons {
    let px = |pt: f32| ((pt * ppp).ceil() as u32).clamp(24, 256);
    Icons {
        modules: ModuleShape::ALL
            .iter()
            .enumerate()
            .map(|(i, s)| to_texture(ctx, &format!("ico-mod-{i}"), &render::module_icon(*s, font, px(40.0))))
            .collect(),
        frames: EyeFrame::ALL
            .iter()
            .enumerate()
            .map(|(i, s)| to_texture(ctx, &format!("ico-ojo-{i}"), &render::eye_frame_icon(*s, font, px(40.0))))
            .collect(),
        balls: EyeBall::ALL
            .iter()
            .enumerate()
            .map(|(i, s)| to_texture(ctx, &format!("ico-centro-{i}"), &render::eye_ball_icon(*s, font, px(40.0))))
            .collect(),
        logos: render::LogoIcon::ALL
            .iter()
            .enumerate()
            .map(|(i, s)| to_texture(ctx, &format!("ico-logo-{i}"), &render::logo_icon_preview(*s, font, px(34.0))))
            .collect(),
    }
}

/// Para qué se elige una imagen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PickFor {
    Logo,
    Scan,
}

/// Lo leído de un código QR: su texto y la imagen de la que salió.
struct ScanResult {
    text: String,
    preview: egui::TextureHandle,
    /// La persona confirmó que el código es suyo o que puede usarlo (para reutilizarlo).
    mine: bool,
}

/// Galería de fotos del teléfono (Android): pide permiso, busca las imágenes y prepara
/// miniaturas en segundo plano.
struct Gallery {
    purpose: PickFor,
    files: Option<Vec<PathBuf>>,
    thumbs: std::collections::HashMap<usize, egui::TextureHandle>,
    rx: Option<std::sync::mpsc::Receiver<(usize, egui::ColorImage)>>,
    asked: bool,
}

/// Formatos en los que se puede guardar el QR.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ExportFormat {
    Png,
    Svg,
    Jpg,
}

impl ExportFormat {
    const ALL: [ExportFormat; 3] = [ExportFormat::Png, ExportFormat::Svg, ExportFormat::Jpg];
    fn name(self) -> &'static str {
        match self {
            ExportFormat::Png => "PNG",
            ExportFormat::Svg => "SVG",
            ExportFormat::Jpg => "JPG",
        }
    }
    fn hint(self) -> &'static str {
        match self {
            ExportFormat::Png => tr("Imagen con transparencia, para web y documentos"),
            ExportFormat::Svg => tr("Ideal para imprenta: se puede agrandar sin perder calidad"),
            ExportFormat::Jpg => tr("Imagen ligera con fondo blanco, para compartir"),
        }
    }
}

pub struct QrApp {
    settings: Settings,
    tab: Tab,
    content: Content,
    rules: Rules,
    style: Style,
    logo: Option<RgbaImage>,
    logo_name: String,
    /// Cambia cada vez que cambia el logo (para saber cuándo redibujar).
    logo_gen: u64,
    /// Letra gruesa para el texto del marco del QR.
    font: ab_glyph::FontArc,
    qr: Result<QrResult, QrError>,
    payload: String,
    last_key: Option<(String, Rules, Style, u64)>,
    tex: Option<egui::TextureHandle>,
    preview: Option<RgbaImage>,
    scene: Option<render::Scene>,
    check: Check,
    export_px: u32,
    toast: Option<Toast>,
    shot: Option<Shot>,
    icons: Icons,
    thumbs: Vec<egui::TextureHandle>,
    thumbs_key: Option<(String, Rules, u64, Lang)>,
    /// En el móvil: lista de archivos abierta para elegir (logo o diseño).
    file_list: Option<FileKind>,
    /// Formato elegido para guardar.
    export_format: ExportFormat,
    /// Categoría que se muestra en la galería (`None` = todas).
    gallery_cat: Option<Cat>,
    /// Historial para deshacer y rehacer cambios de diseño y reglas.
    undo: Vec<(Style, Rules)>,
    redo: Vec<(Style, Rules)>,
    /// El último estado guardado en el historial.
    committed: (Style, Rules),
    /// Cuántas veces se ha pulsado «Sorpréndeme» (cambia la semilla).
    surprise_n: u64,
    /// Ancho en píxeles reales con que se dibuja la vista previa (sigue al tamaño en pantalla,
    /// para que se vea nítida en pantallas de alta densidad).
    preview_px: u32,
    /// Fondo sobre el que se enseña la vista previa.
    preview_bg: PreviewBg,
    /// Ventana «Acerca de» abierta.
    show_about: bool,
    /// Icono de la app (para «Acerca de»).
    app_icon: egui::TextureHandle,
    /// Teléfono: el cajón de opciones está abierto y qué parte de la pantalla ocupa.
    sheet_open: bool,
    sheet_frac: f32,
    /// Teléfono: la última parte de «Estilo» que se abrió.
    style_tab: Tab,
    /// Distancia desde abajo a la que aparecen los avisos.
    toast_bottom: f32,
    /// Densidad de píxeles con la que se dibujaron los iconos.
    icons_ppp: f32,
    /// De dónde sale el logo: la imagen original (sin recolorear) o un icono listo.
    logo_original: Option<RgbaImage>,
    logo_icon: Option<render::LogoIcon>,
    /// Colores y forma de los iconos listos.
    icon_bg: Rgba,
    icon_fg: Rgba,
    icon_shape: render::IconShape,
    /// El fondo del icono sigue al color del código.
    icon_follow: bool,
    /// Pintar la imagen propia de un solo color.
    img_tint: bool,
    img_tint_color: Rgba,
    /// Ajustes con los que se dibujó el logo por última vez (para saber si hay que rehacerlo).
    logo_key: String,
    /// Historial de contenidos guardados o copiados (los más nuevos primero).
    history: Vec<Content>,
    /// Texto de «Crear varios a la vez» (un contenido por línea).
    batch_text: String,
    /// Para qué es la imagen que se está eligiendo en el selector del sistema (iPhone).
    pending_pick: Option<PickFor>,
    /// iPhone: ventana para elegir entre Fotos y Archivos.
    source_choice: Option<PickFor>,
    /// Android: galería de fotos del teléfono dentro de la app.
    gallery: Option<Gallery>,
    /// Resultado de la última lectura de un QR.
    scan: Option<ScanResult>,
    /// Contexto de egui (para crear texturas desde cualquier sitio).
    egui_ctx: egui::Context,
    /// La última imagen leída no tenía ningún QR.
    scan_failed: bool,
    /// Cámara abierta buscando un código.
    scanner: Option<camera::Scanner>,
    /// Última imagen de la cámara (vista previa) y su textura.
    cam_frame: Option<RgbaImage>,
    cam_tex: Option<egui::TextureHandle>,
    /// Por qué no se pudo usar la cámara.
    cam_error: Option<String>,
    /// Android: esperando a que la persona dé permiso de cámara.
    cam_wait_perm: bool,
    /// Ventana con lo leído (abrir enlace, usar en el código…).
    scan_dialog: bool,
    /// Teléfono: alto del teclado en pantalla, en puntos (0 si está cerrado).
    kb_height: f32,
    /// Dónde estaba en pantalla el campo de texto activo (para que el teclado no lo tape).
    focus_rect: Option<egui::Rect>,
    /// Ancho en píxeles de las miniaturas de la galería (sigue al tamaño en pantalla).
    thumb_px: u32,
}

/// Fondo de la vista previa: para ver cómo queda el QR sobre papel claro, sobre algo
/// oscuro o con el tablero que delata las zonas transparentes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PreviewBg {
    Light,
    Dark,
    Checker,
}

/// Letra gruesa para el texto del marco del QR (la del sistema o una incluida).
fn load_frame_font() -> ab_glyph::FontArc {
    ab_glyph::FontArc::try_from_slice(platform::FONT_BOLD).expect("letra incluida")
}

/// Sube una imagen como textura de egui.
fn to_texture(ctx: &egui::Context, name: &str, img: &RgbaImage) -> egui::TextureHandle {
    let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
    ctx.load_texture(name, ci, egui::TextureOptions::LINEAR)
}

/// Un diseño de la galería con su texto de marco traducido al idioma actual.
fn preset_style(p: &Preset) -> Style {
    let mut st = (p.style)();
    st.frame_text = tr(&st.frame_text).to_string();
    st
}

impl QrApp {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<PathBuf>) -> Self {
        let args: Vec<String> = std::env::args().collect();
        let has = |a: &str| args.iter().any(|x| x == a);

        // Preferencias (los argumentos de prueba mandan sobre lo guardado).
        let mut settings = load_settings();
        if has("--modo-oscuro") {
            settings.modo_oscuro = true;
        }
        if has("--modo-claro") {
            settings.modo_oscuro = false;
        }
        if let Some(i) = args.iter().position(|a| a == "--idioma") {
            if let Some(code) = args.get(i + 1) {
                settings.idioma = Lang::from_locale(code).code().into();
            }
        }
        i18n::set_lang(Lang::from_locale(&settings.idioma));

        install_fonts(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx, settings.modo_oscuro);
        // `--escala <x>`: simula otra densidad de pantalla (para probar cómo se ve en teléfonos).
        if let Some(z) = args.iter().position(|a| a == "--escala").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<f32>().ok()) {
            cc.egui_ctx.set_zoom_factor(z);
        }

        // Iconos de formas, marcos y centros de los ojos.
        let font = load_frame_font();
        let ctx = &cc.egui_ctx;
        let icons_ppp = cc.egui_ctx.pixels_per_point();
        let icons = build_icons(ctx, &font, icons_ppp);

        // `--pestana <n>` abre directamente una sección (útil para las capturas de prueba).
        let tab = if has("--galeria") {
            Tab::Gallery
        } else {
            args.iter()
                .position(|a| a == "--pestana")
                .and_then(|i| args.get(i + 1))
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|n| if n == 8 { Some(Tab::Export) } else { Tab::ALL.get(n).copied() })
                .unwrap_or(Tab::Content)
        };
        let style = preset_style(&PRESETS[1]);
        let rules = Rules { ecc: Ecc::Q, ..Rules::default() };
        let mut app = Self {
            settings,
            tab,
            content: Content::default(),
            committed: (style.clone(), rules.clone()),
            rules,
            style,
            logo: None,
            logo_name: String::new(),
            logo_gen: 0,
            font,
            qr: Err(QrError::Empty),
            payload: String::new(),
            last_key: None,
            tex: None,
            preview: None,
            scene: None,
            check: Check::None,
            export_px: 1024,
            toast: None,
            shot: shot.map(|path| Shot { path, frames: 0, requested: false }),
            icons,
            thumbs: Vec::new(),
            thumbs_key: None,
            file_list: None,
            export_format: ExportFormat::Png,
            gallery_cat: None,
            undo: Vec::new(),
            redo: Vec::new(),
            surprise_n: 0,
            preview_px: PREVIEW_PX,
            preview_bg: PreviewBg::Light,
            show_about: has("--acerca"),
            app_icon: to_texture(&cc.egui_ctx, "icono-app", &render::app_icon(128)),
            sheet_open: true,
            sheet_frac: 0.58,
            style_tab: Tab::Shapes,
            toast_bottom: 48.0,
            icons_ppp,
            thumb_px: 240,
            logo_original: None,
            logo_icon: None,
            icon_bg: [99, 91, 255, 255],
            icon_fg: [255, 255, 255, 255],
            icon_shape: render::IconShape::Circle,
            icon_follow: false,
            img_tint: false,
            img_tint_color: [0, 0, 0, 255],
            logo_key: String::new(),
            history: load_history(),
            batch_text: String::new(),
            pending_pick: None,
            source_choice: None,
            gallery: None,
            scan: None,
            egui_ctx: cc.egui_ctx.clone(),
            scan_failed: false,
            scanner: None,
            cam_frame: None,
            cam_tex: None,
            cam_error: None,
            cam_wait_perm: false,
            scan_dialog: false,
            kb_height: 0.0,
            focus_rect: None,
        };
        // `--icono <n>`: empieza con un icono listo como logo (para las capturas de prueba).
        if let Some(n) = args.iter().position(|a| a == "--icono").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<usize>().ok()) {
            if let Some(icon) = render::LogoIcon::ALL.get(n) {
                app.set_icon_logo(*icon);
                app.toast = None;
            }
        }
        // `--leer <imagen>`: lee un QR al arrancar (para las capturas de prueba).
        if let Some(path) = args.iter().position(|a| a == "--leer").and_then(|i| args.get(i + 1)) {
            app.read_qr_file(Path::new(path));
            app.toast = None;
        }
        // `--compartido <texto>`: como si otra app lo hubiera compartido con Super QR.
        if let Some(t) = args.iter().position(|a| a == "--compartido").and_then(|i| args.get(i + 1)) {
            app.receive_shared(t);
        }
        // `--lectura <texto>`: muestra la ventana de un código leído con ese texto (pruebas).
        if let Some(t) = args.iter().position(|a| a == "--lectura").and_then(|i| args.get(i + 1)) {
            app.tab = Tab::Scan;
            app.scan = Some(ScanResult { text: t.clone(), preview: to_texture(&cc.egui_ctx, "lectura", &RgbaImage::new(1, 1)), mine: false });
            app.scan_dialog = true;
        }
        // `--camara`: abre la sección «Leer» con la cámara encendida (para pruebas).
        if has("--camara") {
            app.tab = Tab::Scan;
            app.start_camera();
        }
        // `--color-abierto`: abre la primera ventana de color (para las capturas de prueba).
        if has("--color-abierto") {
            FORCE_COLOR_OPEN.store(true, Ordering::Relaxed);
        }
        if has("--escribir") {
            FORCE_FOCUS.store(true, Ordering::Relaxed);
        }
        app
    }

    // ─────────────────────────────────────────────────── deshacer / rehacer

    /// Guarda el estado anterior en el historial cuando el diseño cambia (espera a que se
    /// suelte el ratón para que arrastrar un deslizador cuente como un solo cambio).
    fn track_history(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        if self.committed.0 != self.style || self.committed.1 != self.rules {
            let prev = std::mem::replace(&mut self.committed, (self.style.clone(), self.rules.clone()));
            self.undo.push(prev);
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }

    fn do_undo(&mut self) {
        if let Some(prev) = self.undo.pop() {
            self.redo.push((self.style.clone(), self.rules.clone()));
            self.style = prev.0.clone();
            self.rules = prev.1.clone();
            self.committed = prev;
        }
    }

    fn do_redo(&mut self) {
        if let Some(next) = self.redo.pop() {
            self.undo.push((self.style.clone(), self.rules.clone()));
            self.style = next.0.clone();
            self.rules = next.1.clone();
            self.committed = next;
        }
    }

    /// Atajos de teclado: Ctrl+Z deshace, Ctrl+Y o Ctrl+Mayús+Z rehace (fuera de los campos de texto).
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
            self.show_about = !self.show_about;
        }
        // Estos funcionan también escribiendo en un campo de texto.
        let (save, save_design, open, copy) = ctx.input_mut(|i| {
            let save_design = i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::S);
            let save = i.consume_key(egui::Modifiers::COMMAND, egui::Key::S);
            let open = i.consume_key(egui::Modifiers::COMMAND, egui::Key::O);
            let copy = i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::C);
            (save, save_design, open, copy)
        });
        if save_design {
            self.save_design();
        } else if save {
            self.save_current();
        }
        if open {
            self.ask_load_design();
        }
        if copy && platform::CAN_COPY_IMAGE && self.qr.is_ok() {
            self.copy_image();
        }
        if ctx.wants_keyboard_input() {
            return;
        }
        let (undo, redo) = ctx.input_mut(|i| {
            let redo = i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z)
                || i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y);
            let undo = i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z);
            (undo, redo)
        });
        if redo {
            self.do_redo();
        } else if undo {
            self.do_undo();
        }
    }

    /// Un diseño al azar que se pueda leer (prueba unos cuantos hasta encontrarlo).
    fn surprise(&mut self) {
        let Ok(q) = &self.qr else { return };
        let base = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(7);
        for k in 0..8u64 {
            self.surprise_n += 1;
            let mut st = random_style(base ^ (self.surprise_n.wrapping_mul(0x9E37_79B9) + k));
            st.frame_text = tr(&st.frame_text).to_string();
            let scene = render::build_scene(q, &st, &self.rules, self.logo.is_some());
            let img = render::rasterize(&scene, self.logo.as_ref(), &self.font, 360);
            if render::verify(&img, &scene, &self.payload).is_ok() {
                // Se conservan el logo y sus ajustes.
                st.logo_size = self.style.logo_size;
                st.logo_clear = self.style.logo_clear;
                st.logo_padding = self.style.logo_padding;
                st.logo_bg = self.style.logo_bg;
                st.logo_round = self.style.logo_round;
                self.style = st;
                return;
            }
        }
    }

    /// Enseña un mensaje breve.
    fn say(&mut self, text: impl Into<String>, ok: bool) {
        self.toast = Some(Toast { text: text.into(), ok, since: Instant::now() });
    }

    /// Cambia el idioma y traduce también el texto del marco si es uno de los sugeridos.
    fn set_lang(&mut self, lang: Lang) {
        let old = i18n::lang();
        if old == lang {
            return;
        }
        self.style.frame_text = i18n::retranslate(&self.style.frame_text, old, lang);
        i18n::set_lang(lang);
        self.settings.idioma = lang.code().into();
        save_settings(&self.settings);
    }

    fn set_dark(&mut self, ctx: &egui::Context, dark: bool) {
        self.settings.modo_oscuro = dark;
        apply_theme(ctx, dark);
        save_settings(&self.settings);
    }

    // ─────────────────────────────────────────────────── dibujo y comprobación

    /// Vuelve a crear el QR y la vista previa si algo cambió.
    fn refresh(&mut self, ctx: &egui::Context) {
        let payload = self.content.payload();
        let key = (payload.clone(), self.rules.clone(), self.style.clone(), self.logo_gen + ((self.preview_px as u64) << 40));
        if self.last_key.as_ref() == Some(&key) {
            return;
        }
        self.last_key = Some(key);
        self.payload = payload;
        self.qr = qr::encode(&self.payload, &self.rules);
        match &self.qr {
            Ok(q) => {
                let scene = render::build_scene(q, &self.style, &self.rules, self.logo.is_some());
                let img = render::rasterize(&scene, self.logo.as_ref(), &self.font, self.preview_px);
                let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
                match &mut self.tex {
                    Some(t) => t.set(ci, egui::TextureOptions::LINEAR),
                    None => self.tex = Some(ctx.load_texture("vista-previa", ci, egui::TextureOptions::LINEAR)),
                }
                self.preview = Some(img);
                self.scene = Some(scene);
                self.check = Check::Pending(Instant::now());
            }
            Err(_) => {
                self.preview = None;
                self.check = Check::None;
            }
        }
    }

    /// Comprueba si el QR se puede leer cuando la persona deja de tocar los controles
    /// (espera un momento para no hacerlo en cada movimiento de un deslizador).
    fn run_check(&mut self, ctx: &egui::Context) {
        if let Check::Pending(t) = self.check {
            let wait = if self.shot.is_some() { Duration::ZERO } else { Duration::from_millis(350) };
            if t.elapsed() >= wait {
                if let (Some(img), Some(scene)) = (&self.preview, &self.scene) {
                    self.check = match render::verify(img, scene, &self.payload) {
                        Ok(k) => Check::Ok(k),
                        Err(e) => Check::Fail(e),
                    };
                }
            } else {
                ctx.request_repaint_after(wait - t.elapsed());
            }
        }
    }

    /// Dibuja el QR al tamaño de exportación.
    fn render_export(&self, px: u32) -> Option<RgbaImage> {
        let q = self.qr.as_ref().ok()?;
        let scene = render::build_scene(q, &self.style, &self.rules, self.logo.is_some());
        Some(render::rasterize(&scene, self.logo.as_ref(), &self.font, px))
    }

    /// Mira qué ha pasado al guardar y lo cuenta.
    fn report_saved(&mut self, res: Result<(), String>, path: &Path) {
        match res {
            Ok(()) => {
                self.remember();
                self.say(trf("Guardado en {0}", &[&path.display()]), true)
            }
            Err(e) => self.say(trf("No se pudo guardar: {0}", &[&e]), false),
        }
    }

    fn save_png(&mut self) {
        let Some(path) = platform::pick_save(FileKind::Png, tr("Guardar QR como PNG"), "codigo-qr.png", tr("Imagen PNG")) else {
            return;
        };
        let res = match self.render_export(self.export_px) {
            Some(img) => img.save_with_format(&path, image::ImageFormat::Png).map_err(|e| e.to_string()),
            None => Err(tr("No hay un QR válido.").to_string()),
        };
        self.report_saved(res, &path);
    }

    /// Guarda en JPG: sin transparencia (se pone sobre blanco) y con buena calidad.
    fn save_jpg(&mut self) {
        let Some(path) = platform::pick_save(FileKind::Jpg, tr("Guardar QR como JPG"), "codigo-qr.jpg", tr("Imagen JPG")) else {
            return;
        };
        let res = match self.render_export(self.export_px) {
            Some(img) => {
                let mut rgb = image::RgbImage::new(img.width(), img.height());
                for (o, p) in rgb.pixels_mut().zip(img.pixels()) {
                    let a = p[3] as f32 / 255.0;
                    for c in 0..3 {
                        o[c] = (p[c] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
                    }
                }
                std::fs::File::create(&path).map_err(|e| e.to_string()).and_then(|f| {
                    let mut w = std::io::BufWriter::new(f);
                    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut w, 92)
                        .encode_image(&rgb)
                        .map_err(|e| e.to_string())
                })
            }
            None => Err(tr("No hay un QR válido.").to_string()),
        };
        self.report_saved(res, &path);
    }

    fn save_svg(&mut self) {
        let Ok(q) = &self.qr else { return };
        let scene = render::build_scene(q, &self.style, &self.rules, self.logo.is_some());
        let svg = render::to_svg(&scene, self.logo.as_ref(), self.export_px);
        let Some(path) = platform::pick_save(FileKind::Svg, tr("Guardar QR como SVG"), "codigo-qr.svg", tr("Imagen vectorial SVG")) else {
            return;
        };
        let res = std::fs::write(&path, svg).map_err(|e| e.to_string());
        self.report_saved(res, &path);
    }

    fn copy_image(&mut self) {
        let Some(img) = self.render_export(self.export_px) else { return };
        let (w, h) = (img.width() as usize, img.height() as usize);
        match platform::copy_image(w, h, img.into_raw()) {
            Ok(()) => {
                self.remember();
                self.say(tr("Imagen copiada. Pégala donde quieras."), true)
            }
            Err(e) => self.say(trf("No se pudo copiar: {0}", &[&e]), false),
        }
    }

    fn save_design(&mut self) {
        let Some(path) = platform::pick_save(FileKind::Design, tr("Guardar diseño"), "mi-diseno-qr.json", tr("Diseño de QR")) else {
            return;
        };
        let df = DesignFile { style: self.style.clone(), rules: self.rules.clone() };
        let res = serde_json::to_string_pretty(&df)
            .map_err(|e| e.to_string())
            .and_then(|s| std::fs::write(&path, s).map_err(|e| e.to_string()));
        self.report_saved(res, &path);
    }

    /// Abre un diseño guardado (en el móvil, desde la lista de archivos).
    fn ask_load_design(&mut self) {
        if platform::IS_MOBILE {
            self.file_list = Some(FileKind::Design);
        } else if let Some(p) = platform::pick_open(FileKind::Design, tr("Cargar diseño"), tr("Diseño de QR")) {
            self.load_design(&p);
        }
    }

    fn load_design(&mut self, path: &Path) {
        match std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str::<DesignFile>(&s).map_err(|e| e.to_string()))
        {
            Ok(df) => {
                self.style = df.style;
                self.rules = df.rules;
                self.say(tr("Diseño cargado."), true);
            }
            Err(e) => self.say(trf("Ese archivo no es un diseño válido: {0}", &[&e]), false),
        }
    }

    /// Pone una imagen como logo (se reduce si es enorme) y sube la corrección a H.
    /// Pone un icono listo como logo.
    fn set_icon_logo(&mut self, icon: render::LogoIcon) {
        self.logo_icon = Some(icon);
        self.logo_original = None;
        self.logo_name = tr(icon.label()).to_string();
        self.logo_key.clear();
        self.sync_logo();
        self.bump_ecc();
    }

    /// Quita el logo.
    fn clear_logo(&mut self) {
        self.logo = None;
        self.logo_original = None;
        self.logo_icon = None;
        self.logo_key.clear();
        self.logo_gen += 1;
    }

    /// Rehace el logo si cambió algo que lo afecta (icono, colores, forma, recoloreado).
    fn sync_logo(&mut self) {
        let bg = if self.icon_follow { self.style.fg.c1 } else { self.icon_bg };
        let key = format!(
            "{:?}|{:?}|{:?}|{:?}|{}|{:?}|{}",
            self.logo_icon,
            bg,
            self.icon_fg,
            self.icon_shape,
            self.img_tint,
            self.img_tint_color,
            self.logo_original.as_ref().map(|i| i.width() as u64 * 100_000 + i.height() as u64).unwrap_or(0)
        );
        if key == self.logo_key {
            return;
        }
        self.logo_key = key;
        let img = if let Some(icon) = self.logo_icon {
            Some(render::builtin_logo(icon, bg, self.icon_fg, self.icon_shape))
        } else {
            self.logo_original.as_ref().map(|o| if self.img_tint { render::tint_image(o, self.img_tint_color) } else { o.clone() })
        };
        if img.is_some() {
            self.logo = img;
            self.logo_gen += 1;
        }
    }

    /// Con logo, la corrección de errores sube a H para que el código se siga leyendo.
    fn bump_ecc(&mut self) {
        if self.rules.ecc != Ecc::H {
            self.rules.ecc = Ecc::H;
            self.say(tr("Subí la corrección de errores a H para que el logo no impida leer el código."), true);
        }
    }

    fn set_logo(&mut self, img: RgbaImage, name: String) {
        let img = if img.width().max(img.height()) > 1024 {
            let k = 1024.0 / img.width().max(img.height()) as f32;
            image::imageops::resize(
                &img,
                ((img.width() as f32 * k) as u32).max(1),
                ((img.height() as f32 * k) as u32).max(1),
                image::imageops::FilterType::Lanczos3,
            )
        } else {
            img
        };
        self.logo_original = Some(img);
        self.logo_icon = None;
        self.logo_name = name;
        self.logo_key.clear();
        self.sync_logo();
        self.bump_ecc();
    }

    /// Pide una imagen al sistema: en el escritorio con el cuadro de diálogo, en iPhone con
    /// Fotos o Archivos y en Android con la galería del teléfono (pidiendo permiso).
    fn ask_image(&mut self, purpose: PickFor) {
        if cfg!(target_os = "android") {
            self.gallery = Some(Gallery { purpose, files: None, thumbs: Default::default(), rx: None, asked: false });
        } else if picker::SYSTEM_PICKER {
            self.source_choice = Some(purpose);
        } else {
            let title = if purpose == PickFor::Logo { tr("Elegir logo") } else { tr("Leer un QR desde una imagen…") };
            if let Some(p) = platform::pick_open(FileKind::Image, title, tr("Imágenes")) {
                self.use_picked(purpose, &p);
            }
        }
    }

    /// Usa la imagen elegida para lo que se pidió.
    fn use_picked(&mut self, purpose: PickFor, path: &Path) {
        match purpose {
            PickFor::Logo => self.open_logo(path),
            PickFor::Scan => self.read_qr_file(path),
        }
    }

    /// iPhone: recoge la imagen que devolvió el selector del sistema.
    fn poll_system_picker(&mut self) {
        if let Some(path) = picker::take_picked() {
            if let Some(purpose) = self.pending_pick.take() {
                self.use_picked(purpose, &path);
            }
        }
    }

    /// iPhone: ventana para elegir entre Fotos y Archivos.
    fn source_choice_window(&mut self, ctx: &egui::Context) {
        let Some(purpose) = self.source_choice else { return };
        let mut pick = None;
        let modal = egui::Modal::new(egui::Id::new("origen-imagen")).show(ctx, |ui| {
            ui.set_width(300.0f32.min(ctx.screen_rect().width() - 48.0));
            ui.label(RichText::new(tr("¿De dónde quieres la imagen?")).family(bold()).size(17.0));
            ui.add_space(8.0);
            let w = ui.available_width();
            if primary_btn(ui, true, &format!("🖼  {}", tr("Fotos")), Vec2::new(w, 44.0)).clicked() {
                pick = Some(picker::Source::Photos);
            }
            if ui.add(egui::Button::new(format!("📁  {}", tr("Archivos"))).min_size(Vec2::new(w, 44.0))).clicked() {
                pick = Some(picker::Source::Files);
            }
            ui.add_space(4.0);
            if ui.add(egui::Button::new(tr("Cancelar")).frame(false).min_size(Vec2::new(w, 36.0))).clicked() {
                ui.close_menu();
                self.source_choice = None;
            }
        });
        if let Some(src) = pick {
            self.source_choice = None;
            self.pending_pick = Some(purpose);
            picker::open_system_picker(src);
        } else if modal.should_close() {
            self.source_choice = None;
        }
    }

    /// Android: galería de fotos del teléfono para elegir una (pide permiso la primera vez).
    fn gallery_window(&mut self, ctx: &egui::Context) {
        let Some(g) = &mut self.gallery else { return };
        let mut chosen: Option<PathBuf> = None;
        let mut close = false;
        // ¿Hay permiso? (el sistema responde de forma asíncrona: se vuelve a mirar cada poco).
        #[cfg(target_os = "android")]
        let granted = picker::android::has_permission();
        #[cfg(not(target_os = "android"))]
        let granted = true;
        if granted && g.files.is_none() {
            #[cfg(target_os = "android")]
            let files = picker::android::device_images();
            #[cfg(not(target_os = "android"))]
            let files: Vec<PathBuf> = Vec::new();
            // Miniaturas en segundo plano para no congelar la app.
            let (tx, rx) = std::sync::mpsc::channel();
            let list = files.clone();
            std::thread::spawn(move || {
                for (i, path) in list.iter().enumerate().take(200) {
                    if let Ok(img) = image::open(path) {
                        let t = img.thumbnail(220, 220).to_rgba8();
                        let ci = egui::ColorImage::from_rgba_unmultiplied([t.width() as usize, t.height() as usize], t.as_raw());
                        if tx.send((i, ci)).is_err() {
                            break;
                        }
                    }
                }
            });
            g.files = Some(files);
            g.rx = Some(rx);
        }
        if let Some(rx) = &g.rx {
            while let Ok((i, ci)) = rx.try_recv() {
                g.thumbs.insert(i, ctx.load_texture(format!("foto-{i}"), ci, egui::TextureOptions::LINEAR));
            }
        }
        ctx.request_repaint_after(Duration::from_millis(250));
        let screen = ctx.screen_rect();
        let title = if g.purpose == PickFor::Logo { tr("Elegir logo") } else { tr("Elegir una foto con un QR") };
        let modal = egui::Modal::new(egui::Id::new("galeria-telefono")).show(ctx, |ui| {
            let w = (screen.width() - 32.0).min(560.0);
            ui.set_width(w);
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).family(bold()).size(17.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr("Cerrar")).clicked() {
                        close = true;
                    }
                });
            });
            ui.add_space(6.0);
            if !granted {
                ui.label(tr("Para mostrarte tus fotos y capturas, la app necesita permiso para leer las imágenes del teléfono. Solo se usan aquí, nada sale del teléfono."));
                ui.add_space(6.0);
                if primary_btn(ui, true, tr("Dar permiso"), Vec2::new(w, 42.0)).clicked() {
                    g.asked = true;
                    #[cfg(target_os = "android")]
                    picker::android::request_permission();
                }
                if g.asked {
                    hint(ui, tr("Si no aparece el aviso, activa el permiso de «Fotos y vídeos» de esta app en los ajustes del teléfono."));
                }
                return;
            }
            let files = g.files.as_deref().unwrap_or(&[]);
            if files.is_empty() {
                hint(ui, tr("No encontré fotos ni capturas en el teléfono."));
                return;
            }
            let gap = 6.0;
            let cols = ((w + gap) / 104.0).floor().max(3.0);
            let side = ((w - gap * (cols - 1.0)) / cols).floor();
            egui::ScrollArea::vertical().max_height(screen.height() * 0.65).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                    for (i, path) in files.iter().enumerate().take(200) {
                        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::click());
                        let painter = ui.painter();
                        painter.rect_filled(rect, 8.0, pal().field);
                        if let Some(t) = g.thumbs.get(&i) {
                            // Recorte cuadrado centrado.
                            let ts = t.size_vec2();
                            let m = ts.x.min(ts.y);
                            let uv = egui::Rect::from_center_size(
                                egui::pos2(0.5, 0.5),
                                Vec2::new(m / ts.x, m / ts.y),
                            );
                            painter.image(t.id(), rect, uv, Color32::WHITE);
                        }
                        if resp.clicked() {
                            chosen = Some(path.clone());
                        }
                    }
                });
            });
        });
        let purpose = g.purpose;
        if let Some(path) = chosen {
            self.gallery = None;
            self.use_picked(purpose, &path);
        } else if close || modal.should_close() {
            self.gallery = None;
        }
    }

    /// Lee el QR de una imagen y pone su contenido como el del código actual.
    fn read_qr_file(&mut self, path: &Path) {
        let img = match image::open(path) {
            Ok(i) => i.to_rgba8(),
            Err(e) => {
                self.say(trf("No se pudo abrir la imagen: {0}", &[&e]), false);
                return;
            }
        };
        let thumb = image::DynamicImage::ImageRgba8(img.clone()).thumbnail(640, 640).to_rgba8();
        self.tab = Tab::Scan;
        match render::decode_qr(&img) {
            Some(text) => {
                self.scan = Some(ScanResult { text, preview: to_texture(&self.preview_ctx(), "lectura", &thumb), mine: false });
                self.scan_failed = false;
                self.scan_dialog = true;
            }
            None => {
                self.scan = None;
                self.scan_failed = true;
                self.say(tr("No encontré ningún código QR en esa imagen."), false);
            }
        }
    }

    /// Contexto de egui (para crear texturas fuera de la pintura).
    fn preview_ctx(&self) -> egui::Context {
        self.egui_ctx.clone()
    }

    /// Abre la cámara para leer un código (pide permiso si hace falta).
    fn start_camera(&mut self) {
        self.cam_error = None;
        if !camera::LIVE {
            // iPhone: la cámara del sistema hace una foto y se lee de ella.
            self.pending_pick = Some(PickFor::Scan);
            picker::open_system_picker(picker::Source::Camera);
            return;
        }
        #[cfg(target_os = "android")]
        if !camera::android::ensure_permission() {
            camera::android::request_permission();
            self.cam_wait_perm = true;
            return;
        }
        self.cam_wait_perm = false;
        self.cam_tex = None;
        self.cam_frame = None;
        self.scanner = Some(camera::Scanner::start());
    }

    /// Recoge lo que manda la cámara: vista previa, código encontrado o error.
    fn poll_camera(&mut self, ctx: &egui::Context) {
        // Android: en cuanto llega el permiso, se abre la cámara.
        #[cfg(target_os = "android")]
        if self.cam_wait_perm {
            if camera::android::ensure_permission() {
                self.start_camera();
            } else {
                ctx.request_repaint_after(Duration::from_millis(400));
            }
        }
        // Al salir de «Leer» se cierra la cámara.
        if self.tab != Tab::Scan {
            self.scanner = None;
        }
        let Some(sc) = &self.scanner else { return };
        let mut found = None;
        let mut error = None;
        while let Ok(ev) = sc.rx.try_recv() {
            match ev {
                camera::CamEvent::Frame { w, h, rgba } => {
                    let ci = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
                    match &mut self.cam_tex {
                        Some(t) => t.set(ci, egui::TextureOptions::LINEAR),
                        None => self.cam_tex = Some(ctx.load_texture("camara", ci, egui::TextureOptions::LINEAR)),
                    }
                    self.cam_frame = RgbaImage::from_raw(w as u32, h as u32, rgba);
                }
                camera::CamEvent::Found(t) => found = Some(t),
                camera::CamEvent::Error(e) => error = Some(e),
            }
        }
        ctx.request_repaint_after(Duration::from_millis(30));
        if let Some(text) = found {
            self.scanner = None;
            self.cam_tex = None;
            let frame = self.cam_frame.take().unwrap_or_else(|| RgbaImage::new(1, 1));
            self.scan = Some(ScanResult { text, preview: to_texture(ctx, "lectura", &frame), mine: false });
            self.scan_failed = false;
            self.scan_dialog = true;
        } else if let Some(e) = error {
            self.scanner = None;
            self.cam_tex = None;
            if !e.is_empty() {
                self.cam_error = Some(e);
            }
        }
    }

    /// Ventana con lo leído: a dónde lleva, avisos de posibles engaños y qué hacer con él.
    fn scan_dialog_window(&mut self, ctx: &egui::Context) {
        if !self.scan_dialog {
            return;
        }
        let Some(r) = &mut self.scan else {
            self.scan_dialog = false;
            return;
        };
        let text = r.text.clone();
        let t = text.trim().to_string();
        let rev = safety::review(&t);
        let mut action = 0;
        let modal = egui::Modal::new(egui::Id::new("lectura-qr")).show(ctx, |ui| {
            let w = (ctx.screen_rect().width() - 48.0).clamp(240.0, 440.0);
            ui.set_width(w);
            egui::ScrollArea::vertical().max_height(ctx.screen_rect().height() * 0.8).show(ui, |ui| {
                ui.label(RichText::new(if rev.is_web { tr("Se encontró un enlace") } else { tr("Código leído") }).family(bold()).size(17.0));
                ui.add_space(6.0);
                if let Some(host) = &rev.host {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(tr("Lleva a:")).color(pal().hint));
                        ui.label(RichText::new(host).family(bold()).size(16.0).color(if rev.warnings.is_empty() { pal().text } else { pal().warn }));
                    });
                    ui.add_space(4.0);
                }
                egui::Frame::new().fill(pal().field).corner_radius(10).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                    ui.set_width(w - 20.0);
                    ui.add(egui::Label::new(RichText::new(&t).monospace()).wrap());
                });
                review_notes(ui, &rev);
                ui.add_space(8.0);
                if rev.is_web && !rev.blocked {
                    let label = if rev.warnings.is_empty() { tr("Abrir en el navegador") } else { tr("Abrir de todos modos") };
                    let open = if rev.warnings.is_empty() {
                        primary_btn(ui, true, &format!("🌐  {label}"), Vec2::new(w, 44.0))
                    } else {
                        ui.add(egui::Button::new(format!("🌐  {label}")).min_size(Vec2::new(w, 40.0)))
                    };
                    if open.clicked() {
                        action = 1;
                    }
                }
                // Reutilizar el contenido en tu propio diseño, solo si es tuyo.
                ui.add_space(4.0);
                ui.checkbox(&mut r.mine, tr("Este código es mío o tengo permiso para usarlo"));
                if ui.add_enabled(r.mine, egui::Button::new(format!("✔  {}", tr("Usar en mi código"))).min_size(Vec2::new(w, 40.0))).clicked() {
                    action = 2;
                }
                if platform::CAN_COPY_IMAGE && !rev.blocked && ui.add(egui::Button::new(format!("📋  {}", tr("Copiar texto"))).min_size(Vec2::new(w, 36.0))).clicked() {
                    action = 3;
                }
                if ui.add(egui::Button::new(tr("Cerrar")).frame(false).min_size(Vec2::new(w, 34.0))).clicked() {
                    action = 4;
                }
            });
        });
        match action {
            1 => {
                picker::open_url(&t);
                self.scan_dialog = false;
            }
            2 => {
                self.scan_dialog = false;
                self.apply_scan(&text);
            }
            3 => {
                ctx.copy_text(text.clone());
                self.say(tr("Texto copiado."), true);
            }
            4 => self.scan_dialog = false,
            _ => {
                if modal.should_close() {
                    self.scan_dialog = false;
                }
            }
        }
    }

    /// La cámara a pantalla completa (en el teléfono) o en toda la ventana (en el
    /// ordenador), con un visor en el centro y un botón para cerrarla.
    fn camera_window(&mut self, ctx: &egui::Context) {
        if self.scanner.is_none() {
            return;
        }
        let screen = ctx.screen_rect();
        let ins = platform::safe_insets(screen, ctx.pixels_per_point());
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Area::new(egui::Id::new("camara-pantalla")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            // Ocupa toda la pantalla y no deja tocar lo de debajo.
            let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
            ui.painter().rect_filled(rect, 0.0, Color32::from_rgb(6, 6, 10));
            let top = rect.top() + ins.top + 8.0;
            let bottom = rect.bottom() - ins.bottom - 8.0;
            let view = egui::Rect::from_min_max(egui::pos2(rect.left() + ins.left, top + 52.0), egui::pos2(rect.right() - ins.right, bottom - 96.0));
            if let Some(tex) = &self.cam_tex {
                // La imagen entera, lo más grande que quepa, sin deformarla.
                let ts = tex.size_vec2();
                let k = (view.width() / ts.x).min(view.height() / ts.y).max(0.01);
                let img = egui::Rect::from_center_size(view.center(), ts * k);
                ui.painter().image(tex.id(), img, full_uv(), Color32::WHITE);
                // Visor: se oscurece lo de fuera y se marcan las esquinas.
                let side = img.width().min(img.height()) * 0.7;
                let v = egui::Rect::from_center_size(img.center(), Vec2::splat(side));
                let dim = Color32::from_black_alpha(110);
                let pnt = ui.painter().with_clip_rect(img);
                pnt.rect_filled(egui::Rect::from_min_max(img.min, egui::pos2(img.max.x, v.min.y)), 0.0, dim);
                pnt.rect_filled(egui::Rect::from_min_max(egui::pos2(img.min.x, v.max.y), img.max), 0.0, dim);
                pnt.rect_filled(egui::Rect::from_min_max(egui::pos2(img.min.x, v.min.y), egui::pos2(v.min.x, v.max.y)), 0.0, dim);
                pnt.rect_filled(egui::Rect::from_min_max(egui::pos2(v.max.x, v.min.y), egui::pos2(img.max.x, v.max.y)), 0.0, dim);
                let (len, st) = (side * 0.16, Stroke::new(4.0f32, Color32::WHITE));
                for (c, dx, dy) in [(v.left_top(), 1.0, 1.0), (v.right_top(), -1.0, 1.0), (v.left_bottom(), 1.0, -1.0), (v.right_bottom(), -1.0, -1.0)] {
                    pnt.line_segment([c, c + Vec2::new(len * dx, 0.0)], st);
                    pnt.line_segment([c, c + Vec2::new(0.0, len * dy)], st);
                }
            } else {
                ui.put(egui::Rect::from_center_size(view.center(), Vec2::splat(48.0)), egui::Spinner::new().size(40.0).color(Color32::WHITE));
                ui.painter().text(view.center() + Vec2::new(0.0, 44.0), egui::Align2::CENTER_CENTER, tr("Abriendo la cámara…"), FontId::proportional(15.0), Color32::WHITE);
            }
            // Arriba: título y botón de cerrar.
            ui.painter().text(egui::pos2(rect.left() + ins.left + 18.0, top + 22.0), egui::Align2::LEFT_CENTER, tr("Leer con la cámara"), FontId::new(18.0, bold()), Color32::WHITE);
            let xr = egui::Rect::from_center_size(egui::pos2(rect.right() - ins.right - 32.0, top + 22.0), Vec2::splat(44.0));
            let xresp = ui.interact(xr, egui::Id::new("cerrar-camara"), egui::Sense::click());
            ui.painter().circle_filled(xr.center(), 20.0, Color32::from_white_alpha(if xresp.hovered() { 60 } else { 34 }));
            let (c, d) = (xr.center(), 7.0);
            ui.painter().line_segment([c + Vec2::new(-d, -d), c + Vec2::new(d, d)], Stroke::new(2.5f32, Color32::WHITE));
            ui.painter().line_segment([c + Vec2::new(d, -d), c + Vec2::new(-d, d)], Stroke::new(2.5f32, Color32::WHITE));
            if xresp.on_hover_text(tr("Cerrar")).clicked() {
                close = true;
            }
            // Abajo: qué hacer y un botón grande para cerrar.
            let tw = (rect.width() - ins.left - ins.right - 40.0).max(120.0);
            let galley = ui.painter().layout(tr("Apunta la cámara al código. Se lee solo en cuanto aparece entero.").to_string(), FontId::proportional(14.0), Color32::from_gray(225), tw);
            let gpos = egui::pos2(rect.center().x - galley.size().x / 2.0, bottom - 92.0);
            ui.painter().galley(gpos, galley, Color32::WHITE);
            let br = egui::Rect::from_center_size(egui::pos2(rect.center().x, bottom - 26.0), Vec2::new(tw.min(320.0), 44.0));
            if ui.put(br, egui::Button::new(RichText::new(tr("Detener la cámara")).size(15.0).color(Color32::WHITE)).fill(Color32::from_white_alpha(30)).corner_radius(22)).clicked() {
                close = true;
            }
        });
        if close {
            self.scanner = None;
            self.cam_tex = None;
        }
    }

    /// Pasa el texto leído al contenido del código actual.
    fn apply_scan(&mut self, text: &str) {
        let t = text.trim();
        if (t.starts_with("http://") || t.starts_with("https://")) && !t.contains('\n') {
            self.content.kind = Kind::Url;
            self.content.url = t.to_string();
        } else {
            self.content.kind = Kind::Text;
            self.content.text = text.to_string();
        }
        self.tab = Tab::Content;
        self.say(tr("Listo: el contenido leído ya está en tu código."), true);
    }

    /// Sección «Leer QR»: elegir una imagen y ver lo que contiene su código.
    fn tab_scan(&mut self, ui: &mut egui::Ui) {
        // Con la cámara.
        let mut start_cam = false;
        let mut stop_cam = false;
        card(ui, tr("Con la cámara"), |ui| {
            if self.scanner.is_some() {
                hint(ui, tr("Apunta la cámara al código. Se lee solo en cuanto aparece entero."));
                stop_cam = ui.add(egui::Button::new(tr("Detener la cámara")).min_size(Vec2::new(ui.available_width(), 38.0))).clicked();
            } else {
                hint(ui, tr("Usa la cámara de tu dispositivo (la webcam en el ordenador). La primera vez el sistema te pedirá permiso."));
                ui.add_space(4.0);
                start_cam = primary_btn(ui, true, &format!("📷  {}", tr("Abrir la cámara")), Vec2::new(ui.available_width(), 44.0)).clicked();
                if self.cam_wait_perm {
                    hint(ui, tr("Concede el permiso de cámara en el aviso del sistema. Si no aparece, actívalo en los ajustes del teléfono."));
                }
                if let Some(e) = &self.cam_error {
                    warn(ui, e);
                }
            }
        });
        if start_cam {
            self.start_camera();
        }
        if stop_cam {
            self.scanner = None;
            self.cam_tex = None;
        }
        // Con una imagen.
        let mut pick = false;
        card(ui, tr("Desde una foto o imagen"), |ui| {
            hint(ui, tr("Elige una foto, una captura de pantalla o cualquier imagen donde se vea un código QR."));
            ui.add_space(4.0);
            pick = ui.add(egui::Button::new(format!("🖼  {}", tr("Elegir imagen…"))).min_size(Vec2::new(ui.available_width(), 44.0))).clicked();
        });
        if pick {
            self.scanner = None;
            self.ask_image(PickFor::Scan);
        }
        if self.scan_failed {
            card(ui, tr("Resultado"), |ui| {
                warn(ui, tr("No encontré ningún código QR en esa imagen."));
                hint(ui, tr("Prueba con una imagen más nítida, más cerca o donde el código se vea entero."));
            });
        }
        let mut apply: Option<String> = None;
        let mut open_dialog = false;
        let mut mine = self.scan.as_ref().is_some_and(|r| r.mine);
        if let Some(r) = &self.scan {
            card(ui, tr("Resultado"), |ui| {
                let ts = r.preview.size_vec2();
                let w = ui.available_width().min(260.0);
                let k = (w / ts.x).min(200.0 / ts.y);
                ui.vertical_centered(|ui| {
                    ui.image((r.preview.id(), ts * k));
                });
                ui.add_space(6.0);
                ui.label(RichText::new(tr("Contenido del código")).small().color(pal().hint));
                let mut t = r.text.clone();
                ui.add(egui::TextEdit::multiline(&mut t).desired_rows(3).desired_width(f32::INFINITY).interactive(false));
                let rev = safety::review(&r.text);
                if let Some(host) = &rev.host {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(tr("Lleva a:")).color(pal().hint));
                        ui.label(RichText::new(host).family(bold()).color(if rev.warnings.is_empty() { pal().text } else { pal().warn }));
                    });
                }
                review_notes(ui, &rev);
                ui.add_space(4.0);
                let bw = ui.available_width();
                if rev.is_web && !rev.blocked && ui.add(egui::Button::new(format!("🌐  {}", tr("Abrir en el navegador"))).min_size(Vec2::new(bw, 38.0))).clicked() {
                    // Se abre la ventana con los avisos antes de ir al navegador.
                    open_dialog = true;
                }
                ui.checkbox(&mut mine, tr("Este código es mío o tengo permiso para usarlo"));
                if primary_btn(ui, mine, &format!("✔  {}", tr("Usar en mi código")), Vec2::new(bw, 40.0)).clicked() {
                    apply = Some(r.text.clone());
                }
                if platform::CAN_COPY_IMAGE && ui.add(egui::Button::new(format!("📋  {}", tr("Copiar texto"))).min_size(Vec2::new(bw, 34.0))).clicked() {
                    ui.ctx().copy_text(r.text.clone());
                }
            });
        }
        if let Some(r) = &mut self.scan {
            r.mine = mine;
        }
        if open_dialog {
            self.scan_dialog = true;
        }
        if let Some(t) = apply {
            self.apply_scan(&t);
        }
    }

    /// Lo que otra app compartió con Super QR: se crea su código al momento.
    fn receive_shared(&mut self, text: &str) {
        // Muchas apps comparten «título + enlace»: se usa solo el enlace.
        let link = text
            .split(char::is_whitespace)
            .map(|w| w.trim_matches(|c: char| matches!(c, '"' | '\'' | '<' | '>' | '(' | ')' | ',')))
            .find(|w| w.starts_with("https://") || w.starts_with("http://"));
        if let Some(url) = link {
            self.content.kind = Kind::Url;
            self.content.url = url.to_string();
        } else {
            self.content.kind = Kind::Text;
            self.content.text = text.to_string();
        }
        self.scanner = None;
        self.scan_dialog = false;
        self.tab = Tab::Content;
        // El código se ve grande: el cajón queda recogido.
        self.sheet_open = false;
        self.say(tr("Listo: este es el código QR de lo que compartiste."), true);
    }

    /// Guarda el contenido actual en el historial (si no es el último que ya está).
    fn remember(&mut self) {
        if self.qr.is_err() || self.history.first() == Some(&self.content) {
            return;
        }
        let payload = self.content.payload();
        self.history.retain(|c| c.payload() != payload);
        self.history.insert(0, self.content.clone());
        self.history.truncate(20);
        save_history(&self.history);
    }

    /// Crea un archivo por cada línea de `batch_text`, con el diseño y el formato actuales.
    fn run_batch(&mut self) {
        let lines: Vec<String> = self.batch_text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        if lines.is_empty() {
            self.say(tr("Escribe al menos un contenido (uno por línea)."), false);
            return;
        }
        let Some(dir) = platform::pick_folder(tr("Elige la carpeta donde guardar los códigos"), "lote") else { return };
        let (mut ok, mut failed) = (0usize, 0usize);
        for (i, line) in lines.iter().enumerate() {
            let slug: String = line
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
                .collect::<String>()
                .split('-')
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join("-")
                .chars()
                .take(28)
                .collect();
            let ext = match self.export_format {
                ExportFormat::Png => "png",
                ExportFormat::Svg => "svg",
                ExportFormat::Jpg => "jpg",
            };
            let path = dir.join(format!("qr-{:03}-{}.{}", i + 1, if slug.is_empty() { "codigo".to_string() } else { slug }, ext));
            let res: Result<(), String> = (|| {
                let q = qr::encode(line, &self.rules).map_err(|e| e.message())?;
                let scene = render::build_scene(&q, &self.style, &self.rules, self.logo.is_some());
                match self.export_format {
                    ExportFormat::Svg => std::fs::write(&path, render::to_svg(&scene, self.logo.as_ref(), self.export_px)).map_err(|e| e.to_string()),
                    ExportFormat::Png => render::rasterize(&scene, self.logo.as_ref(), &self.font, self.export_px)
                        .save_with_format(&path, image::ImageFormat::Png)
                        .map_err(|e| e.to_string()),
                    ExportFormat::Jpg => write_jpg(&render::rasterize(&scene, self.logo.as_ref(), &self.font, self.export_px), &path),
                }
            })();
            if res.is_ok() {
                ok += 1;
            } else {
                failed += 1;
            }
        }
        if failed == 0 {
            self.say(trf("Creados {0} códigos en {1}", &[&ok, &dir.display()]), true);
        } else {
            self.say(trf("Creados {0} códigos; {1} no se pudieron crear (demasiado largos o no válidos).", &[&ok, &failed]), failed < lines.len());
        }
    }

    fn ask_logo(&mut self) {
        self.ask_image(PickFor::Logo);
    }

    fn open_logo(&mut self, path: &Path) {
        match image::open(path) {
            Ok(img) => {
                let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                self.set_logo(img.to_rgba8(), name);
            }
            Err(e) => self.say(trf("No se pudo abrir la imagen: {0}", &[&e]), false),
        }
    }

    /// Dibuja una miniatura de cada diseño de la galería con el contenido actual.
    fn refresh_thumbs(&mut self, ctx: &egui::Context) {
        let Ok(q) = &self.qr else { return };
        let key = (self.payload.clone(), self.rules.clone(), self.logo_gen + ((self.thumb_px as u64) << 40), i18n::lang());
        if self.thumbs_key.as_ref() == Some(&key) && self.thumbs.len() == PRESETS.len() {
            return;
        }
        // Las miniaturas se dibujan a la vez, repartidas entre los núcleos del procesador.
        let scenes: Vec<render::Scene> = PRESETS
            .iter()
            .map(|p| render::build_scene(q, &preset_style(p), &self.rules, self.logo.is_some()))
            .collect();
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 8);
        let mut images: Vec<Option<RgbaImage>> = vec![None; scenes.len()];
        let (logo, font, thumb_px) = (self.logo.as_ref(), &self.font, self.thumb_px);
        std::thread::scope(|sc| {
            for (t, chunk) in images.chunks_mut(scenes.len().div_ceil(threads)).enumerate() {
                let scenes = &scenes;
                sc.spawn(move || {
                    let first = t * scenes.len().div_ceil(threads);
                    for (k, slot) in chunk.iter_mut().enumerate() {
                        *slot = Some(render::rasterize(&scenes[first + k], logo, font, thumb_px));
                    }
                });
            }
        });
        self.thumbs = images
            .into_iter()
            .enumerate()
            .map(|(i, img)| to_texture(ctx, &format!("miniatura-{i}"), &img.expect("miniatura")))
            .collect();
        self.thumbs_key = Some(key);
    }

    // ─────────────────────────────────────────────────── barra superior y navegación


    /// Menú vertical de iconos (pantallas anchas).
    fn nav_rail(&mut self, ui: &mut egui::Ui) {
        let p = pal();
        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for t in Tab::ALL {
                let sel = self.tab == t;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(76.0, 62.0), egui::Sense::click());
                // El resaltado aparece y desaparece suavemente.
                let ctx = ui.ctx().clone();
                let on = ctx.animate_bool_with_time(egui::Id::new(("menu", t as usize)), sel, 0.15);
                let hov = ctx.animate_bool_with_time(egui::Id::new(("menu-h", t as usize)), resp.hovered() && !sel, 0.1);
                let painter = ui.painter();
                let pill_rect = rect.shrink2(Vec2::new(6.0, 2.0));
                if hov > 0.0 {
                    painter.rect_filled(pill_rect, 12.0, p.hover.gamma_multiply(hov));
                }
                if on > 0.0 {
                    painter.rect_filled(pill_rect, 12.0, p.sel_fill.gamma_multiply(on));
                    // Barra de acento a la izquierda.
                    let bar = egui::Rect::from_center_size(
                        egui::pos2(rect.left() + 1.5, rect.center().y),
                        Vec2::new(3.0, 30.0 * on),
                    );
                    painter.rect_filled(bar, 2.0, ACCENT);
                }
                let col = if sel { ACCENT } else { p.icon };
                painter.text(rect.center() - Vec2::new(0.0, 9.0), egui::Align2::CENTER_CENTER, t.icon(), FontId::proportional(20.0), col);
                fit_label(painter, rect.center() + Vec2::new(0.0, 15.0), t.label(), 11.5, FontFamily::Proportional, if sel { ACCENT } else { p.hint }, rect.width() - 8.0);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.tab = t;
                }
            }
        });
    }


    /// El contenido de la pestaña elegida.
    fn options(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(40.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 11.0, ACCENT.gamma_multiply(0.14));
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, self.tab.icon(), FontId::proportional(19.0), ACCENT);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(self.tab.label()).heading());
                ui.label(RichText::new(self.tab.subtitle()).color(pal().hint));
            });
        });
        ui.add_space(10.0);
        self.options_body(ui);
    }

    /// Solo el contenido de la sección elegida (sin cabecera).
    fn options_body(&mut self, ui: &mut egui::Ui) {
        match self.tab {
            Tab::Export => self.tab_export(ui),
            Tab::Scan => self.tab_scan(ui),
            Tab::Gallery => self.tab_gallery(ui),
            Tab::Content => self.tab_content(ui),
            Tab::Shapes => self.tab_shapes(ui),
            Tab::Colors => self.tab_colors(ui),
            Tab::Logo => self.tab_logo(ui),
            Tab::Frame => self.tab_frame(ui),
            Tab::Rules => self.tab_rules(ui),
        }
        ui.add_space(24.0);
    }

    // ─────────────────────────────────────────────────── escritorio: menús, propiedades y estado

    /// Barra de menús clásica de escritorio: Archivo, Editar, Ver y Ayuda.
    fn menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::menu::bar(ui, |ui| {
            ui.spacing_mut().button_padding = Vec2::new(10.0, 4.0);
            app_logo(ui, &self.app_icon.clone(), 20.0);
            ui.add_space(6.0);
            let item = |ui: &mut egui::Ui, text: String, keys: &str| ui.add(egui::Button::new(text).shortcut_text(keys));
            ui.menu_button(tr("Archivo"), |ui| {
                ui.set_min_width(270.0);
                if item(ui, tr("Nuevo").to_string(), "").clicked() {
                    ui.close_menu();
                    self.new_design();
                }
                ui.separator();
                if item(ui, format!("{}…", tr("Cargar diseño")), "Ctrl+O").clicked() {
                    ui.close_menu();
                    self.ask_load_design();
                }
                if item(ui, format!("{}…", tr("Guardar diseño")), "Ctrl+Mayús+S").clicked() {
                    ui.close_menu();
                    self.save_design();
                }
                if item(ui, tr("Leer un QR desde una imagen…").to_string(), "").clicked() {
                    ui.close_menu();
                    self.tab = Tab::Scan;
                    self.ask_image(PickFor::Scan);
                }
                ui.separator();
                for f in ExportFormat::ALL {
                    let keys = if f == self.export_format { "Ctrl+S" } else { "" };
                    if ui.add_enabled(self.qr.is_ok(), egui::Button::new(trf("Exportar como {0}…", &[&f.name()])).shortcut_text(keys)).clicked() {
                        ui.close_menu();
                        self.export_format = f;
                        self.save_current();
                    }
                }
                if platform::CAN_COPY_IMAGE && ui.add_enabled(self.qr.is_ok(), egui::Button::new(tr("Copiar la imagen")).shortcut_text("Ctrl+Mayús+C")).clicked() {
                    ui.close_menu();
                    self.copy_image();
                }
                ui.separator();
                if item(ui, tr("Salir").to_string(), "Alt+F4").clicked() {
                    ui.close_menu();
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button(tr("Editar"), |ui| {
                ui.set_min_width(250.0);
                if ui.add_enabled(!self.undo.is_empty(), egui::Button::new(tr("Deshacer")).shortcut_text("Ctrl+Z")).clicked() {
                    ui.close_menu();
                    self.do_undo();
                }
                if ui.add_enabled(!self.redo.is_empty(), egui::Button::new(tr("Rehacer")).shortcut_text("Ctrl+Y")).clicked() {
                    ui.close_menu();
                    self.do_redo();
                }
                ui.separator();
                if ui.add_enabled(self.qr.is_ok(), egui::Button::new(format!("✨  {}", tr("Sorpréndeme")))).clicked() {
                    ui.close_menu();
                    self.surprise();
                }
                if item(ui, tr("Volver a las reglas de la norma").to_string(), "").clicked() {
                    ui.close_menu();
                    self.rules = Rules::default();
                }
            });
            ui.menu_button(tr("Ver"), |ui| {
                ui.set_min_width(230.0);
                for t in Tab::ALL {
                    if ui.selectable_label(self.tab == t, format!("{}   {}", t.icon(), t.label())).clicked() {
                        ui.close_menu();
                        self.tab = t;
                    }
                }
                ui.separator();
                ui.menu_button(tr("Tema"), |ui| {
                    let dark = self.settings.modo_oscuro;
                    if ui.selectable_label(!dark, tr("Modo claro")).clicked() {
                        ui.close_menu();
                        self.set_dark(ui.ctx(), false);
                    }
                    if ui.selectable_label(dark, tr("Modo oscuro")).clicked() {
                        ui.close_menu();
                        self.set_dark(ui.ctx(), true);
                    }
                });
                ui.menu_button(tr("Idioma"), |ui| {
                    for l in Lang::ALL {
                        if ui.selectable_label(i18n::lang() == l, l.name()).clicked() {
                            ui.close_menu();
                            self.set_lang(l);
                        }
                    }
                });
                ui.menu_button(tr("Fondo de la vista previa"), |ui| {
                    for (bg, name) in [(PreviewBg::Light, tr("Claro")), (PreviewBg::Dark, tr("Oscuro")), (PreviewBg::Checker, tr("Cuadros"))] {
                        if ui.selectable_label(self.preview_bg == bg, name).clicked() {
                            ui.close_menu();
                            self.preview_bg = bg;
                        }
                    }
                });
            });
            ui.menu_button(tr("Ayuda"), |ui| {
                ui.set_min_width(230.0);
                if item(ui, tr("Acerca de").to_string(), "F1").clicked() {
                    ui.close_menu();
                    self.show_about = true;
                }
                if item(ui, tr("Atajos de teclado").to_string(), "").clicked() {
                    ui.close_menu();
                    self.show_about = true;
                }
                ui.separator();
                ui.hyperlink_to(tr("Código abierto en GitHub"), "https://github.com/TheXian10/SuperQR");
            });
            // A la derecha: deshacer, rehacer y tema.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (icon, tip) = if self.settings.modo_oscuro { ("☀", tr("Modo claro")) } else { ("🌙", tr("Modo oscuro")) };
                if ui.add(egui::Button::new(icon).frame(false)).on_hover_text(tip).clicked() {
                    let d = !self.settings.modo_oscuro;
                    self.set_dark(ui.ctx(), d);
                }
                ui.separator();
                if arrow_button(ui, true, !self.redo.is_empty()).on_hover_text(format!("{} (Ctrl+Y)", tr("Rehacer"))).clicked() {
                    self.do_redo();
                }
                if arrow_button(ui, false, !self.undo.is_empty()).on_hover_text(format!("{} (Ctrl+Z)", tr("Deshacer"))).clicked() {
                    self.do_undo();
                }
            });
        });
    }

    /// Empieza un diseño nuevo (diseño clásico, reglas de la norma, sin logo).
    fn new_design(&mut self) {
        self.style = preset_style(&PRESETS[0]);
        self.rules = Rules::default();
        self.clear_logo();
    }

    /// Barra de estado inferior (escritorio): lectura, datos del código y tamaño de salida.
    fn status_bar(&self, ui: &mut egui::Ui) {
        let p = pal();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (txt, col, _) = self.check_status();
            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
            ui.painter().circle_filled(r.center(), 4.0, col);
            ui.label(RichText::new(txt).small().color(col));
            if let Ok(q) = &self.qr {
                let sep = |ui: &mut egui::Ui| ui.label(RichText::new("·").small().color(p.hint));
                sep(ui);
                ui.label(RichText::new(trf("Versión {0}", &[&q.version])).small().color(p.hint));
                sep(ui);
                ui.label(RichText::new(trf("{0}×{0} módulos", &[&q.size])).small().color(p.hint));
                sep(ui);
                ui.label(RichText::new(trf("Corrección {0}", &[&q.ecc.short()])).small().color(p.hint));
                sep(ui);
                ui.label(RichText::new(trf("{0} bytes", &[&q.bytes])).small().color(p.hint));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("v{}", env!("CARGO_PKG_VERSION"))).small().color(p.hint));
                if let Some(img) = &self.preview {
                    let h = (self.export_px as f32 * img.height() as f32 / img.width() as f32).round();
                    ui.label(RichText::new(format!("{} · {} × {} px", self.export_format.name(), self.export_px, h)).small().color(p.hint));
                }
            });
        });
    }

    /// Texto, color y explicación del estado de lectura.
    fn check_status(&self) -> (String, Color32, String) {
        match &self.check {
            Check::Ok(k) => (
                format!("✔ {}", tr("Se puede leer")),
                pal().good,
                match k {
                    render::ReadKind::Camera => tr("Lo encontramos y leímos en la imagen completa, como haría la cámara de un móvil."),
                    render::ReadKind::Modules => tr("Todos los módulos se distinguen bien y el contenido se recupera. Los ojos decorados los reconocen las cámaras de los móviles actuales."),
                }
                .to_string(),
            ),
            Check::Fail(e) => (format!("✖ {}", tr("Lectura dudosa")), pal().bad, e.message().to_string()),
            Check::Pending(_) => (tr("Comprobando lectura…").to_string(), pal().hint, String::new()),
            Check::None => match &self.qr {
                Err(e) => (format!("⚠ {}", tr("Sin código")), pal().warn, e.message()),
                Ok(_) => (String::new(), pal().hint, String::new()),
            },
        }
    }

    /// Exportar, estado de lectura y propiedades del código. Es el panel derecho en el
    /// escritorio y la sección «Guardar» en el teléfono.
    fn tab_export(&mut self, ui: &mut egui::Ui) {
        let ok = self.qr.is_ok();
        let mut save = false;
        let mut copy = false;
        card(ui, tr("Exportar"), |ui| {
            ui.label(RichText::new(tr("Formato")).small().color(pal().hint));
            let items: Vec<(ExportFormat, &str)> = ExportFormat::ALL.iter().map(|f| (*f, f.name())).collect();
            segmented(ui, "formato-exportar", &items, &mut self.export_format);
            hint(ui, self.export_format.hint());
            ui.add_space(4.0);
            ui.label(RichText::new(tr("Tamaño")).small().color(pal().hint));
            egui::ComboBox::from_id_salt("tamano-exportar")
                .width(ui.available_width())
                .selected_text(format!("{} px", self.export_px))
                .show_ui(ui, |ui| {
                    for px in [256u32, 512, 768, 1024, 2048, 3000, 4096] {
                        ui.selectable_value(&mut self.export_px, px, format!("{px} px"));
                    }
                });
            if let Some(img) = &self.preview {
                let h = (self.export_px as f32 * img.height() as f32 / img.width() as f32).round();
                hint(ui, &trf("Se exportará a {0} × {1} px", &[&self.export_px, &h]));
            }
            ui.add_space(6.0);
            let w = ui.available_width();
            save = primary_btn(ui, ok, &format!("⬇  {} {}", tr("Guardar"), self.export_format.name()), Vec2::new(w, 40.0))
                .on_hover_text("Ctrl+S")
                .clicked();
            if platform::CAN_COPY_IMAGE {
                copy = ui
                    .add_enabled(ok, egui::Button::new(format!("📋  {}", tr("Copiar la imagen"))).min_size(Vec2::new(w, 34.0)))
                    .on_hover_text("Ctrl+Mayús+C")
                    .clicked();
            }
            if platform::IS_MOBILE {
                hint(ui, &trf("Se guarda en: {0}", &[&platform::sub_dir("QR").display()]));
            }
        });
        if save {
            self.save_current();
        }
        if copy {
            self.copy_image();
        }

        let mut batch = false;
        card(ui, tr("Crear varios a la vez"), |ui| {
            hint(ui, tr("Un contenido por línea (enlaces, textos…). Se crea un archivo por cada uno con el diseño, el tamaño y el formato actuales."));
            ui.add(
                egui::TextEdit::multiline(&mut self.batch_text)
                    .desired_rows(4)
                    .desired_width(ui.available_width())
                    .hint_text("https://ejemplo.com/1\nhttps://ejemplo.com/2")
                    .margin(Vec2::new(8.0, 6.0)),
            );
            let n = self.batch_text.lines().filter(|l| !l.trim().is_empty()).count();
            batch = ui
                .add_enabled(n > 0, egui::Button::new(trf("Crear {0} códigos", &[&n])).min_size(Vec2::new(ui.available_width(), 34.0)))
                .clicked();
        });
        if batch {
            self.run_batch();
        }

        let (txt, col, tip) = self.check_status();
        if !txt.is_empty() {
            card(ui, tr("Lectura"), |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 6.0, col.gamma_multiply(0.25));
                    ui.painter().circle_filled(r.center(), 3.5, col);
                    ui.label(RichText::new(&txt).color(col).strong());
                });
                if !tip.is_empty() {
                    hint(ui, &tip);
                }
            });
        }

        if let Ok(q) = &self.qr {
            let auto_mask = self.rules.mask.is_none();
            card(ui, tr("Código"), |ui| {
                prop(ui, tr("Versión"), &q.version.to_string());
                prop(ui, tr("Tamaño"), &trf("{0}×{0} módulos", &[&q.size]));
                prop(ui, tr("Corrección de errores"), &format!("{} · ≈{:.0} %", q.ecc.short(), q.ecc.recovery() * 100.0));
                prop(ui, tr("Patrón de máscara"), &format!("{} · {}", q.mask, if auto_mask { tr("elegida sola") } else { tr("fijada a mano") }));
                let modes: Vec<&str> = q.mode_desc.split(" + ").map(tr).collect();
                prop(ui, tr("Modo de codificación"), &modes.join(" + "));
                prop(ui, tr("Contenido"), &trf("{0} bytes", &[&q.bytes]));
                let fill = q.used_bits as f32 / q.capacity_bits as f32;
                ui.add_space(4.0);
                ui.label(RichText::new(trf("Capacidad usada {0} %", &[&format!("{:.0}", fill * 100.0)])).small().color(pal().hint));
                ui.add(egui::ProgressBar::new(fill.min(1.0)).desired_height(7.0).fill(ACCENT).corner_radius(4));
            });
        }
    }

    // ─────────────────────────────────────────────────── teléfono: barra, cajón y navegación

    /// Barra superior del teléfono: logotipo, título, deshacer/rehacer y menú.
    fn app_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            app_logo(ui, &self.app_icon.clone(), 26.0);
            ui.label(RichText::new(tr("Super QR")).family(bold()).size(16.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.menu_button(RichText::new("☰").size(18.0), |ui| {
                    ui.set_min_width(230.0);
                    let item = |ui: &mut egui::Ui, text: String| ui.add(egui::Button::new(text).min_size(Vec2::new(220.0, 38.0)));
                    if item(ui, format!("💾  {}", tr("Guardar diseño"))).clicked() {
                        ui.close_menu();
                        self.save_design();
                    }
                    if item(ui, format!("📂  {}", tr("Cargar diseño"))).clicked() {
                        ui.close_menu();
                        self.ask_load_design();
                    }
                    if item(ui, format!("↺  {}", tr("Nuevo"))).clicked() {
                        ui.close_menu();
                        self.new_design();
                    }
                    ui.separator();
                    let dark = self.settings.modo_oscuro;
                    if item(ui, if dark { format!("☀  {}", tr("Modo claro")) } else { format!("🌙  {}", tr("Modo oscuro")) }).clicked() {
                        ui.close_menu();
                        self.set_dark(ui.ctx(), !dark);
                    }
                    ui.menu_button(format!("🌐  {}", tr("Idioma")), |ui| {
                        for l in Lang::ALL {
                            if ui.add(egui::SelectableLabel::new(i18n::lang() == l, l.name())).clicked() {
                                ui.close_menu();
                                self.set_lang(l);
                            }
                        }
                    });
                    ui.separator();
                    if item(ui, format!("ℹ  {}", tr("Acerca de"))).clicked() {
                        ui.close_menu();
                        self.show_about = true;
                    }
                });
                if arrow_button(ui, true, !self.redo.is_empty()).clicked() {
                    self.do_redo();
                }
                if arrow_button(ui, false, !self.undo.is_empty()).clicked() {
                    self.do_undo();
                }
            });
        });
    }

    /// Las cinco secciones de la barra inferior del teléfono.
    fn phone_sections() -> [(Tab, &'static str, &'static str); 6] {
        [
            (Tab::Gallery, "✨", tr("Diseños")),
            (Tab::Content, "📝", tr("Contenido")),
            (Tab::Shapes, "🎨", tr("Estilo")),
            (Tab::Scan, "📷", tr("Leer")),
            (Tab::Rules, "⚙", tr("Reglas")),
            (Tab::Export, "⬇", tr("Guardar")),
        ]
    }

    /// La sección del teléfono a la que pertenece una pestaña (Estilo agrupa cuatro).
    fn phone_section_of(t: Tab) -> Tab {
        match t {
            Tab::Shapes | Tab::Colors | Tab::Logo | Tab::Frame => Tab::Shapes,
            other => other,
        }
    }

    /// Barra de navegación inferior (como en las apps de teléfono).
    fn bottom_nav(&mut self, ui: &mut egui::Ui) {
        let p = pal();
        let secs = Self::phone_sections();
        let w = ui.available_width() / secs.len() as f32;
        let current = Self::phone_section_of(self.tab);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (t, icon, label) in secs {
                let sel = current == t;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 58.0), egui::Sense::click());
                let on = ui.ctx().animate_bool_with_time(egui::Id::new(("nav", t as usize)), sel, 0.15);
                let icon_c = rect.center() - Vec2::new(0.0, 9.0);
                if on > 0.0 {
                    let pill = egui::Rect::from_center_size(icon_c, Vec2::new(36.0 + 24.0 * on, 30.0));
                    ui.painter().rect_filled(pill, 15.0, p.sel_fill.gamma_multiply(on));
                }
                let col = if sel { ACCENT } else { p.icon };
                ui.painter().text(icon_c, egui::Align2::CENTER_CENTER, icon, FontId::proportional(19.0), col);
                fit_label(
                    ui.painter(),
                    rect.center() + Vec2::new(0.0, 17.0),
                    label,
                    11.5,
                    if sel { bold() } else { FontFamily::Proportional },
                    if sel { ACCENT } else { p.hint },
                    rect.width() - 6.0,
                );
                if resp.clicked() {
                    if sel && self.sheet_open {
                        // Tocar otra vez la sección abierta recoge el cajón.
                        self.sheet_open = false;
                    } else {
                        self.tab = if t == Tab::Shapes && current != Tab::Shapes { self.style_tab } else if t == Tab::Shapes { self.tab } else { t };
                        self.sheet_open = true;
                    }
                }
            }
        });
    }

    /// Cuerpo del teléfono: la vista previa arriba y un cajón con las opciones que se sube,
    /// se baja o se recoge arrastrando el asa (o tocando la sección en la barra inferior).
    fn phone_body(&mut self, ui: &mut egui::Ui) {
        let p = pal();
        let full = ui.available_rect_before_wrap();
        let collapsed_h = 70.0;
        // Alto del cajón abierto, siempre dentro de la pantalla (también si es muy baja).
        let max_h = (full.height() - 120.0).max(collapsed_h);
        let open_h = (full.height() * self.sheet_frac).clamp(collapsed_h.min(max_h), max_h);
        let kb_open = self.kb_height > 0.0;
        if kb_open {
            self.sheet_open = true;
        }
        let target = (if kb_open { max_h } else if self.sheet_open { open_h } else { collapsed_h }).min(full.height().max(0.0));
        let dragging = ui.ctx().is_being_dragged(egui::Id::new("asa-cajon"));
        let sheet_h = ui.ctx().animate_value_with_time(egui::Id::new("alto-cajon"), target, if dragging { 0.0 } else { 0.2 });

        // Vista previa (llega un poco por debajo del cajón, que tiene las esquinas redondeadas).
        let preview_rect = egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, full.max.y - sheet_h + 10.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(preview_rect), |ui| {
            let size = (preview_rect.size() - Vec2::new(0.0, 10.0)).max(Vec2::ZERO);
            self.preview(ui, size);
        });

        // El cajón.
        let sheet = egui::Rect::from_min_max(egui::pos2(full.min.x, full.max.y - sheet_h), full.max);
        let painter = ui.painter();
        let top_round = egui::CornerRadius { nw: 22, ne: 22, sw: 0, se: 0 };
        for k in 1..=4 {
            let f = k as f32;
            painter.rect_filled(sheet.translate(Vec2::new(0.0, -f)), top_round, p.shadow.gamma_multiply(0.12));
        }
        painter.rect_filled(sheet, top_round, p.card);

        // Asa para arrastrar.
        let handle = egui::Rect::from_min_size(sheet.min, Vec2::new(sheet.width(), 24.0));
        let hresp = ui.interact(handle, egui::Id::new("asa-cajon"), egui::Sense::click_and_drag());
        ui.painter().rect_filled(egui::Rect::from_center_size(handle.center(), Vec2::new(40.0, 5.0)), 3.0, p.hint.gamma_multiply(0.45));
        if hresp.dragged() {
            if !self.sheet_open {
                self.sheet_open = true;
                self.sheet_frac = (collapsed_h / full.height()).max(0.12);
            }
            self.sheet_frac = (self.sheet_frac - hresp.drag_delta().y / full.height()).clamp(0.1, 0.92);
        }
        if hresp.drag_stopped() {
            if self.sheet_frac < 0.3 {
                self.sheet_open = false;
                self.sheet_frac = 0.58;
            } else if self.sheet_frac > 0.8 {
                self.sheet_frac = 0.88;
            }
        }
        if hresp.clicked() {
            self.sheet_open = !self.sheet_open;
        }

        let inner = egui::Rect::from_min_max(egui::pos2(sheet.min.x + 14.0, handle.max.y), egui::pos2(sheet.max.x - 14.0, sheet.max.y - 2.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_clip_rect(inner.intersect(ui.clip_rect()));
            // Cabecera del cajón: icono, título y, recogido, la lectura y «Guardar».
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(32.0), egui::Sense::hover());
                let sec = Self::phone_section_of(self.tab);
                let (icon, label) = Self::phone_sections().iter().find(|s| s.0 == sec).map(|s| (s.1, s.2)).unwrap_or(("", ""));
                ui.painter().rect_filled(r, 9.0, ACCENT.gamma_multiply(0.14));
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, icon, FontId::proportional(16.0), ACCENT);
                ui.label(RichText::new(label).family(bold()).size(17.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if chevron_button(ui, !self.sheet_open).clicked() {
                        self.sheet_open = !self.sheet_open;
                    }
                    if !self.sheet_open {
                        if primary_btn(ui, self.qr.is_ok(), &format!("⬇ {}", tr("Guardar")), Vec2::new(0.0, 32.0)).clicked() {
                            self.save_current();
                        }
                        let (txt, col, tip) = self.check_status();
                        if !txt.is_empty() {
                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                            ui.painter().circle_filled(r.center(), 7.0, col.gamma_multiply(0.25));
                            ui.painter().circle_filled(r.center(), 4.0, col);
                            resp.on_hover_text(format!("{txt}\n{tip}"));
                        }
                    }
                });
            });
            if !self.sheet_open {
                return;
            }
            ui.add_space(4.0);
            // En «Estilo», un selector para sus cuatro partes.
            if Self::phone_section_of(self.tab) == Tab::Shapes {
                let items = [(Tab::Shapes, tr("Formas")), (Tab::Colors, tr("Colores")), (Tab::Logo, tr("Logo")), (Tab::Frame, tr("Marco"))];
                segmented(ui, "estilo", &items, &mut self.tab);
                self.style_tab = self.tab;
                ui.add_space(4.0);
            }
            egui::ScrollArea::vertical().id_salt(("cajon", self.tab as usize)).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(ui.available_width() - 2.0);
                self.options_body(ui);
                ui.add_space(8.0);
                // Con el teclado abierto, el campo en el que se escribe se mueve a la vista.
                if kb_open {
                    if let Some(r) = self.focus_rect {
                        let clip = ui.clip_rect();
                        if (r.bottom() > clip.bottom() - 6.0 || r.top() < clip.top()) && r.height() < clip.height() {
                            ui.scroll_to_rect(r, Some(egui::Align::Center));
                        }
                    }
                }
            });
        });
        ui.allocate_rect(full, egui::Sense::hover());
    }

    // ─────────────────────────────────────────────────── pestañas

    fn tab_gallery(&mut self, ui: &mut egui::Ui) {
        if self.qr.is_err() {
            warn(ui, tr("Escribe un contenido válido para ver las miniaturas."));
            return;
        }
        self.refresh_thumbs(ui.ctx());
        if primary_btn(ui, true, &format!("✨  {}", tr("Sorpréndeme")), Vec2::new(ui.available_width(), 40.0))
            .on_hover_text(tr("Crea un diseño al azar que se pueda leer"))
            .clicked()
        {
            self.surprise();
        }
        ui.add_space(4.0);
        let mut cats: Vec<(Option<Cat>, &str)> = vec![(None, tr("Todos"))];
        cats.extend(Cat::ALL.iter().map(|c| (Some(*c), tr(c.label()))));
        segmented(ui, "categorias", &cats, &mut self.gallery_cat);
        ui.add_space(6.0);
        let p = pal();
        let gap = 10.0;
        let avail = ui.available_width();
        let cols = ((avail + gap) / 118.0).floor().max(2.0) as usize;
        let cell = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
        // Miniaturas con tantos píxeles como se ven (en pasos de 16 para no rehacerlas siempre).
        let want = ((((cell - 16.0) * ui.ctx().pixels_per_point()) / 16.0).ceil() * 16.0).clamp(96.0, 480.0) as u32;
        if want != self.thumb_px {
            self.thumb_px = want;
            self.refresh_thumbs(ui.ctx());
        }
        let mut chosen = None;
        egui::Grid::new("galeria").spacing([gap, gap]).show(ui, |ui| {
            let shown = PRESETS
                .iter()
                .enumerate()
                .filter(|(_, p)| self.gallery_cat.is_none_or(|c| p.cat == c));
            for (pos, (i, preset)) in shown.enumerate() {
                let st = preset_style(preset);
                let sel = self.style == st;
                let (slot, resp) = ui.allocate_exact_size(Vec2::new(cell, cell + 24.0), egui::Sense::click());
                let hover = resp.hovered();
                let lift = ui.ctx().animate_bool_with_time(egui::Id::new(("tarjeta", i)), hover, 0.12);
                let rect = slot.translate(Vec2::new(0.0, -3.0 * lift));
                let painter = ui.painter().with_clip_rect(slot.expand(8.0));
                if lift > 0.0 {
                    for k in 1..=3 {
                        let f = k as f32;
                        painter.rect_filled(rect.expand(f).translate(Vec2::new(0.0, 2.0 + f * 1.5)), 14.0 + f, p.shadow.gamma_multiply(0.25 * lift));
                    }
                }
                painter.rect_filled(rect, 14.0, if sel { p.sel_fill } else { p.card });
                painter.rect_stroke(
                    rect,
                    14.0,
                    Stroke::new(if sel { 2.0f32 } else { 1.0 }, if sel { ACCENT } else if hover { ACCENT.gamma_multiply(0.6) } else { p.card_stroke }),
                    egui::StrokeKind::Inside,
                );
                if let Some(tex) = self.thumbs.get(i) {
                    let ts = tex.size_vec2();
                    let room = Vec2::new(cell - 16.0, cell - 12.0);
                    let k = (room.x / ts.x).min(room.y / ts.y);
                    let r = egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 8.0 + room.y * 0.5), ts * k);
                    painter.image(tex.id(), r, full_uv(), Color32::WHITE);
                }
                fit_label(&painter, egui::pos2(rect.center().x, rect.bottom() - 13.0), tr(preset.name), 13.0, FontFamily::Proportional, if sel { ACCENT } else { p.text }, rect.width() - 10.0);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    chosen = Some(st);
                }
                if (pos + 1) % cols == 0 {
                    ui.end_row();
                }
            }
        });
        if let Some(mut st) = chosen {
            // Se conservan el logo y sus ajustes al cambiar de diseño.
            st.logo_size = self.style.logo_size;
            st.logo_clear = self.style.logo_clear;
            st.logo_padding = self.style.logo_padding;
            st.logo_bg = self.style.logo_bg;
            st.logo_round = self.style.logo_round;
            self.style = st;
        }
    }

    fn tab_content(&mut self, ui: &mut egui::Ui) {
        card(ui, tr("¿Qué quieres que abra el QR?"), |ui| {
            let items: Vec<(Kind, &str, &str)> = Kind::ALL.iter().map(|k| (*k, k.icon(), tr(k.label()))).collect();
            icon_tiles(ui, &items, &mut self.content.kind);
        });
        let c = &mut self.content;
        card(ui, tr("Datos"), |ui| {
            let w = ui.available_width().min(420.0);
            // Un campo de una línea con su nombre encima.
            let field = |ui: &mut egui::Ui, label: &str, v: &mut String, hint: &str| {
                ui.label(RichText::new(label).color(pal().hint).small());
                let r = ui.add(egui::TextEdit::singleline(v).hint_text(hint).desired_width(w).margin(Vec2::new(8.0, 6.0)));
                if FORCE_FOCUS.swap(false, Ordering::Relaxed) {
                    r.request_focus();
                }
            };
            let area = |ui: &mut egui::Ui, label: &str, v: &mut String, rows: usize| {
                ui.label(RichText::new(label).color(pal().hint).small());
                ui.add(egui::TextEdit::multiline(v).desired_rows(rows).desired_width(w).margin(Vec2::new(8.0, 6.0)));
            };
            match c.kind {
                Kind::Text => area(ui, tr("Texto"), &mut c.text, 5),
                Kind::Url => field(ui, tr("Dirección web"), &mut c.url, "https://..."),
                Kind::Wifi => {
                    field(ui, tr("Nombre de la red"), &mut c.wifi_ssid, "SSID");
                    ui.label(RichText::new(tr("Seguridad")).color(pal().hint).small());
                    ui.horizontal_wrapped(|ui| {
                        for (v, l) in [(WifiSec::Wpa, "WPA/WPA2/WPA3"), (WifiSec::Wep, "WEP"), (WifiSec::Open, tr("Abierta"))] {
                            if pill(ui, l, c.wifi_sec == v).clicked() {
                                c.wifi_sec = v;
                            }
                        }
                    });
                    if c.wifi_sec != WifiSec::Open {
                        field(ui, tr("Contraseña"), &mut c.wifi_pass, "");
                    }
                    toggle(ui, &mut c.wifi_hidden, tr("Red oculta"));
                }
                Kind::Contact => {
                    field(ui, tr("Nombre"), &mut c.c_name, "");
                    field(ui, tr("Apellidos"), &mut c.c_surname, "");
                    field(ui, tr("Teléfono"), &mut c.c_phone, "+34 ...");
                    field(ui, tr("Correo"), &mut c.c_email, "");
                    field(ui, tr("Empresa"), &mut c.c_org, tr("opcional"));
                    field(ui, tr("Cargo"), &mut c.c_title, tr("opcional"));
                    field(ui, tr("Web"), &mut c.c_web, tr("opcional"));
                    field(ui, tr("Dirección"), &mut c.c_address, tr("opcional"));
                }
                Kind::Email => {
                    field(ui, tr("Para"), &mut c.mail_to, "correo@...");
                    field(ui, tr("Asunto"), &mut c.mail_subject, tr("opcional"));
                    area(ui, tr("Mensaje"), &mut c.mail_body, 3);
                }
                Kind::Phone => field(ui, tr("Número"), &mut c.phone, "+34 ..."),
                Kind::Sms => {
                    field(ui, tr("Número"), &mut c.phone, "+34 ...");
                    area(ui, tr("Mensaje"), &mut c.sms_msg, 3);
                }
                Kind::WhatsApp => {
                    field(ui, tr("Número (con prefijo)"), &mut c.phone, "34600000000");
                    area(ui, tr("Mensaje"), &mut c.wa_msg, 3);
                }
                Kind::Location => {
                    field(ui, tr("Latitud"), &mut c.lat, "40.4168");
                    field(ui, tr("Longitud"), &mut c.lon, "-3.7038");
                }
                Kind::Event => {
                    field(ui, tr("Título"), &mut c.ev_title, "");
                    field(ui, tr("Lugar"), &mut c.ev_place, tr("opcional"));
                    field(ui, tr("Empieza"), &mut c.ev_start, tr("AAAA-MM-DD HH:MM"));
                    field(ui, tr("Termina"), &mut c.ev_end, tr("AAAA-MM-DD HH:MM"));
                    area(ui, tr("Descripción"), &mut c.ev_desc, 2);
                }
            }
        });
        // Historial de contenidos recientes.
        let mut restore: Option<Content> = None;
        let mut clear_hist = false;
        if !self.history.is_empty() {
            card(ui, tr("Recientes"), |ui| {
                for (i, c) in self.history.iter().take(8).enumerate() {
                    let text: String = c.payload().replace('\n', " ").chars().take(60).collect();
                    let label = format!("{}  {}", c.kind.icon(), text);
                    if ui
                        .add(egui::Button::new(RichText::new(label)).truncate().min_size(Vec2::new(ui.available_width(), 34.0)))
                        .on_hover_text(tr("Usar este contenido otra vez"))
                        .clicked()
                    {
                        restore = Some(self.history[i].clone());
                    }
                }
                clear_hist = ui.small_button(tr("Borrar historial")).clicked();
            });
        }
        if let Some(c) = restore {
            self.content = c;
        }
        if clear_hist {
            self.history.clear();
            save_history(&self.history);
        }
        egui::CollapsingHeader::new(tr("Ver el texto exacto que llevará el QR")).show(ui, |ui| {
            let mut p = self.content.payload();
            ui.add(
                egui::TextEdit::multiline(&mut p)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY)
                    .interactive(false)
                    .code_editor(),
            );
            hint(ui, &trf("{0} caracteres · {1} bytes", &[&p.chars().count(), &p.len()]));
        });
    }

    fn tab_shapes(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.style;
        let icons = &self.icons;
        card(ui, tr("Forma de los módulos"), |ui| {
            let items: Vec<_> = ModuleShape::ALL
                .iter()
                .zip(&icons.modules)
                .map(|(m, t)| (*m, t.id(), tr(m.label())))
                .collect();
            tile_picker(ui, &items, &mut s.module_shape);
            ui.add_space(4.0);
            slider_row(ui, tr("Tamaño del módulo"), |ui| {
                ui.add(egui::Slider::new(&mut s.module_scale, 0.5..=1.0).custom_formatter(|v, _| format!("{:.0} %", v * 100.0)))
            });
            hint(ui, tr("Más pequeño deja huecos entre módulos (más ligero), pero cuesta un poco más de leer."));
        });
        card(ui, tr("Marco de los ojos (esquinas)"), |ui| {
            let items: Vec<_> = EyeFrame::ALL.iter().zip(&icons.frames).map(|(m, t)| (*m, t.id(), tr(m.label()))).collect();
            tile_picker(ui, &items, &mut s.eye_frame);
        });
        card(ui, tr("Centro de los ojos"), |ui| {
            let items: Vec<_> = EyeBall::ALL.iter().zip(&icons.balls).map(|(m, t)| (*m, t.id(), tr(m.label()))).collect();
            tile_picker(ui, &items, &mut s.eye_ball);
        });
        card(ui, tr("Esquinas del fondo"), |ui| {
            slider_row(ui, tr("Redondeo"), |ui| ui.add(egui::Slider::new(&mut s.bg_radius, 0.0..=8.0)));
        });
    }

    fn tab_colors(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.style;
        card(ui, tr("Color del código"), |ui| {
            fill_editor(ui, "fg", &mut s.fg, false, &FG_SWATCHES);
        });
        card(ui, tr("Color de los ojos"), |ui| {
            toggle(ui, &mut s.eyes_custom, tr("Usar colores propios para los ojos"));
            if s.eyes_custom {
                ui.horizontal(|ui| {
                    ui.label(tr("Marco"));
                    color_btn(ui, &mut s.eye_frame_color);
                    ui.add_space(16.0);
                    ui.label(tr("Centro"));
                    color_btn(ui, &mut s.eye_ball_color);
                });
            }
        });
        card(ui, tr("Fondo"), |ui| {
            fill_editor(ui, "bg", &mut s.bg, true, &BG_SWATCHES);
        });
        card(ui, tr("Legibilidad"), |ui| {
            if ui.button(tr("Intercambiar código y fondo")).clicked() && s.bg.mode != FillMode::Transparent {
                std::mem::swap(&mut s.fg, &mut s.bg);
            }
            contrast_notes(ui, s);
        });
    }

    fn tab_logo(&mut self, ui: &mut egui::Ui) {
        let mut ask = false;
        let mut sample = false;
        let mut remove = false;
        card(ui, tr("Logo en el centro"), |ui| {
            ui.horizontal_wrapped(|ui| {
                ask = primary_btn(ui, true, &format!("📂  {}", tr("Elegir imagen…")), Vec2::new(0.0, 34.0)).clicked();
                sample = ui.button(format!("⭐ {}", tr("Logo de ejemplo"))).clicked();
                if self.logo.is_some() {
                    remove = ui.button(format!("✖ {}", tr("Quitar"))).clicked();
                }
            });
            if self.logo.is_some() {
                hint(ui, &trf("Imagen: {0}", &[&self.logo_name]));
            } else {
                hint(ui, tr("Puedes poner tu logo o una imagen (PNG con transparencia queda mejor)."));
            }
            if platform::IS_MOBILE {
                hint(ui, &trf("En el móvil, copia tus imágenes a esta carpeta: {0}", &[&platform::sub_dir("Logos").display()]));
            }
        });
        // Colores y forma del icono.
        if self.logo_icon.is_some() {
            card(ui, tr("Color del logo"), |ui| {
                hint(ui, tr("El logo tiene sus propios colores: cambiarlos no afecta al código."));
                let items = [
                    (render::IconShape::Circle, tr("Círculo")),
                    (render::IconShape::Rounded, tr("Cuadrado redondeado")),
                    (render::IconShape::None, tr("Sin fondo")),
                ];
                segmented(ui, "forma-icono", &items, &mut self.icon_shape);
                ui.add_space(4.0);
                let fondo = if self.icon_shape == render::IconShape::None { tr("Color del símbolo") } else { tr("Fondo") };
                toggle(ui, &mut self.icon_follow, tr("Usar el color del código"));
                if !self.icon_follow {
                    ui.horizontal(|ui| {
                        ui.label(fondo);
                        color_btn(ui, &mut self.icon_bg);
                    });
                    swatches(ui, &FG_SWATCHES, &mut self.icon_bg);
                }
                if self.icon_shape != render::IconShape::None {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(tr("Símbolo"));
                        color_btn(ui, &mut self.icon_fg);
                    });
                    swatches(ui, &ICON_FG_SWATCHES, &mut self.icon_fg);
                }
            });
        } else if self.logo_original.is_some() {
            card(ui, tr("Color de la imagen"), |ui| {
                toggle(ui, &mut self.img_tint, tr("Pintar mi imagen de un solo color"));
                hint(ui, tr("Útil para logos de un color: las zonas claras se vuelven transparentes."));
                if self.img_tint {
                    ui.horizontal(|ui| {
                        ui.label(tr("Color"));
                        color_btn(ui, &mut self.img_tint_color);
                    });
                    swatches(ui, &FG_SWATCHES, &mut self.img_tint_color);
                }
            });
        }
        // Iconos listos, ya con los colores y la forma elegidos.
        let mut picked_icon = None;
        let bg = if self.icon_follow { self.style.fg.c1 } else { self.icon_bg };
        let (bgc, fgc) = (Color32::from_rgb(bg[0], bg[1], bg[2]), Color32::from_rgb(self.icon_fg[0], self.icon_fg[1], self.icon_fg[2]));
        let shape = self.icon_shape;
        let current_icon = self.logo_icon;
        card(ui, tr("Iconos listos"), |ui| {
            hint(ui, tr("Toca uno para ponerlo en el centro. Arriba eliges sus colores y su forma."));
            let gap = 8.0;
            let avail = ui.available_width();
            let cols = ((avail + gap) / (58.0 + gap)).floor().max(4.0);
            let side = ((avail - gap * (cols - 1.0)) / cols).floor();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                for (icon, tex) in render::LogoIcon::ALL.iter().zip(&self.icons.logos) {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::click());
                    let painter = ui.painter();
                    let sel = current_icon == Some(*icon);
                    let r = rect.shrink(5.0);
                    let glyph_col = if shape == render::IconShape::None { bgc } else { fgc };
                    match shape {
                        render::IconShape::Circle => { painter.circle_filled(r.center(), r.width() * 0.5, bgc); }
                        render::IconShape::Rounded => { painter.rect_filled(r, r.width() * 0.23, bgc); }
                        render::IconShape::None => { painter.rect_filled(r, r.width() * 0.23, pal().field); }
                    }
                    let glyph_rect = if shape == render::IconShape::None { r.shrink(r.width() * 0.14) } else { r.shrink(r.width() * 0.2) };
                    painter.image(tex.id(), glyph_rect, full_uv(), glyph_col);
                    if sel || resp.hovered() {
                        painter.rect_stroke(rect.shrink(1.0), 12.0, Stroke::new(2.0f32, if sel { ACCENT } else { ACCENT.gamma_multiply(0.5) }), egui::StrokeKind::Inside);
                    }
                    let resp = resp.on_hover_text(tr(icon.label())).on_hover_cursor(egui::CursorIcon::PointingHand);
                    if resp.clicked() {
                        picked_icon = Some(*icon);
                    }
                }
            });
        });
        if let Some(icon) = picked_icon {
            self.set_icon_logo(icon);
            self.style.logo_round = false;
            self.style.logo_bg = LogoBg::Circle;
        }
        if ask {
            self.ask_logo();
        }
        if sample {
            self.set_logo(render::sample_logo(), tr("ejemplo").into());
        }
        if remove {
            self.clear_logo();
        }
        if self.logo.is_none() {
            return;
        }
        let s = &mut self.style;
        card(ui, tr("Tamaño y espacio"), |ui| {
            toggle(ui, &mut s.logo_round, tr("Recortar el logo en círculo"));
            slider_row(ui, tr("Tamaño"), |ui| {
                ui.add(egui::Slider::new(&mut s.logo_size, 0.1..=0.35).custom_formatter(|v, _| format!("{:.0} %", v * 100.0)))
            });
            toggle(ui, &mut s.logo_clear, tr("Quitar los módulos que quedan debajo del logo"));
            slider_row(ui, tr("Espacio alrededor"), |ui| ui.add(egui::Slider::new(&mut s.logo_padding, 0.0..=3.0)));
        });
        card(ui, tr("Fondo del logo"), |ui| {
            ui.horizontal_wrapped(|ui| {
                for b in LogoBg::ALL {
                    if pill(ui, tr(b.label()), s.logo_bg == b).clicked() {
                        s.logo_bg = b;
                    }
                }
            });
            if s.logo_bg != LogoBg::None {
                ui.horizontal(|ui| {
                    ui.label(tr("Color"));
                    color_btn(ui, &mut s.logo_bg_color);
                });
            }
        });
        if let Ok(q) = &self.qr {
            let pad = if s.logo_clear { s.logo_padding * 2.0 } else { 0.0 };
            let covered = ((s.logo_size * q.size as f32 + pad) / q.size as f32).powi(2);
            card(ui, tr("Legibilidad"), |ui| {
                ui.label(trf(
                    "El logo tapa ≈{0} % del código. Con corrección {1} se aguanta hasta ≈{2} %.",
                    &[&format!("{:.0}", covered * 100.0), &q.ecc.short(), &format!("{:.0}", q.ecc.recovery() * 100.0)],
                ));
                if covered > q.ecc.recovery() * 0.75 {
                    warn(ui, tr("El logo es grande para este nivel de corrección: hazlo más pequeño o sube la corrección a H."));
                }
            });
        }
    }

    fn tab_frame(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.style;
        card(ui, tr("Estilo del marco"), |ui| {
            ui.horizontal_wrapped(|ui| {
                for f in FrameStyle::ALL {
                    if pill(ui, tr(f.label()), s.frame == f).clicked() {
                        s.frame = f;
                    }
                }
            });
            if s.frame == FrameStyle::None {
                hint(ui, tr("Añade una etiqueta como «ESCANÉAME» para invitar a la gente a usarlo."));
            }
        });
        if s.frame == FrameStyle::None {
            return;
        }
        card(ui, tr("Texto"), |ui| {
            ui.add(egui::TextEdit::singleline(&mut s.frame_text).desired_width(ui.available_width().min(360.0)).margin(Vec2::new(8.0, 6.0)));
            ui.horizontal_wrapped(|ui| {
                for t in FRAME_TEXTS {
                    let t = tr(t);
                    if ui.small_button(t).clicked() {
                        s.frame_text = t.into();
                    }
                }
            });
            if s.frame_text.trim().is_empty() && s.frame != FrameStyle::Border {
                hint(ui, tr("Escribe un texto para que aparezca la etiqueta."));
            }
            slider_row(ui, tr("Tamaño del texto"), |ui| ui.add(egui::Slider::new(&mut s.frame_text_size, 0.04..=0.16).show_value(false)));
        });
        card(ui, tr("Colores"), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Marco"));
                color_btn(ui, &mut s.frame_color);
                ui.add_space(16.0);
                ui.label(tr("Texto"));
                color_btn(ui, &mut s.frame_text_color);
            });
            if s.frame == FrameStyle::Border {
                slider_row(ui, tr("Grosor del borde"), |ui| ui.add(egui::Slider::new(&mut s.frame_width, 0.5..=6.0)));
            }
            if s.frame == FrameStyle::Visor {
                hint(ui, tr("En el visor, las esquinas y el texto usan el color del marco."));
            }
        });
    }

    fn tab_rules(&mut self, ui: &mut egui::Ui) {
        let r = &mut self.rules;
        card(ui, tr("Corrección de errores"), |ui| {
            hint(ui, tr("Cuanto más alta, más daño o decoración aguanta el código, pero tendrá más cuadritos."));
            let items: Vec<(Ecc, &str)> = Ecc::ALL.iter().map(|e| (*e, e.short())).collect();
            segmented(ui, "correccion", &items, &mut r.ecc);
            ui.label(RichText::new(tr(r.ecc.label())).color(ACCENT).strong());
            toggle(ui, &mut r.boost_ecc, tr("Subirla automáticamente si cabe sin agrandar el código"));
        });
        card(ui, tr("Versión (tamaño)"), |ui| {
            hint(ui, tr("La versión 1 tiene 21×21 módulos y cada versión suma 4 (la 40 tiene 177×177). Se usa la más pequeña donde quepa el contenido."));
            slider_row(ui, tr("Mínima"), |ui| ui.add(egui::Slider::new(&mut r.min_version, 1..=40)));
            slider_row(ui, tr("Máxima"), |ui| ui.add(egui::Slider::new(&mut r.max_version, 1..=40)));
            if r.min_version > r.max_version {
                r.max_version = r.min_version;
            }
        });
        card(ui, tr("Patrón de máscara"), |ui| {
            hint(ui, tr("La norma prueba 8 máscaras y elige la que evita zonas confusas. Puedes fijar una a mano."));
            let names: Vec<String> = (0..8u8).map(|m| m.to_string()).collect();
            let mut items: Vec<(Option<u8>, &str)> = vec![(None, tr("Automática"))];
            items.extend((0..8u8).map(|m| (Some(m), names[m as usize].as_str())));
            segmented(ui, "mascara", &items, &mut r.mask);
        });
        card(ui, tr("Modo de codificación"), |ui| {
            egui::ComboBox::from_id_salt("modo")
                .width(ui.available_width().min(330.0))
                .selected_text(tr(r.mode.label()))
                .show_ui(ui, |ui| {
                    for m in EncMode::ALL {
                        ui.selectable_value(&mut r.mode, m, tr(m.label()));
                    }
                });
            toggle(ui, &mut r.eci_utf8, tr("Marcar el texto como UTF-8 (ECI 26) para tildes y emojis"))
                .on_hover_text(tr("Ayuda a algunos lectores con caracteres especiales. Casi todos los móviles ya entienden UTF-8 sin esto."));
        });
        card(ui, tr("Zona silenciosa (margen)"), |ui| {
            hint(ui, tr("La norma pide 4 módulos de margen libre alrededor. Menos puede fallar en algunos lectores."));
            slider_row(ui, tr("Margen"), |ui| ui.add(egui::Slider::new(&mut r.quiet_zone, 0..=10)));
            if r.quiet_zone < 2 {
                warn(ui, tr("Con menos de 2 módulos de margen algunos lectores no lo detectan."));
            }
        });
        if ui.button(format!("↺  {}", tr("Volver a las reglas de la norma"))).clicked() {
            *r = Rules::default();
        }
    }

    // ─────────────────────────────────────────────────── vista previa, información y guardar

    /// Barra encima de la vista previa: título, tamaño de exportación y fondo de la vista.
    fn preview_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Vista previa")).family(bold()).size(15.0));
            let narrow = ui.available_width() < 520.0;
            if let (Some(img), false) = (&self.preview, narrow) {
                let h = (self.export_px as f32 * img.height() as f32 / img.width() as f32).round();
                ui.label(RichText::new(trf("Se exportará a {0} × {1} px", &[&self.export_px, &h])).small().color(pal().hint));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Fondo sobre el que se ve la vista previa.
                let items = [(PreviewBg::Light, tr("Claro")), (PreviewBg::Dark, tr("Oscuro")), (PreviewBg::Checker, tr("Cuadros"))];
                ui.scope(|ui| {
                    ui.set_max_width(260.0);
                    segmented(ui, "fondo-vista", &items, &mut self.preview_bg);
                })
                .response
                .on_hover_text(tr("Fondo de la vista previa"));
            });
        });
    }

    /// Dibuja la vista previa del QR dentro de un rectángulo de `size` puntos.
    fn preview(&mut self, ui: &mut egui::Ui, size: Vec2) {
        let size = size.max(Vec2::ZERO);
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        if size.x < 40.0 || size.y < 40.0 {
            return;
        }
        let pl = pal();
        // Fondo de "mesa de trabajo" con una rejilla de puntos muy suave.
        {
            let p = ui.painter_at(rect);
            let dot = if DARK.load(Ordering::Relaxed) { Color32::from_white_alpha(14) } else { Color32::from_black_alpha(16) };
            let step = 22.0;
            let mut y = rect.top() + step * 0.5;
            while y < rect.bottom() {
                let mut x = rect.left() + step * 0.5;
                while x < rect.right() {
                    p.circle_filled(egui::pos2(x, y), 1.0, dot);
                    x += step;
                }
                y += step;
            }
        }
        match (&self.qr, &self.tex) {
            (Ok(_), Some(tex)) => {
                let ts = tex.size_vec2();
                let aspect = ts.y / ts.x;
                let dw = (size.x - 56.0).min((size.y - 56.0) / aspect).min(900.0).max(60.0);
                let img_rect = egui::Rect::from_center_size(rect.center(), Vec2::new(dw, dw * aspect));
                // Se pide una vista previa con tantos píxeles como se ven (en pasos, para
                // no redibujar con cada pequeño cambio de tamaño de la ventana).
                let want = ((dw * ui.ctx().pixels_per_point() / 32.0).ceil() * 32.0).clamp(128.0, 2048.0) as u32;
                if want != self.preview_px {
                    self.preview_px = want;
                    ui.ctx().request_repaint();
                }
                let p = ui.painter();
                // Sombra suave en capas.
                for i in 1..=5 {
                    let f = i as f32;
                    p.rect_filled(img_rect.expand(12.0 + f * 2.0).translate(Vec2::new(0.0, 5.0 + f)), 18.0 + f, pl.shadow.gamma_multiply(0.28));
                }
                let paper = match self.preview_bg {
                    PreviewBg::Dark => Color32::from_rgb(26, 27, 34),
                    _ => Color32::WHITE,
                };
                p.rect_filled(img_rect.expand(14.0), 16.0, paper);
                // Tablero: siempre en el modo «Cuadros», y en los demás si el fondo es transparente.
                let checker = self.preview_bg == PreviewBg::Checker || self.style.bg.mode == FillMode::Transparent;
                if checker {
                    let cell = 10.0;
                    let dark_cell = if self.preview_bg == PreviewBg::Dark { Color32::from_rgb(40, 41, 50) } else { pl.checker };
                    let mut y = img_rect.top();
                    let mut row = 0;
                    while y < img_rect.bottom() {
                        let mut x = img_rect.left();
                        let mut col = row;
                        while x < img_rect.right() {
                            if col % 2 == 0 {
                                let r = egui::Rect::from_min_max(
                                    egui::pos2(x, y),
                                    egui::pos2((x + cell).min(img_rect.right()), (y + cell).min(img_rect.bottom())),
                                );
                                p.rect_filled(r, 0.0, dark_cell);
                            }
                            x += cell;
                            col += 1;
                        }
                        y += cell;
                        row += 1;
                    }
                }
                p.image(tex.id(), img_rect, full_uv(), Color32::WHITE);
            }
            (Err(e), _) => {
                let p = ui.painter();
                let r = egui::Rect::from_center_size(rect.center(), Vec2::new((size.x - 48.0).min(420.0), 120.0));
                p.rect_filled(r, 16.0, pl.card);
                p.rect_stroke(r, 16.0, Stroke::new(1.0f32, pl.card_stroke), egui::StrokeKind::Inside);
                let galley = ui.painter().layout(format!("⚠  {}", e.message()), FontId::proportional(15.0), pl.bad, r.width() - 32.0);
                let pos = r.center() - galley.size() * 0.5;
                ui.painter().galley(pos, galley, pl.bad);
            }
            _ => {}
        }
    }



    /// Guarda en el formato elegido.
    fn save_current(&mut self) {
        if self.qr.is_err() {
            return;
        }
        match self.export_format {
            ExportFormat::Png => self.save_png(),
            ExportFormat::Svg => self.save_svg(),
            ExportFormat::Jpg => self.save_jpg(),
        }
    }

    /// Ventana «Acerca de»: versión, qué hace, atajos de teclado y enlace al código.
    fn about_window(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        let mut open = true;
        egui::Window::new(tr("Acerca de"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(360.0f32.min(ctx.screen_rect().width() - 56.0));
                ui.horizontal(|ui| {
                    ui.image((self.app_icon.id(), Vec2::splat(56.0)));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(tr("Super QR")).family(bold()).size(20.0));
                        ui.label(RichText::new(trf("Versión {0}", &[&env!("CARGO_PKG_VERSION")])).color(pal().hint));
                    });
                });
                ui.add_space(6.0);
                ui.label(tr("Crea códigos QR bonitos sin internet, con todas las reglas de la norma."));
                ui.add_space(8.0);
                ui.label(RichText::new(tr("Atajos de teclado")).family(bold()));
                egui::Grid::new("atajos").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
                    for (k, what) in [
                        ("Ctrl+S", tr("Guardar la imagen")),
                        ("Ctrl+Mayús+C", tr("Copiar la imagen")),
                        ("Ctrl+Z", tr("Deshacer")),
                        ("Ctrl+Y", tr("Rehacer")),
                        ("Ctrl+O", tr("Cargar diseño")),
                        ("Ctrl+Mayús+S", tr("Guardar diseño")),
                        ("F1", tr("Acerca de")),
                    ] {
                        ui.label(RichText::new(k).monospace().color(ACCENT));
                        ui.label(what);
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new(tr("Licencia")).family(bold()));
                ui.label("MIT · © 2026 TheXian10");
                hint(ui, tr("Puedes usar, copiar, modificar y compartir este programa libremente, conservando el aviso de copyright."));
                egui::CollapsingHeader::new(tr("Componentes de terceros")).show(ui, |ui| {
                    egui::Grid::new("terceros").num_columns(2).spacing([16.0, 4.0]).show(ui, |ui| {
                        for (name, lic) in THIRD_PARTY {
                            ui.label(*name);
                            ui.label(RichText::new(*lic).small().color(pal().hint));
                            ui.end_row();
                        }
                    });
                });
                ui.add_space(8.0);
                ui.hyperlink_to(format!("🔗 {}", tr("Código abierto en GitHub")), "https://github.com/TheXian10/SuperQR");
            });
        if !open {
            self.show_about = false;
        }
    }

    /// Mensaje breve flotante.
    fn show_toast(&mut self, ctx: &egui::Context) {
        let Some(t) = &self.toast else { return };
        let age = t.since.elapsed();
        if age > Duration::from_secs(6) {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(16));
        let phone = platform::phone_mode() || ctx.screen_rect().width() < COMPACT_WIDTH;
        let col = if t.ok { pal().good } else { pal().bad };
        let secs = age.as_secs_f32();
        let alpha = (secs / 0.18).min(1.0) * ((6.0 - secs) / 0.4).clamp(0.0, 1.0);
        let lift = (1.0 - (secs / 0.18).min(1.0)) * 12.0;
        egui::Area::new(egui::Id::new("aviso"))
            .anchor(
                if phone { egui::Align2::CENTER_BOTTOM } else { egui::Align2::RIGHT_BOTTOM },
                Vec2::new(if phone { 0.0 } else { -20.0 }, -self.toast_bottom + lift),
            )
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.multiply_opacity(alpha);
                egui::Frame::new()
                    .fill(pal().card)
                    .stroke(Stroke::new(1.0f32, col.gamma_multiply(0.6)))
                    .corner_radius(12)
                    .shadow(egui::Shadow { offset: [0, 6], blur: 18, spread: 0, color: pal().shadow })
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.set_max_width(420.0f32.min(ctx.screen_rect().width() - 40.0));
                        ui.label(RichText::new(format!("{}  {}", if t.ok { "✔" } else { "⚠" }, t.text)).color(col));
                    });
            });
    }

    /// En el móvil: ventana con los archivos de la carpeta de la app para elegir uno.
    fn file_list_window(&mut self, ctx: &egui::Context) {
        let Some(kind) = self.file_list else { return };
        let files = platform::list_files(kind);
        let mut open = true;
        let mut chosen: Option<PathBuf> = None;
        let title = if kind == FileKind::Image { tr("Elegir logo") } else { tr("Cargar diseño") };
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(360.0);
                if files.is_empty() {
                    hint(ui, &trf("No hay archivos todavía. Cópialos a: {0}", &[&platform::sub_dir(kind.mobile_folder()).display()]));
                }
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for f in &files {
                        let name = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        if ui.add(egui::Button::new(name).min_size(Vec2::new(ui.available_width(), 34.0))).clicked() {
                            chosen = Some(f.clone());
                        }
                    }
                });
            });
        if let Some(f) = chosen {
            self.file_list = None;
            if kind == FileKind::Image {
                self.open_logo(&f);
            } else {
                self.load_design(&f);
            }
        } else if !open {
            self.file_list = None;
        }
    }

    /// Con `--screenshot`: tras ~120 cuadros guarda una foto de la ventana y la cierra.
    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else { return };
        shot.frames += 1;
        ctx.request_repaint();
        if shot.frames >= 120 && !shot.requested {
            shot.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let mut got = None;
        ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::Screenshot { image, .. } = e {
                    got = Some(image.clone());
                }
            }
        });
        if let Some(img) = got {
            let [w, h] = img.size;
            let mut buf = RgbaImage::new(w as u32, h as u32);
            for (i, c) in img.pixels.iter().enumerate() {
                let [r, g, b, _] = c.to_srgba_unmultiplied();
                buf.as_mut()[i * 4..i * 4 + 4].copy_from_slice(&[r, g, b, 255]);
            }
            if let Some(dir) = shot.path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Err(e) = buf.save_with_format(&shot.path, image::ImageFormat::Png) {
                eprintln!("No se pudo guardar la captura: {e}");
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for QrApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.shortcuts(ctx);
        self.sync_logo();
        // Si cambia la densidad de la pantalla (otro monitor, el teléfono al arrancar), los
        // iconos se vuelven a dibujar a su tamaño real.
        if (ctx.pixels_per_point() - self.icons_ppp).abs() > 0.01 {
            self.icons_ppp = ctx.pixels_per_point();
            self.icons = build_icons(ctx, &self.font, self.icons_ppp);
        }
        self.refresh(ctx);
        self.run_check(ctx);
        // En Android el teclado en pantalla se abre al escribir en un campo de texto.
        platform::set_soft_keyboard(ctx.wants_keyboard_input());
        let p = pal();
        let screen = ctx.screen_rect();
        let phone = platform::phone_mode() || screen.width() < COMPACT_WIDTH;
        // Márgenes del notch, la barra de estado y la de gestos.
        let ins = platform::safe_insets(screen, ctx.pixels_per_point());
        let m = |v: f32| v.round().clamp(0.0, 120.0) as i8;
        // Teléfono: el teclado en pantalla tapa la parte de abajo; se deja ese espacio libre.
        let kb = if phone { platform::keyboard_height(screen, ctx.pixels_per_point(), ctx.wants_keyboard_input()) } else { 0.0 };
        // (No se compara con el margen de abajo: en Android ese margen ya incluye el teclado.)
        self.kb_height = if kb > 60.0 { kb } else { 0.0 };
        // El teclado tarda un momento en abrirse (y en cerrarse): mientras se escribe se
        // vuelve a medir cada poco, aunque no se toque la pantalla.
        if phone && ctx.wants_keyboard_input() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
        if let Some(t) = platform::take_shared_text() {
            self.receive_shared(&t);
        }

        if phone {
            egui::TopBottomPanel::top("barra-app")
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin {
                    left: m(12.0 + ins.left),
                    right: m(8.0 + ins.right),
                    top: m(2.0 + ins.top),
                    bottom: 3,
                }))
                .show(ctx, |ui| self.app_bar(ui));
            if self.kb_height > 0.0 {
                // Mientras se escribe, la barra de secciones se esconde y queda el hueco del
                // teclado, para que el campo de texto no quede debajo de él.
                egui::TopBottomPanel::bottom("teclado")
                    .show_separator_line(false)
                    .exact_height(self.kb_height)
                    .frame(egui::Frame::new().fill(p.card))
                    .show(ctx, |_| {});
                self.toast_bottom = self.kb_height + 70.0;
            } else {
                let nav = egui::TopBottomPanel::bottom("navegacion")
                    .show_separator_line(false)
                    .frame(egui::Frame::new().fill(p.card).inner_margin(egui::Margin {
                        left: m(ins.left),
                        right: m(ins.right),
                        top: 0,
                        bottom: m(2.0 + ins.bottom),
                    }))
                    .show(ctx, |ui| self.bottom_nav(ui));
                self.toast_bottom = nav.response.rect.height() + 82.0;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.canvas).inner_margin(egui::Margin { left: m(ins.left), right: m(ins.right), top: 0, bottom: 0 }))
                .show(ctx, |ui| self.phone_body(ui));
        } else {
            // Escritorio: menús arriba, estado abajo, navegación y opciones a la izquierda,
            // propiedades a la derecha y la vista previa en el centro.
            egui::TopBottomPanel::top("menus")
                .frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin::symmetric(8, 3)))
                .show(ctx, |ui| self.menu_bar(ui));
            egui::TopBottomPanel::bottom("estado")
                .frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin::symmetric(12, 4)))
                .show(ctx, |ui| self.status_bar(ui));
            self.toast_bottom = 48.0;
            egui::SidePanel::left("menu")
                .show_separator_line(false)
                .resizable(false)
                .exact_width(88.0)
                .frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin::symmetric(0, 8)))
                .show(ctx, |ui| self.nav_rail(ui));
            egui::SidePanel::left("opciones")
                .show_separator_line(false)
                .resizable(true)
                .default_width(380.0)
                .width_range(320.0..=540.0)
                .frame(egui::Frame::new().fill(p.canvas).inner_margin(egui::Margin { left: 16, right: 12, top: 12, bottom: 0 }))
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        ui.set_width(ui.available_width() - 6.0);
                        self.options(ui);
                    });
                });
            let wide = screen.width() >= 1180.0;
            egui::SidePanel::right("propiedades")
                .resizable(false)
                .exact_width(if wide { 300.0 } else { 262.0 })
                .frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin { left: 14, right: 14, top: 12, bottom: 0 }))
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        ui.set_width(ui.available_width() - 4.0);
                        ui.label(RichText::new(tr("Propiedades")).family(bold()).size(15.0));
                        ui.add_space(6.0);
                        self.tab_export(ui);
                    });
                });
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.canvas).inner_margin(egui::Margin { left: 8, right: 12, top: 10, bottom: 10 }))
                .show(ctx, |ui| {
                    self.preview_toolbar(ui);
                    let avail = ui.available_size();
                    self.preview(ui, Vec2::new(avail.x, avail.y.max(200.0)));
                });
        }

        self.track_history(ctx);
        self.poll_system_picker();
        self.poll_camera(ctx);
        self.file_list_window(ctx);
        self.source_choice_window(ctx);
        self.gallery_window(ctx);
        self.camera_window(ctx);
        self.scan_dialog_window(ctx);
        self.about_window(ctx);
        self.show_toast(ctx);
        self.handle_screenshot(ctx);
        // Dónde quedó el campo de texto activo (el cajón lo mueve a la vista con el teclado).
        self.focus_rect = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)).map(|r| r.rect);
    }
}

// ───────────────────────────────────────────────────────────── piezas de interfaz

/// Colores rápidos para el código (oscuros, para que se lea bien).
const FG_SWATCHES: [Rgba; 12] = [
    [0, 0, 0, 255],
    [16, 42, 92, 255],
    [0, 92, 151, 255],
    [0, 118, 118, 255],
    [20, 110, 60, 255],
    [88, 28, 135, 255],
    [99, 91, 255, 255],
    [190, 30, 110, 255],
    [200, 40, 50, 255],
    [200, 85, 20, 255],
    [78, 52, 36, 255],
    [44, 52, 64, 255],
];

/// Colores rápidos para el fondo (claros).
const BG_SWATCHES: [Rgba; 10] = [
    [255, 255, 255, 255],
    [250, 247, 240, 255],
    [243, 244, 248, 255],
    [235, 245, 255, 255],
    [236, 250, 244, 255],
    [246, 242, 255, 255],
    [255, 240, 247, 255],
    [255, 250, 230, 255],
    [255, 244, 236, 255],
    [240, 242, 245, 255],
];

/// Textos sugeridos para la etiqueta del marco (se traducen con `tr`).
const FRAME_TEXTS: [&str; 7] = ["ESCANÉAME", "¡ESCANÉAME!", "MENÚ", "WIFI GRATIS", "SÍGUENOS", "MÁS INFO", "PAGA AQUÍ"];

/// Componentes de código abierto que usa el programa y sus licencias.
const THIRD_PARTY: &[(&str, &str)] = &[
    ("egui / eframe", "MIT / Apache-2.0"),
    ("winit", "Apache-2.0"),
    ("qrcodegen", "MIT"),
    ("rqrr", "MIT / Apache-2.0"),
    ("image", "MIT / Apache-2.0"),
    ("ab_glyph", "Apache-2.0"),
    ("serde", "MIT / Apache-2.0"),
    ("rfd", "MIT"),
    ("arboard", "MIT / Apache-2.0"),
    ("sys-locale", "MIT / Apache-2.0"),
    ("Inter", "SIL OFL 1.1"),
    ("Ubuntu / Hack / Noto Emoji", "UFL / MIT / OFL-1.1"),
];

/// Una fila de propiedad: nombre a la izquierda y valor a la derecha.
fn prop(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(pal().hint));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(RichText::new(value).strong()).truncate());
        });
    });
}

/// Botón con una flecha en forma de V (hacia arriba para abrir, hacia abajo para recoger).
fn chevron_button(ui: &mut egui::Ui, up: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(32.0), egui::Sense::click());
    let p = pal();
    if resp.hovered() {
        ui.painter().rect_filled(rect, 8.0, p.hover);
    }
    let c = rect.center();
    let (dy, w) = (if up { 3.0 } else { -3.0 }, 6.0);
    let pts = vec![c + Vec2::new(-w, dy), c + Vec2::new(0.0, -dy), c + Vec2::new(w, dy)];
    ui.painter().add(egui::Shape::line(pts, Stroke::new(2.0f32, p.text)));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Pinta un texto centrado en `center` que nunca ocupa más de `max_w` de ancho: primero
/// reduce la letra (hasta 8,5 puntos) y, si aún no cabe, lo corta con «…».
fn fit_label(painter: &egui::Painter, center: egui::Pos2, text: &str, size: f32, family: FontFamily, color: Color32, max_w: f32) {
    let max_w = max_w.max(10.0);
    let lay = |t: String, sz: f32| painter.layout_no_wrap(t, FontId::new(sz, family.clone()), color);
    let mut galley = lay(text.to_string(), size);
    if galley.size().x > max_w {
        let sz = (size * max_w / galley.size().x).max(8.5);
        galley = lay(text.to_string(), sz);
        let mut chars: Vec<char> = text.chars().collect();
        while galley.size().x > max_w && chars.len() > 1 {
            chars.pop();
            galley = lay(format!("{}…", chars.iter().collect::<String>().trim_end()), sz);
        }
    }
    let pos = center - galley.size() * 0.5;
    painter.galley(egui::pos2(pos.x.round(), pos.y.round()), galley, color);
}

/// Colores rápidos para el símbolo de los iconos (claros y oscuros).
const ICON_FG_SWATCHES: [Rgba; 8] = [
    [255, 255, 255, 255],
    [0, 0, 0, 255],
    [250, 247, 240, 255],
    [255, 214, 102, 255],
    [255, 170, 190, 255],
    [180, 230, 255, 255],
    [190, 240, 200, 255],
    [44, 52, 64, 255],
];

/// Guarda una imagen en JPG (sobre fondo blanco, calidad 92).
fn write_jpg(img: &RgbaImage, path: &Path) -> Result<(), String> {
    let mut rgb = image::RgbImage::new(img.width(), img.height());
    for (o, p) in rgb.pixels_mut().zip(img.pixels()) {
        let a = p[3] as f32 / 255.0;
        for c in 0..3 {
            o[c] = (p[c] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        }
    }
    let f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut w = std::io::BufWriter::new(f);
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut w, 92).encode_image(&rgb).map_err(|e| e.to_string())
}

/// Archivo del historial de contenidos.
fn history_path() -> PathBuf {
    platform::data_dir().join("historial.json")
}

fn load_history() -> Vec<Content> {
    std::fs::read_to_string(history_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save_history(h: &[Content]) {
    let p = history_path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Ok(t) = serde_json::to_string(h) {
        let _ = std::fs::write(p, t);
    }
}

/// Coordenadas de textura completas (0,0)–(1,1).
fn full_uv() -> egui::Rect {
    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
}

/// Pequeño logotipo del programa (el logo de Super QR).
fn app_logo(ui: &mut egui::Ui, tex: &egui::TextureHandle, size: f32) {
    ui.add(egui::Image::new((tex.id(), Vec2::splat(size))).corner_radius(size * 0.22));
}

/// Botón de deshacer (flecha curva a la izquierda) o rehacer (a la derecha), dibujado a mano
/// porque la letra de la interfaz no trae esas flechas.
fn arrow_button(ui: &mut egui::Ui, redo: bool, enabled: bool) -> egui::Response {
    let resp = ui.add_enabled(enabled, egui::Button::new("").min_size(Vec2::splat(34.0)).corner_radius(10));
    let p = pal();
    let col = if enabled { p.text } else { p.hint.gamma_multiply(0.6) };
    let c = resp.rect.center() + Vec2::new(0.0, 1.5);
    let r = 6.5;
    let dir = if redo { -1.0 } else { 1.0 };
    // Arco de unos 230° que termina en la punta de la flecha.
    let pts: Vec<egui::Pos2> = (0..=16)
        .map(|k| {
            let a = (-200.0 + 230.0 * k as f32 / 16.0f32).to_radians();
            egui::pos2(c.x + dir * r * a.cos(), c.y + r * a.sin())
        })
        .collect();
    let tip = pts[0];
    ui.painter().add(egui::Shape::line(pts, Stroke::new(1.8f32, col)));
    // Punta de flecha en el extremo superior izquierdo (o derecho al rehacer).
    let head = [
        tip + Vec2::new(dir * -3.6, -0.8),
        tip + Vec2::new(dir * 1.2, -4.2),
        tip + Vec2::new(dir * 2.2, 1.6),
    ];
    ui.painter().add(egui::Shape::convex_polygon(head.to_vec(), col, Stroke::NONE));
    resp
}

/// Interruptor moderno (en lugar de una casilla): una pastilla con un círculo que se desliza.
fn toggle(ui: &mut egui::Ui, on: &mut bool, label: &str) -> egui::Response {
    let p = pal();
    let size = Vec2::new(38.0, 22.0);
    let galley = ui.painter().layout(label.to_string(), FontId::proportional(14.0), p.text, ui.available_width() - size.x - 12.0);
    let h = galley.size().y.max(size.y);
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h + 4.0), egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *on, 0.14);
    let track = egui::Rect::from_min_size(egui::pos2(rect.left(), rect.center().y - size.y * 0.5), size);
    let off_col = if DARK.load(Ordering::Relaxed) { Color32::from_rgb(70, 73, 92) } else { Color32::from_rgb(208, 210, 222) };
    let col = lerp_col(off_col, ACCENT, t);
    ui.painter().rect_filled(track, 11.0, col);
    let knob_x = egui::lerp((track.left() + 11.0)..=(track.right() - 11.0), t);
    ui.painter().circle_filled(egui::pos2(knob_x, track.center().y + 0.6), 8.5, Color32::from_black_alpha(30));
    ui.painter().circle_filled(egui::pos2(knob_x, track.center().y), 8.5, Color32::WHITE);
    let text_pos = egui::pos2(track.right() + 10.0, rect.center().y - galley.size().y * 0.5);
    ui.painter().galley(text_pos, galley, p.text);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Mezcla dos colores (t = 0 → `a`, t = 1 → `b`).
fn lerp_col(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// Botón principal: color de acento con un brillo suave arriba, sombra de color al pasar el
/// ratón y un ligero hundimiento al pulsarlo.
fn primary_btn(ui: &mut egui::Ui, enabled: bool, text: &str, min: Vec2) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::new(14.5, bold()), Color32::WHITE);
    let size = Vec2::new(min.x.max(galley.size().x + 32.0), min.y.max(34.0));
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    let hov = ui.ctx().animate_bool_with_time(resp.id.with("h"), enabled && resp.hovered(), 0.12);
    let rect = if resp.is_pointer_button_down_on() && enabled { rect.shrink(1.0) } else { rect };
    let painter = ui.painter();
    let base = if enabled { lerp_col(ACCENT, Color32::from_rgb(122, 108, 255), hov) } else { ACCENT.gamma_multiply(0.4) };
    if enabled && hov > 0.0 {
        for k in 1..=3 {
            let f = k as f32;
            painter.rect_filled(rect.expand(f).translate(Vec2::new(0.0, 2.0 + f)), 11.0 + f, ACCENT.gamma_multiply(0.10 * hov));
        }
    }
    let top = lerp_col(base, Color32::WHITE, 0.10);
    let bottom = lerp_col(base, Color32::BLACK, 0.08);
    gradient_rrect(painter, rect, 10.0, top, bottom);
    let pos = rect.center() - galley.size() * 0.5;
    painter.galley(pos, galley, Color32::WHITE);
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Rectángulo redondeado con un degradado vertical (de `top` a `bottom`) y borde suavizado.
fn gradient_rrect(painter: &egui::Painter, rect: egui::Rect, r: f32, top: Color32, bottom: Color32) {
    let r = r.min(rect.width() * 0.5).min(rect.height() * 0.5);
    // Contorno: 4 esquinas de 8 segmentos.
    let mut pts = Vec::with_capacity(36);
    let corners = [
        (egui::pos2(rect.right() - r, rect.top() + r), -90.0f32),
        (egui::pos2(rect.right() - r, rect.bottom() - r), 0.0),
        (egui::pos2(rect.left() + r, rect.bottom() - r), 90.0),
        (egui::pos2(rect.left() + r, rect.top() + r), 180.0),
    ];
    for (c, a0) in corners {
        for k in 0..=8 {
            let a = (a0 + 90.0 * k as f32 / 8.0).to_radians();
            pts.push(egui::pos2(c.x + r * a.cos(), c.y + r * a.sin()));
        }
    }
    let col_at = |y: f32| lerp_col(top, bottom, ((y - rect.top()) / rect.height()).clamp(0.0, 1.0));
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.center(), col_at(rect.center().y));
    for p in &pts {
        mesh.colored_vertex(*p, col_at(p.y));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(egui::Shape::mesh(mesh));
    // Borde fino del color medio para suavizar el contorno.
    painter.add(egui::Shape::closed_line(pts, Stroke::new(1.0f32, lerp_col(top, bottom, 0.5))));
}

/// Control segmentado: una barra con opciones donde la elegida se resalta con una
/// "pastilla" que se desliza. Se desplaza en horizontal si no cabe.
fn segmented<T: Copy + PartialEq>(ui: &mut egui::Ui, id: &str, items: &[(T, &str)], current: &mut T) {
    let p = pal();
    let total: f32 = items
        .iter()
        .map(|(_, l)| (ui.fonts(|f| f.layout_no_wrap(l.to_string(), FontId::proportional(13.5), Color32::WHITE).size().x) + 18.0).max(30.0) + 2.0)
        .sum::<f32>()
        + 8.0;
    if total > ui.available_width() {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for (v, label) in items {
                if pill(ui, label, *current == *v).clicked() {
                    *current = *v;
                }
            }
        });
        return;
    }
    egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
        egui::Frame::new().fill(p.field).corner_radius(12).inner_margin(egui::Margin::same(3)).show(ui, |ui| {
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let mut rects = Vec::with_capacity(items.len());
                for (v, label) in items {
                    let sel = *current == *v;
                    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(13.5), p.text);
                    let (r, resp) = ui.allocate_exact_size(Vec2::new((galley.size().x + 18.0).max(30.0), 28.0), egui::Sense::click());
                    if resp.clicked() {
                        *current = *v;
                    }
                    if resp.hovered() && !sel {
                        ui.painter().rect_filled(r, 9.0, p.hover);
                    }
                    rects.push((r, galley, sel));
                }
                // Pastilla animada bajo la opción elegida.
                if let Some(idx) = rects.iter().position(|x| x.2) {
                    let target = rects[idx].0;
                    let ctx = ui.ctx().clone();
                    let x0 = ctx.animate_value_with_time(egui::Id::new((id, "x0")), target.left(), 0.15);
                    let x1 = ctx.animate_value_with_time(egui::Id::new((id, "x1")), target.right(), 0.15);
                    let pill = egui::Rect::from_min_max(egui::pos2(x0, target.top()), egui::pos2(x1, target.bottom()));
                    ui.painter().rect_filled(pill.translate(Vec2::new(0.0, 1.0)), 9.0, Color32::from_black_alpha(14));
                    ui.painter().rect_filled(pill, 9.0, p.card);
                }
                for (r, galley, sel) in rects {
                    let col = if sel { ACCENT } else { p.hint };
                    ui.painter().galley(r.center() - galley.size() * 0.5, galley, col);
                }
            });
        });
    });
}

/// Rejilla de fichas con un icono (de la letra de la interfaz) y un nombre debajo.
fn icon_tiles<T: Copy + PartialEq>(ui: &mut egui::Ui, items: &[(T, &str, &str)], current: &mut T) {
    let p = pal();
    let gap = 8.0;
    let avail = ui.available_width();
    let cols = ((avail + gap) / 86.0).floor().clamp(3.0, 6.0) as usize;
    let w = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
    egui::Grid::new(ui.next_auto_id()).spacing([gap, gap]).show(ui, |ui| {
        for (n, (v, icon, label)) in items.iter().enumerate() {
            let sel = *current == *v;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 64.0), egui::Sense::click());
            let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() || sel, 0.12);
            let painter = ui.painter();
            painter.rect_filled(rect, 12.0, if sel { p.sel_fill } else { lerp_col(p.field, p.hover, hov) });
            if sel {
                painter.rect_stroke(rect, 12.0, Stroke::new(1.5f32, ACCENT), egui::StrokeKind::Inside);
            }
            let col = if sel { ACCENT } else { p.icon };
            painter.text(rect.center() - Vec2::new(0.0, 9.0), egui::Align2::CENTER_CENTER, *icon, FontId::proportional(19.0), col);
            fit_label(painter, rect.center() + Vec2::new(0.0, 16.0), label, 12.0, FontFamily::Proportional, if sel { ACCENT } else { p.hint }, w - 8.0);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                *current = *v;
            }
            if (n + 1) % cols == 0 {
                ui.end_row();
            }
        }
    });
}

/// Botón "pastilla" que se puede elegir.
fn pill(ui: &mut egui::Ui, text: &str, selected: bool) -> egui::Response {
    let p = pal();
    let txt = if selected { RichText::new(text).color(Color32::WHITE) } else { RichText::new(text).color(p.text) };
    ui.add(
        egui::Button::new(txt)
            .fill(if selected { ACCENT } else { p.field })
            .stroke(Stroke::NONE)
            .corner_radius(18),
    )
}

/// Marco de una tarjeta (con una sombra muy suave en el tema claro).
fn card_frame() -> egui::Frame {
    let p = pal();
    let shadow = if DARK.load(Ordering::Relaxed) {
        egui::Shadow::NONE
    } else {
        egui::Shadow { offset: [0, 1], blur: 6, spread: 0, color: Color32::from_black_alpha(10) }
    };
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0f32, p.card_stroke))
        .corner_radius(14)
        .shadow(shadow)
        .inner_margin(egui::Margin::same(14))
}

/// Tarjeta con título que agrupa unas opciones.
fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).family(bold()).size(15.0));
        ui.add_space(2.0);
        add(ui);
    });
    ui.add_space(10.0);
}

/// Una fila con un nombre y un control (normalmente un deslizador).
fn slider_row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui) -> egui::Response) {
    if ui.available_width() < 420.0 {
        // Pantallas estrechas: el nombre arriba y el deslizador a todo el ancho.
        ui.label(RichText::new(label).small().color(pal().hint));
        ui.scope(|ui| {
            ui.spacing_mut().slider_width = (ui.available_width() - 80.0).max(80.0);
            add(ui);
        });
    } else {
        ui.horizontal(|ui| {
            ui.add_sized([138.0, 20.0], egui::Label::new(RichText::new(label).color(pal().hint)).truncate());
            add(ui);
        });
    }
}

/// Avisos de seguridad de un contenido leído y un consejo contra las estafas.
fn review_notes(ui: &mut egui::Ui, rev: &safety::Review) {
    for w in &rev.warnings {
        warn(ui, w);
    }
    if rev.is_web && rev.warnings.is_empty() {
        hint(ui, tr("No se ven señales de engaño, pero ábrelo solo si confías en quien puso el código."));
    }
    hint(ui, tr("Cuidado con los códigos pegados encima de otros: los estafadores copian códigos reales y cambian a dónde llevan."));
}

fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).small().color(pal().hint));
}

fn warn(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(format!("⚠ {text}")).color(pal().warn));
}

/// Rejilla de fichas con icono para elegir una opción.
fn tile_picker<T: Copy + PartialEq>(ui: &mut egui::Ui, items: &[(T, egui::TextureId, &str)], current: &mut T) {
    let p = pal();
    // Tantas columnas como quepan (fichas de unos 80 puntos) y estiradas para llenar el ancho.
    let gap = 8.0;
    let avail = ui.available_width();
    let cols = ((avail + gap) / (80.0 + gap)).floor().max(2.0);
    let tile = Vec2::new(((avail - gap * (cols - 1.0)) / cols).floor(), 84.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
        for (v, tex, label) in items {
            let sel = *current == *v;
            let (rect, resp) = ui.allocate_exact_size(tile, egui::Sense::click());
            let hov = resp.hovered();
            let painter = ui.painter();
            painter.rect_filled(rect, 12.0, if sel { p.sel_fill } else if hov { p.hover } else { p.field });
            if sel {
                painter.rect_stroke(rect, 12.0, Stroke::new(2.0f32, ACCENT), egui::StrokeKind::Inside);
            }
            let icon = egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 32.0), Vec2::splat(40.0));
            painter.image(*tex, icon, full_uv(), if sel { ACCENT } else { p.icon });
            fit_label(painter, egui::pos2(rect.center().x, rect.bottom() - 15.0), label, 11.5, FontFamily::Proportional, if sel { ACCENT } else { p.hint }, tile.x - 8.0);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                *current = *v;
            }
        }
    });
}

/// Botón de color que abre el selector.
fn color_btn(ui: &mut egui::Ui, c: &mut Rgba) {
    let phone = platform::phone_mode() || ui.ctx().screen_rect().width() < COMPACT_WIDTH;
    if !phone {
        let mut col = Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]);
        if egui::color_picker::color_edit_button_srgba(ui, &mut col, egui::color_picker::Alpha::OnlyBlend).changed() {
            *c = col.to_srgba_unmultiplied();
        }
        return;
    }
    // Teléfono: una muestra grande que abre una ventana con el selector, colores rápidos y
    // botones claros para terminar (la ventana emergente normal solo se cierra tocando fuera).
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(48.0, 32.0), egui::Sense::click());
    let col = Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]);
    ui.painter().rect_filled(rect, 8.0, col);
    ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0f32, pal().card_stroke), egui::StrokeKind::Inside);
    let open_id = resp.id.with("abierto");
    let orig_id = resp.id.with("original");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    if resp.clicked() || FORCE_COLOR_OPEN.swap(false, Ordering::Relaxed) {
        open = true;
        ui.data_mut(|d| d.insert_temp(orig_id, *c));
    }
    if open {
        let ctx = ui.ctx().clone();
        let w = (ctx.screen_rect().width() - 48.0).clamp(220.0, 340.0);
        let mut done = false;
        let mut cancel = false;
        let modal = egui::Modal::new(open_id.with("ventana")).show(&ctx, |ui| {
            ui.set_width(w);
            ui.label(RichText::new(tr("Elige un color")).family(bold()).size(17.0));
            ui.add_space(6.0);
            ui.spacing_mut().slider_width = w - 30.0;
            ui.spacing_mut().interact_size.y = 34.0;
            let mut col = Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]);
            if egui::color_picker::color_picker_color32(ui, &mut col, egui::color_picker::Alpha::OnlyBlend) {
                *c = col.to_srgba_unmultiplied();
            }
            ui.add_space(6.0);
            let mut quick: Vec<Rgba> = FG_SWATCHES.to_vec();
            quick.extend_from_slice(&BG_SWATCHES);
            swatches(ui, &quick, c);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let bw = (w - 8.0) / 2.0;
                if ui.add(egui::Button::new(tr("Cancelar")).min_size(Vec2::new(bw, 42.0))).clicked() {
                    cancel = true;
                }
                if primary_btn(ui, true, tr("Listo"), Vec2::new(bw, 42.0)).clicked() {
                    done = true;
                }
            });
        });
        if cancel {
            if let Some(o) = ui.data(|d| d.get_temp::<Rgba>(orig_id)) {
                *c = o;
            }
            open = false;
        } else if done || modal.should_close() {
            open = false;
        }
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
}

/// Fila de colores rápidos: un clic pone ese color.
fn swatches(ui: &mut egui::Ui, list: &[Rgba], target: &mut Rgba) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        for c in list {
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), egui::Sense::click());
            let col = Color32::from_rgb(c[0], c[1], c[2]);
            let sel = target[..3] == c[..3];
            ui.painter().circle_filled(rect.center(), 11.0, col);
            ui.painter().circle_stroke(rect.center(), 11.0, Stroke::new(1.0f32, pal().card_stroke));
            if sel {
                ui.painter().circle_stroke(rect.center(), 13.5, Stroke::new(2.0f32, ACCENT));
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                *target = *c;
            }
        }
    });
}

/// Editor de un relleno: sólido, degradado lineal o radial (y transparente para el fondo).
fn fill_editor(ui: &mut egui::Ui, id: &str, fill: &mut Fill, allow_transparent: bool, quick: &[Rgba]) {
    let modes: &[FillMode] = if allow_transparent {
        &[FillMode::Solid, FillMode::Linear, FillMode::Radial, FillMode::Transparent]
    } else {
        &[FillMode::Solid, FillMode::Linear, FillMode::Radial]
    };
    ui.push_id(id, |ui| {
        ui.horizontal_wrapped(|ui| {
            for m in modes {
                if pill(ui, tr(m.label()), fill.mode == *m).clicked() {
                    fill.mode = *m;
                }
            }
        });
        ui.add_space(4.0);
        match fill.mode {
            FillMode::Solid => {
                ui.horizontal(|ui| {
                    ui.label(tr("Color"));
                    color_btn(ui, &mut fill.c1);
                });
                swatches(ui, quick, &mut fill.c1);
            }
            FillMode::Linear | FillMode::Radial => {
                ui.horizontal_wrapped(|ui| {
                    ui.label(if fill.mode == FillMode::Radial { tr("Centro") } else { tr("Inicio") });
                    color_btn(ui, &mut fill.c1);
                    ui.add_space(12.0);
                    ui.label(if fill.mode == FillMode::Radial { tr("Borde") } else { tr("Final") });
                    color_btn(ui, &mut fill.c2);
                    if ui.small_button(tr("Intercambiar")).clicked() {
                        std::mem::swap(&mut fill.c1, &mut fill.c2);
                    }
                });
                swatches(ui, quick, &mut fill.c1);
                if fill.mode == FillMode::Linear {
                    slider_row(ui, tr("Ángulo"), |ui| ui.add(egui::Slider::new(&mut fill.angle, 0.0..=360.0).suffix("°")));
                }
            }
            FillMode::Transparent => {
                hint(ui, tr("El PNG y el SVG quedarán sin fondo. Ponlo siempre sobre algo claro."));
            }
        }
    });
}

/// Avisos de contraste entre el código y el fondo.
fn contrast_notes(ui: &mut egui::Ui, s: &Style) {
    let fg = s.fg.average();
    let bg = if s.bg.mode == FillMode::Transparent { [255, 255, 255, 255] } else { s.bg.average() };
    let c = contrast(fg, bg);
    ui.label(trf("Contraste entre código y fondo: {0} : 1", &[&format!("{c:.1}")]));
    if c < 3.0 {
        warn(ui, tr("Contraste bajo: muchos móviles no podrán leerlo. Oscurece el código o aclara el fondo."));
    } else if c < 4.5 {
        hint(ui, tr("Contraste aceptable. Por encima de 4.5 : 1 es más seguro."));
    }
    if luminance(fg) > luminance(bg) {
        warn(ui, tr("Colores invertidos (código claro sobre fondo oscuro): algunos lectores antiguos no lo leen."));
    }
}

//! Lo que cambia según el sistema: dónde se guardan los archivos, los cuadros de diálogo
//! para abrir y guardar, y el portapapeles.
//!
//! - En Windows, Linux y macOS se usan los cuadros de diálogo del sistema (crate `rfd`) y el
//!   portapapeles (crate `arboard`).
//! - En Android e iOS no hay cuadros de diálogo de escritorio: los archivos se guardan en la
//!   carpeta de la propia app y la interfaz muestra una lista para abrirlos.

use std::path::PathBuf;
use std::sync::OnceLock;

/// `true` cuando el programa corre en un teléfono o tableta.
pub const IS_MOBILE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// Carpeta de datos que el sistema da a la app (en Android la fija `android_main`).
static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Fija la carpeta de datos (solo la primera llamada cuenta).
#[allow(dead_code)]
pub fn set_data_dir(p: PathBuf) {
    let _ = DATA_DIR.set(p);
}

/// Carpeta donde la app guarda sus ajustes y, en el móvil, lo que exporta.
pub fn data_dir() -> PathBuf {
    if let Some(p) = DATA_DIR.get() {
        return p.clone();
    }
    // Windows: %APPDATA%\creador-qr
    if let Some(a) = std::env::var_os("APPDATA") {
        return PathBuf::from(a).join("creador-qr");
    }
    // iOS: la carpeta Documents de la app (visible en la app Archivos).
    if cfg!(target_os = "ios") {
        if let Some(h) = std::env::var_os("HOME") {
            return PathBuf::from(h).join("Documents");
        }
    }
    // Linux y macOS: $XDG_CONFIG_HOME o ~/.config
    if let Some(x) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(x).join("creador-qr");
    }
    if let Some(h) = std::env::var_os("HOME") {
        return PathBuf::from(h).join(".config").join("creador-qr");
    }
    std::env::temp_dir().join("creador-qr")
}

/// Subcarpeta de la carpeta de datos (se crea si no existe).
pub fn sub_dir(name: &str) -> PathBuf {
    let d = data_dir().join(name);
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Qué clase de archivo se abre o se guarda.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Png,
    Svg,
    Jpg,
    Design,
    Image,
}

impl FileKind {
    /// Extensiones que se aceptan.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            FileKind::Png => &["png"],
            FileKind::Svg => &["svg"],
            FileKind::Jpg => &["jpg", "jpeg"],
            FileKind::Design => &["json"],
            FileKind::Image => &["png", "jpg", "jpeg", "gif", "bmp", "webp", "ico"],
        }
    }
    /// Subcarpeta que se usa en el móvil.
    pub fn mobile_folder(self) -> &'static str {
        match self {
            FileKind::Png | FileKind::Svg | FileKind::Jpg => "QR",
            FileKind::Design => "Disenos",
            FileKind::Image => "Logos",
        }
    }
}

/// Pide al usuario dónde guardar. En el móvil devuelve directamente un nombre nuevo dentro
/// de la carpeta de la app (no hay cuadro de diálogo).
pub fn pick_save(kind: FileKind, title: &str, default_name: &str, filter_name: &str) -> Option<PathBuf> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        rfd::FileDialog::new()
            .set_title(title)
            .add_filter(filter_name, kind.extensions())
            .set_file_name(default_name)
            .save_file()
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = (title, filter_name);
        let dir = sub_dir(kind.mobile_folder());
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let (stem, ext) = default_name.rsplit_once('.').unwrap_or((default_name, kind.extensions()[0]));
        Some(dir.join(format!("{stem}-{stamp}.{ext}")))
    }
}

/// Pide una carpeta donde guardar varios archivos. En el móvil se crea una carpeta nueva
/// dentro de la de la app.
pub fn pick_folder(title: &str, mobile_name: &str) -> Option<PathBuf> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = mobile_name;
        rfd::FileDialog::new().set_title(title).pick_folder()
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = title;
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let d = sub_dir("QR").join(format!("{mobile_name}-{stamp}"));
        std::fs::create_dir_all(&d).ok()?;
        Some(d)
    }
}

/// Pide al usuario un archivo para abrir. En el móvil devuelve `None`: la interfaz enseña
/// en su lugar la lista de `list_files`.
pub fn pick_open(kind: FileKind, title: &str, filter_name: &str) -> Option<PathBuf> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        rfd::FileDialog::new().set_title(title).add_filter(filter_name, kind.extensions()).pick_file()
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = (kind, title, filter_name);
        None
    }
}

/// Archivos de una clase que hay en la carpeta de la app (para el móvil), los más nuevos primero.
pub fn list_files(kind: FileKind) -> Vec<PathBuf> {
    let dir = sub_dir(kind.mobile_folder());
    let mut v: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .map(|e| kind.extensions().contains(&e.to_lowercase().as_str()))
                .unwrap_or(false)
        })
        .map(|p| (std::fs::metadata(&p).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p))
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter().map(|(_, p)| p).collect()
}

/// ¿Se puede copiar una imagen al portapapeles en este sistema?
pub const CAN_COPY_IMAGE: bool = !IS_MOBILE;

/// Copia una imagen RGBA al portapapeles.
pub fn copy_image(width: usize, height: usize, rgba: Vec<u8>) -> Result<(), String> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        arboard::Clipboard::new()
            .and_then(|mut c| {
                c.set_image(arboard::ImageData { width, height, bytes: std::borrow::Cow::Owned(rgba) })
            })
            .map_err(|e| e.to_string())
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = (width, height, rgba);
        Err("clipboard".into())
    }
}

/// Idioma del sistema, por ejemplo "es-ES" o "en-US".
pub fn system_locale() -> String {
    sys_locale::get_locale().unwrap_or_else(|| "es".into())
}

/// Letras de la interfaz, incluidas dentro del programa (Inter, licencia SIL OFL 1.1).
///
/// Antes se usaba la letra del sistema; en Android esa letra (Roboto) es «variable» y el
/// motor de dibujo la pintaba con rayas y trozos cortados. Con una letra propia el texto se
/// ve igual de nítido en todos los sistemas.
pub const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
/// Variante semigruesa para títulos y botones.
pub const FONT_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
/// Variante gruesa para el texto del marco del QR.
pub const FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-Bold.ttf");

// ───────────────────────────────────────────────────────────── zonas seguras (notch)

/// Márgenes, en puntos, que la interfaz debe dejar libres en cada borde de la pantalla
/// para no quedar debajo del notch, la barra de estado o la barra de gestos.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Insets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

/// Márgenes simulados (con `--movil`) para probar en el escritorio cómo se ve en un teléfono.
static SIMULATED: OnceLock<Insets> = OnceLock::new();

/// Fija unos márgenes simulados (solo la primera llamada cuenta).
pub fn simulate_insets(i: Insets) {
    let _ = SIMULATED.set(i);
}

/// `true` si hay que usar la interfaz de teléfono aunque la ventana sea grande.
pub fn phone_mode() -> bool {
    IS_MOBILE || SIMULATED.get().is_some()
}

#[cfg(target_os = "android")]
static ANDROID_APP: OnceLock<winit::platform::android::activity::AndroidApp> = OnceLock::new();

/// La app de Android (para hablar con el sistema).
#[cfg(target_os = "android")]
pub fn android_app() -> Option<&'static winit::platform::android::activity::AndroidApp> {
    ANDROID_APP.get()
}

/// Guarda la app de Android para poder preguntarle la zona visible y abrir el teclado.
#[cfg(target_os = "android")]
pub fn set_android_app(app: winit::platform::android::activity::AndroidApp) {
    let _ = ANDROID_APP.set(app);
}

/// Márgenes seguros de la pantalla `screen` (en puntos; `ppp` = píxeles por punto).
///
/// - Android: se calculan con la zona visible que da el sistema (sin barra de estado,
///   barra de navegación ni teclado en pantalla).
/// - iOS: valores de los iPhone con notch o Dynamic Island (arriba 47, abajo 34 en
///   vertical; a los lados 47 en horizontal).
pub fn safe_insets(screen: eframe::egui::Rect, ppp: f32) -> Insets {
    let _ = ppp;
    if let Some(s) = SIMULATED.get() {
        return *s;
    }
    #[cfg(target_os = "android")]
    if let Some(app) = ANDROID_APP.get() {
        let r = app.content_rect();
        if r.right > r.left && r.bottom > r.top {
            let (w, h) = (screen.width() * ppp, screen.height() * ppp);
            let lim = |v: f32, max: f32| v.clamp(0.0, max * 0.45);
            // Arriba basta con la barra de estado (con notch rara vez pasa de 48 puntos).
            return Insets {
                top: (lim(r.top as f32, h) / ppp).min(48.0),
                // Abajo, solo la barra de navegación: si el sistema cuenta también el teclado,
                // de eso se ocupa `keyboard_height`.
                bottom: (lim(h - r.bottom as f32, h) / ppp).min(56.0),
                left: lim(r.left as f32, w) / ppp,
                right: lim(w - r.right as f32, w) / ppp,
            };
        }
    }
    if cfg!(target_os = "ios") {
        return if screen.width() > screen.height() {
            Insets { top: 0.0, bottom: 21.0, left: 47.0, right: 47.0 }
        } else {
            Insets { top: 47.0, bottom: 34.0, left: 0.0, right: 0.0 }
        };
    }
    let _ = screen;
    Insets::default()
}

/// Alto, en puntos, del teclado en pantalla de un teléfono (0 si está cerrado).
///
/// - Android: se mide la zona visible de la ventana (lo que queda por encima del teclado).
/// - iOS: no hay forma sencilla de medirlo desde aquí; se usa el alto típico.
/// - Con `--movil` en el escritorio se simula, para probar cómo se ve.
pub fn keyboard_height(screen: eframe::egui::Rect, ppp: f32, wanted: bool) -> f32 {
    let _ = (ppp, screen);
    if !wanted {
        return 0.0;
    }
    #[cfg(target_os = "android")]
    {
        use std::sync::Mutex;
        use std::time::{Duration, Instant};
        // Se pregunta al sistema como mucho cada 150 ms.
        static LAST: Mutex<Option<(Instant, f32)>> = Mutex::new(None);
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((t, v)) = *last {
            if t.elapsed() < Duration::from_millis(150) {
                return v;
            }
        }
        let screen_px = screen.height() * ppp;
        // Lo que tapa la parte de abajo según la zona de contenido que da el sistema.
        let content_cover = ANDROID_APP
            .get()
            .map(|a| a.content_rect())
            .filter(|r| r.bottom > r.top)
            .map(|r| (screen_px - r.bottom as f32).max(0.0))
            .unwrap_or(0.0);
        let v = match crate::picker::android::bottom_cover_px() {
            Some((cover, ime, h)) => {
                let h = if h > 0 { h as f32 } else { screen_px };
                // Se usa la medida más grande de las tres; menos del 15 % de la pantalla es
                // solo la barra de navegación, no el teclado.
                let big = (cover as f32).max(ime.unwrap_or(0) as f32).max(content_cover);
                if big > h * 0.15 {
                    big / ppp
                } else {
                    0.0
                }
            }
            // Si no se pudo preguntar al sistema, se deja el hueco de un teclado típico.
            None if content_cover > screen_px * 0.15 => content_cover / ppp,
            None => screen.height() * 0.40,
        };
        *last = Some((Instant::now(), v));
        return v;
    }
    #[allow(unreachable_code)]
    if cfg!(target_os = "ios") || SIMULATED.get().is_some() {
        let k = if screen.width() > screen.height() { 0.52 } else { 0.40 };
        return screen.height() * k;
    }
    0.0
}

/// Texto que otra app compartió con Super QR (Android: «Compartir → Super QR»). La
/// pequeña actividad de Java que recibe lo compartido lo deja en un archivo; aquí se lee
/// y se borra.
pub fn take_shared_text() -> Option<String> {
    #[cfg(target_os = "android")]
    {
        use std::sync::Mutex;
        use std::time::{Duration, Instant};
        static LAST: Mutex<Option<Instant>> = Mutex::new(None);
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if last.is_some_and(|t| t.elapsed() < Duration::from_millis(300)) {
            return None;
        }
        *last = Some(Instant::now());
        let path = ANDROID_APP.get()?.internal_data_path()?.join("compartido.txt");
        let text = std::fs::read_to_string(&path).ok()?;
        let _ = std::fs::remove_file(&path);
        let text = text.trim().to_string();
        return (!text.is_empty()).then_some(text);
    }
    #[allow(unreachable_code)]
    None
}

/// En Android, abre o cierra el teclado en pantalla (egui no lo hace solo allí).
pub fn set_soft_keyboard(show: bool) {
    #[cfg(target_os = "android")]
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static SHOWN: AtomicBool = AtomicBool::new(false);
        if SHOWN.swap(show, Ordering::Relaxed) != show {
            if let Some(app) = ANDROID_APP.get() {
                if show {
                    app.show_soft_input(true);
                } else {
                    app.hide_soft_input(true);
                }
            }
        }
    }
    let _ = show;
}

//! Leer códigos QR con la cámara.
//!
//! La cámara se abre en un hilo aparte que manda a la interfaz imágenes de vista previa y,
//! en cuanto encuentra un código, su contenido.
//!
//! - **Windows, macOS y Linux**: la cámara web, con la librería `nokhwa`. Windows y macOS
//!   piden permiso la primera vez (en Windows, si el acceso está desactivado en
//!   Configuración → Privacidad → Cámara, se avisa).
//! - **Android**: la cámara trasera con la API de cámara del sistema (NDK camera2), después
//!   de pedir el permiso de cámara.
//! - **iPhone/iPad**: se usa la cámara del sistema para hacer una foto (ver `picker`), y se
//!   lee el código de esa foto.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// Lo que la cámara manda a la interfaz.
pub enum CamEvent {
    /// Una imagen de vista previa (RGBA).
    Frame { w: usize, h: usize, rgba: Vec<u8> },
    /// Se encontró un código: su contenido.
    Found(String),
    /// No se pudo usar la cámara (el texto explica por qué).
    Error(String),
}

/// `true` si este sistema puede mostrar la cámara en directo dentro de la app.
pub const LIVE: bool = !cfg!(target_os = "ios");

/// Una cámara abierta buscando códigos. Se cierra al soltarla.
pub struct Scanner {
    pub rx: Receiver<CamEvent>,
    stop: Arc<AtomicBool>,
}

impl Scanner {
    /// Abre la cámara (la trasera en el teléfono) en un hilo aparte.
    pub fn start() -> Scanner {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let st = stop.clone();
        std::thread::spawn(move || run(tx, st));
        Scanner { rx, stop }
    }
}

impl Drop for Scanner {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Intenta leer un QR en una imagen en escala de grises.
#[cfg(not(target_os = "ios"))]
fn decode_gray(w: usize, h: usize, gray: &[u8]) -> Option<String> {
    let mut prep = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| gray[y * w + x]);
    for g in prep.detect_grids() {
        if let Ok((_, content)) = g.decode() {
            return Some(content);
        }
    }
    None
}

/// Reduce una imagen en gris a una vista previa RGBA de como mucho `max` píxeles de ancho.
#[allow(dead_code)]
fn gray_preview(w: usize, h: usize, gray: &[u8], max: usize) -> (usize, usize, Vec<u8>) {
    let step = w.div_ceil(max).max(1);
    let (pw, ph) = (w / step, h / step);
    let mut out = Vec::with_capacity(pw * ph * 4);
    for y in 0..ph {
        for x in 0..pw {
            let v = gray[(y * step) * w + x * step];
            out.extend_from_slice(&[v, v, v, 255]);
        }
    }
    (pw, ph, out)
}

// ───────────────────────────────────────────────────────────── escritorio

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn run(tx: Sender<CamEvent>, stop: Arc<AtomicBool>) {
    use nokhwa::pixel_format::RgbFormat;
    use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};

    // macOS: pedir permiso de cámara antes de abrirla.
    #[cfg(target_os = "macos")]
    {
        let (ptx, prx) = channel();
        nokhwa::nokhwa_initialize(move |granted| {
            let _ = ptx.send(granted);
        });
        if !prx.recv_timeout(std::time::Duration::from_secs(60)).unwrap_or(false) {
            let _ = tx.send(CamEvent::Error(crate::i18n::tr("Sin permiso para usar la cámara. Actívalo en Ajustes del Sistema → Privacidad → Cámara.").into()));
            return;
        }
    }

    let fmt = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestResolution);
    let mut cam = match nokhwa::Camera::new(CameraIndex::Index(0), fmt) {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(CamEvent::Error(crate::i18n::trf("No se encontró ninguna cámara o no hay permiso para usarla ({0}).", &[&e])));
            return;
        }
    };
    if let Err(e) = cam.open_stream() {
        let _ = tx.send(CamEvent::Error(crate::i18n::trf("No se pudo abrir la cámara ({0}). Revisa que ninguna otra app la esté usando y que el permiso de cámara esté activado.", &[&e])));
        return;
    }
    let mut n = 0u32;
    while !stop.load(Ordering::Relaxed) {
        let frame = match cam.frame() {
            Ok(f) => f,
            Err(_) => continue,
        };
        let Ok(img) = frame.decode_image::<RgbFormat>() else { continue };
        let (w, h) = (img.width() as usize, img.height() as usize);
        let rgb = img.into_raw();
        // Vista previa (como mucho 1280 de ancho: se ve en toda la ventana).
        let step = w.div_ceil(1280).max(1);
        let (pw, ph) = (w / step, h / step);
        let mut rgba = Vec::with_capacity(pw * ph * 4);
        for y in 0..ph {
            for x in 0..pw {
                let i = ((y * step) * w + x * step) * 3;
                rgba.extend_from_slice(&[rgb[i], rgb[i + 1], rgb[i + 2], 255]);
            }
        }
        if tx.send(CamEvent::Frame { w: pw, h: ph, rgba }).is_err() {
            break;
        }
        // Buscar el código cada dos imágenes, en gris.
        n += 1;
        if n % 2 == 0 {
            let gray: Vec<u8> = rgb.chunks_exact(3).map(|p| ((p[0] as u32 * 77 + p[1] as u32 * 150 + p[2] as u32 * 29) >> 8) as u8).collect();
            if let Some(text) = decode_gray(w, h, &gray) {
                let _ = tx.send(CamEvent::Found(text));
                break;
            }
        }
    }
    let _ = cam.stop_stream();
}

// ───────────────────────────────────────────────────────────── iPhone / iPad

#[cfg(target_os = "ios")]
fn run(tx: Sender<CamEvent>, _stop: Arc<AtomicBool>) {
    // En iPhone se usa la cámara del sistema para hacer una foto (ver picker::Source::Camera).
    let _ = tx.send(CamEvent::Error(String::new()));
}

// ───────────────────────────────────────────────────────────── Android

#[cfg(target_os = "android")]
fn run(tx: Sender<CamEvent>, stop: Arc<AtomicBool>) {
    if let Err(msg) = android::scan(&tx, &stop) {
        let _ = tx.send(CamEvent::Error(msg));
    }
}

/// Cámara trasera de Android con la API de cámara del sistema (sin código Java).
#[cfg(target_os = "android")]
pub mod android {
    use super::{decode_gray, CamEvent};
    use ndk_sys as ffi;
    use std::ffi::{c_int, c_void, CStr};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::Sender;
    use std::sync::Arc;

    #[link(name = "camera2ndk")]
    extern "C" {}

    unsafe extern "C" fn on_disconnected(_ctx: *mut c_void, _dev: *mut ffi::ACameraDevice) {}
    unsafe extern "C" fn on_error(_ctx: *mut c_void, _dev: *mut ffi::ACameraDevice, _err: c_int) {}
    unsafe extern "C" fn on_session(_ctx: *mut c_void, _s: *mut ffi::ACameraCaptureSession) {}

    /// ¿Hay permiso de cámara? Si no, se pide al sistema.
    pub fn ensure_permission() -> bool {
        crate::picker::android::has("android.permission.CAMERA")
    }

    pub fn request_permission() {
        crate::picker::android::request("android.permission.CAMERA");
    }

    pub fn scan(tx: &Sender<CamEvent>, stop: &Arc<AtomicBool>) -> Result<(), String> {
        use crate::i18n::tr;
        if !ensure_permission() {
            return Err(tr("Falta el permiso de cámara.").into());
        }
        unsafe {
            let mgr = ffi::ACameraManager_create();
            if mgr.is_null() {
                return Err(tr("No se pudo abrir la cámara.").into());
            }
            // Elegir la cámara trasera (o la primera si no hay).
            let mut list: *mut ffi::ACameraIdList = std::ptr::null_mut();
            if ffi::ACameraManager_getCameraIdList(mgr, &mut list).0 != 0 || list.is_null() || (*list).numCameras < 1 {
                ffi::ACameraManager_delete(mgr);
                return Err(tr("No se encontró ninguna cámara.").into());
            }
            let ids = std::slice::from_raw_parts((*list).cameraIds, (*list).numCameras as usize);
            let mut chosen = ids[0];
            let mut orientation = 90;
            for &id in ids {
                let mut meta: *mut ffi::ACameraMetadata = std::ptr::null_mut();
                if ffi::ACameraManager_getCameraCharacteristics(mgr, id, &mut meta).0 == 0 && !meta.is_null() {
                    let mut e: ffi::ACameraMetadata_const_entry = std::mem::zeroed();
                    let back = ffi::ACameraMetadata_getConstEntry(meta, ffi::acamera_metadata_tag::ACAMERA_LENS_FACING.0, &mut e).0 == 0
                        && e.count > 0
                        && *e.data.u8_ as u32 == ffi::acamera_metadata_enum_acamera_lens_facing::ACAMERA_LENS_FACING_BACK.0;
                    if back {
                        chosen = id;
                        let mut o: ffi::ACameraMetadata_const_entry = std::mem::zeroed();
                        if ffi::ACameraMetadata_getConstEntry(meta, ffi::acamera_metadata_tag::ACAMERA_SENSOR_ORIENTATION.0, &mut o).0 == 0 && o.count > 0 {
                            orientation = *o.data.i32_;
                        }
                        ffi::ACameraMetadata_free(meta);
                        break;
                    }
                    ffi::ACameraMetadata_free(meta);
                }
            }
            let chosen_id = CStr::from_ptr(chosen).to_owned();
            ffi::ACameraManager_deleteCameraIdList(list);

            // Lector de imágenes: 1280×720 en YUV (se usa solo el brillo, plano Y).
            let (cw, ch) = (1280, 720);
            let mut reader: *mut ffi::AImageReader = std::ptr::null_mut();
            if ffi::AImageReader_new(cw, ch, ffi::AIMAGE_FORMATS::AIMAGE_FORMAT_YUV_420_888.0 as i32, 3, &mut reader).0 != 0 || reader.is_null() {
                ffi::ACameraManager_delete(mgr);
                return Err(tr("No se pudo abrir la cámara.").into());
            }
            let mut window: *mut ffi::ANativeWindow = std::ptr::null_mut();
            ffi::AImageReader_getWindow(reader, &mut window);

            let mut dev_cb = ffi::ACameraDevice_StateCallbacks {
                context: std::ptr::null_mut(),
                onDisconnected: Some(on_disconnected),
                onError: Some(on_error),
            };
            let mut device: *mut ffi::ACameraDevice = std::ptr::null_mut();
            if ffi::ACameraManager_openCamera(mgr, chosen_id.as_ptr(), &mut dev_cb, &mut device).0 != 0 || device.is_null() {
                ffi::AImageReader_delete(reader);
                ffi::ACameraManager_delete(mgr);
                return Err(tr("No se pudo abrir la cámara. Puede que otra app la esté usando.").into());
            }
            let mut container: *mut ffi::ACaptureSessionOutputContainer = std::ptr::null_mut();
            ffi::ACaptureSessionOutputContainer_create(&mut container);
            let mut output: *mut ffi::ACaptureSessionOutput = std::ptr::null_mut();
            ffi::ACaptureSessionOutput_create(window, &mut output);
            ffi::ACaptureSessionOutputContainer_add(container, output);
            let mut target: *mut ffi::ACameraOutputTarget = std::ptr::null_mut();
            ffi::ACameraOutputTarget_create(window, &mut target);
            let mut request: *mut ffi::ACaptureRequest = std::ptr::null_mut();
            ffi::ACameraDevice_createCaptureRequest(device, ffi::ACameraDevice_request_template::TEMPLATE_PREVIEW, &mut request);
            ffi::ACaptureRequest_addTarget(request, target);
            let ses_cb = ffi::ACameraCaptureSession_stateCallbacks {
                context: std::ptr::null_mut(),
                onClosed: Some(on_session),
                onReady: Some(on_session),
                onActive: Some(on_session),
            };
            let mut session: *mut ffi::ACameraCaptureSession = std::ptr::null_mut();
            ffi::ACameraDevice_createCaptureSession(device, container, &ses_cb, &mut session);
            ffi::ACameraCaptureSession_setRepeatingRequest(session, std::ptr::null_mut(), 1, &mut request, std::ptr::null_mut());

            // Bucle: coger la imagen más reciente, mandar la vista previa y buscar el código.
            let mut n = 0u32;
            while !stop.load(Ordering::Relaxed) {
                let mut img: *mut ffi::AImage = std::ptr::null_mut();
                if ffi::AImageReader_acquireLatestImage(reader, &mut img).0 != 0 || img.is_null() {
                    std::thread::sleep(std::time::Duration::from_millis(15));
                    continue;
                }
                let (mut w, mut h) = (0i32, 0i32);
                ffi::AImage_getWidth(img, &mut w);
                ffi::AImage_getHeight(img, &mut h);
                let (w, h) = (w.max(0) as usize, h.max(0) as usize);
                if w == 0 || h == 0 {
                    ffi::AImage_delete(img);
                    continue;
                }
                // Los tres planos de la imagen: brillo (Y) y color (U y V).
                let plane = |i: i32| -> Option<Plane> {
                    let (mut row, mut pix, mut len) = (0i32, 0i32, 0i32);
                    let mut data: *mut u8 = std::ptr::null_mut();
                    ffi::AImage_getPlaneRowStride(img, i, &mut row);
                    ffi::AImage_getPlanePixelStride(img, i, &mut pix);
                    ffi::AImage_getPlaneData(img, i, &mut data, &mut len);
                    (!data.is_null() && len > 0 && row > 0).then(|| Plane { data: std::slice::from_raw_parts(data, len as usize), row: row as usize, pix: pix.max(1) as usize })
                };
                let (py, pu, pv) = (plane(0), plane(1), plane(2));
                let mut gray = vec![0u8; w * h];
                let mut preview = None;
                if let Some(y) = &py {
                    if y.row >= w && y.data.len() >= y.row * (h.max(1) - 1) + w {
                        for r in 0..h {
                            gray[r * w..r * w + w].copy_from_slice(&y.data[r * y.row..r * y.row + w]);
                        }
                    }
                    // Vista previa girada según el sensor (normalmente 90°) y a color.
                    preview = Some(rotated_color_preview(w, h, y, pu.as_ref(), pv.as_ref(), orientation, 960));
                }
                ffi::AImage_delete(img);
                if let Some((pw, ph, rgba)) = preview {
                    if tx.send(CamEvent::Frame { w: pw, h: ph, rgba }).is_err() {
                        break;
                    }
                }
                n += 1;
                if n % 2 == 0 {
                    if let Some(text) = decode_gray(w, h, &gray) {
                        let _ = tx.send(CamEvent::Found(text));
                        break;
                    }
                }
            }

            ffi::ACameraCaptureSession_stopRepeating(session);
            ffi::ACameraCaptureSession_close(session);
            ffi::ACaptureRequest_free(request);
            ffi::ACameraOutputTarget_free(target);
            ffi::ACaptureSessionOutputContainer_free(container);
            ffi::ACaptureSessionOutput_free(output);
            ffi::ACameraDevice_close(device);
            ffi::AImageReader_delete(reader);
            ffi::ACameraManager_delete(mgr);
        }
        Ok(())
    }

    /// Un plano de una imagen de la cámara: sus bytes, cuántos hay por fila y entre píxeles.
    struct Plane<'a> {
        data: &'a [u8],
        row: usize,
        pix: usize,
    }

    impl Plane<'_> {
        fn at(&self, x: usize, y: usize) -> u8 {
            self.data.get(y * self.row + x * self.pix).copied().unwrap_or(128)
        }
    }

    /// Vista previa a color girada `deg` grados (0, 90, 180 o 270) y reducida a `max` píxeles
    /// por lado como mucho. El color viene en YUV 4:2:0 (U y V a mitad de tamaño).
    fn rotated_color_preview(w: usize, h: usize, y: &Plane, u: Option<&Plane>, v: Option<&Plane>, deg: i32, max: usize) -> (usize, usize, Vec<u8>) {
        let step = w.max(h).div_ceil(max).max(1);
        let (sw, sh) = (w / step, h / step);
        let (pw, ph) = if deg == 90 || deg == 270 { (sh, sw) } else { (sw, sh) };
        let mut out = vec![0u8; pw * ph * 4];
        for oy in 0..ph {
            for ox in 0..pw {
                let (sx, sy) = match deg {
                    90 => (oy, sh - 1 - ox),
                    180 => (sw - 1 - ox, sh - 1 - oy),
                    270 => (sw - 1 - oy, ox),
                    _ => (ox, oy),
                };
                let (x, yy) = ((sx * step).min(w - 1), (sy * step).min(h - 1));
                let l = y.at(x, yy) as f32;
                let (cu, cv) = match (u, v) {
                    (Some(u), Some(v)) => (u.at(x / 2, yy / 2) as f32 - 128.0, v.at(x / 2, yy / 2) as f32 - 128.0),
                    _ => (0.0, 0.0),
                };
                let r = l + 1.402 * cv;
                let g = l - 0.344 * cu - 0.714 * cv;
                let b = l + 1.772 * cu;
                let i = (oy * pw + ox) * 4;
                out[i..i + 4].copy_from_slice(&[r.clamp(0.0, 255.0) as u8, g.clamp(0.0, 255.0) as u8, b.clamp(0.0, 255.0) as u8, 255]);
            }
        }
        (pw, ph, out)
    }
}

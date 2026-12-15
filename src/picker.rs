//! Elegir una imagen del teléfono (para el logo o para leer un código QR).
//!
//! - **iPhone/iPad**: se abre el selector del sistema, Fotos (`UIImagePickerController`) o
//!   Archivos (`UIDocumentPickerViewController`). Ninguno de los dos necesita permiso: el
//!   sistema solo entrega la imagen que la persona elige.
//! - **Android**: la app no tiene código Java propio y no puede recibir la respuesta del
//!   selector del sistema, así que pide el permiso de leer fotos (como hace cualquier app
//!   de galería) y la interfaz muestra las fotos y capturas del teléfono para elegir una.
//! - **Escritorio**: se usa el cuadro de diálogo normal (ver `platform::pick_open`).
//!
//! La imagen elegida se copia a la carpeta de la app y se recoge con [`take_picked`].

use std::path::PathBuf;
use std::sync::Mutex;

/// Imagen que eligió la persona y que la interfaz aún no ha usado.
static PICKED: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Devuelve (y olvida) la imagen elegida en el selector del sistema, si hay una nueva.
pub fn take_picked() -> Option<PathBuf> {
    PICKED.lock().ok()?.take()
}

/// Copia la imagen elegida a la carpeta de la app (la original puede borrarse pronto).
#[allow(dead_code)]
fn keep(src: &std::path::Path) {
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase();
    let dst = crate::platform::sub_dir("Elegidas").join(format!("imagen-elegida.{ext}"));
    let path = if std::fs::copy(src, &dst).is_ok() { dst } else { src.to_path_buf() };
    if let Ok(mut p) = PICKED.lock() {
        *p = Some(path);
    }
}

/// Dónde buscar la imagen en el iPhone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    /// La fototeca (fotos y capturas de pantalla).
    Photos,
    /// La app Archivos (iCloud Drive, «En mi iPhone»…).
    Files,
    /// La cámara: hacer una foto en el momento.
    Camera,
}

/// `true` si este sistema abre su propio selector de imágenes (iPhone/iPad).
pub const SYSTEM_PICKER: bool = cfg!(target_os = "ios");

/// Abre un enlace leído de un código QR.
///
/// - Android: muestra el aviso del sistema «Abrir con…» para elegir el navegador.
/// - iPhone/iPad: lo abre en el navegador predeterminado.
/// - Escritorio: lo abre en el navegador predeterminado (si no hay uno, el sistema pregunta).
pub fn open_url(url: &str) {
    #[cfg(target_os = "android")]
    android::open_url_chooser(url);
    #[cfg(target_os = "ios")]
    ios::open_url(url);
    #[cfg(target_os = "windows")]
    {
        // rundll32 no pasa por la consola, así que los caracteres como & no dan problemas.
        let _ = std::process::Command::new("rundll32").arg("url.dll,FileProtocolHandler").arg(url).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

/// Abre el selector del sistema (solo iPhone/iPad; en otros sistemas no hace nada).
pub fn open_system_picker(source: Source) {
    #[cfg(target_os = "ios")]
    ios::present(source);
    let _ = source;
}

// ───────────────────────────────────────────────────────────── iPhone / iPad

#[cfg(target_os = "ios")]
#[allow(deprecated)]
mod ios {
    use super::{keep, Source};
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
    use objc2::{declare_class, msg_send_id, mutability, ClassType, DeclaredClass};
    use objc2_foundation::{MainThreadMarker, NSArray, NSData, NSDictionary, NSString, NSURL};
    use objc2_ui_kit::{
        UIApplication, UIDocumentPickerDelegate, UIDocumentPickerMode, UIDocumentPickerViewController,
        UIImage, UIImageJPEGRepresentation, UIImagePickerController, UIImagePickerControllerDelegate,
        UIImagePickerControllerImageURL, UIImagePickerControllerOriginalImage,
        UIImagePickerControllerSourceType, UINavigationControllerDelegate, UIViewController,
    };
    use std::cell::RefCell;

    declare_class!(
        /// Recibe la respuesta de los selectores de Fotos y de Archivos.
        pub struct PickerDelegate;

        unsafe impl ClassType for PickerDelegate {
            type Super = NSObject;
            type Mutability = mutability::MainThreadOnly;
            const NAME: &'static str = "SuperQRPickerDelegate";
        }

        impl DeclaredClass for PickerDelegate {}

        unsafe impl NSObjectProtocol for PickerDelegate {}

        unsafe impl UIDocumentPickerDelegate for PickerDelegate {
            #[method(documentPicker:didPickDocumentsAtURLs:)]
            fn did_pick_documents(&self, _picker: &UIDocumentPickerViewController, urls: &NSArray<NSURL>) {
                if let Some(url) = unsafe { urls.firstObject() } {
                    if let Some(path) = unsafe { url.path() } {
                        keep(std::path::Path::new(&path.to_string()));
                    }
                }
            }
        }

        unsafe impl UINavigationControllerDelegate for PickerDelegate {}

        unsafe impl UIImagePickerControllerDelegate for PickerDelegate {
            #[method(imagePickerController:didFinishPickingMediaWithInfo:)]
            fn did_pick_image(&self, picker: &UIImagePickerController, info: &NSDictionary<NSString, AnyObject>) {
                let key: &NSString = unsafe { UIImagePickerControllerImageURL };
                if let Some(obj) = info.get(key) {
                    // El valor de esta clave es siempre un NSURL.
                    let url: &NSURL = unsafe { &*(obj as *const AnyObject as *const NSURL) };
                    if let Some(path) = unsafe { url.path() } {
                        keep(std::path::Path::new(&path.to_string()));
                    }
                } else {
                    // Foto recién hecha con la cámara: no tiene archivo, se guarda en JPG.
                    let key: &NSString = unsafe { UIImagePickerControllerOriginalImage };
                    if let Some(obj) = info.get(key) {
                        let image: &UIImage = unsafe { &*(obj as *const AnyObject as *const UIImage) };
                        let data = unsafe { UIImageJPEGRepresentation(image, 0.9) };
                        if !data.is_null() {
                            let data: &NSData = unsafe { &*data };
                            let tmp = std::env::temp_dir().join("foto-camara.jpg");
                            if std::fs::write(&tmp, data.bytes()).is_ok() {
                                keep(&tmp);
                            }
                        }
                    }
                }
                unsafe { picker.dismissViewControllerAnimated_completion(true, None) };
            }

            #[method(imagePickerControllerDidCancel:)]
            fn did_cancel(&self, picker: &UIImagePickerController) {
                unsafe { picker.dismissViewControllerAnimated_completion(true, None) };
            }
        }
    );

    impl PickerDelegate {
        fn new(mtm: MainThreadMarker) -> Retained<Self> {
            let this = mtm.alloc::<Self>().set_ivars(());
            unsafe { msg_send_id![super(this), init] }
        }
    }

    thread_local! {
        /// El delegado debe seguir vivo mientras el selector está abierto.
        static DELEGATE: RefCell<Option<Retained<PickerDelegate>>> = const { RefCell::new(None) };
    }

    /// El controlador que está delante (sobre él se presenta el selector).
    fn top_controller(mtm: MainThreadMarker) -> Option<Retained<UIViewController>> {
        let app = UIApplication::sharedApplication(mtm);
        #[allow(deprecated)]
        let window = unsafe { app.keyWindow() }?;
        let mut vc = window.rootViewController()?;
        while let Some(next) = unsafe { vc.presentedViewController() } {
            vc = next;
        }
        Some(vc)
    }

    /// Abre un enlace en el navegador predeterminado.
    pub fn open_url(url: &str) {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let app = UIApplication::sharedApplication(mtm);
        let Some(u) = (unsafe { NSURL::URLWithString(&NSString::from_str(url)) }) else { return };
        let options = NSDictionary::new();
        unsafe { app.openURL_options_completionHandler(&u, &options, None) };
    }

    pub fn present(source: Source) {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let Some(top) = top_controller(mtm) else { return };
        let delegate = DELEGATE.with(|d| d.borrow_mut().get_or_insert_with(|| PickerDelegate::new(mtm)).clone());
        unsafe {
            match source {
                Source::Photos | Source::Camera => {
                    let picker = UIImagePickerController::new(mtm);
                    picker.setSourceType(if source == Source::Camera {
                        UIImagePickerControllerSourceType::Camera
                    } else {
                        UIImagePickerControllerSourceType::PhotoLibrary
                    });
                    let obj: &AnyObject = &delegate;
                    picker.setDelegate(Some(obj));
                    top.presentViewController_animated_completion(&picker, true, None);
                }
                Source::Files => {
                    let types = NSArray::from_vec(vec![NSString::from_str("public.image")]);
                    let picker = UIDocumentPickerViewController::initWithDocumentTypes_inMode(
                        mtm.alloc(),
                        &types,
                        UIDocumentPickerMode::Import,
                    );
                    picker.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
                    top.presentViewController_animated_completion(&picker, true, None);
                }
            }
        }
    }
}

// ───────────────────────────────────────────────────────────── Android

/// Permiso para leer fotos y acceso a las imágenes del teléfono (Android).
#[cfg(target_os = "android")]
pub mod android {
    use jni::objects::{JObject, JValue};
    use jni::JavaVM;
    use std::path::PathBuf;

    /// Ejecuta `f` con el entorno de Java y la actividad de la app.
    fn with_env<R>(f: impl FnOnce(&mut jni::JNIEnv, &JObject) -> jni::errors::Result<R>) -> Option<R> {
        let app = crate::platform::android_app()?;
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }.ok()?;
        let mut env = vm.attach_current_thread_permanently().ok()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        // Un marco local: las referencias que se crean dentro se liberan al salir (el hilo
        // queda unido a Java para siempre y, sin esto, se acumularían hasta cerrar la app).
        let r = env.with_local_frame(32, |env| f(env, &activity));
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        r.ok()
    }

    /// Versión de Android (nivel de API).
    fn sdk_int() -> i32 {
        with_env(|env, _| env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?.i()).unwrap_or(30)
    }

    /// El permiso que hay que pedir en esta versión de Android.
    fn permission() -> &'static str {
        if sdk_int() >= 33 {
            "android.permission.READ_MEDIA_IMAGES"
        } else {
            "android.permission.READ_EXTERNAL_STORAGE"
        }
    }

    /// ¿Ya dio la persona permiso para leer sus fotos?
    pub fn has_permission() -> bool {
        has(permission())
    }

    /// ¿Está concedido este permiso?
    pub fn has(name: &str) -> bool {
        with_env(|env, act| {
            let s = env.new_string(name)?;
            let r = env.call_method(act, "checkSelfPermission", "(Ljava/lang/String;)I", &[JValue::Object(&s)])?.i()?;
            Ok(r == 0)
        })
        .unwrap_or(false)
    }

    /// Muestra el aviso del sistema para pedir el permiso de leer fotos.
    pub fn request_permission() {
        request(permission());
    }

    /// Abre el enlace con el aviso del sistema «Abrir con…» (para elegir el navegador).
    pub fn open_url_chooser(url: &str) {
        let _ = with_env(|env, act| {
            let s = env.new_string(url)?;
            let uri = env.call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&s)])?.l()?;
            let action = env.new_string("android.intent.action.VIEW")?;
            let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;Landroid/net/Uri;)V", &[JValue::Object(&action), JValue::Object(&uri)])?;
            let title = env.new_string(crate::i18n::tr("Abrir con…"))?;
            let chooser = env
                .call_static_method(
                    "android/content/Intent",
                    "createChooser",
                    "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
                    &[JValue::Object(&intent), JValue::Object(&title)],
                )?
                .l()?;
            env.call_method(&chooser, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(0x1000_0000)])?;
            env.call_method(act, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&chooser)])?;
            Ok(())
        });
    }

    /// Alto, en píxeles, de lo que tapa la parte de abajo de la ventana: el teclado en
    /// pantalla (si está abierto) y la barra de navegación.
    ///
    /// Devuelve `(tapado, teclado, alto)`: lo tapado según la zona visible de la ventana, el
    /// alto exacto del teclado que da Android 11+ (`None` en versiones anteriores) y el alto
    /// de la ventana, todo en píxeles.
    pub fn bottom_cover_px() -> Option<(i32, Option<i32>, i32)> {
        let api = sdk_int();
        with_env(|env, act| {
            let win = env.call_method(act, "getWindow", "()Landroid/view/Window;", &[])?.l()?;
            let decor = env.call_method(&win, "getDecorView", "()Landroid/view/View;", &[])?.l()?;
            let rect = env.new_object("android/graphics/Rect", "()V", &[])?;
            env.call_method(&decor, "getWindowVisibleDisplayFrame", "(Landroid/graphics/Rect;)V", &[JValue::Object(&rect)])?;
            let bottom = env.get_field(&rect, "bottom", "I")?.i()?;
            let height = env.call_method(&decor, "getHeight", "()I", &[])?.i()?;
            // Android 11+: el alto del teclado tal cual (WindowInsets.Type.ime()).
            let mut ime = None;
            if api >= 30 {
                let insets = env.call_method(&decor, "getRootWindowInsets", "()Landroid/view/WindowInsets;", &[])?.l()?;
                if !insets.is_null() {
                    let kind = env.call_static_method("android/view/WindowInsets$Type", "ime", "()I", &[])?.i()?;
                    let r = env.call_method(&insets, "getInsets", "(I)Landroid/graphics/Insets;", &[JValue::Int(kind)])?.l()?;
                    if !r.is_null() {
                        ime = Some(env.get_field(&r, "bottom", "I")?.i()?);
                    }
                }
            }
            Ok((height - bottom, ime, height))
        })
    }

    /// Muestra el aviso del sistema para pedir un permiso.
    pub fn request(name: &str) {
        let _ = with_env(|env, act| {
            let arr = env.new_object_array(1, "java/lang/String", JObject::null())?;
            let s = env.new_string(name)?;
            env.set_object_array_element(&arr, 0, s)?;
            env.call_method(act, "requestPermissions", "([Ljava/lang/String;I)V", &[JValue::Object(&arr), JValue::Int(7)])?;
            Ok(())
        });
    }

    /// Fotos y capturas del teléfono (cámara, capturas, descargas, imágenes…), las más
    /// nuevas primero.
    pub fn device_images() -> Vec<PathBuf> {
        let roots = ["/storage/emulated/0/DCIM", "/storage/emulated/0/Pictures", "/storage/emulated/0/Download", "/storage/emulated/0/Documents"];
        let mut found: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
        fn walk(dir: &std::path::Path, depth: usize, out: &mut Vec<(std::time::SystemTime, PathBuf)>) {
            let Ok(rd) = std::fs::read_dir(dir) else { return };
            for e in rd.flatten() {
                let p = e.path();
                let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name.starts_with('.') {
                    continue;
                }
                if p.is_dir() {
                    if depth < 3 {
                        walk(&p, depth + 1, out);
                    }
                } else if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                    if matches!(ext.to_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp") {
                        let t = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
                        out.push((t, p));
                    }
                }
            }
        }
        for r in roots {
            walk(std::path::Path::new(r), 0, &mut found);
        }
        found.sort_by(|a, b| b.0.cmp(&a.0));
        found.truncate(400);
        found.into_iter().map(|(_, p)| p).collect()
    }
}

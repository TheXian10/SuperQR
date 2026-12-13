<img src="assets/brand/super-qr.jpg" width="128" alt="Super QR">

# Super QR

**Español** · [English](#english)

Crea códigos QR bonitos **sin internet**, con todas las reglas de la norma QR y muchas
formas de decorarlos. Escrito en Rust con [egui](https://github.com/emilk/egui).

Descarga el programa para tu sistema en
**[Releases](https://github.com/TheXian10/SuperQR/releases/latest)**.

## Qué puede hacer

- **Contenido**: enlace web, texto, Wi-Fi, contacto (vCard), correo, teléfono, SMS,
  WhatsApp, ubicación y evento de calendario.
- **Todas las reglas de la norma QR** (ISO/IEC 18004): corrección de errores L/M/Q/H,
  versión mínima y máxima (1–40), patrón de máscara automático o fijo (0–7), modo
  numérico, alfanumérico o bytes, marca UTF-8 (ECI 26) y zona silenciosa.
- **Diseño**: 19 formas de módulos (incluidas «Red», «Orgánico» y «Gotas»), 12 marcos y
  17 centros para los ojos, colores sólidos o degradados (lineal y radial), fondo
  transparente, esquinas redondeadas, logo en el centro (recortable en círculo) y 7 tipos
  de marco: etiqueta abajo o arriba, borde con texto, burbuja, visor y polaroid.
- **35 iconos listos** para el centro, con sus propios colores (fondo y símbolo, sin cambiar
  los del código) y la forma que elijas; tu propia imagen también se puede pintar de un
  solo color.
- **Leer un QR con la cámara** (a pantalla completa; la del teléfono o la webcam del
  ordenador) **o desde una foto**; si el código tiene un enlace, la app muestra a qué web
  lleva de verdad, avisa de señales de estafa y ofrece abrirlo en el navegador.
- **Compartir → Super QR** (Android): comparte un enlace desde cualquier app y aparece su
  código QR.
- **Crear varios a la vez** (uno por línea) y lista de
  **recientes**.
- **31 diseños listos** en una galería con miniaturas y categorías, y el botón
  **«Sorpréndeme»**, que crea un diseño al azar que se puede leer.
- **Deshacer y rehacer** (Ctrl+Z / Ctrl+Y) y más atajos: Ctrl+S guarda, Ctrl+Mayús+C copia,
  Ctrl+O abre un diseño y F1 muestra la ayuda.
- **Vista previa nítida** a la resolución de tu pantalla, sobre fondo claro, oscuro o a
  cuadros para ver las zonas transparentes.
- **Rápido**: el dibujo se reparte entre todos los núcleos del procesador (una imagen de
  4096 px tarda una décima de segundo y usa poca memoria).
- **Comprueba que se pueda leer** mientras lo diseñas y avisa de contraste bajo o de un
  logo demasiado grande.
- **Exporta** a PNG (hasta 4096 px), SVG (vectorial, para imprenta) y JPG, o copia la imagen.
- **Guarda tus diseños** en un archivo para usarlos otra vez.
- **Modo claro y oscuro**, e **idiomas**: español, inglés, portugués y francés.
- Funciona en **Windows, Linux y macOS**, y se compila para **Android e iOS**.

## Descargar e instalar

Descarga la última versión en **[Releases](https://github.com/TheXian10/SuperQR/releases/latest)**:

| Sistema | Archivo |
|---|---|
| Windows 10/11 | Instalador `.exe` o versión portátil `.zip` |
| Linux | Paquete `.deb` (Debian/Ubuntu) o `.tar.gz` |
| macOS 11+ | Imagen de disco `.dmg` (Apple Silicon e Intel) |
| Android 7+ | `.apk` |
| iOS 14+ | `.ipa` sin firmar (se instala con AltStore o Sideloadly) |

Las instrucciones de instalación de cada sistema están en la página de cada versión.

### Publicar una versión nueva

Cambia `version` en `Cargo.toml`, sube los cambios y crea una etiqueta:

```bash
git tag v3.0.1
git push origin v3.0.1
```

GitHub Actions compila todo y publica la versión (`.github/workflows/release.yml`).
### Firma de la app de Android

Android solo instala apps firmadas, y para **actualizar** una app sin desinstalarla, cada
versión nueva tiene que estar firmada con **la misma clave**. Para que GitHub use siempre tu
clave (a nombre de TheXian10):

1. En GitHub, entra en *Settings → Secrets and variables → Actions → New repository secret*.
2. Crea `ANDROID_KEYSTORE_BASE64` con el contenido del archivo `ANDROID_KEYSTORE_BASE64.txt`.
3. Crea `ANDROID_KEYSTORE_PASSWORD` con el contenido de `ANDROID_KEYSTORE_PASSWORD.txt`.

Esos archivos y la clave están en la carpeta `privado/`, que nunca se sube al repositorio.
Guarda una copia de seguridad: si se pierde la clave, la app no se podrá actualizar.
Sin esos secretos, GitHub firma cada versión con una clave temporal.

## Compilar desde el código

Necesitas [Rust](https://rustup.rs) (versión estable reciente).

### Windows, macOS y Linux

```bash
cargo run --release
```

En Linux puede que necesites estos paquetes (Debian/Ubuntu):

```bash
sudo apt install libxkbcommon-dev libwayland-dev libgl1-mesa-dev libx11-dev
```

### Android

Necesitas el Android SDK y el NDK instalados, y la herramienta `cargo-apk`:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-apk
export ANDROID_HOME=/ruta/al/android-sdk
export ANDROID_NDK_ROOT=/ruta/al/android-ndk
cargo apk build --lib
```

El APK queda en `target/debug/apk/`. Instálalo con `cargo apk run --lib` (con el teléfono
conectado) o copiándolo al teléfono.

En el teléfono los archivos se guardan en la carpeta de la app
(`Android/data/io.github.thexian10.qrcreator/files/`): los QR en `QR/`, los diseños en
`Disenos/` y, para usar tu propio logo, copia la imagen a `Logos/`.

### iOS

Se necesita un Mac con Xcode. El código compila para iOS con el motor de dibujo Metal:

```bash
rustup target add aarch64-apple-ios
cargo build --release --target aarch64-apple-ios
```

Para instalarlo en un iPhone hay que empaquetarlo como app y firmarlo con tu cuenta de
Apple, por ejemplo con [`cargo-bundle`](https://github.com/burtonageo/cargo-bundle)
(`cargo bundle --target aarch64-apple-ios --release`) o con
[`xbuild`](https://github.com/rust-mobile/xbuild). Los archivos se guardan en la carpeta
*Documentos* de la app (visible en la app Archivos si activas `UIFileSharingEnabled`).

## Licencia

Licencia **MIT** © 2026 TheXian10 (archivo `LICENSE`). Los componentes de terceros y sus
licencias están en `THIRD-PARTY.md`.

## Cómo está organizado el código

| Archivo | Qué hace |
|---|---|
| `src/main.rs` | Arranque del programa de escritorio |
| `src/lib.rs` | Arranque común (escritorio, iOS) y de Android |
| `src/app.rs` | La ventana: menú, opciones, vista previa, guardar |
| `src/qr.rs` | Crea el QR según la norma y calcula la capacidad |
| `src/content.rs` | Plantillas: Wi-Fi, contacto, evento… |
| `src/style.rs` | Opciones de diseño, reglas y diseños de la galería |
| `src/render.rs` | Dibuja el QR (PNG y SVG) y comprueba que se pueda leer |
| `src/camera.rs` | Lee códigos QR con la cámara o la webcam |
| `src/picker.rs` | Selectores de fotos y archivos del sistema, abrir enlaces |
| `src/safety.rs` | Revisa lo leído de un código y avisa de posibles estafas |
| `packaging/android/` | Actividad «Compartir → Super QR» (Java) y el script que la añade al APK |
| `src/i18n.rs` | Traducciones de la interfaz |
| `src/platform.rs` | Diferencias entre escritorio y móvil |

Para añadir un idioma, sigue las instrucciones del principio de `src/i18n.rs`.

Pruebas: `cargo test` comprueba que todas las formas, ojos, marcos, iconos y los 31 diseños
(con y sin logo) se puedan leer, y que la tabla de traducciones esté completa.

---

<a name="english"></a>

## English

Create beautiful QR codes **offline**, following every rule of the QR standard, with lots
of ways to decorate them. Written in Rust with [egui](https://github.com/emilk/egui).

### Features

- **Download**: installers for Windows, Linux, macOS, Android and iOS on the
  [Releases](https://github.com/TheXian10/SuperQR/releases/latest) page.
- **Content**: web link, text, Wi-Fi, contact (vCard), email, phone, SMS, WhatsApp,
  location and calendar event.
- **Every QR standard rule** (ISO/IEC 18004): error correction L/M/Q/H, minimum and
  maximum version (1–40), automatic or fixed mask pattern (0–7), numeric, alphanumeric
  or byte mode, UTF-8 marker (ECI 26) and quiet zone.
- **Design**: 19 module shapes, 12 eye frames and 17 eye centers, solid or gradient colors
  (linear and radial), transparent background, rounded corners, a logo in the middle
  (optionally cropped into a circle) and 7 frame types: label below/above, border with
  text, speech bubble, viewfinder and instant photo.
- **35 ready-made center icons** with their own colors, independent from the code's.
- **Read a QR with the camera** (full screen; phone camera or computer webcam) **or from a
  photo**, with scam warnings before opening the link in your browser.
- **Share → Super QR** (Android): share a link from any app to get its QR code.
- **31 ready-made designs** in a gallery with categories, plus a **"Surprise me"** button
  that creates a random design that still scans.
- **Undo and redo** (Ctrl+Z / Ctrl+Y) and more shortcuts: Ctrl+S saves, Ctrl+Shift+C copies,
  Ctrl+O opens a design and F1 shows help.
- **Sharp preview** at your screen's resolution, on a light, dark or checkered background.
- **Fast**: drawing is spread across every CPU core (a 4096 px image takes about a tenth
  of a second and little memory).
- **Checks that it scans** while you design, and warns about low contrast or a logo
  that is too large.
- **Export** to PNG (up to 4096 px), SVG (vector, for print) and JPG, or copy the image.
- **Save your designs** to a file and reuse them.
- **Light and dark mode**, and **languages**: Spanish, English, Portuguese and French.
- Runs on **Windows, Linux and macOS**, and builds for **Android and iOS**.

### Build

```bash
cargo run --release              # Windows, macOS, Linux
cargo apk build --lib            # Android (needs SDK + NDK and cargo-apk)
cargo build --release --target aarch64-apple-ios   # iOS (needs a Mac with Xcode)
```

See the Spanish section above for the details of each platform.

## Novedades de la versión 3.1.1 · What's new in 3.1.1

- **Arreglado: el teclado del teléfono tapaba lo que escribías.** En Android la app no
  detectaba bien el teclado (el sistema ya lo contaba como parte del margen de abajo). Ahora
  lo mide con la información exacta de Android 11 o más nuevo (y con la zona visible en
  versiones anteriores), sube el panel y deja a la vista el campo en el que escribes.

---

- **Fixed: the phone keyboard covered what you were typing.** Android's keyboard is now
  measured correctly; the panel moves up and the text field stays visible.

## Novedades de la versión 3.1 · What's new in 3.1

- **La cámara ocupa toda la pantalla** para leer códigos (antes se veía pequeña), con un
  visor en el centro y un botón grande para cerrarla.
- **Cámara a color en Android** (antes se veía en blanco y negro).
- **El teclado ya no tapa lo que escribes** en el teléfono: el panel sube y el campo de
  texto se coloca a la vista.
- **Más seguridad con lo que lees**: la app muestra a qué web lleva de verdad el código y
  avisa de señales típicas de estafa (enlaces acortados, direcciones con números o con
  «@», letras que imitan a otras webs, conexiones no seguras, descargas de apps, pagos).
  Los códigos que intentan ejecutar algo no se abren. Para reutilizar un código leído en
  tu diseño hay que confirmar que es tuyo o que tienes permiso.
- **Compartir → Super QR (Android)**: comparte un enlace desde el navegador o cualquier
  app, elige Super QR y verás su código QR al momento.

---

- **Full-screen camera** for reading codes, and **color camera on Android**.
- **The keyboard no longer covers the text field** on phones.
- **Safer reading**: shows where a link really goes and warns about common scam signs;
  reusing a scanned code requires confirming it's yours.
- **Share → Super QR (Android)**: share a link from any app and get its QR code instantly.

## Novedades de la versión 3.0 · What's new in 3.0

- **Ahora se llama Super QR**, con su logo nuevo (el icono de la app, del instalador y del
  teléfono). Si ya tenías la app instalada, se actualiza sola y conserva tus ajustes.
- **Leer un QR con la cámara**: en la sección «Leer» hay una opción nueva que abre la
  cámara del teléfono o la webcam del ordenador y lee el código en cuanto aparece. La
  primera vez el sistema pide permiso. En iPhone se abre la cámara del sistema para hacer
  la foto.
- **Abrir el enlace leído**: si el código (leído por cámara o por foto) tiene un enlace,
  la app pregunta si quieres abrirlo en el navegador. En Android puedes elegir con qué
  navegador abrirlo.
- **12 iconos nuevos para el logo** (35 en total): campana, marcador, maletín, libro, lupa,
  avión, sol, luna, huella, etiqueta, descuento y más.
- **Color del logo independiente**: el logo tiene sus propios colores y cambiarlos no
  cambia los del código.
- **Nuevos estilos de ojos**: marcos «Cojín», «Escudo» y «Esquina cortada», y centros con
  esas formas y «Cuatro cuadros» (12 marcos y 17 centros en total).

---

- **Now called Super QR**, with its new logo. Existing installs update in place and keep
  their settings.
- **Read a QR with the camera** (phone camera or computer webcam; permission is asked the
  first time).
- **Open the link you read** in your browser; on Android you can choose which browser.
- **12 new logo icons** (35 in total) and **independent logo colors**.
- **New eye styles**: Cushion, Shield, Cut corner and Four squares.

## Novedades de la versión 2.6 · What's new in 2.6

- **Elegir imágenes como en cualquier app**: en iPhone se abre el selector del sistema
  (Fotos o Archivos); en Android, la app pide permiso para ver tus fotos y te las muestra
  en una galería para tocar la que quieras. Sirve para el logo y para leer un QR. Ya no
  hace falta copiar archivos a una carpeta.
- **«Leer QR», sección propia**: elige una foto o captura, mira el contenido del código y
  úsalo en tu diseño con un toque.
- **Selector de color en el teléfono** con botones «Listo» y «Cancelar» (antes solo se
  cerraba tocando fuera).

---

- **Pick images like any app**: system picker on iPhone (Photos or Files); on Android the
  app asks for photo permission and shows your photos in a gallery. Used for the logo and
  for reading a QR.
- **"Read QR" has its own section**.
- **Phone color picker** with "Done" and "Cancel" buttons.

## Novedades de la versión 2.5 · What's new in 2.5

- **23 iconos listos para el logo** (antes 9): web, enlace, casa, persona, calendario,
  cámara, tienda, regalo, café, comida, información, candado, listo, rayo y más.
- **Elige el color del logo**: color del fondo y del símbolo (o el mismo color del código)
  y la forma: círculo, cuadrado redondeado o sin fondo. Tu propia imagen también se puede
  pintar de un solo color.
- **Leer un QR desde una imagen**: abre una foto o captura con un código y su contenido
  pasa a la app para rediseñarlo.
- **Crear varios a la vez**: escribe un contenido por línea y se crea un archivo por cada
  uno con el mismo diseño (PNG, SVG o JPG).
- **Recientes**: los últimos contenidos que guardaste o copiaste, para volver a usarlos.

---

- **23 ready-made logo icons**, with **custom colors** (background, symbol or the code color)
  and shape (circle, rounded square, none); your own image can be recolored too.
- **Read a QR from an image**, **create many at once** (one per line) and **recent** contents.

## Novedades de la versión 2.4.5 · What's new in 2.4.5

- **Texto rayado en Android, arreglado de raíz**: el problema no era la letra sino el
  motor de dibujo. Con OpenGL, muchos teléfonos calculan la posición de cada letra con
  poca precisión y mezclan trozos de las letras vecinas (rayas como «es|til|os»). La app
  de Android dibuja ahora con Vulkan (wgpu), el mismo tipo de motor que usa la versión de
  iPhone, que trabaja con precisión completa.
- Arreglado un cierre inesperado cuando la pantalla quedaba muy baja (por ejemplo, con el
  teclado abierto o el teléfono en horizontal).

---

- **Striped text on Android fixed at the root**: the OpenGL renderer lost precision on many
  phones and mixed in pieces of neighbouring letters. Android now renders with Vulkan (wgpu).
- Fixed a crash when the screen became very short (keyboard open, landscape).

## Novedades de la versión 2.4.4 · What's new in 2.4.4

- **Letras arregladas en Android**: se veían con rayas y trozos cortados porque la app
  usaba la letra del sistema (Roboto en formato «variable»), que el motor de dibujo no
  pinta bien. Ahora la app trae su propia letra (Inter) y se ve nítida e igual en todos los
  sistemas, también en el texto del marco del QR.
- **Más adaptable a cada pantalla**: las rejillas de formas llenan todo el ancho, los
  selectores que no caben pasan a varias filas y los deslizadores ponen su nombre encima
  en pantallas estrechas.

---

- **Android text fixed**: it looked striped and cut because the app used the system font
  (variable Roboto). The app now ships its own font (Inter): sharp and identical everywhere.
- **More responsive**: shape grids fill the width, selectors wrap when they don't fit and
  sliders stack their label on narrow screens.

## Novedades de la versión 2.4.3 · What's new in 2.4.3

- **Letras e imágenes nítidas**: la vista previa, las miniaturas y los iconos se dibujan
  ahora con los mismos píxeles que ocupan en la pantalla. Antes se reducían mucho y
  aparecían líneas y bordes rotos, sobre todo en teléfonos.
- **Ningún texto se pisa**: los nombres de pestañas, diseños, formas y tipos de contenido
  se ajustan (o se acortan con «…») para no chocar con el de al lado, y la cabecera del
  cajón recogido muestra un punto de color en lugar de un texto que no cabía.
- **Barra superior del teléfono más baja**: deja solo el espacio del notch y la barra de
  estado, sin margen de más.

---

- **Sharp text and images**: preview, thumbnails and icons are drawn at the exact pixels
  they use on screen (they used to be heavily downscaled, causing lines and jagged edges).
- **No overlapping text**: labels shrink or are shortened with "…" to fit.
- **Slimmer phone top bar**: only the space needed for the notch and status bar.

## Novedades de la versión 2.4 · What's new in 2.4


- **Teléfono (Android e iPhone)**: la app respeta el notch, la barra de estado y la barra
  de gestos. Nueva organización como app de verdad: barra superior, vista previa fija,
  barra de pestañas abajo (Diseños, Contenido, Estilo, Reglas, Guardar) y un cajón
  deslizable con las opciones, que se sube, se baja o se recoge con el dedo. En Android
  se abre el teclado al tocar un campo de texto.
- **Escritorio (Windows, Mac, Linux)**: barra de menús (Archivo, Editar, Ver, Ayuda),
  panel de propiedades a la derecha (exportar, lectura y datos del código) y barra de
  estado abajo.
- **Licencia**: el programa se publica con licencia MIT a nombre de TheXian10. La licencia
  y la lista de componentes de terceros van dentro de todos los paquetes (también en la
  app de iPhone y en el instalador de Windows) y en «Acerca de».

---

- **Phone (Android and iPhone)**: respects the notch, status bar and gesture bar. New
  real-app layout: top bar, fixed preview, bottom tab bar and a draggable options sheet.
  On Android the keyboard opens when you tap a text field.
- **Desktop**: menu bar (File, Edit, View, Help), properties panel on the right and a
  status bar at the bottom.
- **License**: MIT, by TheXian10, included in every package (iPhone app and Windows
  installer too) and in About.

## Novedades de la versión 2.3 · What's new in 2.3

- **Arreglado el APK de Android**: la versión anterior se publicó sin firma y Android decía
  «el paquete no es válido». Ahora se firma siempre (firmas v1, v2 y v3, a nombre de
  TheXian10) y se comprueba antes de publicarlo.
- **Interfaz más moderna**: interruptores en lugar de casillas, selectores segmentados con
  animación, botones con degradado, fichas con icono para el tipo de contenido y tarjetas
  de la galería que se elevan al pasar el ratón.
- **Instaladores revisados**: el paquete de Linux declara las bibliotecas que necesita, y
  los de Mac e iPhone incluyen los datos que faltaban y se comprueban al crearse.

Si tenías instalado el APK de una versión anterior y Android no deja actualizar,
desinstálalo primero (las versiones antiguas estaban firmadas de otra manera).

---

- **Android APK fixed**: the previous one was published unsigned and Android said "package
  is invalid". It is now always signed (v1, v2 and v3, as TheXian10) and verified first.
- **More modern interface**: toggle switches, animated segmented controls, gradient
  buttons, icon tiles for content types and gallery cards that lift on hover.
- **Installers reviewed**: the Linux package declares its libraries, and the Mac and iPhone
  packages include missing metadata and are checked when built.

## Novedades de la versión 2.2 · What's new in 2.2

- **Interfaz renovada**: menú lateral animado, cabeceras con icono, barras de
  desplazamiento finas, tarjetas con sombra suave, avisos con animación y una barra
  inferior más limpia con los datos del código.
- **Vista previa nítida** a la resolución de la pantalla, con fondo claro, oscuro o a
  cuadros.
- **Atajos de teclado** (Ctrl+S, Ctrl+Mayús+C, Ctrl+O, Ctrl+Mayús+S, F1) y ventana
  «Acerca de».
- **Mucho más rápido**: el dibujo usa todos los núcleos del procesador (de 5 a 8 veces más
  rápido) y gasta mucha menos memoria al exportar en tamaños grandes.

---

- **Refreshed interface**: animated side menu, section headers with icons, thin scrollbars,
  softly shadowed cards, animated notifications and a cleaner bottom bar.
- **Sharp preview** at screen resolution, on a light, dark or checkered background.
- **Keyboard shortcuts** (Ctrl+S, Ctrl+Shift+C, Ctrl+O, Ctrl+Shift+S, F1) and an About window.
- **Much faster**: drawing uses every CPU core (5–8× faster) and far less memory for large
  exports.

## Novedades de la versión 2.1 · What's new in 2.1

- **Nuevos tipos de marco**: burbuja de diálogo, visor de cámara y foto polaroid.
- **Nuevas formas**: gotas, octágonos, red (puntos unidos) y orgánico; nuevo marco de ojo
  «pétalo» y centros «cruz», «flor» y «nueve puntos».
- **9 iconos listos** para el centro del QR y opción para recortar el logo en círculo.
- **31 diseños** en la galería, ahora con categorías, y botón **«Sorpréndeme»**.
- **Deshacer / rehacer** (Ctrl+Z / Ctrl+Y) y guardado en **JPG**.

---

- **New frame types**: speech bubble, camera viewfinder and instant photo.
- **New shapes**: drops, octagons, network and organic; new "petal" eye frame and
  "plus", "flower" and "nine dots" eye centers.
- **9 ready-made center icons** and an option to crop the logo into a circle.
- **31 designs** in the gallery, now with categories, plus a **"Surprise me"** button.
- **Undo / redo** (Ctrl+Z / Ctrl+Y) and **JPG** export.

## Descargas · Downloads

| Sistema / System | Archivo / File |
|---|---|
| **Windows** (10/11, 64 bits) | `…-Windows-Instalador.exe` (instalador) · `…-Windows-portable.zip` (sin instalar) |
| **Linux** (x86_64) | `…-Linux-amd64.deb` (Debian, Ubuntu, Mint…) · `…-Linux-x86_64.tar.gz` (cualquier distribución) |
| **macOS** (11+, Apple Silicon e Intel) | `…-macOS.dmg` |
| **Android** (7.0+) | `…-Android.apk` |
| **iOS / iPadOS** (14+) | `…-iOS-sin-firmar.ipa` |

### Cómo instalar

- **Windows**: abre el instalador. Si Windows SmartScreen avisa, pulsa *Más información →
  Ejecutar de todas formas* (el programa no está firmado con un certificado de pago).
- **Linux**: `sudo apt install ./SuperQR-…-Linux-amd64.deb`, o descomprime el `.tar.gz`
  y ejecuta `./super-qr`.
- **macOS**: abre el `.dmg` y arrastra *Super QR* a *Aplicaciones*. La primera vez, haz
  clic derecho en la app → *Abrir* (no está notarizada por Apple).
- **Android**: abre el `.apk` en el teléfono y permite instalar apps de origen desconocido.
- **iOS**: Apple no permite instalar apps sin firmar directamente. Instala el `.ipa` con
  [AltStore](https://altstore.io) o [Sideloadly](https://sideloadly.io) usando tu cuenta
  de Apple.

### How to install

- **Windows**: run the installer. If SmartScreen warns you, click *More info → Run anyway*
  (the app isn't signed with a paid certificate).
- **Linux**: `sudo apt install ./SuperQR-…-Linux-amd64.deb`, or extract the `.tar.gz` and
  run `./super-qr`.
- **macOS**: open the `.dmg` and drag *Super QR* to *Applications*. The first time,
  right-click the app → *Open* (it isn't notarized by Apple).
- **Android**: open the `.apk` on your phone and allow installing unknown apps.
- **iOS**: Apple doesn't allow installing unsigned apps directly. Install the `.ipa` with
  [AltStore](https://altstore.io) or [Sideloadly](https://sideloadly.io) using your Apple ID.

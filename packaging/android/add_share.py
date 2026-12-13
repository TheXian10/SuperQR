"""Añade al APK de cargo-apk la actividad «Compartir → Super QR».

cargo-apk solo sabe declarar una actividad (la NativeActivity, sin código Java). Este
script rehace el APK con:

- el manifiesto de cargo-apk más `ShareActivity` (recibe el texto compartido por otras
  apps), `hasCode="true"` y la app principal en modo `singleTask` (una sola ventana);
- `classes.dex` con `ShareActivity` compilada (javac + d8);
- las bibliotecas nativas (`lib/`) del APK original.

El resultado queda sin firmar: se alinea y firma después con zipalign y apksigner.

Uso: python3 add_share.py <apk de cargo-apk> <carpeta apk de cargo-apk> <salida.apk>
Necesita ANDROID_HOME con platforms;android-34 y build-tools;34.0.0, y javac.
"""
import os, re, subprocess, sys, tempfile, zipfile, glob

apk_in, apk_dir, apk_out = sys.argv[1], sys.argv[2], sys.argv[3]
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..'))
sdk = os.environ['ANDROID_HOME']
jar = os.path.join(sdk, 'platforms', 'android-34', 'android.jar')
bt = os.path.join(sdk, 'build-tools', '34.0.0')

def run(*cmd):
    print('+', ' '.join(cmd), flush=True)
    subprocess.run(cmd, check=True)

# ── Manifiesto
src = os.path.join(apk_dir, 'AndroidManifest.xml')
man = open(src, encoding='utf-8').read()
if 'hasCode=' in man:
    man = re.sub(r'android:hasCode="[^"]*"', 'android:hasCode="true"', man)
else:
    man = man.replace('<application', '<application android:hasCode="true"', 1)
# La actividad principal: una sola ventana, que se trae al frente al compartir.
m = re.search(r'<activity\b[^>]*android:name="android\.app\.NativeActivity"[^>]*>', man, re.S)
assert m, 'No se encontró la NativeActivity en el manifiesto'
tag = m.group(0)
if 'launchMode' not in tag:
    man = man.replace(tag, tag.replace('<activity', '<activity android:launchMode="singleTask"', 1), 1)
share = '''
        <activity android:name="io.github.thexian10.qrcreator.ShareActivity"
            android:exported="true"
            android:excludeFromRecents="true"
            android:noHistory="true"
            android:theme="@android:style/Theme.Translucent.NoTitleBar">
            <intent-filter>
                <action android:name="android.intent.action.SEND" />
                <category android:name="android.intent.category.DEFAULT" />
                <data android:mimeType="text/plain" />
            </intent-filter>
        </activity>
    '''
assert '</application>' in man
man = man.replace('</application>', share + '</application>', 1)

work = tempfile.mkdtemp()
man_path = os.path.join(work, 'AndroidManifest.xml')
open(man_path, 'w', encoding='utf-8').write(man)
print(man)

# ── Código Java → classes.dex
java = glob.glob(os.path.join(here, 'java', '**', '*.java'), recursive=True)
classes = os.path.join(work, 'classes')
os.makedirs(classes)
run('javac', '--release', '8', '-cp', jar, '-d', classes, *java)
class_files = glob.glob(os.path.join(classes, '**', '*.class'), recursive=True)
dex_dir = os.path.join(work, 'dex')
os.makedirs(dex_dir)
run(os.path.join(bt, 'd8'), '--release', '--min-api', '24', '--lib', jar, '--output', dex_dir, *class_files)

# ── Recursos y manifiesto compilados
base = os.path.join(work, 'base.apk')
res = os.path.join(root, 'packaging', 'icons', 'android', 'res')
run(os.path.join(bt, 'aapt'), 'package', '-f', '-M', man_path, '-S', res, '-I', jar, '-F', base)

# ── APK final: recursos + classes.dex + bibliotecas nativas (y assets, si hay)
with zipfile.ZipFile(apk_out, 'w') as out:
    names = set()
    with zipfile.ZipFile(base) as b:
        for info in b.infolist():
            out.writestr(info, b.read(info.filename))
            names.add(info.filename)
    out.write(os.path.join(dex_dir, 'classes.dex'), 'classes.dex', compress_type=zipfile.ZIP_DEFLATED)
    with zipfile.ZipFile(apk_in) as a:
        for info in a.infolist():
            n = info.filename
            if (n.startswith('lib/') or n.startswith('assets/')) and n not in names:
                ct = zipfile.ZIP_STORED if n.endswith('.so') else zipfile.ZIP_DEFLATED
                out.writestr(zipfile.ZipInfo(n, date_time=info.date_time), a.read(n), compress_type=ct)
                names.add(n)
    libs = [n for n in names if n.startswith('lib/')]
    assert libs, 'El APK original no tiene bibliotecas nativas'
    print('bibliotecas:', sorted(libs))
print('APK con «Compartir» listo:', apk_out)

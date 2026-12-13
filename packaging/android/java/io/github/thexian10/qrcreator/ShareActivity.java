package io.github.thexian10.qrcreator;

import android.app.Activity;
import android.app.NativeActivity;
import android.content.Intent;
import android.os.Bundle;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;

/**
 * Recibe lo que otra app comparte con Super QR («Compartir → Super QR»): deja el texto
 * en un archivo de la app y abre (o trae al frente) la app, que lo lee y crea su código.
 * No muestra nada: se cierra al momento.
 */
public class ShareActivity extends Activity {
    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        try {
            Intent in = getIntent();
            String text = null;
            if (in != null && Intent.ACTION_SEND.equals(in.getAction())) {
                CharSequence cs = in.getCharSequenceExtra(Intent.EXTRA_TEXT);
                if (cs != null) {
                    text = cs.toString();
                }
            }
            if (text != null && !text.trim().isEmpty()) {
                // Como mucho 4000 caracteres (un QR no admite mucho más).
                if (text.length() > 4000) {
                    text = text.substring(0, 4000);
                }
                File tmp = new File(getFilesDir(), "compartido.tmp");
                FileOutputStream out = new FileOutputStream(tmp);
                out.write(text.getBytes(StandardCharsets.UTF_8));
                out.close();
                tmp.renameTo(new File(getFilesDir(), "compartido.txt"));
            }
            Intent open = new Intent(this, NativeActivity.class);
            open.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_REORDER_TO_FRONT);
            startActivity(open);
        } catch (Exception e) {
            // Si algo falla, simplemente no se abre nada.
        }
        finish();
    }
}

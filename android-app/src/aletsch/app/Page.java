package aletsch.app;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.widget.Toast;
import java.io.File;
import java.io.FileInputStream;
import java.io.InputStream;
import java.io.OutputStream;

/** What the screens of the app share: their looks, and saving a copy of a file. */
abstract class Page extends Activity {
    private static final int SAVE = 1;
    /** What is being saved; it outlives the screen, which Android may take away meanwhile. */
    private static File saving;

    Look look;

    /** The language and the colours the user chose: before anything is shown. */
    void dress() {
        Settings.language(this);
        look = new Look(this);
        dress(this, look);
    }

    /** The bars of the system in the colours of the screen. */
    static void dress(Activity screen, Look look) {
        screen.getWindow().setStatusBarColor(look.ground);
        screen.getWindow().setNavigationBarColor(look.ground);
        screen.getWindow().setBackgroundDrawable(look.shape(look.ground, 0, 0));
        // LIGHT_STATUS_BAR | LIGHT_NAVIGATION_BAR: dark signs on a light ground.
        screen.getWindow().getDecorView().setSystemUiVisibility(look.dark ? 0 : 0x2000 | 0x10);
    }

    void say(String words) {
        Toast.makeText(this, words, 1).show();
    }

    static String number(int count) {
        return String.format(java.util.Locale.ROOT, "%,d", count);
    }

    AlertDialog.Builder dialog(String title) {
        // THEME_DEVICE_DEFAULT_DARK and _LIGHT.
        return new AlertDialog.Builder(this, look.dark ? 4 : 5).setTitle(title);
    }

    /** Let the user pick where a copy goes, with Android's own picker. */
    void save(File file, String type) {
        saving = file;
        Intent pick = new Intent("android.intent.action.CREATE_DOCUMENT");
        pick.addCategory("android.intent.category.OPENABLE");
        pick.setType(type);
        pick.putExtra("android.intent.extra.TITLE", file.getName());
        startActivityForResult(pick, SAVE);
    }

    @Override
    protected void onActivityResult(int which, int result, Intent data) {
        super.onActivityResult(which, result, data);
        Uri to = data == null ? null : data.getData();
        if (which != SAVE || result != -1 || to == null) {
            return;
        }
        if (saving == null) {
            say(Words.of("另存失敗，請再試一次。", "Could not save. Please try again."));
            return;
        }
        try {
            InputStream in = new FileInputStream(saving);
            OutputStream out = getContentResolver().openOutputStream(to);
            byte[] part = new byte[1 << 16];
            for (int read = in.read(part); read > 0; read = in.read(part)) {
                out.write(part, 0, read);
            }
            out.close();
            in.close();
            say(Words.of("已另存。", "Saved."));
        } catch (Exception error) {
            say(Words.of("另存失敗：", "Could not save: ") + error);
        }
    }
}

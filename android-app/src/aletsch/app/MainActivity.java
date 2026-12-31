package aletsch.app;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import java.io.File;
import java.io.FileInputStream;
import java.io.InputStream;
import java.io.OutputStream;

/** The one screen of the app: what it does, how to switch it on, start and stop. */
public final class MainActivity extends Activity {
    private static final int SAVE_TEXT = 1;
    private static final int SAVE_JSON = 2;

    private final Handler main = new Handler(Looper.getMainLooper());
    private TextView status;
    private Button start;
    private Button here;
    private Button stop;
    private Button restarted;
    private Button rehearse;
    private Button saveText;
    private Button saveJson;
    private boolean shown;

    private Button button(LinearLayout into, String words, View.OnClickListener pressed) {
        Button button = new Button(this);
        button.setText(words);
        button.setOnClickListener(pressed);
        into.addView(button, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT));
        return button;
    }

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        LinearLayout all = new LinearLayout(this);
        all.setOrientation(1);
        all.setPadding(48, 48, 48, 48);
        TextView title = new TextView(this);
        title.setText("Aletsch 阿萊奇備份器");
        title.setTextSize(24);
        all.addView(title);
        TextView about = new TextView(this);
        about.setTextSize(15);
        about.setPadding(0, 24, 0, 24);
        about.setText(Words.of(
                "把 LINE 的聊天文字備份到這支手機，不需要電腦，也不連網路。\n\n"
                        + "怎麼用\n1. 按「開啟無障礙設定」，啟用 Aletsch。\n"
                        + "2. 回到這裡按「開始」。\n"
                        + "3. 切換到 LINE，打開要備份的聊天。\n"
                        + "4. 等它讀完，過程中不要碰螢幕。\n\n"
                        + "想提早結束，離開 LINE 即可，已經讀到的內容會存下來。\n\n"
                        + "很長的聊天\n一次最多讀 " + ReadService.linesPerStart(this) + " 行，避免 LINE 當掉。要接著備份：\n"
                        + "1. 到「設定 → 應用程式 → LINE」按「強制停止」，再重新打開 LINE。\n"
                        + "2. 回到這裡按「我已經重開 LINE」。\n"
                        + "3. 在 LINE 打開同一個聊天，按右上角的搜尋，再按月曆，選擇備份檔寫的那一天，然後按左上角返回。\n"
                        + "4. 回到這裡按「從畫面上這裡繼續往回讀」，再切回 LINE。\n"
                        + "各段會自動接成一份。\n\n"
                        + "Aletsch 只會捲動聊天，不打字、不傳送。備份檔只存在這支手機。\n\n"
                        + "這是實驗版，只備份文字，照片、貼圖和檔案只會記下 [照片] 這類標記。",
                "Back up the text of your LINE chats to this phone. No computer or network needed.\n\n"
                        + "How to use it\n1. Tap Open Accessibility settings and turn Aletsch on.\n"
                        + "2. Come back here and tap Start.\n"
                        + "3. Switch to LINE and open the chat you want to back up.\n"
                        + "4. Do not touch the screen until it finishes.\n\n"
                        + "To stop early, leave LINE. Everything read so far is saved.\n\n"
                        + "Very long chats\nAletsch reads at most " + ReadService.linesPerStart(this) + " lines at a time, so that LINE does not crash. To continue:\n"
                        + "1. In Settings → Apps → LINE, tap Force stop, then open LINE again.\n"
                        + "2. Come back here and tap I restarted LINE.\n"
                        + "3. In LINE, open the same chat, tap search at the top right, then the calendar, pick the date noted in the backup, and tap the back arrow.\n"
                        + "4. Come back here, tap Read on from here, then switch back to LINE.\n"
                        + "The parts are joined automatically.\n\n"
                        + "Aletsch only scrolls the chat. It never types or sends anything, and the backup stays on this phone.\n\n"
                        + "This is an experimental version. It backs up text only; photos, stickers and files are noted with marks such as [照片] (photo)."));
        button(all, Words.of("開啟無障礙設定", "Open Accessibility settings"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                startActivity(new Intent("android.settings.ACCESSIBILITY_SETTINGS"));
            }
        });
        start = button(all, Words.of("開始（按下後切換到 LINE）", "Start (then switch to LINE)"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                ReadService service = ReadService.running;
                if (service != null) {
                    service.start(ReadService.LINE, 0, null);
                }
            }
        });
        here = button(all, Words.of("從畫面上這裡繼續往回讀", "Read on from here"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                ReadService service = ReadService.running;
                if (service != null) {
                    service.startFromHere();
                }
            }
        });
        stop = button(all, Words.of("停止", "Stop"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                ReadService service = ReadService.running;
                if (service != null) {
                    service.stop();
                }
            }
        });
        restarted = button(all, Words.of("我已經重開 LINE", "I restarted LINE"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                ReadService service = ReadService.running;
                if (service != null) {
                    service.restarted();
                }
            }
        });
        rehearse = button(all, Words.of("試讀（虛構的聊天，不需要 LINE）", "Rehearse (a made-up chat, no LINE needed)"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                startActivity(new Intent(MainActivity.this, RehearsalActivity.class));
            }
        });
        saveText = button(all, Words.of("另存文字檔…", "Save the text file to…"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                save(ReadService.savedText, "text/plain", SAVE_TEXT);
            }
        });
        saveJson = button(all, Words.of("另存 JSON 檔…", "Save the JSON to…"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                save(ReadService.savedJson, "application/json", SAVE_JSON);
            }
        });
        status = new TextView(this);
        status.setTextSize(15);
        status.setPadding(0, 32, 0, 32);
        all.addView(status);
        // The buttons stand first: the words alone fill the screen of a phone.
        all.addView(about);
        ScrollView scroll = new ScrollView(this);
        scroll.addView(all);
        setContentView(scroll);
    }

    /** Let the user pick where a copy goes, with Android's own picker. */
    private void save(File file, String type, int which) {
        if (file == null) {
            return;
        }
        Intent pick = new Intent("android.intent.action.CREATE_DOCUMENT");
        pick.addCategory("android.intent.category.OPENABLE");
        pick.setType(type);
        pick.putExtra("android.intent.extra.TITLE", file.getName());
        startActivityForResult(pick, which);
    }

    @Override
    protected void onActivityResult(int which, int result, Intent data) {
        super.onActivityResult(which, result, data);
        File file = which == SAVE_TEXT ? ReadService.savedText : which == SAVE_JSON ? ReadService.savedJson : null;
        Uri to = data == null ? null : data.getData();
        if (result != -1 || file == null || to == null) {
            return;
        }
        try {
            InputStream in = new FileInputStream(file);
            OutputStream out = getContentResolver().openOutputStream(to);
            byte[] part = new byte[1 << 16];
            for (int read = in.read(part); read > 0; read = in.read(part)) {
                out.write(part, 0, read);
            }
            out.close();
            in.close();
        } catch (Exception error) {
            status.setText(Words.of("另存失敗：", "Saving failed: ") + error);
        }
    }

    private final Runnable refresh = new Runnable() {
        @Override
        public void run() {
            boolean on = ReadService.running != null;
            boolean busy = ReadService.reading;
            start.setEnabled(on && !busy);
            here.setEnabled(on && !busy);
            restarted.setEnabled(on && !busy);
            rehearse.setEnabled(on && !busy);
            stop.setEnabled(busy);
            saveText.setEnabled(ReadService.savedText != null && !busy);
            saveJson.setEnabled(ReadService.savedJson != null && !busy);
            status.setText((on ? Words.of("無障礙服務：已開啟", "Accessibility service: on")
                    : Words.of("無障礙服務：尚未開啟（請先按「開啟無障礙設定」）", "Accessibility service: off (tap Open Accessibility settings)"))
                    + "\n\n" + ReadService.state);
            if (shown) {
                main.postDelayed(this, 500);
            }
        }
    };

    @Override
    protected void onResume() {
        super.onResume();
        shown = true;
        main.post(refresh);
    }

    @Override
    protected void onPause() {
        super.onPause();
        shown = false;
        main.removeCallbacks(refresh);
    }
}

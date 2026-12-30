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
                "把 LINE 畫面上開著的那一個聊天室讀成文字檔，全程在這支手機上完成，不需要電腦，也不連網路。\n\n"
                        + "怎麼用：\n1. 按上面的第一個按鈕，在「無障礙」設定裡開啟 Aletsch。\n"
                        + "2. 回到這裡按「開始」，再切到 LINE、打開要備份的聊天室。\n"
                        + "3. 它會自己往上捲、往回讀，最多 " + ReadService.linesPerStart(this) + " 行就會自己停下（LINE 會把讀過的都留在記憶體，讀太多會當掉）。讀的時候請不要碰螢幕；離開 LINE 就會停下並存下已讀到的部分。\n"
                        + "4. 沒有讀到開頭時，檔案和這裡都會寫明只讀到哪一天。很長的聊天要分段讀，見下面。\n\n"
                        + "很長的聊天怎麼接著讀：把 LINE 完全關掉再打開（設定 → 應用程式 → LINE → 強制停止），回這裡按「我已經重開 LINE」；再到 LINE 打開同一個聊天室，按右上角的搜尋（放大鏡）、再按月曆，選檔案寫的「只往回讀到」的那一天，等畫面跳到那天後按左上角返回；回這裡按「從畫面上這裡繼續往回讀」，再切回 LINE。讀完會自動和先前的接成一份。\n\n"
                        + "它只看畫面、只捲動訊息列表：不輸入、不傳送、不按 LINE 裡的任何東西。"
                        + "讀到的內容只存在這支手機上這個 App 自己的資料夾。\n\n"
                        + "實驗性：只有畫面樹模式，一次一個聊天室；照片、貼圖、檔案只記成 [照片] 這類標記。",
                "Reads the one chat that is open in LINE into a text file, all on this phone: no computer, no network.\n\n"
                        + "How:\n1. Press the first button above and switch Aletsch on under Accessibility.\n"
                        + "2. Come back, press Start, then switch to LINE and open the chat to back up.\n"
                        + "3. It scrolls up by itself and stops after " + ReadService.linesPerStart(this) + " lines at most (LINE keeps in memory what was read, and too much makes it crash). Do not touch the screen meanwhile; leaving LINE stops it and keeps what was read.\n"
                        + "4. Where the beginning was not reached, the files and this page say which day it read back to. A very long chat is read in parts, see below.\n\n"
                        + "To read on in a very long chat: close LINE completely and open it again (Settings → Apps → LINE → Force stop), come back and press \"I restarted LINE\"; open the same chat in LINE, press the search (magnifying glass) at the top right, then the calendar, choose the day the file says it read back to, and when the chat stands there press the arrow at the top left; come back, press \"Read on from here\" and switch to LINE again. The parts are joined into one by themselves.\n\n"
                        + "It only looks at the screen and scrolls the list of messages: it types nothing, sends nothing and presses nothing in LINE. "
                        + "What it reads stays in this app's own folder on this phone.\n\n"
                        + "Experimental: tree mode only, one chat per run; photos, stickers and files are noted as marks like [照片]."));
        button(all, Words.of("開啟無障礙設定", "Open Accessibility settings"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                startActivity(new Intent("android.settings.ACCESSIBILITY_SETTINGS"));
            }
        });
        start = button(all, Words.of("開始（然後切到 LINE 的聊天室）", "Start (then switch to the chat in LINE)"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                ReadService service = ReadService.running;
                if (service != null) {
                    service.start(ReadService.LINE, 0, null);
                }
            }
        });
        here = button(all, Words.of("從畫面上這裡繼續往回讀（分段讀很長的聊天室）", "Read on from here (a very long chat, in parts)"), new View.OnClickListener() {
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
        rehearse = button(all, Words.of("試讀（不需要 LINE，讀一個編出來的聊天室）", "Rehearse (no LINE needed: reads a made-up chat)"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                startActivity(new Intent(MainActivity.this, RehearsalActivity.class));
            }
        });
        saveText = button(all, Words.of("把文字檔另存到…", "Save the text file to…"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                save(ReadService.savedText, "text/plain", SAVE_TEXT);
            }
        });
        saveJson = button(all, Words.of("把 JSON 另存到…", "Save the JSON to…"), new View.OnClickListener() {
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
                    : Words.of("無障礙服務：尚未開啟（請先按第一個按鈕）", "Accessibility service: off (press the first button)"))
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

package aletsch.app;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.DatePickerDialog;
import android.content.DialogInterface;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.View;
import android.widget.CompoundButton;
import android.widget.DatePicker;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.Switch;
import android.widget.TextView;
import android.widget.Toast;
import java.io.File;
import java.io.FileInputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.time.Instant;
import java.time.LocalDate;
import java.time.ZoneId;
import java.time.format.DateTimeFormatter;

/** The app's screen: what to do next, the last backup, and the settings. */
public final class MainActivity extends Activity {
    private static final int SAVE_TEXT = 1;
    private static final int SAVE_JSON = 2;
    private static final int[] MINUTES = {0, 5, 10, 20, 30, 60};

    private static String starting() {
        return Words.of("無障礙服務正在啟動，請再按一次。", "The accessibility service is starting. Please tap again.");
    }

    private final Handler main = new Handler(Looper.getMainLooper());
    private Look look;
    /** The parts that change with what goes on, and what they were last drawn from. */
    private LinearLayout next;
    private LinearLayout last;
    private LinearLayout guide;
    private LinearLayout settings;
    private String drawn;
    private boolean shown;

    /** The bars of the system in the colours of the screen. */
    static void dress(Activity screen, Look look) {
        screen.getWindow().setStatusBarColor(look.ground);
        screen.getWindow().setNavigationBarColor(look.ground);
        screen.getWindow().setBackgroundDrawable(look.shape(look.ground, 0, 0));
        // LIGHT_STATUS_BAR | LIGHT_NAVIGATION_BAR: dark signs on a light ground.
        screen.getWindow().getDecorView().setSystemUiVisibility(look.dark ? 0 : 0x2000 | 0x10);
    }

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        Settings.language(this);
        look = new Look(this);
        dress(this, look);
        LinearLayout all = look.column();
        all.setPadding(look.dp(20), look.dp(20), look.dp(20), look.dp(32));

        LinearLayout header = look.row();
        header.addView(look.logo(48));
        LinearLayout names = look.column();
        names.addView(look.text("Aletsch", 24, look.ink, true));
        names.addView(look.text(Words.of("阿萊奇備份器", "Backs up your LINE chats"), 14, look.soft, false));
        header.addView(names, look.part(14));
        all.addView(header, look.under(0));

        next = look.column();
        last = look.column();
        guide = look.column();
        settings = look.column();
        all.addView(next, look.under(0));
        all.addView(guide, look.under(0));
        all.addView(last, look.under(0));
        all.addView(settings, look.under(0));

        LinearLayout foot = look.row();
        foot.addView(look.button(Words.of("試讀", "Try it out"), false, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                tryOut();
            }
        }), look.part(0));
        foot.addView(look.button(Words.of("說明", "Help"), false, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                help();
            }
        }), look.part(12));
        all.addView(foot, look.under(20));

        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(look.ground);
        scroll.addView(all);
        setContentView(scroll);
        settings();
    }

    /** An empty card in `into`, in place of what was there. */
    private LinearLayout card(LinearLayout into) {
        into.removeAllViews();
        LinearLayout card = look.column();
        card.setPadding(look.dp(20), look.dp(18), look.dp(20), look.dp(20));
        card.setBackground(look.shape(look.card, 20, look.line));
        into.addView(card, look.under(18));
        return card;
    }

    private void put(LinearLayout into, View view, double room) {
        into.addView(view, look.under(room));
    }

    private static String number(int count) {
        return String.format(java.util.Locale.ROOT, "%,d", count);
    }

    // ---- what to do next

    private final View.OnClickListener start = new View.OnClickListener() {
        @Override
        public void onClick(View view) {
            ReadService service = ReadService.running;
            if (service == null) {
                say(starting());
            } else if (!ReadService.refuses(MainActivity.this) && toLine()) {
                service.start(ReadService.LINE, null);
            }
        }
    };
    private final View.OnClickListener stop = new View.OnClickListener() {
        @Override
        public void onClick(View view) {
            ReadService service = ReadService.running;
            if (service != null) {
                service.stop();
            }
        }
    };
    private final View.OnClickListener line = new View.OnClickListener() {
        @Override
        public void onClick(View view) {
            toLine();
        }
    };

    private boolean toLine() {
        Intent open = getPackageManager().getLaunchIntentForPackage(ReadService.LINE);
        if (open == null) {
            say(Words.of("這支手機沒有安裝 LINE。", "LINE is not installed on this phone."));
            return false;
        }
        startActivity(open);
        return true;
    }

    private void say(String words) {
        Toast.makeText(this, words, 1).show();
    }

    /** The system's page about an app. */
    private View.OnClickListener about(final String app) {
        return new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                startActivity(new Intent("android.settings.APPLICATION_DETAILS_SETTINGS").setData(Uri.parse("package:" + app)));
            }
        };
    }

    /** Whether the service counts as on, and since when it has not answered. */
    private boolean on;
    private long silent;

    /**
     * Android puts a service aside for some seconds now and then, though it stays switched on.
     * Only where it stays away does the user have to see to it.
     */
    private void ask() {
        if (ReadService.running != null) {
            on = true;
            silent = 0;
            return;
        }
        String all = android.provider.Settings.Secure.getString(getContentResolver(), "enabled_accessibility_services");
        silent = silent == 0 ? SystemClock.uptimeMillis() : silent;
        on = all != null && all.contains(getPackageName() + "/") && SystemClock.uptimeMillis() - silent < 15000;
    }

    private void next(Settings.Last kept) {
        LinearLayout card = card(next);
        int phase = ReadService.phase;
        if (!on) {
            tell(card, Words.of("先開啟無障礙服務", "First, turn on the accessibility service"), look.ink,
                    Words.of("Aletsch 要靠這項服務讀取聊天。在清單裡選 Aletsch，再打開開關。",
                            "Aletsch needs it to read the chat. Choose Aletsch in the list and turn it on."));
            put(card, look.button(Words.of("開啟無障礙設定", "Open Accessibility settings"), true, new View.OnClickListener() {
                @Override
                public void onClick(View view) {
                    startActivity(new Intent("android.settings.ACCESSIBILITY_SETTINGS"));
                }
            }), 16);
            if (Build.VERSION.SDK_INT >= 33) {
                put(card, look.text(Words.of("如果系統顯示「受限制的設定」，請到 Aletsch 的「應用程式資訊」頁，從右上角選單選「允許受限制的設定」，再回來啟用。",
                        "If Android shows “Restricted setting”, open the app info page for Aletsch, choose Allow restricted settings from the top-right menu, then try again."),
                        14, look.soft, false), 16);
                put(card, look.button(Words.of("應用程式資訊", "App info"), false, about(getPackageName())), 10);
            }
        } else if (phase == ReadService.WAITING) {
            tell(card, Words.of("請到 LINE 打開聊天", "Open a chat in LINE"), look.ink,
                    Words.of("打開要備份的聊天，就會自動開始。", "The backup starts by itself once the chat is open."));
            put(card, look.button(Words.of("切換到 LINE", "Go to LINE"), true, line), 16);
            put(card, look.button(Words.of("停止", "Stop"), false, stop), 10);
        } else if (phase == ReadService.READING) {
            tell(card, Words.of("備份進行中", "Backup in progress"), look.terra,
                    Words.of("已讀 ", "") + number(ReadService.linesRead) + Words.of(" 則訊息", " messages read"));
            put(card, look.button(Words.of("停止", "Stop"), true, stop), 16);
        } else if (phase == ReadService.LINE_IS_FULL) {
            tell(card, Words.of("請先重開 LINE", "Restart LINE first"), look.ink,
                    Words.of("LINE 載入太多舊訊息會當掉，所以每次重開後最多讀 ", "LINE crashes when too many old messages are loaded, so Aletsch reads at most ")
                            + number(ReadService.linesPerStart(this)) + Words.of(" 行。請照下面的步驟做。", " lines before a restart. Follow the steps below."));
        } else {
            if (phase == ReadService.DONE && kept != null) {
                boolean good = good(kept);
                tell(card, title(good),
                        good ? look.good : look.terra, result(kept) + (ReadService.state.isEmpty() ? "" : "\n" + ReadService.state));
            } else if (phase == ReadService.FAILED) {
                tell(card, Words.of("這次沒有備份", "Nothing was backed up"), look.terra, ReadService.state);
            } else if (phase == ReadService.REHEARSED) {
                boolean good = ReadService.rehearsed.startsWith("OK");
                tell(card, good ? Words.of("試讀成功", "The trial worked") : Words.of("試讀結果不一致", "The trial did not match"),
                        good ? look.good : look.terra, ReadService.state);
            } else {
                tell(card, Words.of("可以開始備份", "Ready to back up"), look.ink,
                        Words.of("按下後會切換到 LINE。打開要備份的聊天，就會自動開始。",
                                "This takes you to LINE. Open the chat you want to back up and it starts by itself."));
            }
            put(card, look.button(Words.of("開始備份", "Start backup"), true, start), 16);
        }
    }

    private void tell(LinearLayout card, String title, int colour, String words) {
        put(card, look.text(title, 21, colour, true), 0);
        put(card, look.text(words, 16, look.ink, false), 6);
    }

    static boolean good(Settings.Last kept) {
        return kept.gaps == 0 && (kept.whole() || kept.ended == Transcript.Ended.SINCE);
    }

    static String title(boolean good) {
        return good ? Words.of("備份完成", "Backup complete") : Words.of("備份了一部分", "Partly backed up");
    }

    /** How far a backup goes and what it lacks. */
    static String result(Settings.Last kept) {
        if (kept.from == null) {
            return Words.of("沒有讀到訊息：", "No message was read: ") + Words.of(kept.ended.chinese, kept.ended.english) + Words.of("。", ".");
        }
        String all = number(kept.lines) + Words.of(" 行，讀到 ", " lines, back to ") + kept.from + Words.of("。", ".");
        if (kept.whole()) {
            return all + Words.of("已經讀到聊天的開頭，沒有發現缺漏。", " This is the beginning of the chat. No gaps were found.");
        }
        if (kept.ended != Transcript.Ended.BEGINNING) {
            all += Words.of("更早的訊息不在裡面：", " Older messages are not included: ") + Words.of(kept.ended.chinese, kept.ended.english) + Words.of("。", ".");
        }
        if (kept.fromHere) {
            all += Words.of("最新的訊息也不在裡面。", " The newest messages are not included either.");
        }
        if (kept.gaps > 0) {
            all += Words.of("有 " + kept.gaps + " 處可能少了訊息。", " Messages may be missing in " + kept.gaps + (kept.gaps == 1 ? " place." : " places."));
        }
        return all;
    }

    // ---- a long chat, read in parts

    private void guide(Settings.Last kept) {
        guide.removeAllViews();
        boolean full = ReadService.phase == ReadService.LINE_IS_FULL;
        boolean lines = kept != null && kept.ended == Transcript.Ended.LINES && kept.from != null;
        boolean time = kept != null && kept.ended == Transcript.Ended.TIME && kept.from != null;
        if (!on || ReadService.reading || !full && !lines && !time) {
            return;
        }
        boolean restarted = !full && ReadService.held(this) == 0;
        LinearLayout card = card(guide);
        put(card, look.text(lines || time ? Words.of("接著備份更早的訊息", "Continue with older messages") : Words.of("重開 LINE", "Restart LINE"),
                18, look.ink, true), 0);
        if (lines || time) {
            put(card, look.text(Words.of("「" + kept.title + "」備份到 " + kept.from + "。照這些步驟繼續，各段會自動接成一份。",
                    "“" + kept.title + "” is backed up to " + kept.from + ". Follow these steps to go on. The parts are joined automatically."),
                    15, look.soft, false), 6);
        }
        int step = 1;
        if (full || lines) {
            LinearLayout one = step(card, step++, restarted, Words.of("在 LINE 的應用程式資訊頁按「強制停止」，再重新打開 LINE。",
                    "On LINE's app info page, tap Force stop. Then open LINE again."));
            if (!restarted) {
                put(one, look.button(Words.of("LINE 的應用程式資訊", "LINE's app info"), false, about(ReadService.LINE)), 10);
                put(one, look.button(Words.of("我已經重開 LINE", "I restarted LINE"), false, new View.OnClickListener() {
                    @Override
                    public void onClick(View view) {
                        ReadService.restarted(MainActivity.this);
                        refresh();
                    }
                }), 10);
            }
        }
        if (lines || time) {
            LinearLayout two = step(card, step++, false, Words.of("在 LINE 打開同一個聊天，按右上角的搜尋，再按月曆，選 " + kept.from + "，然後按左上角返回。",
                    "In LINE, open the same chat. Tap search at the top right, then the calendar, pick " + kept.from + ", and tap the back arrow."));
            put(two, look.button(Words.of("切換到 LINE", "Go to LINE"), false, line), 10);
            LinearLayout three = step(card, step, false, Words.of("畫面停在那一天後，回到這裡按「從那裡繼續」。",
                    "With that day on screen, come back here and tap Continue from there."));
            put(three, look.button(Words.of("從那裡繼續", "Continue from there"), !full && (time || restarted), new View.OnClickListener() {
                @Override
                public void onClick(View view) {
                    ReadService service = ReadService.running;
                    if (service == null) {
                        say(starting());
                    } else if (toLine()) {
                        service.startFromHere();
                    }
                }
            }), 10);
        }
    }

    /** One numbered step; what belongs to it is put into what comes back. */
    private LinearLayout step(LinearLayout card, int number, boolean done, String words) {
        LinearLayout row = look.row();
        row.setGravity(0x30);
        TextView mark = look.text(done ? "✓" : Integer.toString(number), 14, done ? look.good : look.terra, true);
        mark.setGravity(Look.MIDDLE);
        mark.setBackground(look.shape(look.well, 15, 0));
        mark.setMinWidth(look.dp(30));
        mark.setMinHeight(look.dp(30));
        row.addView(mark);
        LinearLayout side = look.column();
        side.addView(look.text(words, 15, done ? look.soft : look.ink, false));
        row.addView(side, look.part(12));
        put(card, row, 16);
        return side;
    }

    // ---- the last backup

    private void last(final Settings.Last kept) {
        last.removeAllViews();
        if (kept == null || ReadService.reading) {
            return;
        }
        LinearLayout card = card(last);
        put(card, look.text(Words.of("上次備份", "Last backup"), 14, look.soft, true), 0);
        put(card, look.text(kept.title.isEmpty() ? kept.text.getName() : kept.title, 18, look.ink, true), 4);
        String when = DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm").format(Instant.ofEpochMilli(kept.when).atZone(ZoneId.systemDefault()));
        put(card, look.text(when + "\n" + number(kept.lines) + Words.of(" 行，", " lines, ")
                + (kept.whole() ? Words.of("完整", "complete") : Words.of("不完整", "incomplete"))
                + (kept.from == null ? "" : Words.of("，讀到 ", ", back to ") + kept.from), 15, look.soft, false), 4);
        put(card, look.button(Words.of("開啟", "Open"), false, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                startActivity(new Intent(MainActivity.this, BackupActivity.class));
            }
        }), 14);
        LinearLayout row = look.row();
        row.addView(look.button(Words.of("另存文字檔", "Save text file"), false, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                save(kept.text, "text/plain", SAVE_TEXT);
            }
        }), look.part(0));
        row.addView(look.button(Words.of("另存 JSON", "Save JSON"), false, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                save(kept.json, "application/json", SAVE_JSON);
            }
        }), look.part(10));
        put(card, row, 10);
    }

    /** Let the user pick where a copy goes, with Android's own picker. */
    private void save(File file, String type, int which) {
        Intent pick = new Intent("android.intent.action.CREATE_DOCUMENT");
        pick.addCategory("android.intent.category.OPENABLE");
        pick.setType(type);
        pick.putExtra("android.intent.extra.TITLE", file.getName());
        startActivityForResult(pick, which);
    }

    @Override
    protected void onActivityResult(int which, int result, Intent data) {
        super.onActivityResult(which, result, data);
        Settings.Last kept = Settings.last(this);
        Uri to = data == null ? null : data.getData();
        if (result != -1 || kept == null || to == null) {
            return;
        }
        try {
            InputStream in = new FileInputStream(which == SAVE_TEXT ? kept.text : kept.json);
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

    // ---- settings

    private void settings() {
        final Settings now = Settings.of(this);
        LinearLayout card = card(settings);
        put(card, look.text(Words.of("設定", "Settings"), 18, look.ink, true), 0);
        choice(card, Words.of("從哪一天開始", "Start from"), now.since == null ? Words.of("全部", "All messages") : now.since.toString(),
                new View.OnClickListener() {
                    @Override
                    public void onClick(View view) {
                        askSince(now.since);
                    }
                });
        choice(card, Words.of("最多讀幾分鐘", "Time limit"), minutes(now.minutes), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                askMinutes(now.minutes);
            }
        });
        choice(card, Words.of("備份檔裡我的名字", "My name in the backup"), now.name, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                askName(now.name);
            }
        });
        toggle(card, Words.of("讀取時顯示遮罩", "Cover LINE while reading"),
                Words.of("關掉可以直接看讀取過程。", "Turn this off to watch it work."), now.cover,
                new CompoundButton.OnCheckedChangeListener() {
                    @Override
                    public void onCheckedChanged(CompoundButton view, boolean on) {
                        Settings.cover(MainActivity.this, on);
                    }
                });
        toggle(card, Words.of("讀取時螢幕保持亮著", "Keep the screen on while reading"),
                Words.of("螢幕關掉，備份就會停止。", "The backup stops when the screen turns off."), now.awake,
                new CompoundButton.OnCheckedChangeListener() {
                    @Override
                    public void onCheckedChanged(CompoundButton view, boolean on) {
                        Settings.awake(MainActivity.this, on);
                    }
                });
        // Each language by its own name, for whoever does not read the other.
        LinearLayout tongues = look.row();
        for (final boolean chinese : new boolean[] {true, false}) {
            tongues.addView(look.button(chinese ? "中文" : "English", chinese == Words.chinese(), new View.OnClickListener() {
                @Override
                public void onClick(View view) {
                    if (chinese != Words.chinese()) {
                        Settings.language(MainActivity.this, chinese);
                        recreate();
                    }
                }
            }), look.part(chinese ? 0 : 10));
        }
        put(card, tongues, 18);
    }

    private void rule(LinearLayout card) {
        View rule = new View(this);
        rule.setBackgroundColor(look.line);
        LinearLayout.LayoutParams place = new LinearLayout.LayoutParams(Look.MATCH, Math.max(1, look.dp(0.7)));
        card.addView(rule, place);
    }

    private void choice(LinearLayout card, String name, String value, View.OnClickListener pressed) {
        LinearLayout row = look.row();
        row.setPadding(0, look.dp(14), 0, look.dp(14));
        row.setMinimumHeight(look.dp(52));
        row.setBackground(look.pressed(look.card, 8, 0, look.terra));
        row.addView(look.text(name, 16, look.ink, false), look.part(0));
        TextView now = look.text(value, 16, look.terra, true);
        now.setGravity(5);
        LinearLayout.LayoutParams place = new LinearLayout.LayoutParams(Look.WRAP, Look.WRAP);
        place.leftMargin = look.dp(12);
        row.addView(now, place);
        row.setOnClickListener(pressed);
        put(card, row, 0);
        rule(card);
    }

    private void toggle(LinearLayout card, String name, String words, boolean on, CompoundButton.OnCheckedChangeListener changed) {
        LinearLayout row = look.row();
        row.setPadding(0, look.dp(12), 0, 0);
        LinearLayout side = look.column();
        side.addView(look.text(name, 16, look.ink, false));
        side.addView(look.text(words, 14, look.soft, false));
        row.addView(side, look.part(0));
        Switch toggle = new Switch(this);
        toggle.setContentDescription(name);
        int[][] states = {{0x010100a0}, {}};
        toggle.setThumbTintList(new ColorStateList(states, new int[] {look.terra, look.soft}));
        toggle.setTrackTintList(new ColorStateList(states, new int[] {look.terra, look.line}));
        toggle.setMinimumHeight(look.dp(48));
        toggle.setChecked(on);
        toggle.setOnCheckedChangeListener(changed);
        LinearLayout.LayoutParams place = new LinearLayout.LayoutParams(Look.WRAP, Look.WRAP);
        place.leftMargin = look.dp(12);
        row.addView(toggle, place);
        put(card, row, 0);
    }

    private static String minutes(int minutes) {
        return minutes == 0 ? Words.of("不限", "None") : minutes + Words.of(" 分鐘", " minutes");
    }

    private AlertDialog.Builder dialog(String title) {
        // THEME_DEVICE_DEFAULT_DARK and _LIGHT.
        return new AlertDialog.Builder(this, look.dark ? 4 : 5).setTitle(title);
    }

    private void askSince(final LocalDate now) {
        String[] ways = {Words.of("全部", "All messages"), Words.of("選一天…", "Pick a day…")};
        dialog(Words.of("從哪一天開始", "Start from")).setItems(ways, new DialogInterface.OnClickListener() {
            @Override
            public void onClick(DialogInterface dialog, int which) {
                if (which == 0) {
                    Settings.since(MainActivity.this, null);
                    settings();
                    return;
                }
                LocalDate from = now == null ? LocalDate.now().minusMonths(1) : now;
                DatePickerDialog days = new DatePickerDialog(MainActivity.this, look.dark ? 4 : 5, new DatePickerDialog.OnDateSetListener() {
                    @Override
                    public void onDateSet(DatePicker view, int year, int month, int day) {
                        Settings.since(MainActivity.this, LocalDate.of(year, month + 1, day));
                        settings();
                    }
                }, from.getYear(), from.getMonthValue() - 1, from.getDayOfMonth());
                days.getDatePicker().setMaxDate(System.currentTimeMillis());
                days.show();
            }
        }).show();
    }

    private void askMinutes(int now) {
        String[] ways = new String[MINUTES.length];
        int chosen = 0;
        for (int at = 0; at < ways.length; at++) {
            ways[at] = minutes(MINUTES[at]);
            chosen = MINUTES[at] == now ? at : chosen;
        }
        final AlertDialog[] open = {null};
        open[0] = dialog(Words.of("最多讀幾分鐘", "Time limit")).setSingleChoiceItems(ways, chosen, new DialogInterface.OnClickListener() {
            @Override
            public void onClick(DialogInterface dialog, int which) {
                Settings.minutes(MainActivity.this, MINUTES[which]);
                settings();
                open[0].dismiss();
            }
        }).show();
    }

    private void askName(String now) {
        final EditText name = new EditText(this);
        name.setSingleLine(true);
        name.setText(now);
        name.selectAll();
        FrameLayout room = new FrameLayout(this);
        room.setPadding(look.dp(20), look.dp(8), look.dp(20), 0);
        room.addView(name);
        dialog(Words.of("備份檔裡我的名字", "My name in the backup"))
                .setMessage(Words.of("文字檔會用這個名字標示你自己傳的訊息。", "Your own messages appear under this name in the text file."))
                .setView(room)
                .setPositiveButton(Words.of("儲存", "Save"), new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface dialog, int which) {
                        Settings.name(MainActivity.this, name.getText().toString());
                        settings();
                    }
                }).setNegativeButton(Words.of("取消", "Cancel"), null).show();
    }

    // ---- trying it, and help

    private void tryOut() {
        if (ReadService.running == null) {
            say(Words.of("請先開啟無障礙服務。", "Turn on the accessibility service first."));
        } else if (!ReadService.reading) {
            startActivity(new Intent(this, RehearsalActivity.class));
        }
    }

    private void help() {
        dialog(Words.of("說明", "Help")).setMessage(Words.of(
                "Aletsch 把 LINE 聊天的文字備份到這支手機。它只會捲動聊天，不打字、不傳送，也沒有網路權限。備份檔沒有加密，請自己保管好。\n\n"
                        + "怎麼用\n按「開始備份」，在 LINE 打開要備份的聊天，等它讀完。過程中請不要操作 LINE。按「停止」會保留已經讀到的內容。\n\n"
                        + "備份什麼\n只備份文字。照片、貼圖和檔案只會留下 [照片] 這類標記。\n\n"
                        + "很長的聊天\nLINE 載入太多舊訊息會當掉，所以一次最多讀 " + number(ReadService.linesPerStart(this)) + " 行。停下來之後，畫面上會出現接著備份的步驟。\n\n"
                        + "試讀\n用一個虛構的聊天跑一次，不需要 LINE。\n\n"
                        + "這是實驗版，重要的聊天請自己核對一次。",
                "Aletsch backs up the text of your LINE chats to this phone. It only scrolls the chat. It never types or sends anything, and it has no network permission. The backup files are not encrypted, so keep them safe.\n\n"
                        + "How to use it\nTap Start backup, open the chat in LINE, and wait until it finishes. Please do not use LINE meanwhile. If you tap Stop, everything read so far is kept.\n\n"
                        + "What is backed up\nText only. Photos, stickers and files are noted with marks such as [照片] (photo).\n\n"
                        + "Very long chats\nLINE crashes when too many old messages are loaded, so Aletsch reads at most " + number(ReadService.linesPerStart(this)) + " lines at a time. When it stops there, the steps to continue appear on this screen.\n\n"
                        + "Try it out\nRuns on a made-up chat, without LINE.\n\n"
                        + "This version is experimental. Please check the backup of an important chat yourself."))
                .setPositiveButton(Words.of("關閉", "Close"), null).show();
    }

    // ---- keeping up with the service

    private void refresh() {
        Settings.Last kept = Settings.last(this);
        ask();
        String now = on + " " + ReadService.phase + " " + ReadService.reading + " " + ReadService.linesRead / 100
                + " " + ReadService.state + " " + (kept == null ? 0 : kept.when) + " " + (ReadService.held(this) == 0);
        if (!now.equals(drawn)) {
            drawn = now;
            next(kept);
            guide(kept);
            last(kept);
        }
    }

    private final Runnable again = new Runnable() {
        @Override
        public void run() {
            refresh();
            if (shown) {
                main.postDelayed(this, 500);
            }
        }
    };

    @Override
    protected void onResume() {
        super.onResume();
        shown = true;
        ReadService service = ReadService.running;
        if (service != null) {
            // What it says stands on this screen.
            service.closeEnd();
        }
        main.post(again);
    }

    @Override
    protected void onPause() {
        super.onPause();
        shown = false;
        main.removeCallbacks(again);
    }
}

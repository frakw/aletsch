package aletsch.app;

import android.accessibilityservice.AccessibilityService;
import android.accessibilityservice.AccessibilityServiceInfo;
import android.accessibilityservice.GestureDescription;
import android.content.Intent;
import android.graphics.Path;
import android.graphics.Rect;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityNodeInfo;
import android.widget.Toast;
import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.time.LocalDate;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicLong;

/**
 * The part of the app that Android lets see the screen: it reads the chat LINE shows from what
 * Android tells of the screen, and moves the list of messages with a finger of its own. It
 * presses nothing and types nothing.
 */
public final class ReadService extends AccessibilityService implements Reader.Screen {
    static final String LINE = "jp.naver.line.android";
    private static final int VIEW_SCROLLED = 0x1000;

    /** The service, while Android keeps it switched on. */
    static volatile ReadService running;
    /** Where a run is, for the app's screen. */
    static final int NOTHING = 0;
    static final int WAITING = 1;
    static final int READING = 2;
    /** A backup was written: `Settings.last` tells of it. */
    static final int DONE = 3;
    /** No backup came of it: `state` says why. */
    static final int FAILED = 4;
    /** LINE has to be closed and opened first. */
    static final int LINE_IS_FULL = 5;
    static final int REHEARSED = 6;
    static volatile int phase = NOTHING;
    /** What more there is to say of it, in words. */
    static volatile String state = "";
    static volatile boolean reading;
    /** How the last rehearsal ended. */
    static volatile String rehearsed = "";
    /** How far the run is: lines, the oldest day in view, and since when it goes. */
    static volatile int linesRead;
    static volatile LocalDate back;
    static volatile long since;
    /** What is held over LINE during a run; made and taken away where views may be. */
    private volatile Cover cover;

    /** Where the time of a run went. */
    private long millisSettling;
    private long millisTree;
    private long millisDragging;
    private int drags;
    private int nodes;
    /** Whether only the list of messages is asked for (`whole=1` in `tune.txt`: all the screen). */
    private boolean narrow = true;
    /** Whether a row is asked for with all under it at once (`single=1` in `tune.txt`: not). */
    private boolean together = true;
    /** Whether a reading is joined to the one saved before (`join=0` in `tune.txt`: not). */
    private boolean join = true;
    /** End after so many lines (`read=300` in `tune.txt`), to read the same part twice; 0: go on. */
    private int few;
    /** Whether anything is laid over LINE (`cover=0` in `tune.txt`: nothing, not even the bar). */
    private boolean over = true;
    /** Whether `looks.txt` is written: one line a look, numbers only (`trace=1`). */
    private boolean traced;
    /** Whether `rows.txt` is written: every look with its rows, words and all (`trace=2`). */
    private boolean kept;
    /** FLAG_PREFETCH_DESCENDANTS_DEPTH_FIRST | FLAG_PREFETCH_UNINTERRUPTIBLE. */
    private static final int WITH_ALL_UNDER_IT = 0x8 | 0x20;
    /** The title of the chat, asked for once in a run. */
    private Node title;
    /**
     * How the list is moved and when it counts as at rest, in milliseconds: no word from the
     * screen for `quiet`, the finger moving for `move` and held still for `hold`; `step` is the
     * part of the list's height it is moved by. These were measured on LINE: shorter (40, 100,
     * 40) and the list is still moving when it is read, and lines are lost; a longer step and
     * the finger has no more room under LINE's banners. A file `tune.txt` beside the
     * transcripts (lines `quiet=120`, `move=`, `hold=`, `step=0.5`, `whole=1` for all the
     * screen, `single=1` for one question an element) sets them for a run, for whoever measures.
     */
    private long quiet = 60;
    private long move = 120;
    private long hold = 80;
    private double step = 0.65;

    private final Handler main = new Handler(Looper.getMainLooper());
    private volatile long lastEvent;
    private final AtomicLong scrolled = new AtomicLong();
    private volatile boolean told;
    private volatile boolean stop;
    /** The app whose chat is read: LINE, or this app itself in a rehearsal. */
    private volatile String target = LINE;

    @Override
    protected void onServiceConnected() {
        running = this;
        Settings.language(this);
    }

    @Override
    public boolean onUnbind(Intent intent) {
        stop = true;
        running = null;
        return false;
    }

    @Override
    public void onInterrupt() {}

    @Override
    public void onAccessibilityEvent(AccessibilityEvent event) {
        lastEvent = SystemClock.uptimeMillis();
        try {
            if (event.getEventType() == VIEW_SCROLLED) {
                // A list that tells of moving without saying how far (the older kinds of
                // list say 0) has told nothing.
                int went = event.getScrollDeltaY();
                if (went != 0) {
                    scrolled.addAndGet(went);
                    told = true;
                }
            }
        } catch (Throwable none) {
            // An event that does not tell: the rows themselves will.
        }
    }

    /** Go on from where the chat on screen stands, for a chat that is read in parts. */
    void startFromHere() {
        if (!reading) {
            fromHere = true;
            start(LINE, null);
        }
    }

    /** Whether the reading to come begins where the chat stands; true for one reading. */
    private boolean fromHere;

    /** Read the chat `app` shows, as soon as one is on screen. */
    void start(final String app, final java.util.List<String> expected) {
        if (reading) {
            return;
        }
        reading = true;
        stop = false;
        uncover();
        linesRead = 0;
        back = null;
        state = "";
        phase = WAITING;
        target = app;
        // Android tells of what moves only in the apps the service names.
        try {
            AccessibilityServiceInfo info = getServiceInfo();
            info.packageNames = new String[] {LINE, app};
            setServiceInfo(info);
        } catch (Throwable same) {
            // As it was set up.
        }
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    read(expected);
                } catch (InterruptedException ended) {
                    none(Words.of("已停止。", "Stopped."));
                } catch (Throwable error) {
                    none(Words.of("出錯了：", "Something went wrong: ") + error);
                } finally {
                    if (expected == null && (phase == DONE || phase == FAILED || phase == LINE_IS_FULL)) {
                        showEnd();
                    } else {
                        uncover();
                    }
                    fromHere = false;
                    reading = false;
                }
            }
        }, "aletsch-reader").start();
    }

    void stop() {
        stop = true;
    }

    /** The run ended with no backup. */
    private static void none(String why) {
        state = why;
        phase = FAILED;
    }

    private void cover(final double middle, final Settings settings) {
        main.post(new Runnable() {
            @Override
            public void run() {
                if (!reading || cover != null) {
                    return;
                }
                cover = cover(middle, settings.awake);
                try {
                    cover.show(settings.cover);
                } catch (RuntimeException none) {
                    // The reading does not depend on it.
                    uncover();
                }
            }
        });
    }

    private Cover cover(double middle, boolean awake) {
        return new Cover(this, middle, awake, new Cover.Run() {
            @Override
            public int lines() {
                return linesRead;
            }

            @Override
            public String day() {
                return back == null ? null : back.toString();
            }

            @Override
            public long seconds() {
                return (SystemClock.uptimeMillis() - since) / 1000;
            }

            @Override
            public boolean stopping() {
                return stop;
            }

            @Override
            public void stop() {
                ReadService.this.stop();
            }
        });
    }

    /** Whether the app that is read is what the user has before them. */
    private boolean inFront() {
        try {
            AccessibilityNodeInfo root = getRootInActiveWindow();
            return root != null && target.contentEquals(root.getPackageName());
        } catch (RuntimeException unknown) {
            return false;
        }
    }

    /** Says over LINE how the backup ended, or why it did not begin. (A short notice is not shown where the user turned the app's notices off.) */
    private void showEnd() {
        main.post(new Runnable() {
            @Override
            public void run() {
                if (cover == null) {
                    // It never came to a reading. In this app its own screen says why.
                    if (!inFront()) {
                        return;
                    }
                    cover = cover(0, false);
                }
                Settings.Last kept = phase == DONE ? Settings.last(ReadService.this) : null;
                boolean good = kept != null && MainActivity.good(kept);
                String more = state.isEmpty() ? "" : "\n" + state;
                try {
                    cover.finish(phase == LINE_IS_FULL ? Words.of("請先重開 LINE", "Restart LINE first")
                                    : kept == null ? Words.of("這次沒有備份", "Nothing was backed up") : MainActivity.title(good), good,
                            kept == null ? state : MainActivity.result(kept) + more,
                            new android.view.View.OnClickListener() {
                                @Override
                                public void onClick(android.view.View view) {
                                    uncover();
                                    startActivity(new Intent(ReadService.this, MainActivity.class).addFlags(0x10000000));
                                }
                            }, new android.view.View.OnClickListener() {
                                @Override
                                public void onClick(android.view.View view) {
                                    uncover();
                                }
                            });
                } catch (RuntimeException none) {
                    uncover();
                }
            }
        });
    }

    /** Takes away what says how the last backup ended. */
    void closeEnd() {
        if (!reading) {
            uncover();
        }
    }

    private void uncover() {
        main.post(new Runnable() {
            @Override
            public void run() {
                if (cover != null) {
                    cover.remove();
                    cover = null;
                }
            }
        });
    }

    private void read(java.util.List<String> expected) throws Exception {
        Settings settings = Settings.of(this);
        // The user presses Start in this app and then goes to the chat: wait for it.
        double middle = 0;
        int seen = 0;
        for (int waited = 0; seen < 2; waited++) {
            if (stop || waited > 360) {
                none(stop ? Words.of("已停止。", "Stopped.") : Words.of("等了三分鐘，沒有看到聊天。", "No chat was opened within three minutes."));
                return;
            }
            Node root = look();
            Node list = root == null ? null : root.named(Phone.MESSAGE_LIST);
            seen = list == null ? 0 : seen + 1;
            middle = list == null ? 0 : list.x + list.width / 2.0;
            Thread.sleep(500);
        }
        File folder = getExternalFilesDir(null);
        if (folder == null) {
            folder = getFilesDir();
        }
        folder.mkdirs();
        tune(new File(folder, "tune.txt"));
        millisSettling = 0;
        millisTree = 0;
        millisDragging = 0;
        drags = 0;
        nodes = 0;
        title = null;
        int held = LINE.equals(target) ? held(this) : 0;
        if (LINE.equals(target) && full(most, held)) {
            phase = LINE_IS_FULL;
            state = Words.of("還沒有開始備份，請回到 Aletsch 看說明。", "The backup did not start. See Aletsch for what to do.");
            return;
        }
        if (most <= 0) {
            held = most;
        }
        boolean line = LINE.equals(target);
        Reader reader = new Reader(this, LocalDate.now(), line ? settings.minutes * 60000L : 0);
        reader.since = line ? settings.since : null;
        reader.stepPart = step;
        reader.fromHere = fromHere;
        reader.mostLines = LINE.equals(target) ? most - held : 0;
        if (few > 0) {
            reader.mostLines = reader.mostLines > 0 ? Math.min(few, reader.mostLines) : few;
        }
        reader.trace = traced ? new StringBuilder() : null;
        reader.kept = kept ? new StringBuilder() : null;
        heldBefore = held;
        running(folder, reader);
        wroteUnfinished = false;
        ownName = settings.name;
        since = SystemClock.uptimeMillis();
        phase = READING;
        if (over) {
            cover(middle, settings);
        }
        Transcript transcript;
        try {
            transcript = reader.read();
        } catch (Reader.NoChat none) {
            none(Words.of("畫面上沒有聊天，已停止。", "No chat is on screen. Stopped."));
            return;
        } catch (Reader.NotUnderstood strange) {
            none(Words.of("看不懂 LINE 顯示的日期或時間「" + strange.words + "」，已停止。請把 LINE 的語言改成中文、日文、英文或泰文，再試一次。",
                    "LINE shows a day or a time as \"" + strange.words + "\", which is not understood. Stopped."
                            + " Set LINE to Chinese, Japanese, English or Thai and try again."));
            return;
        }
        if (LINE.equals(target) && transcript.lines.isEmpty()) {
            // Nothing to write: an empty file would take the place of an earlier backup.
            handOn();
            none(transcript.ended == Transcript.Ended.SINCE
                    ? Words.of("你指定的日期之後沒有訊息，所以沒有存檔。先前的備份沒有變動。",
                            "There are no messages from the day you chose on, so nothing was saved. Earlier backups are unchanged.")
                    : Words.of("還沒讀到任何日期就停止了，所以沒有存檔。先前的備份沒有變動。",
                            "It stopped before any date was read, so nothing was saved. Earlier backups are unchanged."));
            return;
        }
        String name = "[LINE] " + transcript.fileName();
        long writing = SystemClock.uptimeMillis();
        int read = transcript.lines.size();
        String beside = "";
        if (join && LINE.equals(target)) {
            File last = new File(folder, name + ".json");
            Transcript before = saved(last);
            // One that is there but cannot be read is not written over either.
            boolean strange = before == null && (last.exists() || new File(folder, name + ".txt").exists());
            Transcript kept = strange ? null : Transcript.kept(transcript, before);
            if (kept == null) {
                // It does not meet what was saved before: neither may take the other's place.
                name += Words.of("（", " (") + transcript.lines.get(0).date + Words.of(" 到 ", " to ")
                        + transcript.lines.get(read - 1).date + Words.of("）", ")");
                name = free(name);
                beside = Words.of("和先前的備份接不起來，已另存成一個新檔案。", "It could not be joined to the earlier backup, so it was saved as a separate file.");
            } else if (kept != transcript) {
                beside = Words.of("這次讀到 ", "Read this time: ") + read + Words.of(" 行，已接上先前的備份。", " lines, joined to the earlier backup.");
                Transcript part = transcript;
                transcript = kept;
                forget(part);
            }
        }
        File text = new File(folder, name + ".txt");
        File json = new File(folder, name + ".json");
        if (expected == null) {
            // (Of a rehearsal nothing is kept: it is no backup.)
            write(text, transcript.export(ownName));
            write(json, transcript.json());
            Settings.last(this, transcript, text, json);
        }
        handOn();
        forget(transcript);
        if (LINE.equals(target)) {
            hold(this, Math.max(held, 0) + read);
        }
        // Numbers only: how long the run took and where the time went.
        write(new File(folder, "timing.txt"), "lines=" + read + " lines_kept=" + transcript.lines.size()
                + " reached_start=" + transcript.reachedStart + " ended=" + transcript.ended.name + " gaps=" + transcript.gaps
                + " ms_reading=" + reader.millisReading + " ms_going_down=" + reader.millisGoingDown
                + " looks=" + reader.looks + " looks_going_down=" + reader.looksGoingDown
                + " stepped_back=" + reader.steppedBack + " nothing_new=" + reader.looksWithNothingNew
                + " guessed=" + reader.looksGuessed + " told=" + reader.looksTold
                + " px_moved=" + Math.round(reader.pixelsMoved) + " px_asked=" + Math.round(reader.pixelsAsked)
                + " list_height=" + Math.round(reader.listHeightSeen) + " drags=" + drags
                + " looks_again=" + reader.looksAgain + " looks_torn=" + reader.looksTorn
                + " ms_settling=" + millisSettling + " ms_tree=" + millisTree
                + " ms_dragging=" + millisDragging + " nodes=" + nodes + " narrow=" + narrow + " together=" + together + " ms_parsing=" + reader.nanosParsing / 1000000
                + " ms_joining=" + reader.nanosJoining / 1000000
                + " ms_writing=" + (SystemClock.uptimeMillis() - writing)
                + " quiet=" + quiet + " move=" + move + " hold=" + hold + " step=" + step + " cover=" + (!over ? "none" : settings.cover ? "shown" : "bar") + "\n");
        if (expected != null) {
            // A rehearsal knows what it showed: say whether all of it was read.
            java.util.List<String> got = new java.util.ArrayList<String>();
            for (Transcript.Line one : transcript.lines) {
                got.add(one.date + " " + one.time + " " + one.sender + " " + one.text);
            }
            boolean same = got.equals(expected);
            rehearsed = (same ? "OK " : "DIFFERENT ") + got.size() + " of " + expected.size();
            // Kept beside the transcript, so that a rehearsal can be checked from outside.
            write(new File(folder, "rehearsal.txt"), rehearsed + ", reached the beginning " + transcript.reachedStart
                    + ", gaps " + transcript.gaps + "\n");
            if (transcript.ended == Transcript.Ended.STOPPED) {
                state = "";
                phase = NOTHING;
                return;
            }
            state = same ? Words.of("讀到的 " + got.size() + " 行和畫面上的完全一樣。", "All " + got.size() + " lines were read exactly as shown.")
                    : Words.of("讀到 " + got.size() + " 行，和畫面上的 " + expected.size() + " 行不一樣。",
                            got.size() + " lines were read, which do not match the " + expected.size() + " shown.");
            phase = REHEARSED;
            say(Words.of("試讀完成", "Practice run finished"));
            return;
        }
        state = reader.failed == null ? beside : Words.of("中途出錯：", "Something went wrong on the way: ") + reader.failed + (beside.isEmpty() ? "" : "\n" + beside);
        phase = DONE;
        say(Words.of("備份結束，回到 Aletsch 看結果。", "The backup has ended. See Aletsch for the result."));
    }

    /** How many lines may be read between two starts of LINE; 0 is no limit. */
    private int most;

    /** That number on this phone. */
    static int linesPerStart(android.content.Context context) {
        try {
            return Reader.linesFor(((android.app.ActivityManager) context.getSystemService("activity")).getLargeMemoryClass());
        } catch (RuntimeException none) {
            return Reader.LINES_PER_START;
        }
    }

    private static File heldFile(android.content.Context context) {
        return new File(context.getFilesDir(), "lines-since-line-started.txt");
    }

    /** How many lines were read since the user last said that LINE was restarted. */
    static int held(android.content.Context context) {
        try {
            return Integer.parseInt(new String(java.nio.file.Files.readAllBytes(heldFile(context).toPath()), StandardCharsets.UTF_8).trim());
        } catch (Exception none) {
            return 0;
        }
    }

    /** Whether too little may still be read before LINE is restarted. */
    static boolean full(int most, int held) {
        return most > 0 && most - held < most / 10;
    }

    /** Asked before the user is sent to LINE: whether it has to be restarted first. Then the app's screen says so. */
    static boolean refuses(android.content.Context context) {
        if (reading || !full(linesPerStart(context), held(context))) {
            return false;
        }
        phase = LINE_IS_FULL;
        return true;
    }

    private static void hold(android.content.Context context, int lines) {
        try {
            write(heldFile(context), Integer.toString(lines));
        } catch (Exception full) {
            // Nowhere to write: the limit of each run still holds.
        }
    }

    /** The user says that LINE was closed and opened again. */
    static void restarted(android.content.Context context) {
        hold(context, 0);
        if (phase == LINE_IS_FULL) {
            phase = NOTHING;
        }
    }

    private void tune(File file) {
        quiet = 60;
        move = 120;
        hold = 80;
        step = 0.65;
        narrow = true;
        together = true;
        traced = false;
        kept = false;
        join = true;
        over = true;
        few = 0;
        most = linesPerStart(this);
        try {
            for (String line : new String(java.nio.file.Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8).split("\n")) {
                String[] pair = line.trim().split("=");
                if (pair.length != 2) {
                    continue;
                }
                if (pair[0].equals("quiet")) {
                    quiet = Long.parseLong(pair[1]);
                } else if (pair[0].equals("move")) {
                    move = Long.parseLong(pair[1]);
                } else if (pair[0].equals("hold")) {
                    hold = Long.parseLong(pair[1]);
                } else if (pair[0].equals("trace")) {
                    traced = !pair[1].equals("0");
                    kept = pair[1].equals("2");
                } else if (pair[0].equals("lines")) {
                    most = Integer.parseInt(pair[1]);
                } else if (pair[0].equals("join")) {
                    join = !pair[1].equals("0");
                } else if (pair[0].equals("read")) {
                    few = Integer.parseInt(pair[1]);
                } else if (pair[0].equals("cover")) {
                    over = !pair[1].equals("0");
                } else if (pair[0].equals("single")) {
                    together = !pair[1].equals("1");
                } else if (pair[0].equals("whole")) {
                    narrow = !pair[1].equals("1");
                } else if (pair[0].equals("step")) {
                    step = Double.parseDouble(pair[1]);
                }
            }
        } catch (Exception none) {
            // No such file, or not as described: as usual.
        }
    }

    /** The whole file or, if the app is ended in the middle of it, the one that was there. */
    private static void write(File file, String text) throws Exception {
        File next = new File(file.getPath() + ".new");
        put(next, text, false);
        if (!next.renameTo(file)) {
            put(file, text, false);
            next.delete();
        }
    }

    private static void put(File file, String text, boolean after) throws Exception {
        FileOutputStream out = new FileOutputStream(file, after);
        try {
            out.write(text.getBytes(StandardCharsets.UTF_8));
        } finally {
            out.close();
        }
    }

    private File folder;
    private int heldBefore;
    private String ownName;
    private Reader reader;

    private void running(File into, Reader now) {
        folder = into;
        reader = now;
        new File(folder, "looks.txt").delete();
        new File(folder, "rows.txt").delete();
    }

    /** Write down what was kept of the looks, and hold it no longer. */
    private void handOn() throws Exception {
        if (reader.trace != null) {
            put(new File(folder, "looks.txt"), reader.trace.toString(), true);
            reader.trace.setLength(0);
        }
        if (reader.kept != null) {
            put(new File(folder, "rows.txt"), reader.kept.toString(), true);
            reader.kept.setLength(0);
        }
    }

    /** A reading saved before; null where there is none, or none of this kind. */
    private static Transcript saved(File json) {
        try {
            return Transcript.fromJson(new String(java.nio.file.Files.readAllBytes(json.toPath()), StandardCharsets.UTF_8));
        } catch (Exception none) {
            return null;
        }
    }

    /** The name of what a run leaves that was cut off: beside an older whole one, not over it. */
    private boolean wroteUnfinished;

    private File unfinished(Transcript transcript, String end) {
        return new File(folder, "[LINE] " + transcript.fileName() + Words.of("（未完成）", " (unfinished)") + end);
    }

    private void forget(Transcript transcript) {
        if (wroteUnfinished) {
            unfinished(transcript, ".txt").delete();
            unfinished(transcript, ".json").delete();
        }
    }

    /** This name, or with a number after it where there is a file of it already. */
    private String free(String name) {
        String free = name;
        for (int n = 2; new File(folder, free + ".json").exists() || new File(folder, free + ".txt").exists(); n++) {
            free = name + " (" + n + ")";
        }
        return free;
    }

    @Override
    public void soFar(Transcript transcript) {
        if (transcript.lines.isEmpty()) {
            return;
        }
        try {
            File text = unfinished(transcript, ".txt");
            File json = unfinished(transcript, ".json");
            if (!wroteUnfinished && (text.exists() || json.exists())) {
                // What an earlier run left when it was cut off: it may hold more than this one will.
                String name = text.getName().substring(0, text.getName().length() - ".txt".length());
                String free = free(name);
                text.renameTo(new File(folder, free + ".txt"));
                json.renameTo(new File(folder, free + ".json"));
            }
            wroteUnfinished = true;
            write(text, transcript.export(ownName));
            write(json, transcript.json());
            if (LINE.equals(target)) {
                Settings.last(this, transcript, text, json);
            }
            handOn();
            if (LINE.equals(target)) {
                hold(this, Math.max(heldBefore, 0) + transcript.lines.size());
            }
        } catch (Exception full) {
            // The reading goes on: it is written once more at its end.
        }
    }

    private void say(final String words) {
        main.post(new Runnable() {
            @Override
            public void run() {
                try {
                    Toast.makeText(ReadService.this, words, 1).show();
                } catch (Throwable quiet) {
                    // Nothing depends on it.
                }
            }
        });
    }

    /** The screen once nothing on it has changed for a moment, or after a second and a half. */
    @Override
    public Node look() throws InterruptedException {
        long began = SystemClock.uptimeMillis();
        while (SystemClock.uptimeMillis() - lastEvent < quiet && SystemClock.uptimeMillis() - began < 1500) {
            Thread.sleep(10);
        }
        long settled = SystemClock.uptimeMillis();
        millisSettling += settled - began;
        try {
            return tree();
        } finally {
            millisTree += SystemClock.uptimeMillis() - settled;
        }
    }

    private Node tree() throws InterruptedException {
        AccessibilityNodeInfo root = null;
        for (int tries = 0; tries < 10 && root == null; tries++) {
            root = getRootInActiveWindow();
            if (root == null) {
                Thread.sleep(100);
            }
        }
        if (root == null) {
            return null;
        }
        try {
            // Another app in front: nothing of the chat is on screen.
            if (!target.contentEquals(String.valueOf(root.getPackageName()))) {
                return new Node();
            }
            if (!narrow) {
                return describe(root);
            }
            // Only the list of messages is asked for, not the whole screen around it: every
            // element costs a question to LINE. The title is asked for once.
            java.util.List<AccessibilityNodeInfo> lists =
                    root.findAccessibilityNodeInfosByViewId(target + ":id/" + Phone.MESSAGE_LIST);
            Node screen = new Node();
            Rect bounds = new Rect();
            root.getBoundsInScreen(bounds);
            screen.width = bounds.right - bounds.left;
            screen.height = bounds.bottom - bounds.top;
            if (lists == null || lists.isEmpty()) {
                return screen;
            }
            if (title == null) {
                java.util.List<AccessibilityNodeInfo> titles =
                        root.findAccessibilityNodeInfosByViewId(target + ":id/" + Phone.CHAT_TITLE);
                title = new Node();
                if (titles != null && !titles.isEmpty()) {
                    title = describe(titles.get(0));
                }
            }
            screen.children.add(title);
            screen.children.add(describe(lists.get(0)));
            return screen;
        } finally {
            root.recycle();
        }
    }

    private Node describe(AccessibilityNodeInfo from) {
        nodes += 1;
        Node node = new Node();
        Rect bounds = new Rect();
        from.getBoundsInScreen(bounds);
        node.x = bounds.left;
        node.y = bounds.top;
        node.width = bounds.right - bounds.left;
        node.height = bounds.bottom - bounds.top;
        CharSequence text = from.getText();
        node.text = text == null ? "" : text.toString().replace("\r", "");
        CharSequence label = from.getContentDescription();
        node.label = label == null ? "" : label.toString();
        CharSequence cls = from.getClassName();
        node.cls = cls == null ? "" : cls.toString();
        String id = from.getViewIdResourceName();
        node.id = id == null ? "" : id.substring(id.lastIndexOf('/') + 1);
        int count = from.getChildCount();
        for (int at = 0; at < count; at++) {
            // From Android 13 on a child can be asked for together with all under it, in one
            // question to LINE where it took one for every element.
            AccessibilityNodeInfo child = together && Build.VERSION.SDK_INT >= 33
                    ? from.getChild(at, WITH_ALL_UNDER_IT) : from.getChild(at);
            if (child == null) {
                continue;
            }
            if (child.isVisibleToUser()) {
                node.children.add(describe(child));
            }
            child.recycle();
        }
        return node;
    }

    /**
     * A finger put down, moved in a straight line and held still before it is lifted, so that
     * the list stops where the finger does and does not run on.
     */
    @Override
    public void drag(double x, double from, double to) throws InterruptedException {
        Cover over = cover;
        while (over != null && over.touched()) {
            Thread.sleep(20);
        }
        long began = SystemClock.uptimeMillis();
        try {
            finger(x, from, to);
        } finally {
            millisDragging += SystemClock.uptimeMillis() - began;
            drags += 1;
        }
    }

    private void finger(double x, double from, double to) throws InterruptedException {
        scrolled.set(0);
        told = false;
        Path way = new Path();
        way.moveTo((float) x, (float) from);
        way.lineTo((float) x, (float) to);
        GestureDescription.StrokeDescription stroke = new GestureDescription.StrokeDescription(way, 0, move, true);
        if (!gesture(stroke)) {
            return;
        }
        Path rest = new Path();
        rest.moveTo((float) x, (float) to);
        rest.lineTo((float) x, (float) to + 1);
        gesture(stroke.continueStroke(rest, 0, hold, false));
    }

    private boolean gesture(GestureDescription.StrokeDescription stroke) throws InterruptedException {
        final CountDownLatch over = new CountDownLatch(1);
        final boolean[] done = {false};
        GestureDescription gesture = new GestureDescription.Builder().addStroke(stroke).build();
        boolean taken = dispatchGesture(gesture, new GestureResultCallback() {
            @Override
            public void onCompleted(GestureDescription gestureDescription) {
                done[0] = true;
                over.countDown();
            }

            @Override
            public void onCancelled(GestureDescription gestureDescription) {
                over.countDown();
            }
        }, main);
        if (!taken) {
            return false;
        }
        over.await(4, TimeUnit.SECONDS);
        return done[0];
    }

    @Override
    public Double scrolled() {
        // Android counts a list as scrolled further the further down it shows: the rows then
        // moved up the screen.
        return told ? Double.valueOf(-(double) scrolled.get()) : null;
    }

    @Override
    public boolean stopping() {
        return stop;
    }

    @Override
    public void pause(long milliseconds) throws InterruptedException {
        Thread.sleep(milliseconds);
    }

    @Override
    public void progress(int lines, LocalDate oldest) {
        linesRead = lines;
        if (oldest != null) {
            back = oldest;
        }
    }
}

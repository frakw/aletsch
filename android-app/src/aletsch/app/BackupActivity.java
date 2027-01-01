package aletsch.app;

import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.View;
import android.view.ViewGroup;
import android.widget.BaseAdapter;
import android.widget.LinearLayout;
import android.widget.ListView;
import android.widget.TextView;
import java.io.File;
import java.time.LocalDate;
import java.util.ArrayList;
import java.util.List;

/** Shows a backup as a chat, one's own messages at the right. */
public final class BackupActivity extends Page {
    private static final int[] FACES = {0xff8c6d5a, 0xff5f7f79, 0xff7d6a92, 0xff9a7440, 0xff57779a, 0xff93606c, 0xff6c7f52};
    private static final String[] WEEK = {"一", "二", "三", "四", "五", "六", "日"};

    /** What stands under each other: a day, or a line and whether its sender is told. */
    private static final class Row {
        LocalDate day;
        Transcript.Line line;
        boolean named;
    }

    private final Handler main = new Handler(Looper.getMainLooper());
    private LinearLayout all;

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        dress();
        all = look.column();
        all.setBackgroundColor(look.ground);
        setContentView(all);
        String path = getIntent().getStringExtra("json");
        final File json = new File(path == null ? "" : path);
        new Thread(new Runnable() {
            @Override
            public void run() {
                final Transcript read = Backup.read(json);
                final List<Row> rows = read == null ? new ArrayList<Row>() : rows(read.lines);
                main.post(new Runnable() {
                    @Override
                    public void run() {
                        show(read, rows);
                    }
                });
            }
        }).start();
    }

    private static boolean same(String a, String b) {
        return a == null ? b == null : a.equals(b);
    }

    private static List<Row> rows(List<Transcript.Line> lines) {
        List<Row> rows = new ArrayList<Row>();
        Transcript.Line before = null;
        for (Transcript.Line line : lines) {
            boolean sameDay = before != null && before.date.equals(line.date);
            if (!sameDay) {
                Row day = new Row();
                day.day = line.date;
                rows.add(day);
            }
            Row row = new Row();
            row.line = line;
            row.named = !sameDay || before.time == null || !same(before.sender, line.sender);
            rows.add(row);
            before = line;
        }
        return rows;
    }

    private void show(Transcript read, final List<Row> rows) {
        LinearLayout head = look.column();
        head.setPadding(look.dp(20), look.dp(14), look.dp(20), look.dp(12));
        head.setBackgroundColor(look.card);
        if (read == null) {
            head.addView(look.text(Words.of("這份備份讀不出來。", "This backup cannot be read."), 16, look.ink, false), look.under(0));
            all.addView(head, look.under(0));
            return;
        }
        int messages = 0;
        for (Transcript.Line line : read.lines) {
            messages += line.time == null ? 0 : 1;
        }
        head.addView(look.text(read.title, 20, look.ink, true), look.under(0));
        head.addView(look.text(number(messages) + Words.of(" 則訊息", " messages")
                + (read.lines.isEmpty() ? "" : " · " + read.lines.get(0).date + " – " + read.lines.get(read.lines.size() - 1).date)
                + (read.gaps > 0 ? "\n" + Words.of("有 " + read.gaps + " 處可能少了訊息", "Messages may be missing in " + read.gaps + (read.gaps == 1 ? " place" : " places")) : ""),
                13, look.soft, false), look.under(2));
        all.addView(head, look.under(0));
        View rule = new View(this);
        rule.setBackgroundColor(look.line);
        all.addView(rule, new LinearLayout.LayoutParams(Look.MATCH, Math.max(1, look.dp(0.7))));

        final ListView list = new ListView(this);
        list.setDivider(null);
        list.setFastScrollEnabled(true);
        list.setAdapter(new BaseAdapter() {
            @Override
            public int getCount() {
                return rows.size();
            }

            @Override
            public Object getItem(int position) {
                return rows.get(position);
            }

            @Override
            public long getItemId(int position) {
                return position;
            }

            @Override
            public View getView(int position, View old, ViewGroup parent) {
                return view(rows.get(position));
            }
        });
        all.addView(list, new LinearLayout.LayoutParams(Look.MATCH, 0, 1.0f));
        list.setSelection(Math.max(0, rows.size() - 1));

        LinearLayout ways = look.row();
        ways.setPadding(look.dp(20), look.dp(8), look.dp(20), look.dp(8));
        ways.setBackgroundColor(look.card);
        ways.addView(look.quiet(Words.of("↑ 最舊", "↑ Oldest"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                list.setSelection(0);
            }
        }), look.part(0));
        ways.addView(look.quiet(Words.of("↓ 最新", "↓ Newest"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                list.setSelection(Math.max(0, rows.size() - 1));
            }
        }), look.part(12));
        all.addView(ways, look.under(0));
    }

    private View view(Row row) {
        LinearLayout whole = look.row();
        whole.setLayoutParams(new ListView.LayoutParams(Look.MATCH, Look.WRAP));
        LinearLayout.LayoutParams wrap = new LinearLayout.LayoutParams(Look.WRAP, Look.WRAP);
        if (row.day != null) {
            whole.setGravity(Look.MIDDLE);
            whole.setPadding(0, look.dp(14), 0, look.dp(10));
            String words = Words.chinese()
                    ? row.day.toString().replace('-', '/') + "（" + WEEK[row.day.getDayOfWeek().getValue() - 1] + "）"
                    : row.day.toString();
            TextView day = look.text(words, 12, look.soft, false);
            day.setPadding(look.dp(10), look.dp(3), look.dp(10), look.dp(3));
            day.setBackground(look.shape(look.well, 12, 0));
            whole.addView(day, wrap);
            return whole;
        }
        Transcript.Line line = row.line;
        if (line.time == null) {
            whole.setGravity(Look.MIDDLE);
            whole.setPadding(look.dp(32), look.dp(4), look.dp(32), look.dp(4));
            TextView notice = look.text(line.text, 13, look.soft, false);
            notice.setGravity(Look.MIDDLE);
            whole.addView(notice, wrap);
            return whole;
        }
        boolean own = "".equals(line.sender);
        // TOP, at the right for one's own.
        whole.setGravity(own ? 0x30 | 5 : 0x30 | 3);
        whole.setPadding(look.dp(14), look.dp(row.named ? 10 : 2), look.dp(14), look.dp(2));
        int widest = getResources().getDisplayMetrics().widthPixels - look.dp(own ? 90 : 132);
        TextView words = look.text(line.text, 15, own ? look.onTerra : look.ink, false);
        words.setMaxWidth(widest);
        words.setPadding(look.dp(12), look.dp(8), look.dp(12), look.dp(8));
        words.setBackground(own ? look.shape(look.terra, 16, 0) : look.shape(look.card, 16, look.line));
        // "[照片]", "[貼圖]": what stands for something that is no text.
        words.setAlpha(line.text.startsWith("[") && line.text.endsWith("]") ? 0.75f : 1.0f);
        TextView time = look.text(line.time, 11, look.soft, false);
        LinearLayout said = look.row();
        // BOTTOM: the time stands at the foot of the bubble.
        said.setGravity(0x50);
        said.setBaselineAligned(false);
        LinearLayout.LayoutParams next = new LinearLayout.LayoutParams(Look.WRAP, Look.WRAP);
        next.leftMargin = look.dp(6);
        said.addView(own ? time : words, wrap);
        said.addView(own ? words : time, next);
        if (own) {
            whole.addView(said, wrap);
            return whole;
        }
        String name = line.sender == null ? Words.of("LINE 沒有說是誰", "LINE does not say who") : line.sender;
        TextView face = look.text(!row.named ? "" : line.sender == null ? "?" : name.substring(0, name.offsetByCodePoints(0, 1)), 15, 0xffffffff, true);
        face.setGravity(Look.MIDDLE);
        if (row.named) {
            face.setBackground(look.shape(FACES[Math.floorMod(name.hashCode(), FACES.length)], 18, 0));
        }
        whole.addView(face, new LinearLayout.LayoutParams(look.dp(36), look.dp(row.named ? 36 : 1)));
        LinearLayout side = look.column();
        if (row.named) {
            side.addView(look.text(name, 12, look.soft, false), wrap);
        }
        LinearLayout.LayoutParams under = new LinearLayout.LayoutParams(Look.WRAP, Look.WRAP);
        under.topMargin = row.named ? look.dp(3) : 0;
        side.addView(said, under);
        LinearLayout.LayoutParams beside = new LinearLayout.LayoutParams(Look.WRAP, Look.WRAP);
        beside.leftMargin = look.dp(8);
        whole.addView(side, beside);
        return whole;
    }
}

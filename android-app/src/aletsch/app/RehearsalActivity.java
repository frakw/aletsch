package aletsch.app;

import android.app.Activity;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.View;
import android.view.ViewGroup;
import android.widget.BaseAdapter;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ListView;
import android.widget.TextView;
import java.time.LocalDate;
import java.util.ArrayList;
import java.util.List;
import java.util.Random;

/**
 * A made-up chat laid out and named like one of LINE, for trying the reader without LINE: the
 * service reads it as it would a real chat, and what it read is laid against what was shown.
 */
public final class RehearsalActivity extends Activity {
    /** One row of the made-up chat. */
    private static final class Row {
        /** 0 a day, 1 a message, 2 a photo, 3 a notice. */
        int kind;
        boolean own;
        String sender = "";
        String text = "";
        String time = "";
        int lines = 1;
    }

    /** The lines a faultless reading of the rehearsal gives. */
    static List<String> expected = new ArrayList<String>();

    private final List<Row> rows = new ArrayList<Row>();
    private Look look;
    private final Handler back = new Handler(Looper.getMainLooper());

    /** Back to the app's screen, which tells how it went. */
    private final Runnable whenRead = new Runnable() {
        @Override
        public void run() {
            if (ReadService.reading) {
                back.postDelayed(this, 500);
            } else {
                finish();
            }
        }
    };

    private void makeUp() {
        Random random = new Random(7);
        LocalDate day = LocalDate.now().minusDays(9);
        int minute = 8 * 60;
        expected = new ArrayList<String>();
        for (int at = 0; at < 140; at++) {
            if (at % 19 == 0) {
                day = day.plusDays(1);
                minute = 8 * 60;
                Row divider = new Row();
                divider.text = day.getYear() + "/" + day.getMonthValue() + "/" + day.getDayOfMonth();
                rows.add(divider);
            }
            minute += 1 + random.nextInt(4);
            Row row = new Row();
            int kind = random.nextInt(10);
            row.kind = kind >= 7 && kind < 9 ? 2 : 1;
            row.own = random.nextInt(3) == 0;
            row.sender = row.own ? "" : "Sender " + (at / 6 % 3 + 1);
            row.time = String.format(java.util.Locale.ROOT, "%d:%02d", minute / 60, minute % 60);
            // Now and then a message higher than the screen. (This list does not say how far it
            // moved, as LINE's does; so these are kept under three screens.)
            row.lines = kind == 9 ? 40 + random.nextInt(30) : 1 + random.nextInt(5);
            StringBuilder text = new StringBuilder("message " + at);
            for (int line = 1; line < row.lines; line++) {
                text.append("\nline ").append(line).append(" of message ").append(at);
            }
            row.text = row.kind == 2 ? "[照片]" : text.toString();
            rows.add(row);
            String clock = String.format(java.util.Locale.ROOT, "%02d:%02d", minute / 60, minute % 60);
            expected.add(day + " " + clock + " " + row.sender + " " + row.text);
            if (at % 23 == 5) {
                Row notice = new Row();
                notice.kind = 3;
                notice.text = "notice " + at;
                rows.add(notice);
                expected.add(day + " null null " + notice.text);
            }
        }
    }

    private TextView text(String words, int id, float size) {
        TextView view = new TextView(this);
        view.setText(words);
        view.setTextSize(size);
        view.setTextColor(look.soft);
        if (id != 0) {
            view.setId(id);
        }
        return view;
    }

    private View view(Row row) {
        int wrap = ViewGroup.LayoutParams.WRAP_CONTENT;
        int match = ViewGroup.LayoutParams.MATCH_PARENT;
        FrameLayout outer = new FrameLayout(this);
        outer.setLayoutParams(new ListView.LayoutParams(match, wrap));
        if (row.kind == 0) {
            FrameLayout divider = new FrameLayout(this);
            divider.setId(Ids.CHAT_UI_ROW_DATE_INDICATOR);
            divider.setPadding(0, 24, 0, 24);
            divider.addView(text(row.text, Ids.CHAT_UI_DATE_INDICATOR_TEXT, 13),
                    new FrameLayout.LayoutParams(wrap, wrap, 17));
            outer.addView(divider, new FrameLayout.LayoutParams(match, wrap));
            return outer;
        }
        LinearLayout whole = new LinearLayout(this);
        whole.setId(Ids.CHAT_UI_ROW_SWIPEABLE_FRAMELAYOUT);
        whole.setOrientation(1);
        whole.setPadding(24, 16, 24, 16);
        outer.addView(whole, new FrameLayout.LayoutParams(match, wrap));
        if (row.kind == 3) {
            whole.addView(text(row.text, Ids.CHAT_UI_ROW_SYSTEM_MSG_TEXT, 13));
            return outer;
        }
        if (!row.own) {
            LinearLayout head = new LinearLayout(this);
            View face = new View(this);
            face.setId(Ids.CHAT_UI_ROW_THUMBNAIL);
            face.setBackgroundColor(0xff8899aa);
            head.addView(face, new LinearLayout.LayoutParams(72, 72));
            TextView name = text(row.sender, Ids.CHAT_UI_ROW_SENDER, 13);
            name.setPadding(16, 0, 0, 0);
            head.addView(name);
            whole.addView(head);
        }
        FrameLayout bubble = new FrameLayout(this);
        bubble.setId(Ids.CHAT_UI_ROW_MESSAGE_LAYOUT);
        bubble.setBackgroundColor(row.own ? 0xffc8f0c8 : 0xffe8e8e8);
        bubble.setPadding(20, 12, 20, 12);
        if (row.kind == 2) {
            View photo = new View(this);
            photo.setId(Ids.CHAT_UI_ROW_IMAGE);
            photo.setBackgroundColor(0xff557799);
            bubble.addView(photo, new FrameLayout.LayoutParams(420, 420));
        } else {
            TextView said = text(row.text, Ids.CHAT_UI_MESSAGE_TEXT, 16);
            said.setTextColor(0xff111111);
            bubble.addView(said);
        }
        LinearLayout.LayoutParams place = new LinearLayout.LayoutParams(wrap, wrap);
        // The user's own stand on the right.
        place.gravity = row.own ? 5 : 3;
        if (!row.own) {
            place.leftMargin = 88;
        }
        whole.addView(bubble, place);
        LinearLayout.LayoutParams under = new LinearLayout.LayoutParams(wrap, wrap);
        under.gravity = row.own ? 5 : 3;
        if (!row.own) {
            under.leftMargin = 88;
        }
        whole.addView(text(row.time, Ids.CHAT_UI_ROW_TIMESTAMP, 11), under);
        return outer;
    }

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        Settings.language(this);
        look = new Look(this);
        MainActivity.dress(this, look);
        makeUp();
        LinearLayout screen = look.column();
        screen.setBackgroundColor(look.ground);
        TextView title = text(Words.of("試讀聊天", "Practice chat"), Ids.HEADER_TITLE, 20);
        title.setPadding(32, 32, 32, 32);
        screen.addView(title);
        ListView list = new ListView(this);
        list.setId(Ids.CHATHISTORY_MESSAGE_LIST);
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
        screen.addView(list, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1.0f));
        setContentView(screen);
        // A chat opens somewhere over its end.
        list.setSelection(rows.size() * 2 / 3);
        ReadService service = ReadService.running;
        if (service != null) {
            ReadService.rehearsed = "";
            service.start(getPackageName(), expected);
            back.postDelayed(whenRead, 1000);
        }
    }
}

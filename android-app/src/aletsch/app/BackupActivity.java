package aletsch.app;

import android.app.Activity;
import android.os.Bundle;
import android.view.View;
import android.view.ViewGroup;
import android.widget.BaseAdapter;
import android.widget.LinearLayout;
import android.widget.ListView;
import android.widget.TextView;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

/** Shows the text file of the last backup, so that it can be looked at without another app. */
public final class BackupActivity extends Activity {
    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        Settings.language(this);
        final Look look = new Look(this);
        MainActivity.dress(this, look);
        final Settings.Last last = Settings.last(this);
        String[] read = {};
        try {
            read = last == null ? read : new String(Files.readAllBytes(last.text.toPath()), StandardCharsets.UTF_8).split("\n");
        } catch (Exception gone) {
            // An empty list, then.
        }
        final String[] lines = read;
        LinearLayout all = look.column();
        all.setBackgroundColor(look.ground);
        TextView title = look.text(last == null ? "" : last.title, 20, look.ink, true);
        title.setPadding(look.dp(20), look.dp(16), look.dp(20), look.dp(12));
        all.addView(title, look.under(0));
        ListView list = new ListView(this);
        list.setDivider(null);
        list.setFastScrollEnabled(true);
        list.setAdapter(new BaseAdapter() {
            @Override
            public int getCount() {
                return lines.length;
            }

            @Override
            public Object getItem(int position) {
                return lines[position];
            }

            @Override
            public long getItemId(int position) {
                return position;
            }

            @Override
            public View getView(int position, View old, ViewGroup parent) {
                TextView view = old != null ? (TextView) old : look.text("", 15, look.ink, false);
                String line = lines[position];
                boolean day = line.length() == 10 && line.charAt(4) == '/' && line.charAt(7) == '/';
                view.setText(line.replace("\t", "  "));
                view.setTextColor(day ? look.terra : look.ink);
                view.setPadding(look.dp(20), look.dp(day ? 12 : 3), look.dp(28), look.dp(3));
                return view;
            }
        });
        all.addView(list, new LinearLayout.LayoutParams(Look.MATCH, 0, 1.0f));
        setContentView(all);
    }
}

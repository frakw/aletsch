package aletsch.app;

import android.content.DialogInterface;
import android.content.Intent;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import java.io.File;
import java.time.Instant;
import java.time.ZoneId;
import java.time.format.DateTimeFormatter;
import java.util.List;

/** All backups on this phone: to look at, to save elsewhere, and to delete. */
public final class ShelfActivity extends Page {
    private final Handler main = new Handler(Looper.getMainLooper());
    private LinearLayout all;

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        dress();
        all = look.column();
        all.setPadding(look.dp(20), look.dp(20), look.dp(20), look.dp(32));
        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(look.ground);
        scroll.addView(all);
        setContentView(scroll);
        show(null);
        fill();
    }

    /** Long backups take a moment to read: not on the thread that draws. */
    private void fill() {
        File outer = getExternalFilesDir(null);
        final File folder = outer == null ? getFilesDir() : outer;
        new Thread(new Runnable() {
            @Override
            public void run() {
                final List<Backup> found = Backup.all(folder);
                main.post(new Runnable() {
                    @Override
                    public void run() {
                        show(found);
                    }
                });
            }
        }).start();
    }

    private void show(List<Backup> found) {
        all.removeAllViews();
        all.addView(look.text(Words.of("備份列表", "Backups"), 24, look.ink, true), look.under(0));
        if (found == null || found.isEmpty()) {
            all.addView(look.text(found == null ? Words.of("讀取中…", "Reading…") : Words.of("這支手機上還沒有備份。", "There is no backup on this phone yet."),
                    15, look.soft, false), look.under(8));
            return;
        }
        long bytes = 0;
        for (Backup one : found) {
            bytes += one.bytes;
        }
        all.addView(look.text(number(found.size()) + Words.of(" 份備份 · ", found.size() == 1 ? " backup · " : " backups · ") + Backup.size(bytes),
                15, look.soft, false), look.under(4));
        for (Backup one : found) {
            all.addView(card(one), look.under(16));
        }
    }

    private View card(final Backup one) {
        LinearLayout card = look.column();
        card.setPadding(look.dp(20), look.dp(16), look.dp(20), look.dp(18));
        card.setBackground(look.shape(look.card, 20, look.line));
        card.addView(look.text(one.title, 18, look.ink, true), look.under(0));
        String when = DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm").format(Instant.ofEpochMilli(one.when).atZone(ZoneId.systemDefault()));
        String days = one.first == null ? "" : one.first.equals(one.last) ? one.first : one.first + " – " + one.last;
        card.addView(look.text(Words.of("備份於 ", "Made ") + when + "\n" + days + "\n" + number(one.messages) + Words.of(" 則 · ", " messages · ")
                + (one.whole() ? Words.of("完整", "complete") : Words.of("不完整", "incomplete")) + " · " + Backup.size(one.bytes),
                15, look.soft, false), look.under(4));
        LinearLayout first = look.row();
        first.addView(look.quiet(Words.of("檢視", "View"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                startActivity(new Intent(ShelfActivity.this, BackupActivity.class).putExtra("json", one.json.getPath()));
            }
        }), look.part(0));
        first.addView(look.quiet(Words.of("刪除", "Delete"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                ask(one);
            }
        }), look.part(10));
        card.addView(first, look.under(12));
        LinearLayout second = look.row();
        if (one.text != null) {
            second.addView(look.quiet(Words.of("匯出 TXT", "Export TXT"), new View.OnClickListener() {
                @Override
                public void onClick(View view) {
                    save(one.text, "text/plain");
                }
            }), look.part(0));
        }
        second.addView(look.quiet(Words.of("匯出 JSON", "Export JSON"), new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                save(one.json, "application/json");
            }
        }), look.part(one.text == null ? 0 : 10));
        card.addView(second, look.under(10));
        return card;
    }

    private void ask(final Backup one) {
        if (ReadService.reading) {
            say(Words.of("備份進行中，結束後才能刪除。", "A backup is running. Delete this when it has ended."));
            return;
        }
        dialog(Words.of("刪除這份備份？", "Delete this backup?"))
                .setMessage("「" + one.title + "」\n" + Words.of("會釋放 ", "This frees ") + Backup.size(one.bytes)
                        + Words.of("，刪除後無法復原。", ". It cannot be undone."))
                .setPositiveButton(Words.of("刪除", "Delete"), new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface dialog, int which) {
                        say(!ReadService.reading && one.delete() ? Words.of("已刪除。", "Deleted.") : Words.of("沒有刪除成功。", "It could not be deleted."));
                        fill();
                    }
                }).setNegativeButton(Words.of("取消", "Cancel"), null).show();
    }
}

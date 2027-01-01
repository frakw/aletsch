package aletsch.app;

import android.content.Context;
import android.content.SharedPreferences;
import java.io.File;
import java.time.LocalDate;

/** What the user has set, and what is known of the last backup. */
final class Settings {
    /** The first day to read; null for all of the chat. */
    LocalDate since;
    /** Read for so many minutes at most; 0 is no limit. */
    int minutes;
    /** The name the user's own messages stand under in the text file. */
    String name;
    /** Whether LINE is covered from the start of a reading. */
    boolean cover;
    /** Whether the screen stays on during a reading. */
    boolean awake;

    private static SharedPreferences kept(Context context) {
        return context.getSharedPreferences("settings", 0);
    }

    static Settings of(Context context) {
        SharedPreferences kept = kept(context);
        Settings all = new Settings();
        all.since = day(kept.getString("since", ""));
        all.minutes = Math.max(0, kept.getInt("minutes", 0));
        all.name = kept.getString("name", "");
        if (all.name.isEmpty()) {
            all.name = Words.of("我", "Me");
        }
        all.cover = kept.getBoolean("cover", true);
        all.awake = kept.getBoolean("awake", true);
        return all;
    }

    /** Take up the language the user chose: before anything is said. */
    static void language(Context context) {
        Words.chosen = kept(context).getString("language", "");
    }

    static void language(Context context, boolean chinese) {
        kept(context).edit().putString("language", chinese ? "zh" : "en").apply();
        language(context);
    }

    /** Whether the screens are dark: as the user chose, else as the device is set. */
    static boolean dark(Context context) {
        String chosen = kept(context).getString("look", "");
        return chosen.isEmpty() ? (context.getResources().getConfiguration().uiMode & 0x30) == 0x20 : chosen.equals("dark");
    }

    static void dark(Context context, boolean dark) {
        kept(context).edit().putString("look", dark ? "dark" : "light").apply();
    }

    static LocalDate day(String text) {
        try {
            return LocalDate.parse(text);
        } catch (RuntimeException none) {
            return null;
        }
    }

    static void since(Context context, LocalDate day) {
        kept(context).edit().putString("since", day == null ? "" : day.toString()).apply();
    }

    static void minutes(Context context, int minutes) {
        kept(context).edit().putInt("minutes", minutes).apply();
    }

    /** A name fills one column of one line of the text file. */
    static void name(Context context, String name) {
        kept(context).edit().putString("name", name.replaceAll("\\s+", " ").trim()).apply();
    }

    static void cover(Context context, boolean on) {
        kept(context).edit().putBoolean("cover", on).apply();
    }

    static void awake(Context context, boolean on) {
        kept(context).edit().putBoolean("awake", on).apply();
    }

    /** The last backup: its two files and what is told of them. */
    static final class Last {
        File text;
        File json;
        String title;
        int lines;
        int gaps;
        /** Whether it lacks the newest messages: it was read from somewhere up the chat. */
        boolean fromHere;
        /** The first day in it; null where it has no line. */
        LocalDate from;
        Transcript.Ended ended;
        long when;

        boolean whole() {
            return ended == Transcript.Ended.BEGINNING && gaps == 0 && !fromHere;
        }
    }

    static void last(Context context, Transcript transcript, File text, File json) {
        kept(context).edit()
                .putString("last.text", text.getPath())
                .putString("last.json", json.getPath())
                .putString("last.title", transcript.title)
                .putInt("last.lines", transcript.lines.size())
                .putInt("last.gaps", transcript.gaps)
                .putBoolean("last.fromHere", transcript.fromHere)
                .putString("last.from", transcript.lines.isEmpty() ? "" : transcript.lines.get(0).date.toString())
                .putString("last.ended", transcript.ended.name())
                .putLong("last.when", System.currentTimeMillis())
                .apply();
    }

    /** Null where there is none, or its file is gone. */
    static Last last(Context context) {
        SharedPreferences kept = kept(context);
        Last last = new Last();
        last.text = new File(kept.getString("last.text", ""));
        last.json = new File(kept.getString("last.json", ""));
        if (!last.text.isFile()) {
            return null;
        }
        last.title = kept.getString("last.title", "");
        last.lines = kept.getInt("last.lines", 0);
        last.gaps = kept.getInt("last.gaps", 0);
        last.fromHere = kept.getBoolean("last.fromHere", false);
        last.from = day(kept.getString("last.from", ""));
        last.when = kept.getLong("last.when", 0);
        try {
            last.ended = Transcript.Ended.valueOf(kept.getString("last.ended", ""));
        } catch (RuntimeException unknown) {
            last.ended = Transcript.Ended.FAILED;
        }
        return last;
    }
}

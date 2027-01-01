package aletsch.app;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;

/** One of the backups in the app's folder, and what is told of it. */
final class Backup {
    private static final String BEGINS = "[LINE] ";

    File json;
    /** Null where it is gone. */
    File text;
    String title;
    Transcript.Ended ended;
    int messages;
    int gaps;
    boolean fromHere;
    String first;
    String last;
    long bytes;
    long when;

    static Transcript read(File json) {
        try {
            return Transcript.fromJson(new String(Files.readAllBytes(json.toPath()), StandardCharsets.UTF_8));
        } catch (Exception gone) {
            return null;
        }
    }

    /** The backups of a folder, the newest first; what is not one of ours is passed over. */
    static List<Backup> all(File folder) {
        List<Backup> all = new ArrayList<Backup>();
        File[] files = folder == null ? null : folder.listFiles();
        for (File file : files == null ? new File[0] : files) {
            Backup one = file.getName().startsWith(BEGINS) && file.getName().endsWith(".json") ? of(file) : null;
            if (one != null) {
                all.add(one);
            }
        }
        Collections.sort(all, new Comparator<Backup>() {
            @Override
            public int compare(Backup a, Backup b) {
                int newer = Long.compare(b.when, a.when);
                return newer != 0 ? newer : a.json.compareTo(b.json);
            }
        });
        return all;
    }

    static Backup of(File json) {
        Transcript read = read(json);
        if (read == null) {
            return null;
        }
        Backup one = new Backup();
        one.json = json;
        String name = json.getName();
        name = name.substring(0, name.length() - ".json".length());
        File text = new File(json.getParentFile(), name + ".txt");
        one.text = text.isFile() ? text : null;
        one.title = read.title == null || read.title.isEmpty() ? name.substring(BEGINS.length()) : read.title;
        one.ended = read.ended;
        one.gaps = read.gaps;
        one.fromHere = read.fromHere;
        for (Transcript.Line line : read.lines) {
            one.messages += line.time == null ? 0 : 1;
        }
        if (!read.lines.isEmpty()) {
            one.first = read.lines.get(0).date.toString();
            one.last = read.lines.get(read.lines.size() - 1).date.toString();
        }
        one.bytes = json.length() + (one.text == null ? 0 : one.text.length());
        one.when = json.lastModified();
        return one;
    }

    boolean whole() {
        return ended == Transcript.Ended.BEGINNING && gaps == 0 && !fromHere;
    }

    /** Take both files away for good. Whether they are gone. */
    boolean delete() {
        boolean gone = text == null || text.delete() || !text.exists();
        // Last: as long as it is there the backup stands in the list.
        return gone && (json.delete() || !json.exists());
    }

    static String size(long bytes) {
        if (bytes < 1000000) {
            return (bytes + 999) / 1000 + " KB";
        }
        return String.format(java.util.Locale.ROOT, "%.1f MB", bytes / 1e6);
    }
}

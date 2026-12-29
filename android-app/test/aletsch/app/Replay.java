package aletsch.app;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.time.LocalDate;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.TreeMap;

/**
 * Takes saved screens of a phone (the XML `uiautomator` and aletsch's helper write) apart as
 * the app would, and counts what it found. It prints numbers only, nothing of what a screen
 * says: the screens of real chats stay where they are.
 *
 *     java -cp build/test aletsch.app.Replay <folder of .xml files>...
 */
public final class Replay {
    public static void main(String[] folders) throws Exception {
        LocalDate today = LocalDate.now();
        for (String folder : folders) {
            File[] files = new File(folder).listFiles();
            if (files == null) {
                continue;
            }
            Arrays.sort(files);
            int screens = 0;
            int chats = 0;
            int failed = 0;
            int rows = 0;
            int pieces = 0;
            int unknown = 0;
            TreeMap<Integer, Integer> kinds = new TreeMap<Integer, Integer>();
            // Screens saved one after another in one run are laid over each other too.
            TreeMap<String, Strip> runs = new TreeMap<String, Strip>();
            int joined = 0;
            int apart = 0;
            for (File file : files) {
                if (!file.getName().endsWith(".xml")) {
                    continue;
                }
                screens += 1;
                try {
                    Node root = XmlDump.parse(new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8));
                    Node list = root.named(Phone.MESSAGE_LIST);
                    if (list == null) {
                        continue;
                    }
                    chats += 1;
                    List<Strip.Seen> seen = Strip.seen(list.children, list.y, list.y + list.height, root.width, today, false, false);
                    for (Strip.Seen one : seen) {
                        rows += 1;
                        if (one.piece != null) {
                            pieces += 1;
                        } else {
                            Integer had = kinds.get(one.item.kind);
                            kinds.put(one.item.kind, had == null ? 1 : had + 1);
                        }
                    }
                    for (Node row : list.children) {
                        if (!Phone.isRow(row)) {
                            unknown += 1;
                        }
                    }
                    String run = file.getName().split("_")[0];
                    Strip strip = runs.get(run);
                    if (strip == null) {
                        strip = new Strip();
                        runs.put(run, strip);
                    }
                    Double moved = strip.joins(seen, list.height * 0.5);
                    if (strip.begun) {
                        if (moved != null) {
                            joined += 1;
                        } else {
                            apart += 1;
                        }
                    }
                    strip.add(seen, list.height * 0.5);
                } catch (Exception error) {
                    failed += 1;
                }
            }
            int lines = 0;
            int undated = 0;
            for (Strip strip : runs.values()) {
                List<Item> items = strip.oldestFirst();
                undated += Transcript.undated(items);
                lines += Transcript.toLines(items, today, "").size();
            }
            System.out.println(new File(folder).getName() + ": screens " + screens + ", with a chat " + chats
                    + ", could not be read " + failed + ", rows " + rows + " (cut by an edge " + pieces
                    + "), by kind " + kinds + ", children of the list that are no rows " + unknown
                    + "; runs " + runs.size() + ", looks that join the one before " + joined + ", that do not "
                    + apart + ", lines " + lines + ", messages before any date " + undated);
        }
    }
}

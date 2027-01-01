package aletsch.app;

import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.List;

/** One chat, read: the same two files the command line tool writes. */
final class Transcript {
    static final String FORMAT = "aletsch-transcript/2";
    static final String SOURCE = "line-android-app";

    /** One line of a chat. */
    /**
     * What LINE writes over the first message that was not read yet, in each of its languages. It is
     * no part of the chat: it is gone once the chat was seen.
     */
    private static final java.util.Set<String> UNREAD_BELOW = new java.util.HashSet<>(java.util.Arrays.asList(
            "以下為尚未閱讀的訊息", "未读消息", "ここから未読メッセージ", "Unread messages below",
            "ข้อความที่ยังไม่อ่าน", "읽지않은 메시지", "Pesan yang belum dibaca", "Mensajes sin leer",
            "Okunmayan Mesaj", "Непрочитанные сообщение внизу"));

    static final class Line {
        LocalDate date;
        /** `HH:MM`, as LINE shows it; null for a line LINE shows no time with: a notice. */
        String time;
        /** Null for a notice, empty for a message of the signed-in user. */
        String sender;
        String text;
    }

    /** What ended a reading. Everything but the first leaves older messages unread. */
    enum Ended {
        BEGINNING("beginning", null, null),
        SINCE("since", "只要求讀到這一天", "that day was asked for"),
        TIME("time", "設定的時間到了", "the time allowed was over"),
        STOPPED("stopped", "使用者停止", "stopped by the user"),
        LINES("lines", "已讀到一次能安全讀取的行數", "as many lines were read as are safe at one time"),
        LEFT("left", "聊天室離開了畫面，或 LINE 關閉了", "the chat left the screen, or LINE ended"),
        STUCK("stuck", "聊天室捲不上去了", "the list would not go further back"),
        WORDS("words", "看不懂那裡的日期或時間寫法", "a day or a time there is written in a way that is not understood"),
        FAILED("failed", "中途出錯", "something went wrong on the way");

        final String name;
        final String chinese;
        final String english;

        Ended(String name, String chinese, String english) {
            this.name = name;
            this.chinese = chinese;
            this.english = english;
        }
    }

    /** Until a reading says how it ended, it broke off. */
    Ended ended = Ended.FAILED;
    String title = "";
    /** False if reading stopped before the beginning of what the app holds. */
    boolean reachedStart;
    /** Whether reading began where the chat stood: what is newer than the last line is not here. */
    boolean fromHere;
    /** How often the list jumped while it was read, so that messages may be missing there. */
    int gaps;
    final List<Line> lines = new ArrayList<Line>();

    /** The first day that is here as a whole, where the chat is not whole; null where it is. */
    LocalDate readBackTo() {
        return ended == Ended.BEGINNING || lines.isEmpty() ? null : lines.get(0).date;
    }

    /**
     * Two readings of one chat as one: `newer` as far as it goes back, before it what `older` has.
     * They are put together at a day `newer` has as a whole, and only where `older` was read from
     * that day or a later one, so that nothing can be missing between them; null where they do
     * not meet, or `older` adds nothing.
     */
    static Transcript join(Transcript newer, Transcript older) {
        LocalDate seam = newer.readBackTo();
        if (seam == null || older.lines.isEmpty() || !newer.title.equals(older.title)
                || older.lines.get(older.lines.size() - 1).date.isBefore(seam) || !older.lines.get(0).date.isBefore(seam)) {
            return null;
        }
        // Two chats may have one title, and what `older` has from that day on is left out of the
        // whole: `newer` has to have it.
        int first = 0;
        while (older.lines.get(first).date.isBefore(seam)) {
            first += 1;
        }
        if (!newer.has(older.lines.subList(first, older.lines.size()), newer.gaps > older.gaps)) {
            return null;
        }
        Transcript whole = new Transcript();
        whole.title = newer.title;
        whole.fromHere = newer.fromHere;
        whole.ended = older.ended;
        whole.reachedStart = older.reachedStart;
        // Which of its gaps are in what is left out of `older` is not known: all are told.
        whole.gaps = newer.gaps + older.gaps;
        for (Line line : older.lines) {
            if (line.date.isBefore(seam)) {
                whole.lines.add(line);
            }
        }
        whole.lines.addAll(newer.lines);
        return whole;
    }

    /**
     * What is to be kept of a reading and the one saved before: the two joined, whichever of
     * them is the newer. The new one alone where nothing was saved, or where it goes as far back
     * and has what was saved. Null in every other case: then the new one has to be kept beside
     * the other, for nothing that was saved may be lost.
     */
    static Transcript kept(Transcript now, Transcript saved) {
        if (saved == null || saved.lines.isEmpty()) {
            return now;
        }
        if (now.lines.isEmpty()) {
            return null;
        }
        Transcript joined = now.fromHere ? join(saved, now) : join(now, saved);
        if (joined != null) {
            return joined;
        }
        boolean covers = !now.fromHere && !now.lines.get(0).date.isAfter(saved.lines.get(0).date);
        return covers && now.has(saved.lines, now.gaps > saved.gaps) ? now : null;
    }

    /**
     * Whether these lines are here too, so that they may be left out of what is kept. One in ten
     * may differ, or one of a few: messages are taken back, and media loses its words when it
     * expires. None where `all` is asked for. Notices alone, which tell no time, prove nothing.
     */
    private boolean has(List<Line> others, boolean all) {
        java.util.Map<List<Object>, Integer> here = new java.util.HashMap<List<Object>, Integer>();
        for (Line line : lines) {
            List<Object> key = java.util.Arrays.<Object>asList(line.date, line.time, line.text);
            Integer count = here.get(key);
            here.put(key, count == null ? 1 : count + 1);
        }
        int missing = 0;
        boolean timed = false;
        for (Line line : others) {
            List<Object> key = java.util.Arrays.<Object>asList(line.date, line.time, line.text);
            Integer count = here.get(key);
            if (count == null || count == 0) {
                missing += 1;
            } else {
                here.put(key, count - 1);
                timed |= line.time != null;
            }
        }
        return timed && missing <= (all ? 0 : Math.max(1, others.size() / 10));
    }

    /** What `json` wrote, read back; null where the text is not that. */
    static Transcript fromJson(String text) {
        try {
            java.util.Map<?, ?> all = (java.util.Map<?, ?>) new Json(text).value();
            if (!FORMAT.equals(all.get("format"))) {
                return null;
            }
            Transcript back = new Transcript();
            back.title = (String) all.get("title");
            back.reachedStart = Boolean.TRUE.equals(all.get("reached_start"));
            back.gaps = Integer.parseInt((String) all.get("gaps").toString());
            back.fromHere = all.containsKey("read_from");
            for (Ended end : Ended.values()) {
                if (end.name.equals(all.get("ended"))) {
                    back.ended = end;
                }
            }
            for (Object one : (List<?>) all.get("lines")) {
                java.util.Map<?, ?> told = (java.util.Map<?, ?>) one;
                Line line = new Line();
                line.date = LocalDate.parse((String) told.get("date"));
                line.time = (String) told.get("time");
                line.sender = (String) told.get("sender");
                line.text = (String) told.get("text");
                back.lines.add(line);
            }
            return back;
        } catch (RuntimeException broken) {
            return null;
        }
    }

    /** As much of JSON as `json` writes: numbers are given back as their letters. */
    private static final class Json {
        private final String text;
        private int at;

        Json(String text) {
            this.text = text;
        }

        private char next() {
            while (Character.isWhitespace(text.charAt(at))) {
                at += 1;
            }
            return text.charAt(at);
        }

        private void pass(char wanted) {
            if (next() != wanted) {
                throw new IllegalArgumentException();
            }
            at += 1;
        }

        Object value() {
            char first = next();
            if (first == '{') {
                java.util.Map<String, Object> all = new java.util.HashMap<String, Object>();
                pass('{');
                while (next() != '}') {
                    if (!all.isEmpty()) {
                        pass(',');
                    }
                    String name = word();
                    pass(':');
                    all.put(name, value());
                }
                pass('}');
                return all;
            } else if (first == '[') {
                List<Object> all = new ArrayList<Object>();
                pass('[');
                while (next() != ']') {
                    if (!all.isEmpty()) {
                        pass(',');
                    }
                    all.add(value());
                }
                pass(']');
                return all;
            } else if (first == '"') {
                return word();
            }
            int from = at;
            while (at < text.length() && ",]} \n".indexOf(text.charAt(at)) < 0) {
                at += 1;
            }
            String bare = text.substring(from, at);
            return bare.equals("null") ? null : bare.equals("true") ? Boolean.TRUE : bare.equals("false") ? Boolean.FALSE : bare;
        }

        private String word() {
            pass('"');
            StringBuilder out = new StringBuilder();
            while (text.charAt(at) != '"') {
                char letter = text.charAt(at++);
                if (letter != '\\') {
                    out.append(letter);
                    continue;
                }
                char which = text.charAt(at++);
                if (which == 'u') {
                    out.append((char) Integer.parseInt(text.substring(at, at + 4), 16));
                    at += 4;
                } else {
                    int known = "nrtbf".indexOf(which);
                    out.append(known >= 0 ? "\n\r\t\b\f".charAt(known) : which);
                }
            }
            at += 1;
            return out.toString();
        }
    }

    /** How many messages stand before the first day divider: they have no date. */
    static int undated(List<Item> items) {
        int count = 0;
        for (Item item : items) {
            if (item.kind == Item.DATE || item.kind == Item.DAY_WITHOUT_YEAR) {
                break;
            }
            if (item.kind == Item.MESSAGE) {
                count += 1;
            }
        }
        return count;
    }

    /**
     * Turn the gathered rows into lines. Rows before the first day divider have no date and are
     * left out. `title` names the sender where a chat between two people does not.
     */
    static List<Line> toLines(List<Item> items, LocalDate today, String title) {
        // A divider without a year is the latest such day that is not after the divider below it.
        LocalDate limit = today;
        for (int at = items.size() - 1; at >= 0; at--) {
            Item item = items.get(at);
            if (item.kind == Item.DATE) {
                limit = item.date;
            } else if (item.kind == Item.DAY_WITHOUT_YEAR) {
                LocalDate date = Parse.latestNotAfter(item.month, item.day, limit);
                if (date != null) {
                    limit = date;
                    items.set(at, Item.date(date));
                }
            }
        }
        List<Line> lines = new ArrayList<Line>();
        LocalDate day = null;
        // Who wrote the message before, if it was not the user.
        String before = null;
        // A chat is named after the other person only where there is one other person: where
        // somebody of another name wrote, it says nothing of who sent a message.
        boolean several = false;
        for (Item item : items) {
            several |= item.kind == Item.MESSAGE && item.sender == Item.NAMED && !item.name.equals(title);
        }
        for (Item item : items) {
            if (item.kind == Item.DATE) {
                day = item.date;
            } else if (item.kind == Item.MESSAGE) {
                String sender = item.sender == Item.ME ? ""
                        : item.sender == Item.NAMED ? item.name
                        : item.sender == Item.UNKNOWN ? null
                        : before != null ? before
                        : several ? null : title;
                before = sender == null || sender.isEmpty() ? null : sender;
                if (day == null) {
                    continue;
                }
                Line line = new Line();
                line.date = day;
                line.time = String.format(java.util.Locale.ROOT, "%02d:%02d", item.time.getHour(), item.time.getMinute());
                line.sender = sender;
                line.text = item.text;
                lines.add(line);
            } else if (item.kind == Item.NOTICE) {
                if (day == null || item.text.isEmpty() || UNREAD_BELOW.contains(item.text.trim())) {
                    continue;
                }
                Line line = new Line();
                line.date = day;
                line.text = item.text;
                lines.add(line);
            }
        }
        return lines;
    }

    private static void quoted(String text, StringBuilder out) {
        out.append('"');
        for (int at = 0; at < text.length(); at++) {
            char letter = text.charAt(at);
            switch (letter) {
                case '"': out.append("\\\""); break;
                case '\\': out.append("\\\\"); break;
                case '\n': out.append("\\n"); break;
                case '\r': out.append("\\r"); break;
                case '\t': out.append("\\t"); break;
                default:
                    if (letter < 0x20) {
                        out.append(String.format(java.util.Locale.ROOT, "\\u%04x", (int) letter));
                    } else {
                        out.append(letter);
                    }
            }
        }
        out.append('"');
    }

    String json() {
        StringBuilder out = new StringBuilder();
        out.append("{\n  \"format\": ");
        quoted(FORMAT, out);
        out.append(",\n  \"source\": ");
        quoted(SOURCE, out);
        out.append(",\n  \"title\": ");
        quoted(title, out);
        out.append(",\n  \"reached_start\": ").append(reachedStart);
        out.append(",\n  \"ended\": ");
        quoted(ended.name, out);
        if (readBackTo() != null) {
            out.append(",\n  \"read_back_to\": ");
            quoted(lines.get(0).date.toString(), out);
        }
        if (fromHere && !lines.isEmpty()) {
            // This day itself may be here in part only.
            out.append(",\n  \"read_from\": ");
            quoted(lines.get(lines.size() - 1).date.toString(), out);
        }
        out.append(",\n  \"gaps\": ").append(gaps);
        out.append(",\n  \"lines\": [");
        for (int at = 0; at < lines.size(); at++) {
            Line line = lines.get(at);
            out.append(at == 0 ? "\n" : ",\n");
            out.append("    {\n      \"date\": ");
            quoted(line.date.toString(), out);
            if (line.time != null) {
                out.append(",\n      \"time\": ");
                quoted(line.time, out);
            }
            if (line.sender != null) {
                out.append(",\n      \"sender\": ");
                quoted(line.sender, out);
            } else if (line.time != null) {
                // A message LINE does not tell the sender of; a notice has none.
                out.append(",\n      \"sender\": null");
            }
            out.append(",\n      \"text\": ");
            quoted(line.text, out);
            out.append("\n    }");
        }
        out.append(lines.isEmpty() ? "]\n}" : "\n  ]\n}");
        return out.toString();
    }

    /**
     * What the text file says under its title where the chat is not whole, null where it is: one
     * line, where LINE's own export says when it was written.
     */
    String note() {
        String zh = "";
        String en = "";
        if (ended != Ended.BEGINNING) {
            if (lines.isEmpty()) {
                zh = "沒有讀到訊息（" + ended.chinese + "）";
                en = "no message was read (" + ended.english + ")";
            } else {
                LocalDate day = lines.get(0).date;
                zh = "只往回讀到 " + day + "，更早的訊息不在這裡（" + ended.chinese + "）";
                en = "read back to " + day + ", nothing older is here (" + ended.english + ")";
            }
        }
        if (fromHere && !lines.isEmpty()) {
            LocalDate day = lines.get(lines.size() - 1).date;
            zh = "從 " + day + " 的一則訊息開始往回讀，比它新的不在這裡" + (zh.isEmpty() ? "" : "；") + zh;
            en = "read back from a message of " + day + ", nothing newer is here" + (en.isEmpty() ? "" : "; ") + en;
        }
        if (gaps > 0) {
            zh += (zh.isEmpty() ? "" : "；") + "有 " + gaps + " 處可能少了訊息";
            en += (en.isEmpty() ? "" : "; ") + "messages may be missing in " + gaps + (gaps == 1 ? " place" : " places");
        }
        return zh.isEmpty() ? null : "不完整：" + zh + "。Incomplete: " + en + ".";
    }

    /** Stands for the sender of a message LINE does not tell the sender of. */
    static final String NOBODY_KNOWN = "[LINE 沒有說是誰]";

    /** The chat as LINE's phone apps write one out as text: a format other programs read. */
    String export(String ownName) {
        StringBuilder out = new StringBuilder("[LINE] " + title + "的聊天記錄\n");
        String note = note();
        if (note != null) {
            out.append(note).append('\n');
        }
        DateTimeFormatter slashed = DateTimeFormatter.ofPattern("yyyy/MM/dd");
        LocalDate day = null;
        String last = "00:00";
        for (Line line : lines) {
            // LINE's own export has a line for a message somebody else unsent, and none for one's own.
            if (line.sender == null && line.time == null && saysOwnUnsent(line.text)) {
                continue;
            }
            if (!line.date.equals(day)) {
                day = line.date;
                last = "00:00";
                out.append('\n').append(slashed.format(day)).append('\n');
            }
            String text = line.text.replace("\n", "\n\t\t");
            // Every line of this format begins with a time: one that does not goes on with the
            // message before it. LINE writes a notice as its time, a tab and its text; the time is
            // not on the screen, so it stands at the one before it.
            last = line.time == null ? last : line.time;
            out.append(last).append('\t');
            if (line.sender != null) {
                out.append(line.sender.isEmpty() ? ownName : line.sender).append('\t');
            } else if (line.time != null) {
                out.append(NOBODY_KNOWN).append('\t');
            }
            out.append(text).append('\n');
        }
        return out.toString();
    }

    /** Whether a line without a sender is the one LINE leaves where one unsent a message oneself. */
    private static boolean saysOwnUnsent(String notice) {
        String said = notice.trim();
        return said.startsWith("您已收回訊息") || said.startsWith("你已收回訊息") || said.startsWith("You unsent a message")
                || said.startsWith("メッセージの送信を取り消しました") || said.startsWith("คุณยกเลิกข้อความ");
    }

    /** The title as a name for a file. */
    String fileName() {
        StringBuilder name = new StringBuilder();
        for (int at = 0; at < title.length(); at++) {
            char letter = title.charAt(at);
            name.append("/\\:*?\"<>|\n\r\t".indexOf(letter) >= 0 ? '_' : letter);
        }
        String trimmed = name.toString().trim();
        return trimmed.isEmpty() ? "chat" : trimmed;
    }
}

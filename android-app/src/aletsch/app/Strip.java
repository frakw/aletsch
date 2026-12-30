package aletsch.app;

import java.time.LocalDate;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;

/**
 * The rows of one chat, gathered from many looks at a list that is moved in between.
 *
 * A list shows only the rows in view, and the same words may stand in several rows (three
 * photos in a row read the same). So the looks are joined by place, not by words: rows seen in
 * two looks tell how far the list has moved, and that puts every row of the new look in its
 * place.
 */
final class Strip {
    static final double SAME_PLACE = 3.0;

    /** A row as it was seen in one look: an item, or a part of a message cut off by an edge. */
    static final class Seen {
        /** What the row reads as: rows are told apart and found again by it. */
        String text;
        double top;
        double height;
        Item item;
        /** The part of a message, where the row was cut off; `upper` says which end. */
        Piece piece;
        boolean upper;
        /** Where it was put. */
        Placed place;

        boolean whole() {
            return piece == null;
        }

        /** The end of the row that is where it seems to be. */
        double anchor() {
            return piece != null && !upper ? top + height : top;
        }

        /** The day this row starts, if it is a day divider. */
        LocalDate day(LocalDate today) {
            if (item == null) {
                return null;
            }
            if (item.kind == Item.DATE) {
                return item.date;
            }
            if (item.kind == Item.DAY_WITHOUT_YEAR) {
                return Parse.latestNotAfter(item.month, item.day, today);
            }
            return null;
        }

        /** The row as one line of text, and back: for looks kept to be joined again. */
        String line() {
            int sender = item != null ? item.sender : piece.sender;
            LocalDate date = item != null ? item.date : null;
            Object[] all = {item == null ? "part" : "item", top, height, upper, item == null ? 0 : item.kind, date,
                    item == null ? 0 : item.month, item == null ? 0 : item.day, sender, item != null ? item.name : piece.name,
                    item != null ? item.text : piece.text, piece == null ? null : piece.said, item != null ? item.time : piece.time};
            StringBuilder out = new StringBuilder();
            for (Object one : all) {
                String word = one == null ? "\\0" : one.toString().replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r").replace("\t", "\\t");
                out.append(out.length() == 0 ? "" : "\t").append(word);
            }
            return out.toString();
        }

        /** Everything the row holds, for telling whether two are the same thing. */
        String all() {
            return piece == null ? "item " + item.key() : "piece " + upper + " " + piece.key();
        }
    }

    /** A row with its place in the whole chat. */
    static final class Placed {
        double at;
        double height;
        Seen row;
    }

    /**
     * What the rows in view hold. A phone tells only the part of a row that is in view: a row
     * cut off by the edge of the list may lack its sender or its time, and its place is not its
     * real one. `top` and `bottom` say whether the rows at those edges are known to be whole.
     */
    static List<Seen> seen(List<Node> rows, double listY, double listBottom,
            LocalDate today, boolean top, boolean bottom) {
        List<Seen> all = new ArrayList<Seen>();
        for (Node row : rows) {
            List<Phone.Found> found = Phone.entries(row, today);
            if (found.isEmpty()) {
                // Of a row too little may be in view to tell what it is: that is no line.
                if (Phone.isRow(row)) {
                    continue;
                }
                for (Node node : row.walk()) {
                    if (node.isText() && !node.text.isEmpty()) {
                        Seen line = new Seen();
                        LocalDate date = Parse.date(node.text);
                        line.item = date != null ? Item.date(date) : Item.notice(node.text.trim());
                        line.text = line.item.key();
                        line.top = row.y;
                        line.height = row.height;
                        all.add(line);
                        break;
                    }
                }
                continue;
            }
            for (Phone.Found one : found) {
                // An edge the list is known to end at cuts nothing off.
                boolean cutAtTop = !top && one.y <= listY + 1.0;
                boolean cutAtBottom = !bottom && one.y + one.height >= listBottom - 1.0;
                if (cutAtTop || cutAtBottom) {
                    // Of a message what is in view is kept: one higher than the list is never
                    // in view as a whole, and is put together from its parts in the end.
                    if (one.piece != null && cutAtTop != cutAtBottom) {
                        Seen part = new Seen();
                        part.piece = one.piece;
                        part.upper = cutAtBottom;
                        part.text = "part of " + (one.piece.said != null ? one.piece.said : one.piece.text);
                        part.top = one.y;
                        part.height = one.height;
                        all.add(part);
                    }
                    continue;
                }
                // A message whose time is not on screen (yet) is no line between messages.
                if (one.piece != null && one.item.kind == Item.NOTICE) {
                    continue;
                }
                Seen whole = new Seen();
                whole.item = one.item;
                whole.text = one.item.key();
                whole.top = one.y;
                whole.height = one.height;
                all.add(whole);
            }
        }
        return all;
    }

    /** How many messages and notices were seen whole so far. */
    int entries() {
        int count = 0;
        for (Placed row : rows) {
            Item item = row.row.item;
            count += item != null && item.kind != Item.DATE && item.kind != Item.DAY_WITHOUT_YEAR ? 1 : 0;
        }
        return count;
    }

    /** Whether the first look was somewhere in the chat, not at its newest message. */
    boolean fromHere;

    /** The rows gathered so far, to be put in order without touching these. */
    Strip copy() {
        Strip copy = new Strip();
        copy.rows.addAll(rows);
        copy.gaps = gaps;
        copy.fromHere = fromHere;
        return copy;
    }

    /** Whether rows lie over each other, which no screen shows: they were not read at one moment. */
    static boolean overlap(List<Seen> rows) {
        for (int at = 1; rows != null && at < rows.size(); at++) {
            Seen above = rows.get(at - 1);
            if (rows.get(at).top < above.top + above.height - 1.0) {
                return true;
            }
        }
        return false;
    }

    final List<Placed> rows = new ArrayList<Placed>();
    /** Added to a row's place on screen to get its place in the chat. */
    double offset;
    List<Seen> last = new ArrayList<Seen>();
    /** Whether a look was taken in yet. */
    boolean begun;
    /** Whether how far the list moved before the look to come is known from the device. */
    boolean sure;
    /** How often a look shared no row with the one before, so that rows may be missing. */
    int gaps;
    /** How often a row fell on the place of a row that reads otherwise. */
    int clashes;
    /**
     * Parts of messages that could not be kept, because their other end was not seen, and that
     * no whole row explains: something may be missing there. Known after `oldestFirst`.
     */
    int loose;
    /** Rows seen whole that took the room of another one. Known after `oldestFirst`. */
    int crowded;
    /** Where those are, each by how many entries stand before it. */
    final List<Integer> loosePlaces = new ArrayList<Integer>();
    /** Whether the look to come shows just what the last one did: then the list did not move. */
    boolean rests;

    private static boolean same(Seen a, Seen b) {
        if (a.piece != null && b.piece != null) {
            // Parts of a row are the same if they are the same end of it; how much of the row
            // is in view differs from look to look.
            return a.text.equals(b.text) && a.upper == b.upper;
        }
        if (a.piece != null || b.piece != null) {
            return false;
        }
        return a.text.equals(b.text) && Math.abs(a.height - b.height) < 1.0;
    }

    /** Whether two rows are certainly not the same one: they are of another kind, or say something else. */
    private static boolean unlike(Seen a, Seen b) {
        if (a.whole() && b.whole()) {
            return !a.text.equals(b.text);
        }
        if (!a.whole() && !b.whole()) {
            return a.upper != b.upper || a.piece.said != null && b.piece.said != null && !a.piece.said.equals(b.piece.said);
        }
        Seen whole = a.whole() ? a : b;
        Piece part = a.whole() ? b.piece : a.piece;
        return whole.item.kind != Item.MESSAGE || part.said != null && !part.said.equals(whole.item.text);
    }

    /**
     * Whether `part` may be an end of the message `whole` shows as a whole: a row at the edge
     * of the list in one look and clear of it in the next. Where the same thing stands several
     * times in a row (photos of one minute), such a pair is often the only true one two looks
     * have in common.
     */
    private static boolean partOf(Seen whole, Seen part) {
        if (whole.piece != null || part.piece == null || whole.item.kind != Item.MESSAGE
                || !part.text.equals("part of " + whole.item.text)) {
            return false;
        }
        // The upper end shows who sent it, the lower end when.
        if (part.upper) {
            return mayBeOf(part.piece, whole.item);
        }
        return part.piece.time == null || part.piece.time.equals(whole.item.time);
    }

    /** The end of the whole row `whole` that the part `part` shows. */
    private static double end(Seen whole, Seen part) {
        return part.upper ? whole.top : whole.top + whole.height;
    }

    /** The whole rows of `rows` whose words stand there only once, a part of a row counted too. */
    private static java.util.Map<String, Seen> once(List<Seen> rows) {
        java.util.Map<String, Seen> found = new java.util.HashMap<String, Seen>();
        java.util.Set<String> more = new java.util.HashSet<String>();
        for (Seen row : rows) {
            if (found.put(row.text, row) != null) {
                more.add(row.text);
            }
        }
        for (Seen row : rows) {
            if (more.contains(row.text) || !row.whole()) {
                found.remove(row.text);
            }
        }
        return found;
    }

    /**
     * How far the list went by the rows alone, where no distance fits every one of them: a row
     * went away or came between the looks (LINE's sign that it fetches older messages), or
     * changed its height when its picture came, and the rows over and under it went differently
     * far. Rows that read alike are left out. New rows come in at the end the list is moved
     * to, so the row nearest to that end holds, if another one says the same; else the nearest,
     * where the device told of such a distance too.
     */
    private Double agreed(List<Seen> now, double expected) {
        // (136 points were seen on LINE: the height of its sign.)
        double near = 200.0;
        java.util.Map<String, Seen> before = once(last);
        java.util.Map<String, Seen> known = once(now);
        List<Double> ways = new ArrayList<Double>();
        for (Seen fresh : now) {
            Seen old = before.get(fresh.text);
            if (old != null && known.get(fresh.text) == fresh && Math.abs(fresh.top - old.top - expected) <= near) {
                ways.add(expected >= 0.0 ? ways.size() : 0, fresh.top - old.top);
            }
        }
        for (Double way : ways) {
            int say = 0;
            for (Double other : ways) {
                say += Math.abs(way - other) < SAME_PLACE ? 1 : 0;
            }
            if (say >= 2) {
                return way;
            }
        }
        return ways.isEmpty() || !sure ? null : ways.get(0);
    }

    /**
     * How far the list went where rows were pushed down besides: LINE lays out an older message
     * and puts something under it a moment later (the card of a link, some 430 to 560 points
     * high), and every row below goes down by that, which Android does not tell as scrolling.
     * Asked only where no row went as far as the device told. A message counts that stands once
     * in both looks, with the same words and time, as a whole or its lower end; one is enough if
     * it is text, two must agree if they are notices or marks such as [照片], for those read alike.
     * (The reader may have gone back since, so the told way can be of either sign.)
     */
    private Double pushed(List<Seen> now, double expected) {
        if (!sure) {
            return null;
        }
        List<double[]> ways = new ArrayList<double[]>();
        for (Seen old : last) {
            Seen fresh = again(old, now);
            Double way = fresh == null ? null : way(old, fresh);
            if (way != null && way > expected + SAME_PLACE) {
                ways.add(new double[] {way, words(old).startsWith("[") || old.item != null && old.item.kind == Item.NOTICE ? 1 : 2});
            }
        }
        for (double[] way : ways) {
            double say = 0;
            for (double[] other : ways) {
                say += Math.abs(way[0] - other[0]) < SAME_PLACE ? other[1] : 0;
            }
            if (say >= 2) {
                return way[0];
            }
        }
        return null;
    }

    /**
     * Whether a row that stands once in both looks cannot be where the told distance puts it,
     * and nothing says where it is: its lower end was seen, and now its upper end below that.
     * Or whether one that ought to be well in view by that distance is nowhere to be seen.
     */
    private boolean disagrees(List<Seen> now, double expected) {
        if (!now.isEmpty()) {
            Seen end = now.get(now.size() - 1);
            double from = now.get(0).top + 60.0;
            double to = end.top + end.height - 60.0;
            for (Seen old : last) {
                String words = words(old);
                double at = old.anchor() + expected;
                // (A mark such as [照片] may become another one when the picture comes.)
                // An upper end at the edge that does not show its words yet may be the row.
                if (end.piece != null && end.upper && end.piece.said == null && !media(end.piece.text) && Math.abs(end.top - at) < 200.0) {
                    continue;
                }
                if (words != null && !words.startsWith("[") && !(old.piece != null && old.piece.said == null) && !old.upper
                        && at > from && at < to && count(now, words) == 0) {
                    return true;
                }
            }
        }
        if (photoGone(now, expected)) {
            return true;
        }
        // Where the lower end of a message stood no other row can begin.
        for (Seen old : last) {
            for (Seen fresh : now) {
                if (!old.whole() && !old.upper && (fresh.whole() || fresh.upper)
                        && fresh.top > old.top + expected + 200.0 && fresh.top < old.top + old.height + expected - 200.0) {
                    return true;
                }
            }
        }
        // Photos read alike, but not one that is the only one of its minute in both looks. Those
        // sent in one minute may be mistaken for each other: so it is looked at once more, and
        // nothing is moved by it.
        for (Seen old : last) {
            String mark = timed(old);
            Seen again = mark == null || only(last, mark) == null ? null : only(now, mark);
            if (again != null && again.top + again.height > old.top + old.height + expected + 200.0) {
                return true;
            }
        }
        for (Seen old : last) {
            Seen fresh = again(old, now);
            if (fresh == null) {
                continue;
            }
            Double way = way(old, fresh);
            if (way != null && way > expected + 200.0) {
                return true;
            }
            if (!old.whole() && !old.upper && !fresh.whole() && fresh.upper
                    && old.top + old.height + expected < fresh.top) {
                return true;
            }
        }
        return false;
    }

    /** Whether a photo (or the like) that ought to stand in this look has none of its minute near its place. */
    private boolean photoGone(List<Seen> now, double expected) {
        if (now.isEmpty()) {
            return false;
        }
        Seen end = now.get(now.size() - 1);
        double from = now.get(0).top + 60.0;
        double to = end.top + end.height - 60.0;
        for (Seen old : last) {
            double top = old.top + expected;
            double low = top + old.height;
            if (!old.whole() || timed(old) == null || top < from || top > to) {
                continue;
            }
            // The row at the lower edge may be it, unless it shows another's name.
            boolean there = end.piece != null && end.upper && end.piece.said == null && Math.abs(end.top - top) < 200.0
                    && (end.piece.sender != Item.NAMED || old.item.sender != Item.NAMED || end.piece.name.equals(old.item.name));
            for (Seen fresh : now) {
                java.time.LocalTime time = timed(fresh) == null ? null : fresh.whole() ? fresh.item.time : fresh.piece.time;
                there = there || old.item.time.equals(time)
                        && (Math.abs(fresh.top + fresh.height - low) < 200.0 || Math.abs(fresh.top - top) < 200.0);
            }
            if (!there) {
                return true;
            }
        }
        return false;
    }

    /** What a message says, whole or in part; null for anything else. */
    private static String words(Seen row) {
        if (row.whole()) {
            return row.item.kind == Item.MESSAGE || row.item.kind == Item.NOTICE ? row.item.text : null;
        }
        return row.piece.said != null ? row.piece.said : row.piece.text;
    }

    /** Whether this is the mark of something known to be no text. */
    private static boolean media(String text) {
        return text.startsWith("[") && !text.equals(Parse.MEDIA_PLACEHOLDER);
    }

    /** The mark of a photo, a video or a sticker with its time, the lower end of its row being in view; else null. */
    private static String timed(Seen row) {
        if (row.whole()) {
            return row.item.kind == Item.MESSAGE && row.item.text.startsWith("[") ? row.item.text + row.item.time : null;
        }
        return !row.upper && row.piece.said == null && row.piece.time != null && row.piece.text.startsWith("[")
                ? row.piece.text + row.piece.time : null;
    }

    /** The one row of this mark and time; null if there is none or another besides. */
    private static Seen only(List<Seen> rows, String mark) {
        Seen found = null;
        for (Seen row : rows) {
            if (mark.equals(timed(row))) {
                if (found != null) {
                    return null;
                }
                found = row;
            }
        }
        return found;
    }

    /**
     * The row of this look that `old` of the last one is, if it stands once in each: by its
     * words, or as a whole by its words with sender and time. Null if that cannot be told.
     */
    private Seen again(Seen old, List<Seen> now) {
        String words = words(old);
        if (words == null) {
            return null;
        }
        if (count(last, words) == 1 && count(now, words) == 1) {
            for (Seen fresh : now) {
                if (words.equals(words(fresh))) {
                    return fresh;
                }
            }
        }
        return old.whole() && alone(last, old.text) != null ? alone(now, old.text) : null;
    }

    /** The one whole row that reads like this; null if there is none or another besides. */
    private static Seen alone(List<Seen> rows, String text) {
        Seen found = null;
        for (Seen row : rows) {
            if (row.whole() && row.text.equals(text)) {
                if (found != null) {
                    return null;
                }
                found = row;
            }
        }
        return found;
    }

    private static int count(List<Seen> rows, String words) {
        int count = 0;
        for (Seen row : rows) {
            count += words.equals(words(row)) ? 1 : 0;
        }
        return count;
    }

    /** How far a row of the last look went, if this may be the same one; null if it is not. */
    private static Double way(Seen old, Seen fresh) {
        if (old.whole() && fresh.whole()) {
            return old.text.equals(fresh.text) ? Double.valueOf(fresh.top - old.top) : null;
        }
        if (same(old, fresh)) {
            return fresh.anchor() - old.anchor();
        }
        if (partOf(old, fresh)) {
            return fresh.anchor() - end(old, fresh);
        }
        return partOf(fresh, old) ? Double.valueOf(end(fresh, old) - old.anchor()) : null;
    }

    /**
     * Where rows of the two looks went differently far (one changed its height, or went away):
     * finds the rows of the last look again in this one, each at most once and in their order,
     * and moves the places of all that is known so that they are true for this look. Gives how
     * far the row nearest to the end the list was moved to went, or null if none is found.
     */
    private Double settle(List<Seen> now, double moved, double told) {
        int n = last.size();
        int m = now.size();
        // A row whose words stand once in each of the two looks is the same one however far
        // the change moved it, though that be more than its own height.
        java.util.Map<String, Seen> before = once(last);
        java.util.Map<String, Seen> after = once(now);
        // The most pairs, and of as many those that went most nearly as far as `moved`.
        double[][] best = new double[n + 1][m + 1];
        for (int i = n - 1; i >= 0; i--) {
            for (int j = m - 1; j >= 0; j--) {
                best[i][j] = Math.max(best[i + 1][j], best[i][j + 1]);
                double worth = worth(last.get(i), now.get(j), moved, told, before, after);
                if (worth > 0.0) {
                    best[i][j] = Math.max(best[i][j], worth + best[i + 1][j + 1]);
                }
            }
        }
        List<Seen[]> pairs = new ArrayList<Seen[]>();
        for (int i = 0, j = 0; i < n && j < m;) {
            double worth = worth(last.get(i), now.get(j), moved, told, before, after);
            if (worth > 0.0 && best[i][j] == worth + best[i + 1][j + 1]) {
                pairs.add(new Seen[] {last.get(i), now.get(j)});
                i += 1;
                j += 1;
            } else if (best[i][j] == best[i + 1][j]) {
                i += 1;
            } else {
                j += 1;
            }
        }
        if (pairs.isEmpty()) {
            return null;
        }
        // The place of the look is `offset - by`: the row at the end the list goes to stays
        // where it was put, and all others are moved to agree with it.
        double by = way(pairs.get(0)[0], pairs.get(0)[1]);
        List<double[]> shifts = new ArrayList<double[]>();
        for (Seen[] pair : pairs) {
            shifts.add(new double[] {pair[0].place.at, way(pair[0], pair[1]) - by});
        }
        Collections.sort(shifts, new Comparator<double[]>() {
            @Override
            public int compare(double[] a, double[] b) {
                return Double.compare(a[0], b[0]);
            }
        });
        for (Placed row : rows) {
            double shift = shifts.get(0)[1];
            for (double[] one : shifts) {
                if (one[0] <= row.at + 0.01) {
                    shift = one[1];
                }
            }
            row.at += shift;
        }
        return by;
    }

    /** Whether a row whose words stand once in each of the two looks went a little less or more far than `moved`. */
    private boolean parted(List<Seen> now, double moved) {
        java.util.Map<String, Seen> before = once(last);
        for (Seen fresh : once(now).values()) {
            Seen old = before.get(fresh.text);
            if (old != null) {
                double off = Math.abs(fresh.top - old.top - moved);
                if (off >= SAME_PLACE && off < 200.0) {
                    return true;
                }
            }
        }
        return false;
    }

    /** Whether this is the upper end of a message that does not show what it says. */
    private static boolean wordless(Seen row) {
        return !row.whole() && row.upper && row.piece.said == null;
    }

    /** What it is worth to take the two for the same row: 0 if they cannot be. */
    private static double worth(Seen old, Seen fresh, double moved, double told,
            java.util.Map<String, Seen> before, java.util.Map<String, Seen> after) {
        Double way = old.place == null ? null : way(old, fresh);
        if (way == null) {
            return 0.0;
        }
        // Where a row came in between them, those over it went as far as `moved`, those under it
        // as far as the device told. Two rows that read alike stand at least the height of
        // one apart.
        // An upper end that shows no words yet may be of any row: it goes with the others.
        double off = Math.abs(way - moved);
        if (!wordless(old) && !wordless(fresh)) {
            off = Math.min(off, Math.abs(way - told));
        }
        boolean alone = before.get(old.text) == old && after.get(fresh.text) == fresh;
        double most = old.whole() && fresh.whole() && !alone ? Math.min(200.0, Math.min(old.height, fresh.height) * 0.95) : 200.0;
        return off < most ? 1.0 - off / 100000.0 : 0.0;
    }

    /** Whether a row of the last look ought to stand in this one after such a move, and does not. */
    boolean contradicted(List<Seen> now, double moved) {
        double first = Double.POSITIVE_INFINITY;
        double lowest = Double.POSITIVE_INFINITY;
        for (Seen row : now) {
            if (row.whole()) {
                first = Math.min(first, row.top);
                lowest = lowest == Double.POSITIVE_INFINITY ? row.top : Math.max(lowest, row.top);
            }
        }
        return first != Double.POSITIVE_INFINITY && !possible(now, moved, first, lowest);
    }

    /** For the trace: how far each row of the last look is from where it ought to be, and how its height changed. */
    String offsets(List<Seen> now, double moved) {
        StringBuilder out = new StringBuilder();
        for (Seen old : last) {
            if (!old.whole()) {
                continue;
            }
            for (Seen fresh : now) {
                if (fresh.whole() && fresh.text.equals(old.text)) {
                    out.append(Math.round(fresh.top - old.top - moved)).append('/').append(Math.round(fresh.height - old.height)).append(' ');
                }
            }
        }
        return out.toString();
    }

    private boolean possible(List<Seen> now, double moved, double nowFirst, double nowLast) {
        for (Seen old : last) {
            if (!old.whole()) {
                continue;
            }
            double at = old.top + moved;
            // A row that would lie outside the new look says nothing.
            if (at < nowFirst - SAME_PLACE || at > nowLast + SAME_PLACE) {
                continue;
            }
            boolean there = false;
            for (Seen fresh : now) {
                if (same(old, fresh) && Math.abs(fresh.top - at) < SAME_PLACE) {
                    there = true;
                    break;
                }
            }
            if (!there) {
                return false;
            }
        }
        return true;
    }

    /**
     * How far the rows moved down the screen between the last look and this one; null where
     * no row tells. Every pair of rows that read the same proposes a distance. A distance is
     * possible if it lays the two looks over each other without a contradiction. Among the
     * possible ones the one nearest to `expected` wins, since rows that read the same (photos
     * in a row) allow several.
     */
    Double movement(List<Seen> now, double expected) {
        if (rests) {
            return 0.0;
        }
        double nowFirst = Double.POSITIVE_INFINITY;
        double nowLast = Double.POSITIVE_INFINITY;
        boolean any = false;
        for (Seen row : now) {
            if (row.whole()) {
                if (!any) {
                    nowFirst = row.top;
                    any = true;
                }
                nowLast = row.top;
            }
        }
        // What two whole rows say holds (of several distances, the one nearest to what was
        // asked for). Where that is far from what was asked for, a row and its part at the
        // edge may say a distance near it: that one holds if as many pairs of rows say it.
        double near = Math.abs(expected) * 0.2 + 40.0;
        List<double[]> said = new ArrayList<double[]>();
        for (Seen old : last) {
            for (Seen fresh : now) {
                boolean whole = same(old, fresh);
                double moved;
                if (whole) {
                    moved = fresh.anchor() - old.anchor();
                } else if (partOf(old, fresh)) {
                    moved = fresh.anchor() - end(old, fresh);
                } else if (partOf(fresh, old)) {
                    moved = end(fresh, old) - old.anchor();
                } else {
                    continue;
                }
                said.add(new double[] {moved, whole ? 1 : 0});
            }
        }
        Double best = null;
        Double byPart = null;
        for (double[] one : said) {
            if (!possible(now, one[0], nowFirst, nowLast)) {
                continue;
            }
            if (one[1] > 0) {
                if (best == null || Math.abs(one[0] - expected) < Math.abs(best - expected)) {
                    best = one[0];
                }
            } else if (Math.abs(one[0] - expected) <= near
                    && (byPart == null || Math.abs(one[0] - expected) < Math.abs(byPart - expected))) {
                byPart = one[0];
            }
        }
        // Where the device itself told how far the list went, a distance the rows allow and
        // that is the one it told holds, whatever else rows that read alike allow.
        if (sure) {
            for (double[] one : said) {
                if (Math.abs(one[0] - expected) < 2.0 * SAME_PLACE && possible(now, one[0], nowFirst, nowLast)) {
                    return one[0];
                }
            }
        }
        // And one far from what it told is that of two rows that only read alike.
        if (sure && best != null && Math.abs(best - expected) > near + 120.0) {
            best = null;
        }
        if (best == null || byPart == null) {
            return best != null ? best : byPart;
        }
        if (Math.abs(best - expected) <= near) {
            return best;
        }
        return saying(said, byPart) >= saying(said, best) ? byPart : best;
    }

    private static int saying(List<double[]> said, double moved) {
        int count = 0;
        for (double[] one : said) {
            if (Math.abs(one[0] - moved) < SAME_PLACE) {
                count += 1;
            }
        }
        return count;
    }

    /**
     * By how much the place of this look is off, told by rows of it that are known already: the
     * amount most of them agree on. Nothing if none is near where it should be.
     */
    private double correction(List<Seen> now) {
        final double near = 160.0;
        List<double[]> votes = new ArrayList<double[]>();
        for (Seen row : now) {
            if (!row.whole()) {
                continue;
            }
            double at = row.top + offset;
            for (Placed known : rows) {
                if (known.row.all().equals(row.all())
                        && Math.abs(known.height - row.height) < 1.0
                        && Math.abs(known.at - at) < near) {
                    double off = known.at - at;
                    boolean counted = false;
                    for (double[] vote : votes) {
                        if (Math.abs(vote[0] - off) < SAME_PLACE) {
                            vote[1] += 1;
                            counted = true;
                            break;
                        }
                    }
                    if (!counted) {
                        votes.add(new double[] {off, 1});
                    }
                }
            }
        }
        double[] best = null;
        for (double[] vote : votes) {
            // Of amounts with as many votes the smaller one holds, the later one if equal.
            if (best == null || vote[1] > best[1]
                    || (vote[1] == best[1] && Math.abs(vote[0]) <= Math.abs(best[0]))) {
                best = vote;
            }
        }
        return best == null ? 0.0 : best[0];
    }

    private static boolean anyWhole(List<Seen> rows) {
        for (Seen row : rows) {
            if (row.whole()) {
                return true;
            }
        }
        return false;
    }

    /** How far the rows moved since the last look, if this look can be joined to it. */
    Double joins(List<Seen> now, double expected) {
        if (!begun) {
            return 0.0;
        }
        Double moved = movement(now, expected);
        if (moved == null) {
            moved = agreed(now, expected);
        }
        if (moved == null) {
            moved = pushed(now, expected);
        }
        if (moved != null) {
            return moved;
        }
        // In the middle of a message higher than the list no row is in view as a whole, and
        // nothing can be found again: the list then went as far as the finger did. And where
        // the device itself tells how far the list went, its word holds, unless a row says that
        // it cannot be: then it is better to go back a little and look again.
        if (sure && disagrees(now, expected)) {
            return null;
        }
        return sure || !anyWhole(now) || !anyWhole(last) ? Double.valueOf(expected) : null;
    }

    /**
     * Take in one look. `expected` is how far the list was asked to move since the last one.
     * Returns how far it did move (null if that could not be told) and, in `gained`, how many
     * rows are new.
     */
    int gained;

    Double add(List<Seen> now, double expected) {
        Double found = begun ? movement(now, expected) : null;
        // A distance that lays the two looks over each other may still leave a row elsewhere
        // that changed its height, where little else is in view.
        if (found != null && !rests && parted(now, found)) {
            found = null;
        }
        boolean unlike = begun && found == null;
        if (unlike) {
            found = agreed(now, expected);
        }
        if (found == null && begun) {
            found = pushed(now, expected);
        }
        Double moved = joins(now, expected);
        if (unlike && moved != null) {
            Double by = settle(now, moved, sure ? expected : moved);
            if (by != null) {
                found = by;
                moved = by;
            }
        }
        begun = true;
        gained = 0;
        // Where the way the list went was only taken from the finger, the place may be off by a
        // little, and rows known already would be taken for new ones. They are looked for near
        // where they should be, and the place is set right by them.
        boolean guessed = moved != null && found == null;
        if (moved != null) {
            offset -= moved;
            if (guessed) {
                offset += correction(now);
            }
        } else {
            // Nothing in common with the last look: put this one clear of everything known, on
            // the side the list was moved to, and remember that rows may be missing.
            gaps += 1;
            if (now.isEmpty()) {
                last = now;
                return null;
            }
            Seen end = now.get(now.size() - 1);
            double span = end.top + end.height - now.get(0).top;
            // (Where the device tells how far, a way back only looks for the last look again.)
            if (expected >= 0.0 || sure) {
                double first = Double.POSITIVE_INFINITY;
                for (Placed row : rows) {
                    first = Math.min(first, row.at);
                }
                offset = first - span - 10000.0 - now.get(0).top;
            } else {
                double lowest = Double.NEGATIVE_INFINITY;
                for (Placed row : rows) {
                    lowest = Math.max(lowest, row.at + row.height);
                }
                offset = lowest + 10000.0 - now.get(0).top;
            }
        }
        for (Seen row : now) {
            // A lower part is put just above its lower end: after everything above the row and
            // before everything below it, wherever the row begins.
            double at = (row.piece != null && !row.upper ? row.top + row.height - 2.0 * SAME_PLACE : row.top) + offset;
            int known = -1;
            for (int i = 0; i < rows.size(); i++) {
                if (Math.abs(rows.get(i).at - at) < SAME_PLACE) {
                    known = i;
                    if (!unlike(rows.get(i).row, row)) {
                        break;
                    }
                }
            }
            Placed placed = new Placed();
            placed.at = at;
            placed.height = row.height;
            placed.row = row;
            row.place = placed;
            if (known < 0) {
                rows.add(placed);
                gained += 1;
            } else if (unlike(rows.get(known).row, row)) {
                // Another row stands there: one that has gone since, or a look was put a little
                // wrong. Whichever it is, this row is one more, and is never left out for it.
                clashes += 1;
                rows.add(placed);
                gained += 1;
            } else {
                row.place = rows.get(known);
                // The whole row is worth more than a part of it seen before, and its height now
                // more than the one it had. And of two parts the one that shows more: of the
                // lower end no more may have been in view than a strip without words and time.
                if (row.whole() || !row.place.row.whole() && row.height > row.place.height) {
                    row.place.at = at;
                    row.place.height = row.height;
                    row.place.row = row;
                }
            }
        }
        last = now;
        return moved;
    }

    /** Whether nothing a part shows of its sender speaks against its being of this message. */
    private static boolean mayBeOf(Piece part, Item whole) {
        return part.sender == Item.UNKNOWN || whole.sender == Item.UNKNOWN && part.sender != Item.NAMED
                || part.sender == whole.sender && part.name.equals(whole.name);
    }

    private static boolean sameMessage(Item whole, Item pieced) {
        return whole.text.equals(pieced.text) && whole.time != null && whole.time.equals(pieced.time)
                && (pieced.sender == Item.UNNAMED || pieced.sender == Item.UNKNOWN || whole.sender == Item.UNKNOWN
                        || pieced.sender == whole.sender && pieced.name.equals(whole.name));
    }

    /**
     * Whether a part is of the row seen whole: at the same end of it, and nothing it shows
     * speaks against that. The next row begins a few points under the end of a part, so the
     * place alone would lose a message where the device told a distance a little wrong.
     */
    private static boolean ofIt(Placed whole, Placed part) {
        Piece piece = part.row.piece;
        Item item = whole.row.item;
        if (item.kind != Item.MESSAGE || piece.said != null && !piece.said.equals(item.text)) {
            return false;
        }
        if (part.row.upper) {
            return Math.abs(part.at - whole.at) < Math.min(200.0, whole.height * 0.95)
                    && mayBeOf(piece, item);
        }
        return sameEnd(whole, part) && (piece.time == null || piece.time.equals(item.time));
    }

    /** Whether the lower part of a row ends where the whole row does. */
    private static boolean sameEnd(Placed whole, Placed lower) {
        return Math.abs(whole.at + whole.height - 2.0 * SAME_PLACE - lower.at) < Math.min(200.0, whole.height * 0.95);
    }

    /**
     * The rows in the order of the chat. Messages that were only seen in parts are put together
     * here: the upper part of a row tells who sent it, the lower part when.
     */
    List<Item> oldestFirst() {
        Collections.sort(rows, new Comparator<Placed>() {
            @Override
            public int compare(Placed a, Placed b) {
                return Double.compare(a.at, b.at);
            }
        });
        List<Item> entries = new ArrayList<Item>();
        // Which of the entries were put together from parts.
        List<Integer> pieced = new ArrayList<Integer>();
        List<Placed> places = new ArrayList<Placed>();
        Piece upper = null;
        // The whole row before.
        Placed above = null;
        crowded = 0;
        loosePlaces.clear();
        java.util.Set<String> names = new java.util.HashSet<String>();
        for (Placed placed : rows) {
            Seen row = placed.row;
            if (row.whole() ? row.item.kind == Item.MESSAGE && row.item.sender == Item.NAMED : row.piece.sender == Item.NAMED) {
                names.add(row.whole() ? row.item.name : row.piece.name);
            }
        }
        boolean several = names.size() > 1;
        for (Placed placed : rows) {
            Seen row = placed.row;
            if (row.piece == null) {
                apart(upper != null, entries);
                upper = null;
                // Two rows that take the same room: seen from looks that were not laid quite
                // right. The same thing twice is one row; of two others one is in a wrong
                // place, and nothing says which: that is told.
                if (above != null && above.at + above.height - placed.at > 0.5 * Math.min(above.height, placed.height)) {
                    crowded += 1;
                    if (above.row.text.equals(row.text)) {
                        continue;
                    }
                    apart(true, entries);
                }
                above = placed;
                entries.add(row.item);
                places.add(placed);
                continue;
            }
            // Where rows were seen as a whole: a part that lies in one of them is that row again.
            boolean inside = false;
            for (Placed other : rows) {
                if (other.row.whole() && ofIt(other, placed)) {
                    inside = true;
                    break;
                }
            }
            if (inside) {
                continue;
            }
            if (row.upper) {
                apart(upper != null, entries);
                upper = row.piece;
                continue;
            }
            Piece piece = row.piece;
            // The part right above is the other end of the same message, unless the two show
            // different words: then they are parts of two messages.
            Piece head = upper;
            upper = null;
            if (head != null && (head.said != null && piece.said != null ? !head.said.equals(piece.said)
                    : head.said != null && media(piece.text) || piece.said != null && media(head.text))) {
                apart(true, entries);
                head = null;
            }
            // Without its time a message cannot be kept; the lower part has it.
            if (piece.time == null) {
                apart(true, entries);
                continue;
            }
            Item message;
            if (head != null) {
                String text = head.said != null ? head.said : piece.said != null ? piece.said : head.text;
                // The upper end shows the name; whose a message without one is the side of the
                // time tells, which the lower end shows.
                boolean byTheLower = head.sender != Item.NAMED && piece.sender != Item.UNKNOWN;
                message = Item.message(byTheLower ? piece.sender : head.sender, byTheLower ? piece.name : head.name, text, piece.time);
            } else {
                // Whose name stood at the end that was not seen is not known where several write.
                message = Item.message(several && piece.sender == Item.UNNAMED ? Item.UNKNOWN : piece.sender, piece.name, piece.said != null ? piece.said : piece.text, piece.time);
            }
            pieced.add(entries.size());
            entries.add(message);
            places.add(placed);
        }
        // (Where reading began in the middle of the chat, the row at the lower edge was cut there.)
        apart(upper != null && !fromHere, entries);
        // A part put a little off its place may be of a row that was seen whole as well: that
        // message is there already, right next to it. It has to be that very message: people
        // say the same thing twice, and photos all read alike.
        List<Item> kept = new ArrayList<Item>();
        List<Integer> twiceAt = new ArrayList<Integer>();
        for (int at = 0; at < entries.size(); at++) {
            boolean twice = false;
            if (pieced.contains(at)) {
                int from = Math.max(0, at - 3);
                int to = Math.min(entries.size(), at + 4);
                for (int other = from; other < to; other++) {
                    if (other != at && !pieced.contains(other)
                            && entries.get(other).kind == Item.MESSAGE
                            && sameMessage(entries.get(other), entries.get(at))
                            && sameEnd(places.get(other), places.get(at))) {
                        twice = true;
                    }
                }
            }
            if (twice) {
                twiceAt.add(at);
            } else {
                kept.add(entries.get(at));
            }
        }
        loose = loosePlaces.size();
        for (int i = 0; i < loose; i++) {
            int place = loosePlaces.get(i);
            int gone = 0;
            for (int at : twiceAt) {
                gone += at < place ? 1 : 0;
            }
            loosePlaces.set(i, place - gone);
        }
        return kept;
    }

    private void apart(boolean is, List<Item> before) {
        if (is) {
            loosePlaces.add(before.size());
        }
    }
}

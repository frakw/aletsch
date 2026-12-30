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
    static List<Seen> seen(List<Node> rows, double listY, double listBottom, double screenWidth,
            LocalDate today, boolean top, boolean bottom) {
        List<Seen> all = new ArrayList<Seen>();
        for (Node row : rows) {
            List<Phone.Found> found = Phone.entries(row, today, screenWidth);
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

    /** Whether two rows seen whole are certainly not the same one. */
    private static boolean unlike(Seen a, Seen b) {
        return a.whole() && b.whole() && !a.text.equals(b.text);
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
            return part.piece.sender == whole.item.sender && part.piece.name.equals(whole.item.name);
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
        if (moved != null) {
            return moved;
        }
        // In the middle of a message higher than the list no row is in view as a whole, and
        // nothing can be found again: the list then went as far as the finger did. And where
        // the device itself tells how far the list went, its word holds.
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
        boolean unlike = begun && found == null;
        if (unlike) {
            found = agreed(now, expected);
            unlike = found != null;
        }
        Double moved = joins(now, expected);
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
            if (expected >= 0.0) {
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
        // Where rows went differently far, one that stood in the last look too is known,
        // wherever it stands now: a row that changed its height moved those beyond it.
        java.util.Map<String, Seen> before = unlike ? once(last) : new java.util.HashMap<String, Seen>();
        java.util.Map<String, Seen> single = once(now);
        for (Seen row : now) {
            if (single.get(row.text) == row && before.containsKey(row.text)
                    && Math.abs(row.top - before.get(row.text).top - moved) < 400.0) {
                continue;
            }
            if (unlike && row.whole()) {
                // A part of it that the last look showed at the edge stands where the row no
                // longer does: the whole row takes its place.
                for (Seen part : last) {
                    if (partOf(row, part) && Math.abs(end(row, part) - part.anchor() - moved) < 400.0) {
                        for (int i = rows.size() - 1; i >= 0; i--) {
                            if (rows.get(i).row == part) {
                                rows.remove(i);
                            }
                        }
                    }
                }
            }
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
            // Two rows with the same words stand at least a row's height apart: one that lies
            // over the other is that row again, seen after something near it changed its height.
            for (int i = 0; known < 0 && row.whole() && i < rows.size(); i++) {
                Placed other = rows.get(i);
                if (other.row.whole() && other.row.text.equals(row.text)
                        && Math.abs(other.at - at) < Math.min(other.height, row.height) * 0.75) {
                    known = i;
                }
            }
            Placed placed = new Placed();
            placed.at = at;
            placed.height = row.height;
            placed.row = row;
            if (known < 0) {
                rows.add(placed);
                gained += 1;
            } else if (unlike(rows.get(known).row, row)) {
                // Another row stands there: one that has gone since, or a look was put a little
                // wrong. Whichever it is, this row is one more, and is never left out for it.
                clashes += 1;
                rows.add(placed);
                gained += 1;
            } else if (row.whole() && !rows.get(known).row.whole()) {
                // The whole row is worth more than a part of it seen before.
                rows.set(known, placed);
            }
        }
        last = now;
        return moved;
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
        Piece upper = null;
        for (Placed placed : rows) {
            Seen row = placed.row;
            if (row.piece == null) {
                upper = null;
                entries.add(row.item);
                continue;
            }
            // Where rows were seen as a whole: a part that lies in one of them is that row again.
            boolean inside = false;
            for (Placed other : rows) {
                if (other.row.whole() && placed.at > other.at - SAME_PLACE
                        && placed.at < other.at + other.height - SAME_PLACE) {
                    inside = true;
                    break;
                }
            }
            if (inside) {
                continue;
            }
            if (row.upper) {
                upper = row.piece;
                continue;
            }
            Piece piece = row.piece;
            // The part right above is the other end of the same message, unless the two show
            // different words: then they are parts of two messages.
            Piece above = upper;
            upper = null;
            if (above != null && above.said != null && piece.said != null && !above.said.equals(piece.said)) {
                above = null;
            }
            // Without its time a message cannot be kept; the lower part has it.
            if (piece.time == null) {
                continue;
            }
            Item message;
            if (above != null) {
                String text = above.said != null ? above.said : piece.said != null ? piece.said : above.text;
                message = Item.message(above.sender, above.name, text, piece.time);
            } else {
                message = Item.message(piece.sender, piece.name, piece.said != null ? piece.said : piece.text, piece.time);
            }
            pieced.add(entries.size());
            entries.add(message);
        }
        // A part put a little off its place may be of a row that was seen whole as well: that
        // message is there already, right next to it, and with the right time.
        List<Item> kept = new ArrayList<Item>();
        for (int at = 0; at < entries.size(); at++) {
            boolean twice = false;
            if (pieced.contains(at)) {
                int from = Math.max(0, at - 3);
                int to = Math.min(entries.size(), at + 4);
                for (int other = from; other < to; other++) {
                    if (other != at && !pieced.contains(other)
                            && entries.get(other).kind == Item.MESSAGE
                            && entries.get(other).text.equals(entries.get(at).text)) {
                        twice = true;
                    }
                }
            }
            if (!twice) {
                kept.add(entries.get(at));
            }
        }
        return kept;
    }
}

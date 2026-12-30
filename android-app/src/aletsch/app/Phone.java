package aletsch.app;

import java.time.LocalDate;
import java.time.LocalTime;
import java.util.ArrayList;
import java.util.List;

/**
 * LINE on a phone: every element is named by the app (`chat_ui_row_timestamp`), so a row is
 * taken apart by those names, not by where things are or by the language of the interface.
 */
final class Phone {
    static final String MESSAGE_LIST = "chathistory_message_list";
    static final String CHAT_TITLE = "header_title";

    /** One thing a row of the message list shows. */
    static final class Found {
        double y;
        double height;
        Item item;
        /** For a message: what of it is to be seen, also where only a part of its row is in view. */
        Piece piece;
    }

    private Phone() {}

    private static String valueOf(List<Node> all, String id) {
        for (Node node : all) {
            if (node.id.equals(id) && !node.text.isEmpty()) {
                return node.text;
            }
        }
        return null;
    }

    private static boolean has(List<Node> all, String part) {
        for (Node node : all) {
            if (node.id.contains(part)) {
                return true;
            }
        }
        return false;
    }

    /** What stands in for a message without words, named as LINE's own text export names it. */
    private static String kindOf(List<Node> all) {
        if (has(all, "sticker")) {
            return "[貼圖]";
        } else if (has(all, "row_image") || has(all, "image_balloon")) {
            return "[照片]";
        } else if (has(all, "video") && !has(all, "link_preview")) {
            return "[影片]";
        } else if (has(all, "audio") || has(all, "voice")) {
            return "[語音訊息]";
        } else if (has(all, "file")) {
            return "[檔案]";
        }
        return null;
    }

    /** Ids whose text is about the message, not part of it. */
    private static boolean aboutTheMessage(String id) {
        return id.equals("chat_ui_row_timestamp")
                || id.equals("chat_ui_row_read_count")
                || id.equals("chat_ui_row_sender")
                || id.equals("chat_ui_sender_name")
                || id.equals("chat_ui_content_text")
                || id.equals("chat_ui_reaction_count_view")
                || id.equals("count_text")
                || id.contains("reaction")
                || id.contains("edited");
    }

    /** Every text of the row that belongs to the message itself, top to bottom. */
    private static String wordsOf(List<Node> all) {
        StringBuilder words = new StringBuilder();
        for (Node node : all) {
            if (!node.text.isEmpty() && !aboutTheMessage(node.id)) {
                if (words.length() > 0) {
                    words.append('\n');
                }
                words.append(node.text);
            }
        }
        return words.toString();
    }

    private static String textOf(List<Node> all) {
        String said = valueOf(all, "chat_ui_message_text");
        if (said != null) {
            return said;
        }
        String kind = kindOf(all);
        String words = wordsOf(all);
        if (kind != null) {
            // A file is named by LINE's export as well.
            return kind.equals("[檔案]") && !words.isEmpty() ? kind + " " + words : kind;
        }
        return words.isEmpty() ? Parse.MEDIA_PLACEHOLDER : words;
    }

    private static Node first(List<Node> all, String id) {
        for (Node part : all) {
            if (part.id.equals(id)) {
                return part;
            }
        }
        return null;
    }

    /**
     * Whether a message without a name is somebody else's. The user's own stand on the right,
     * their time on the left of them. Told by the parts of the row alone: on a tablet the chat
     * takes only a part of the screen, beside the list of chats, so where a bubble is on the
     * screen says nothing.
     */
    private static boolean fromLeft(Node row, List<Node> all) {
        if (first(all, "chat_ui_row_thumbnail") != null) {
            return true;
        }
        Node bubble = first(all, "chat_ui_row_message_layout");
        if (bubble == null) {
            return false;
        }
        Node time = first(all, "chat_ui_row_timestamp");
        if (time != null && time.x + time.width <= bubble.x) {
            return false;
        }
        if (time != null && time.x >= bubble.x + bubble.width) {
            return true;
        }
        // The time is under the message or out of view: then by the side it stands nearer to.
        return bubble.x - row.x < row.x + row.width - (bubble.x + bubble.width);
    }

    private static Found message(Node node) {
        List<Node> all = node.walk();
        Found found = new Found();
        found.y = node.y;
        found.height = node.height;
        String system = valueOf(all, "chat_ui_row_system_msg_text");
        if (system != null) {
            found.item = Item.notice(system);
            return found;
        }
        String stamp = valueOf(all, "chat_ui_row_timestamp");
        LocalTime time = stamp == null ? null : Parse.clock(stamp);
        // Who sent it, as far as the row shows.
        int sender;
        String name = valueOf(all, "chat_ui_row_sender");
        boolean ofAMessage = false;
        if (name != null) {
            sender = Item.NAMED;
        } else {
            boolean fromLeft = fromLeft(node, all);
            sender = fromLeft ? Item.UNNAMED : Item.ME;
        }
        // A row with the picture of its sender or a bubble is a message, whether its time is in
        // view or not.
        for (Node part : all) {
            if (part.id.equals("chat_ui_row_message_layout")
                    || part.id.equals("chat_ui_row_thumbnail")
                    || part.id.equals("chat_ui_row_timestamp")) {
                ofAMessage = true;
            }
        }
        String text = textOf(all);
        if (ofAMessage) {
            Piece piece = new Piece();
            piece.sender = sender;
            piece.name = name == null ? "" : name;
            piece.said = valueOf(all, "chat_ui_message_text");
            piece.text = text;
            piece.time = time;
            found.piece = piece;
        }
        if (time == null) {
            // Not a message: a line LINE puts between them. Or one whose time is out of view,
            // which `piece` tells of.
            String words = wordsOf(all);
            if (words.isEmpty() && found.piece == null) {
                return null;
            }
            found.item = Item.notice(words);
            return found;
        }
        found.item = Item.message(sender, name, text, time);
        return found;
    }

    /** Whether this is a row of the phone's message list, whatever is in view of it. */
    static boolean isRow(Node row) {
        for (Node node : row.walk()) {
            if (node.id.startsWith("chat_ui_")) {
                return true;
            }
        }
        return false;
    }

    /**
     * A day or a time this row shows in words that are not understood; null if there is none.
     * Without the day what stands under it would be put under the day before, and a message
     * without its time be left out.
     */
    static String strangeWords(Node row, LocalDate today) {
        for (Node node : row.walk()) {
            if (node.id.equals("chat_ui_row_date_indicator")) {
                for (Node inner : node.walk()) {
                    if (!inner.text.isEmpty()) {
                        if (Parse.day(inner.text, today) == null) {
                            return inner.text;
                        }
                        break;
                    }
                }
            } else if (node.id.equals("chat_ui_row_timestamp") && Parse.clock(node.text) == null) {
                // (Only what holds a figure is a time: a message on its way may say so there.)
                for (int at = 0; at < node.text.length(); at++) {
                    if (Character.isDigit(node.text.charAt(at))) {
                        return node.text;
                    }
                }
            }
        }
        return null;
    }

    /** Take one row of the message list apart. A row may hold a day divider and a message. */
    static List<Found> entries(Node row, LocalDate today) {
        List<Found> found = new ArrayList<Found>();
        for (Node node : row.walk()) {
            if (node.id.equals("chat_ui_row_date_indicator")) {
                String text = null;
                for (Node inner : node.walk()) {
                    if (!inner.text.isEmpty()) {
                        text = inner.text;
                        break;
                    }
                }
                Item item = text == null ? null : Parse.day(text, today);
                if (item != null) {
                    Found day = new Found();
                    day.y = node.y;
                    day.height = node.height;
                    day.item = item;
                    found.add(day);
                }
            } else if (node.id.equals("chat_ui_row_swipeable_framelayout")) {
                Found one = message(node);
                if (one != null) {
                    found.add(one);
                }
            }
        }
        return found;
    }
}

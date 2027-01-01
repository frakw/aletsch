//! LINE on an iPad, as a UI test is told it: each row of a chat is a cell with its parts.
//!
//! LINE gives those parts no names, but they always stand in the same order and depth. Here they
//! are given the names LINE for Android has for them, so that [`super::phone`] takes the rows of
//! both apart. A cell is told whole also where the edge of the screen cuts it.

use super::{parse, phone};
use crate::ui::{Frame, Node, Role};
use regex::Regex;
use serde::Deserialize;
use std::sync::LazyLock;

/// One look at LINE, as the runner on the iPad tells it.
#[derive(Debug, Clone, Deserialize)]
pub struct Look {
    pub front: bool,
    #[serde(default)]
    app: Option<[f64; 4]>,
    /// The column of the open chat.
    #[serde(default)]
    pub list: Option<[f64; 4]>,
    /// The texts over that column.
    #[serde(default)]
    above: Vec<Part>,
    #[serde(default)]
    rows: Vec<Row>,
}

#[derive(Debug, Clone, Deserialize)]
struct Row {
    cell: bool,
    at: [f64; 4],
    parts: Vec<Part>,
}

#[derive(Debug, Clone, Deserialize)]
struct Part {
    kind: String,
    depth: usize,
    label: String,
    #[serde(default)]
    id: String,
    at: [f64; 4],
}

fn frame(at: [f64; 4]) -> Frame {
    Frame {
        x: at[0],
        y: at[1],
        width: at[2],
        height: at[3],
    }
}

fn node(role: Role, id: &str, value: &str, at: [f64; 4], children: Vec<Node>) -> Node {
    Node {
        role,
        native_role: format!("ipad#{id}"),
        label: String::new(),
        value: value.to_string(),
        frame: frame(at),
        handle: 0,
        children,
    }
}

/// How many members a group has, after its title: `(7,786)`. It may change any moment.
static RE_MEMBERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*[(（]\d[\d,]*[)）]$").unwrap());

/// The title of the open chat: the first text over its column, without how many members it has.
pub fn title(look: &Look) -> Option<String> {
    let first = look.above.iter().find(|part| part.kind == "text")?;
    Some(RE_MEMBERS.replace(first.label.trim(), "").into_owned())
}

/// The window, with the open chat and its title where there is one.
pub fn window(look: &Look) -> Node {
    let mut parts = Vec::new();
    if let Some(list) = look.list {
        parts.push(node(
            Role::List,
            "chathistory_message_list",
            "",
            list,
            Vec::new(),
        ));
        if let Some(title) = title(look) {
            parts.push(node(Role::Text, "header_title", &title, list, Vec::new()));
        }
    }
    node(Role::Window, "", "", look.app.unwrap_or_default(), parts)
}

/// The rows of the open chat, from the top down.
pub fn rows(look: &Look) -> Vec<Node> {
    let mut rows: Vec<Node> = look.rows.iter().filter_map(row).collect();
    rows.sort_by(|a, b| a.frame.y.total_cmp(&b.frame.y));
    rows
}

/// A place between two rows that is wider than rows stand apart: LINE draws a day there, which
/// it tells nobody (an iPad's screen reader does not say them either), or a row told nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    /// What the rows over and under it say: tells it again in another look.
    pub between: String,
    pub frame: Frame,
}

impl Room {
    /// Whether it is as high as the place of a day is, and nothing else known.
    pub fn for_a_day(&self) -> bool {
        (30.0..50.0).contains(&self.frame.height)
    }

    /// Whether nothing stands over it: it is the place before the first row of the chat.
    pub fn first(&self) -> bool {
        self.between.starts_with('\n')
    }

    /// The middle of it, so wide at most.
    pub fn middle(&self, width: f64) -> Frame {
        let width = width.min(self.frame.width);
        Frame {
            x: self.frame.x + (self.frame.width - width) / 2.0,
            width,
            ..self.frame
        }
    }

    /// The day in it, as a row.
    pub fn day(&self, text: &str) -> Node {
        let at = [
            self.frame.x,
            self.frame.y,
            self.frame.width,
            self.frame.height,
        ];
        let text = node(Role::Text, "chat_ui_date_indicator_text", text, at, vec![]);
        node(Role::Row, "chat_ui_row_date_indicator", "", at, vec![text])
    }
}

/// The places in a look where a day may stand. Rows are 6 to 12 points apart.
pub fn rooms(look: &Look) -> Vec<Room> {
    const APART: f64 = 20.0;
    const DAY: f64 = 41.0;
    let Some(list) = look.list.map(frame) else {
        return Vec::new();
    };
    let words = |row: &Row| {
        let all: Vec<&str> = row.parts.iter().map(|part| part.label.as_str()).collect();
        // (How many answered with a stamp may change meanwhile, so the time and text do.)
        all.iter().take(6).copied().collect::<Vec<_>>().join("|")
    };
    let mut cells: Vec<&Row> = look.rows.iter().filter(|row| row.cell).collect();
    cells.sort_by(|a, b| a.at[1].total_cmp(&b.at[1]));
    let mut found = Vec::new();
    let mut room = |above: &str, below: &Row, top: f64| {
        found.push(Room {
            between: format!("{above}\n{}", words(below)),
            frame: Frame {
                x: list.x,
                y: top,
                width: list.width,
                height: below.at[1] - top,
            },
        });
    };
    // Nothing over the first row: the chat begins with it, and its day stands over it.
    if let Some(first) = cells.first().filter(|row| row.at[1] - DAY >= list.y) {
        room("", first, first.at[1] - DAY);
    }
    for pair in cells.windows(2) {
        let end = pair[0].at[1] + pair[0].at[3];
        if pair[1].at[1] - end > APART {
            room(&words(pair[0]), pair[1], end);
        }
    }
    found
}

/// The day a strip of the screen says, in the words [`parse::parse_day`] knows. A picture is
/// read with spaces that are not there, and brackets come out in several forms.
pub fn day_in(read: &str, today: chrono::NaiveDate) -> Option<String> {
    let text = read.trim().trim_matches(['.', '·', '•', '-', '—']).trim();
    let tight: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    [text.to_string(), tight].into_iter().find(|text| {
        // (A bare time means today where a phone words a day. Here it is a message's.)
        parse::parse_clock(text).is_none() && parse::parse_day(text, today).is_some()
    })
}

/// What LINE puts before the words of an answer; the message it answers stands over them.
static RE_ANSWER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[^：:\n]{1,24}[：:]\s?").unwrap());

/// The time of a message, after whether it was read where that is told in the same place.
static RE_TIME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)^(?P<read>.*?)(?P<time>(?:[上下]午|午[前後夜]|凌晨|清晨|早上|中午|晚上|[AP]M|[ap]m)?\s?\d{1,2}:\d{2}(?:\s?(?:[AP]M|[ap]m|น\.))?)$")
        .unwrap()
});

fn time_of(part: &Part) -> Option<&str> {
    let time = RE_TIME.captures(&part.label)?.name("time")?.as_str();
    parse::parse_clock(time).map(|_| time)
}

/// The Android name of a message without words, by how LINE describes it to screen readers.
fn kind_named(label: &str) -> Option<&'static str> {
    let label = label.to_lowercase();
    let says = |words: &[&str]| words.iter().any(|word| label.contains(word));
    if says(&["貼圖", "sticker", "スタンプ", "สติกเกอร์"]) {
        Some("sticker")
    } else if says(&["影片", "video", "動画", "วิดีโอ"]) {
        Some("row_video")
    } else if says(&["照片", "圖片", "photo", "image", "写真", "画像", "รูป"]) {
        Some("row_image")
    } else if says(&["語音", "voice", "audio", "ボイス", "เสียง"]) {
        Some("row_voice")
    } else {
        None
    }
}

fn row(row: &Row) -> Option<Node> {
    let of_row = |name: &str, children| Some(node(Role::Row, name, "", row.at, children));
    if !row.cell {
        // A day stands between the cells, as the head of those under it.
        let day = row.parts.iter().find(|part| !part.label.is_empty())?;
        let text = node(
            Role::Text,
            "chat_ui_date_indicator_text",
            &day.label,
            day.at,
            vec![],
        );
        return of_row("chat_ui_row_date_indicator", vec![text]);
    }
    let top = || row.parts.iter().filter(|part| part.depth == 2);
    let message = |children| {
        let inside = node(
            Role::Other,
            "chat_ui_row_swipeable_framelayout",
            "",
            row.at,
            children,
        );
        of_row("", vec![inside])
    };
    // The words of a message may end with a time too. Its own time is the smallest of what ends
    // so, and for others' messages no text to LINE. A text that stands alone is a notice.
    let area = |part: &Part| part.at[2] * part.at[3];
    let alone = top().count() < 2;
    let Some((time, clock)) = top()
        .filter(|part| part.kind == "other" || (part.kind == "text" && !alone))
        .filter_map(|part| Some((part, time_of(part)?)))
        .min_by(|(a, _), (b, _)| {
            (a.kind == "text")
                .cmp(&(b.kind == "text"))
                .then(area(a).total_cmp(&area(b)))
        })
    else {
        // Somebody joined, a message was taken back, or a day.
        let says = row.parts.iter().find(|part| !part.label.is_empty())?;
        let text = node(
            Role::Text,
            "chat_ui_row_system_msg_text",
            &says.label,
            says.at,
            vec![],
        );
        return message(vec![text]);
    };
    let mut parts = vec![node(
        Role::Text,
        "chat_ui_row_timestamp",
        clock,
        time.at,
        vec![],
    )];
    // The content is what stands beside the time and is no button over it: the picture and the
    // name of the sender are buttons at the top, and the name is a text in the second of them.
    let sender = row
        .parts
        .iter()
        .find(|part| part.depth == 3 && part.kind == "text" && part.at[1] <= row.at[1] + 24.0)
        .filter(|name| {
            // (A name stands over the bubble, never in it.)
            top().any(|b| {
                b.kind == "button" && b.at[1] <= name.at[1] && b.label.contains(&name.label)
            })
        });
    if let Some(name) = sender {
        parts.push(node(
            Role::Text,
            "chat_ui_row_sender",
            &name.label,
            name.at,
            vec![],
        ));
    }
    let above = sender.map_or(row.at[1] - 1.0, |name| name.at[1] + name.at[3]);
    let content: Vec<&Part> = top()
        .filter(|part| !std::ptr::eq(*part, time) && !part.label.is_empty())
        .filter(|part| part.at[1] >= above && part.at[1] < time.at[1] + time.at[3])
        .collect();
    let all = row.parts.iter().filter(|part| part.depth <= 4);
    let answers = all.clone().any(|p| p.id == "bubble_reply_arrow")
        || all
            .clone()
            .any(|p| p.depth == 4 && p.kind == "other" && !p.label.is_empty());
    let without = |label: &str| {
        if answers {
            RE_ANSWER.replace(label, "").into_owned()
        } else {
            label.to_string()
        }
    };
    // Whose it is, by the side of the bubble its time stands on.
    // (Of a text with the card of a link under it, the card.)
    let lowest = content.iter().max_by(|a, b| a.at[1].total_cmp(&b.at[1]));
    if let Some(bubble) = lowest.map(|part| part.at).or_else(|| {
        all.clone()
            .find(|part| part.depth >= 3 && part.at[0] >= 0.0 && part.at[1] >= above)
            .map(|part| part.at)
    }) {
        let id = if time.at[0] + time.at[2] <= bubble[0] + 1.0 {
            Some(phone::OWN)
        } else if time.at[0] >= bubble[0] + bubble[2] - 1.0 {
            Some(phone::THEIRS)
        } else {
            None
        };
        parts.extend(id.map(|id| node(Role::Other, id, "", bubble, vec![])));
    }
    if let Some(text) = content.iter().find(|part| part.kind == "text") {
        // (What stands under a text besides is the card of a link in it.)
        parts.push(node(
            Role::Text,
            "chat_ui_message_text",
            &without(&text.label),
            text.at,
            vec![],
        ));
    } else {
        for part in &content {
            let label = without(&part.label);
            match kind_named(&label)
                .filter(|_| part.kind != "button" && label.chars().count() <= 24)
            {
                Some(kind) => parts.push(node(Role::Other, kind, "", part.at, vec![])),
                None => parts.push(node(Role::Text, "content", &label, part.at, vec![])),
            }
        }
    }
    message(parts)
}

#[cfg(test)]
mod tests {
    use super::super::parse::{Item, Sender};
    use super::*;
    use chrono::NaiveDate;
    use serde_json::{Value, json};

    fn part(kind: &str, depth: usize, label: &str, id: &str, at: [i32; 4]) -> Value {
        json!({"kind": kind, "depth": depth, "label": label, "value": "", "id": id, "at": at})
    }

    fn said(at: [i32; 4], parts: Vec<Value>) -> Vec<Item> {
        let look: Look = serde_json::from_value(json!({
            "front": true, "app": [0, 0, 834, 1194], "list": [320, 90, 514, 1024],
            "rows": [{"cell": true, "at": at, "parts": parts}],
        }))
        .unwrap();
        let today = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        rows(&look)
            .iter()
            .flat_map(|row| phone::entries(row, today))
            .map(|found| found.item)
            .collect()
    }

    fn sender(name: &str, top: i32) -> Vec<Value> {
        vec![
            part(
                "button",
                2,
                &format!("{name}的個人檔案"),
                "",
                [328, top, 30, 30],
            ),
            part(
                "button",
                2,
                &format!("標註{name}"),
                "",
                [366, top - 6, 50, 24],
            ),
            part("text", 3, name, "", [366, top, 50, 12]),
        ]
    }

    fn message(sender: Sender, text: &str, hour: u32, minute: u32) -> Vec<Item> {
        vec![Item::Message {
            sender,
            text: text.into(),
            time: chrono::NaiveTime::from_hms_opt(hour, minute, 0).unwrap(),
        }]
    }

    fn named(name: &str) -> Sender {
        Sender::Named(name.into())
    }

    /// A bubble of somebody else with its text; the parts as an iPad (iPadOS 27.2, LINE 26.20)
    /// told them, with other words.
    fn bubble(text: &str, top: i32) -> Vec<Value> {
        vec![
            part(
                "image",
                3,
                "",
                "charoom_bubble_receive.png",
                [361, top, 63, 36],
            ),
            part("text", 2, text, "", [361, top, 63, 36]),
            part("text", 4, text, "", [378, top + 8, 32, 20]),
            part("other", 7, text, "", [378, top + 8, 32, 20]),
        ]
    }

    #[test]
    fn a_text_has_its_sender_and_time_wherever_the_row_stands() {
        for top in [-400, 26, 1090] {
            let mut parts = sender("Alice", top);
            parts.extend(bubble("好的", top + 16));
            parts.push(part("other", 2, "晚上8:22", "", [429, top + 36, 44, 12]));
            // What others answered with stands under the message and is no part of it.
            parts.push(part(
                "button",
                6,
                "展開可用的表情回應選項",
                "",
                [364, top + 60, 20, 20],
            ));
            parts.push(part("text", 6, "1", "", [416, top + 62, 4, 11]));
            assert_eq!(
                said([320, top, 514, 84], parts),
                message(named("Alice"), "好的", 20, 22)
            );
        }
    }

    #[test]
    fn a_time_in_the_words_of_a_message_is_not_its_own_time() {
        for words in ["14:00", "明天下午1:30", "那就13:00-14:00"] {
            let mut parts = sender("Alice", 178);
            parts.extend(bubble(words, 194));
            parts.push(part("other", 2, "晚上11:25", "", [429, 214, 46, 12]));
            assert_eq!(
                said([320, 178, 514, 60], parts),
                message(named("Alice"), words, 23, 25)
            );
            // LINE tells the time of an own message as a text, before or after the words.
            let time = part("text", 2, "已讀, 晚上11:25", "", [638, 2, 43, 25]);
            let bubble = [
                part(
                    "image",
                    3,
                    "",
                    "charoom_bubble_send.png",
                    [686, -5, 143, 36],
                ),
                part("text", 2, words, "", [686, -5, 143, 36]),
                part("text", 4, words, "", [700, 3, 112, 20]),
            ];
            let before = [&[time.clone()][..], &bubble].concat();
            let after = [&bubble[..], &[time]].concat();
            for parts in [before, after] {
                assert_eq!(
                    said([320, -5, 514, 36], parts),
                    message(Sender::Me, words, 23, 25)
                );
            }
        }
    }

    #[test]
    fn a_message_without_a_name_is_told_by_its_side() {
        let mut parts = bubble("ok", 194);
        parts.push(part("other", 2, "上午8:48", "", [429, 214, 44, 12]));
        assert_eq!(
            said([320, 194, 514, 36], parts),
            message(Sender::Unnamed, "ok", 8, 48)
        );
        let own = vec![
            part("text", 2, "ok", "", [740, 194, 63, 36]),
            part("other", 2, "已讀 3中午12:48", "", [690, 204, 44, 24]),
        ];
        assert_eq!(
            said([320, 194, 514, 36], own),
            message(Sender::Me, "ok", 12, 48)
        );
    }

    #[test]
    fn an_answer_is_told_without_what_it_answers() {
        let mut parts = sender("Bob", 354);
        parts.extend([
            part("text", 2, "回覆訊息：好：的", "", [361, 370, 321, 93]),
            part(
                "other",
                4,
                "Alice的訊息。原始訊息：幾點？",
                "",
                [364, 370, 318, 53],
            ),
            part("text", 4, "回覆訊息：好：的", "", [378, 432, 290, 20]),
            part("other", 2, "下午1:24", "", [687, 446, 44, 12]),
        ]);
        assert_eq!(
            said([320, 354, 514, 110], parts),
            message(named("Bob"), "好：的", 13, 24)
        );
        // With a sticker.
        let parts = vec![
            part("other", 2, "回覆訊息：貼圖", "", [361, 81, 308, 184]),
            part("image", 2, "", "bubble_reply_arrow", [366, 142, 14, 14]),
            part("other", 2, "晚上10:20", "", [674, 249, 48, 12]),
        ];
        assert_eq!(
            said([320, 65, 514, 201], parts),
            message(Sender::Unnamed, "[貼圖]", 22, 20)
        );
        // A text of its own that looks like one is left alone.
        let mut parts = bubble("時間：八點", 100);
        parts.push(part("other", 2, "凌晨12:05", "", [429, 120, 44, 12]));
        assert_eq!(
            said([320, 100, 514, 36], parts),
            message(Sender::Unnamed, "時間：八點", 0, 5)
        );
    }

    #[test]
    fn what_has_no_words_is_named_and_a_link_is_told_once() {
        let photo = vec![
            part("image", 2, "夾帶照片", "", [361, -106, 257, 243]),
            part("button", 3, "分享", "", [628, 0, 32, 32]),
            part("other", 2, "下午4:40", "", [623, 122, 44, 12]),
        ];
        assert_eq!(
            said([320, -122, 514, 260], photo),
            message(Sender::Unnamed, "[照片]", 16, 40)
        );
        let mut link = bubble("https://example.com/a", 176);
        link.extend([
            part("button", 2, "Example：something", "", [364, 238, 200, 224]),
            part("button", 3, "分享", "", [615, 334, 32, 32]),
            part("other", 2, "中午12:35", "", [610, 446, 48, 12]),
        ]);
        assert_eq!(
            said([320, 160, 514, 303], link),
            message(Sender::Unnamed, "https://example.com/a", 12, 35)
        );
    }

    #[test]
    fn a_line_between_messages_is_a_notice() {
        let joined = vec![part("other", 2, "Carol已加入聊天", "", [516, 372, 122, 24])];
        assert_eq!(
            said([320, 372, 514, 24], joined),
            [Item::Notice("Carol已加入聊天".into())]
        );
    }

    #[test]
    fn the_title_is_the_same_when_somebody_joins() {
        let title = |label: &str| {
            title(
                &serde_json::from_value(json!({
                    "front": true, "list": [320, 90, 514, 1024],
                    "above": [part("other", 0, "", "", [320, 24, 514, 66]),
                              part("text", 0, label, "", [369, 44, 320, 20])],
                }))
                .unwrap(),
            )
        };
        assert_eq!(title("Hiking (7,786)").as_deref(), Some("Hiking"));
        assert_eq!(title("Hiking (7,787)").as_deref(), Some("Hiking"));
        assert_eq!(title("Alice").as_deref(), Some("Alice"));
    }

    #[test]
    fn a_day_stands_where_rows_are_further_apart() {
        let cell = |top: i32, height: i32, label: &str| {
            json!({"cell": true, "at": [320, top, 514, height],
                   "parts": [part("text", 2, label, "", [361, top, 63, height])]})
        };
        let look: Look = serde_json::from_value(json!({
            "front": true, "list": [320, 90, 514, 1024],
            "rows": [cell(300, 53, "b"), cell(150, 53, "a"), cell(394, 53, "c"), cell(454, 53, "d")],
        }))
        .unwrap();
        let rooms = rooms(&look);
        // Over the first row, for the chat may begin there; a to b; b to c. Not c to d.
        let places: Vec<(f64, f64)> = rooms
            .iter()
            .map(|room| (room.frame.y, room.frame.height))
            .collect();
        assert_eq!(places, [(109.0, 41.0), (203.0, 97.0), (353.0, 41.0)]);
        assert!(rooms[0].first() && !rooms[2].first());
        assert!(rooms[2].for_a_day() && !rooms[1].for_a_day());
        let middle = rooms[2].middle(180.0);
        assert_eq!((middle.x, middle.width), (487.0, 180.0));
        assert_eq!(rooms[2].middle(900.0), rooms[2].frame);
        let today = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let day = rooms[2].day(&day_in("12月 30 日", today).unwrap());
        assert!(matches!(
            phone::entries(&day, today)[0].item,
            Item::DayWithoutYear { month: 12, day: 30 }
        ));
        assert_eq!(day_in("今天", today).as_deref(), Some("今天"));
        assert_eq!(day_in("晚上11:50", today), None);
        assert_eq!(day_in("", today), None);
    }

    /// For study: what becomes of looks that were kept (`ALETSCH_IPAD_LOOKS`, a file), told
    /// without a word of them.
    #[test]
    fn kept_looks() {
        let Some(file) = std::env::var_os("ALETSCH_IPAD_LOOKS") else {
            return;
        };
        let today = chrono::Local::now().date_naive();
        let mut sums = std::collections::BTreeMap::<String, usize>::new();
        for line in std::fs::read_to_string(file).unwrap().lines() {
            let look: Look = serde_json::from_str(line).unwrap();
            for row in rows(&look) {
                let found = phone::entries(&row, today);
                if found.is_empty() {
                    *sums
                        .entry(format!("nothing, {} high", row.frame.height))
                        .or_default() += 1;
                }
                for one in found {
                    let what = match &one.item {
                        Item::Message { sender, text, .. } => format!(
                            "message {} {}",
                            match sender {
                                Sender::Named(_) => "named",
                                Sender::Me => "own",
                                Sender::Unnamed => "unnamed",
                                Sender::Unknown => "UNKNOWN",
                            },
                            if text.starts_with('[') {
                                text.chars().take(12).collect()
                            } else {
                                "text".to_string()
                            }
                        ),
                        Item::Notice(text) => format!("notice {}", crate::mask(text)),
                        other => format!("{other:?}"),
                    };
                    *sums.entry(what).or_default() += 1;
                }
            }
        }
        for (what, n) in sums {
            println!("{n:5} {what}");
        }
    }
}

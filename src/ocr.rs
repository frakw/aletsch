//! What a reader of text finds in a picture of LINE's screen, and how it is laid against
//! what the app itself tells.
//!
//! The app tells where each element of a screen is. On a phone, what the element says can then
//! be taken from the picture instead of from the app ([`HybridPhone`]): for the day an app
//! still tells how its screen is laid out but no longer what it says. Recognized text has
//! mistakes in it, so wherever the app tells the text too, the two are compared and the run
//! says how far they agree.

use crate::android::AndroidLine;
use crate::ui::{Frame, Node, Role, Screen};
use anyhow::Result;
use chrono::NaiveDate;
use std::time::Instant;

/// One line of text found in a picture.
#[derive(Debug, Clone, PartialEq)]
pub struct TextLine {
    pub text: String,
    pub frame: Frame,
}

/// Finds the text in a picture.
pub trait Recognizer {
    /// The lines of text in a PNG picture, with their places in pixels.
    fn lines(&mut self, png: &[u8]) -> Result<Vec<TextLine>>;
    /// The same word by word, for whoever knows better than the recognizer what belongs
    /// together.
    fn words(&mut self, png: &[u8]) -> Result<Vec<TextLine>> {
        self.lines(png)
    }
    /// What the picture says at each of the given places, for a recognizer that reads one
    /// place at a time and cannot tell where on a picture a text is. `None` from the others.
    fn texts_at(&mut self, _png: &[u8], _frames: &[Frame]) -> Result<Option<Vec<String>>> {
        Ok(None)
    }
    /// As [`Recognizer::texts_at`], but each place is read as it is given, with no room
    /// added around it: for places that were cut to measure, one line of text each.
    fn texts_in(&mut self, png: &[u8], frames: &[Frame]) -> Result<Option<Vec<String>>> {
        self.texts_at(png, frames)
    }

    /// As [`Recognizer::texts_at`], of a picture that is there as its dots already, with
    /// `room` dots added around each place.
    fn texts_of(
        &mut self,
        _picture: &crate::vlm::Picture,
        _frames: &[Frame],
        _room: u32,
    ) -> Result<Option<Vec<String>>> {
        Ok(None)
    }

    fn describe(&self) -> String;
}

/// Whether a character is written without spaces between words (Chinese, Japanese, Korean).
fn is_wide(ch: char) -> bool {
    (ch as u32) >= 0x2E80
}

/// Put two pieces of text together as they were written: words of the Latin kind with a space
/// between them, Chinese and Japanese without.
pub(crate) fn join(left: &mut String, right: &str) {
    let apart = match (left.chars().last(), right.chars().next()) {
        (Some(a), Some(b)) => !is_wide(a) && !is_wide(b),
        _ => false,
    };
    if apart {
        left.push(' ');
    }
    left.push_str(right);
}

/// How far the words found in pictures agree with what the app itself tells, summed up over a
/// run. No word of a chat is kept, only counts.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Agreement {
    /// Elements of text the app told.
    pub texts: usize,
    /// Of them, those the picture gave letter for letter.
    pub exact: usize,
    /// The characters the app told, and how many of them the picture gave in the same order.
    pub characters: usize,
    pub found: usize,
    /// The characters the picture gave for those elements. A window often tells more of an
    /// element than it draws (a long message cut short), so how much of what was read is
    /// right says more than how much of what was told was found.
    pub read: usize,
}

/// What a message is measured by: the characters the app told, or, where the screen plainly
/// drew less than that (LINE folds long messages and cuts long lines short) and what it drew
/// was read right, the characters read.
pub(crate) fn measure(told: usize, read: usize, common: usize) -> usize {
    if read >= 4 && read * 5 < told * 4 && common * 10 >= read * 9 {
        read
    } else {
        told
    }
}

/// How many characters two texts have in common, in the same order.
pub(crate) fn in_common(a: &[char], b: &[char]) -> usize {
    let mut row = vec![0usize; b.len() + 1];
    for x in a {
        let mut diagonal = 0;
        for (at, y) in b.iter().enumerate() {
            let above = row[at + 1];
            row[at + 1] = if x == y {
                diagonal + 1
            } else {
                above.max(row[at])
            };
            diagonal = above;
        }
    }
    row[b.len()]
}

fn leaves<'a>(node: &'a mut Node, found: &mut Vec<&'a mut Node>) {
    if node.children.is_empty() {
        if node.role == Role::Text {
            found.push(node);
        }
        return;
    }
    for child in &mut node.children {
        leaves(child, found);
    }
}

/// Give the elements of text of a screen the words found in its picture: where each element is
/// comes from the app, what it says from the picture. What the app itself said they hold is
/// dropped; it only goes into the count of how far the two agree.
pub fn words_into(roots: &mut [Node], words: &[TextLine], agreement: &mut Agreement) {
    let mut texts = Vec::new();
    for root in roots {
        leaves(root, &mut texts);
    }
    let mut held: Vec<Vec<&TextLine>> = vec![Vec::new(); texts.len()];
    for word in words {
        let (x, y) = (
            word.frame.x + word.frame.width / 2.0,
            word.frame.y + word.frame.height / 2.0,
        );
        // A word belongs to the smallest element it lies in.
        let inside = |frame: &Frame| {
            x >= frame.x && x <= frame.x + frame.width && y >= frame.y && y <= frame.bottom()
        };
        let home = texts
            .iter()
            .enumerate()
            .filter(|(_, node)| inside(&node.frame))
            .min_by(|a, b| {
                (a.1.frame.width * a.1.frame.height)
                    .total_cmp(&(b.1.frame.width * b.1.frame.height))
            })
            .map(|(at, _)| at);
        if let Some(at) = home {
            held[at].push(word);
        }
    }
    for (node, words) in texts.into_iter().zip(held) {
        let seen = written(words);
        if !node.value.trim().is_empty() {
            agreement.count(&node.value, &seen);
        }
        node.value = seen;
    }
}

/// Words put together as they are written: line by line from the top, each from the left.
/// Words whose middles are less than half a word's height apart stand on one line.
pub(crate) fn written(mut words: Vec<&TextLine>) -> String {
    words.sort_by(|a, b| a.frame.y.total_cmp(&b.frame.y));
    let mut lines: Vec<Vec<&TextLine>> = Vec::new();
    for word in words {
        let middle = word.frame.y + word.frame.height / 2.0;
        match lines.last_mut() {
            Some(line)
                if line.iter().any(|other| {
                    (other.frame.y + other.frame.height / 2.0 - middle).abs()
                        < other.frame.height.max(word.frame.height) / 2.0
                }) =>
            {
                line.push(word)
            }
            _ => lines.push(vec![word]),
        }
    }
    let mut seen = String::new();
    for mut line in lines {
        line.sort_by(|a, b| a.frame.x.total_cmp(&b.frame.x));
        for word in line {
            join(&mut seen, &word.text);
        }
    }
    seen
}

impl Agreement {
    /// Take one text into the count: what the app told and what the picture gave.
    pub(crate) fn count(&mut self, told: &str, read: &str) {
        let plain = |text: &str| {
            text.chars()
                .filter(|c| !c.is_whitespace())
                .collect::<Vec<_>>()
        };
        let (told, read) = (plain(told), plain(read));
        self.texts += 1;
        self.exact += usize::from(told == read);
        self.characters += told.len();
        self.read += read.len();
        self.found += in_common(&told, &read);
    }
}

/// How far the words found in the picture of a window agree with what the app tells of the
/// rows of its lists, for the rows that are in view. Nothing of what they say is kept.
pub fn rows_against(root: &Node, words: &[TextLine]) -> Agreement {
    let mut agreement = Agreement::default();
    for list in root.walk().into_iter().filter(|n| n.role == Role::List) {
        for row in &list.children {
            let frame = row.frame;
            if frame.height <= 0.0 || frame.y < list.frame.y || frame.bottom() > list.frame.bottom()
            {
                continue;
            }
            // What the row says: its own name, or else what the texts inside it say.
            let told = if row.text().trim().is_empty() {
                row.walk()
                    .into_iter()
                    .map(Node::text)
                    .filter(|text| !text.trim().is_empty())
                    .collect::<Vec<_>>()
                    .join(" ")
            } else {
                row.text().to_string()
            };
            if told.trim().is_empty() {
                continue;
            }
            let inside = words
                .iter()
                .filter(|word| {
                    let (x, y) = (
                        word.frame.x + word.frame.width / 2.0,
                        word.frame.y + word.frame.height / 2.0,
                    );
                    x >= frame.x
                        && x <= frame.x + frame.width
                        && y >= frame.y
                        && y <= frame.bottom()
                })
                .collect();
            let read = written(inside);
            if std::env::var_os("ALETSCH_TRACE").is_some() {
                // For diagnosis, without what the row says: sizes and counts.
                let mut one = Agreement::default();
                one.count(&told, &read);
                eprintln!(
                    "row {:.0}x{:.0} at {:.0},{:.0}: told {} characters, read {}, in common {}",
                    frame.width,
                    frame.height,
                    frame.x,
                    frame.y,
                    one.characters,
                    read.chars().filter(|c| !c.is_whitespace()).count(),
                    one.found
                );
            }
            agreement.count(&told, &read);
        }
    }
    agreement
}

/// The element of a message's text, as LINE for Android names it.
const MESSAGE: &str = "chat_ui_message_text";

/// LINE on an Android device, read both ways at once: what the chat says and where comes
/// from the app, as in [`AndroidLine`], and is what is kept; each message is then laid against
/// the picture of the screen, which says how much of it could really be seen there.
pub struct HybridPhone {
    phone: AndroidLine,
    recognizer: Box<dyn Recognizer>,
    /// For each message looked at: how many characters the app told, and how many of them
    /// the picture gave.
    seen: std::collections::HashMap<String, (usize, usize)>,
    /// How many elements lay under something else when they were looked at, and kept what
    /// the app told of them.
    covered: usize,
    /// The picture the latest look at the rows was laid against, if it took one.
    picture: Option<Vec<u8>>,
    /// No message is looked at before then: the list stands still meanwhile, most of a second.
    not_before: Option<Instant>,
}

impl HybridPhone {
    pub fn new(phone: AndroidLine, recognizer: Box<dyn Recognizer>) -> Self {
        Self {
            phone,
            recognizer,
            seen: std::collections::HashMap::new(),
            covered: 0,
            picture: None,
            not_before: None,
        }
    }

    /// Lay the messages in view that were not looked at before against a picture of the
    /// screen. What the app told stays; the picture only says how much of it could be seen.
    /// `covers` is what lies over the elements on the screen: under it the picture shows the
    /// cover, not the element, so such an element is not judged.
    ///
    /// A quarter of the time goes into this at most: messages that come by meanwhile are not
    /// looked at.
    fn see(&mut self, roots: &mut [Node], covers: &[Frame], list: Frame) -> Result<()> {
        if self.not_before.is_some_and(|then| Instant::now() < then) {
            return Ok(());
        }
        let hidden = |frame: &Frame| covers.iter().any(|c| crate::android::overlap(c, frame));
        let mut texts = Vec::new();
        for root in roots.iter_mut() {
            leaves(root, &mut texts);
        }
        let before = texts.len();
        texts.retain(|node| node.id() == MESSAGE && !node.value.trim().is_empty());
        let messages = texts.len();
        texts.retain(|node| !hidden(&node.frame));
        self.covered += messages - texts.len();
        // Whole on the screen, and not looked at before.
        texts.retain(|node| {
            node.frame.y >= list.y
                && node.frame.bottom() <= list.bottom()
                && !self.seen.contains_key(&node.value)
        });
        if texts.is_empty() {
            return Ok(());
        }
        let began = Instant::now();
        let png = self.phone.screenshot()?;
        let pictured = began.elapsed();
        let frames: Vec<Frame> = texts.iter().map(|node| node.frame).collect();
        // A recognizer that reads one place at a time is shown each element for itself;
        // another reads the whole picture, and its words go to the element they lie in.
        let read: Vec<String> = match self.recognizer.texts_at(&png, &frames)? {
            Some(read) => read,
            None => {
                let words = self.recognizer.words(&png)?;
                frames
                    .iter()
                    .map(|frame| {
                        written(
                            words
                                .iter()
                                .filter(|word| {
                                    let x = word.frame.x + word.frame.width / 2.0;
                                    let y = word.frame.y + word.frame.height / 2.0;
                                    x >= frame.x
                                        && x <= frame.x + frame.width
                                        && y >= frame.y
                                        && y <= frame.bottom()
                                })
                                .collect(),
                        )
                    })
                    .collect()
            }
        };
        if std::env::var_os("ALETSCH_TRACE").is_some() {
            eprintln!(
                "seen: picture {} ms, {} of {before} texts read in {} ms",
                pictured.as_millis(),
                frames.len(),
                (began.elapsed() - pictured).as_millis()
            );
        }
        for (node, shown) in texts.into_iter().zip(read) {
            let plain =
                |text: &str| -> Vec<char> { text.chars().filter(|c| !c.is_whitespace()).collect() };
            let (said, shown) = (plain(&node.value), plain(&shown));
            let found = in_common(&said, &shown);
            if std::env::var_os("ALETSCH_TRACE").is_some() {
                // counts only: no word of the chat
                eprintln!(
                    "check: told {} read {} common {} at {:.0},{:.0} {:.0}x{:.0}",
                    said.len(),
                    shown.len(),
                    found,
                    node.frame.x,
                    node.frame.y,
                    node.frame.width,
                    node.frame.height
                );
            }
            let of = measure(said.len(), shown.len(), found);
            self.seen.insert(node.value.clone(), (of, found));
        }
        self.picture = Some(png);
        self.not_before = Some(Instant::now() + began.elapsed() * 3);
        Ok(())
    }
}

impl Screen for HybridPhone {
    fn begin(&mut self) -> Result<()> {
        self.phone.begin()
    }

    fn end(&mut self) {
        self.phone.end();
    }

    fn today(&self) -> NaiveDate {
        self.phone.today()
    }

    fn utc_offset_minutes(&self) -> Option<i32> {
        self.phone.utc_offset_minutes()
    }

    fn read(&mut self) -> Result<Node> {
        // What the reader finds its way by (the title of a chat, the buttons) stays as the
        // app tells it: the screen shortens a long title, and a chat taken for another is
        // worse than a misread word. Only what is kept, the messages, comes from the picture.
        self.phone.read()
    }

    fn rows_in_view(&mut self, list: Frame) -> Result<Vec<Node>> {
        self.picture = None;
        let mut rows = self.phone.rows_in_view(list)?;
        // The rows of the list of chats are found by, not kept: they stay as told, too.
        let messages = rows
            .iter()
            .any(|row| row.walk().iter().any(|n| n.id().starts_with("chat_ui_")));
        if messages {
            let covers = self.phone.covers().to_vec();
            if let Err(error) = self.see(&mut rows, &covers, list) {
                eprintln!("check: {error:#}");
            }
        }
        Ok(rows)
    }

    fn press(&mut self, handle: usize) -> Result<()> {
        self.phone.press(handle)
    }

    fn scroll(&mut self, list: Frame, distance: f64) -> Result<bool> {
        self.phone.scroll(list, distance)
    }

    fn scrolled(&self) -> Option<f64> {
        self.phone.scrolled()
    }

    fn step_part(&self) -> f64 {
        self.phone.step_part()
    }

    fn shown(&mut self, list: Frame) -> Result<Option<crate::keep::Shown>> {
        use crate::keep::{Dots, Shown};
        match self.picture.take() {
            Some(png) => Ok(self
                .phone
                .shows_chat()
                .then(|| Shown::of(Dots::Png(png), list, 0.0, 0.0, 1.0))),
            None => self.phone.shown(list),
        }
    }

    fn covered(&self) -> &[Frame] {
        self.phone.covered()
    }

    fn seen(&self, text: &str) -> Option<u8> {
        let (told, found) = self.seen.get(text)?;
        (*told > 0).then(|| (found * 100 / told).min(100) as u8)
    }

    fn agreement(&self) -> Option<Agreement> {
        // Summed up over the messages looked at, each by what it is measured by.
        let mut sum = Agreement::default();
        for (of, found) in self.seen.values() {
            sum.texts += 1;
            sum.exact += usize::from(found == of);
            sum.characters += of;
            sum.found += found;
            sum.read += found;
        }
        Some(sum)
    }

    fn waits_for_rest(&self) -> bool {
        self.phone.waits_for_rest()
    }

    fn reading_chat(&mut self, title: &str) {
        self.phone.reading_chat(title);
    }

    fn describe(&self) -> String {
        format!(
            "{}, checked by {}",
            self.phone.describe(),
            self.recognizer.describe()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folded_message_is_measured_by_what_the_screen_drew() {
        // 856 characters told, 150 drawn and read right: measured by the 150
        assert_eq!(measure(856, 150, 149), 150);
        // read short and wrong: by what was told
        assert_eq!(measure(40, 20, 9), 40);
        // nearly all of it read: by what was told
        assert_eq!(measure(30, 28, 28), 30);
        // two characters prove nothing
        assert_eq!(measure(30, 2, 2), 30);
    }

    #[test]
    fn words_go_to_the_element_they_lie_in() {
        let text = |value: &str, x: f64, y: f64, width: f64, height: f64| Node {
            role: Role::Text,
            native_role: "android.widget.TextView".to_string(),
            label: String::new(),
            value: value.to_string(),
            frame: Frame {
                x,
                y,
                width,
                height,
            },
            handle: 0,
            children: Vec::new(),
        };
        let mut row = text("", 0.0, 0.0, 1000.0, 200.0);
        row.role = Role::Row;
        row.children = vec![
            text("see you at nine", 100.0, 20.0, 600.0, 120.0),
            text("09:05", 720.0, 100.0, 120.0, 40.0),
            text("gone", 100.0, 150.0, 300.0, 40.0),
        ];
        let words = [
            line("at", 290.0, 82.0, 60.0, 40.0),
            line("see", 110.0, 30.0, 90.0, 40.0),
            line("you", 210.0, 32.0, 90.0, 40.0),
            line("nine", 110.0, 80.0, 120.0, 40.0),
            line("09:05", 725.0, 102.0, 110.0, 36.0),
            line("stray", 900.0, 10.0, 80.0, 30.0),
        ];
        let mut agreement = Agreement::default();
        words_into(std::slice::from_mut(&mut row), &words, &mut agreement);
        let values: Vec<&str> = row.children.iter().map(|n| n.value.as_str()).collect();
        // The second line was found in another order than it is written, and one text not at
        // all: what the app said about it is not kept.
        assert_eq!(values, ["see you nine at", "09:05", ""]);
        assert_eq!(
            agreement,
            Agreement {
                texts: 3,
                exact: 1,
                characters: 12 + 5 + 4,
                found: 10 + 5,
                read: 12 + 5,
            }
        );
    }

    fn line(text: &str, x: f64, y: f64, width: f64, height: f64) -> TextLine {
        TextLine {
            text: text.to_string(),
            frame: Frame {
                x,
                y,
                width,
                height,
            },
        }
    }
}

//! Giving the chat LINE shows on an Android device a background of one colour, through
//! LINE's own screens: the menu button of the chat, its settings, the chat wallpaper, the
//! tab of colours, one of them, apply. Asked for only (`--plain-background`,
//! `aletsch background`).
//!
//! Every step is found in what the app tells of its screen (ids and the words of its
//! controls), and each screen is looked at again before it is touched. Which of the colours
//! LINE offers are of one colour is told by a picture of the screen: most of what LINE
//! calls colours runs from one colour into another. Where a step is not found surely,
//! nothing more is touched, the way back to the chat is taken, and the reason is said.
//! Nothing else is pressed, and the old background is not put back.
//!
//! The screens were seen on LINE in English (an emulator); the words of other languages
//! in [`SETTINGS`], [`BACKGROUND`], [`COLOURS`] and [`APPLY`] were not.

use crate::ui::Frame;
use crate::vlm::Picture;
use anyhow::{Result, bail};
use regex::Regex;
use std::sync::LazyLock;
use std::time::Duration;

/// The words of the control that leads to the settings of a chat, as LINE may write them.
pub const SETTINGS: &[&str] = &[
    "其他設定",
    "設定",
    "Other settings",
    "Settings",
    "その他の設定",
];
/// The words of the control that leads to the background of a chat.
pub const BACKGROUND: &[&str] = &[
    "背景",
    "聊天背景",
    "背景設定",
    "Wallpaper",
    "Background",
    "Chat wallpaper",
    "背景デザイン",
];
/// The words of the control that shows the colours.
pub const COLOURS: &[&str] = &[
    "顏色",
    "選擇顏色",
    "Colors",
    "Color",
    "Select color",
    "カラー",
];
/// The words of the control that takes the colour chosen.
pub const APPLY: &[&str] = &["套用", "Apply", "適用"];

const LINE_PACKAGE: &str = "jp.naver.line.android";
const LIST: &str = "chathistory_message_list";

/// Which of the colours LINE offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colour {
    /// Of the colours of one colour the screen shows, the one nearest to the blue LINE
    /// draws a chat on by default.
    Auto,
    /// Of the colours of one colour the screen shows, counted from 1, row by row from the
    /// left.
    Nth(usize),
}

impl std::str::FromStr for Colour {
    type Err = anyhow::Error;

    fn from_str(told: &str) -> Result<Self> {
        match told.trim().to_lowercase().as_str() {
            "" | "auto" => Ok(Colour::Auto),
            number => match number.parse::<usize>() {
                Ok(nth) if nth >= 1 => Ok(Colour::Nth(nth)),
                _ => bail!(
                    "`{told}` is no colour: `auto`, or the number of the colour, counted from \
                     1, row by row from the left"
                ),
            },
        }
    }
}

/// One element of a screen, as far as a step is found by it.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub text: String,
    pub label: String,
    pub id: String,
    pub package: String,
    pub frame: Frame,
    pub clickable: bool,
    /// Whether the app marks it as chosen.
    pub selected: bool,
    /// Whether it lies in the list of a chat's messages: what a message says is no control.
    pub in_list: bool,
}

static RE_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<(/?)node\b([^>]*?)(/?)>").expect("a pattern"));
static RE_ATTRIBUTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"([\w-]+)="([^"]*)""#).expect("a pattern"));
static RE_BOUNDS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]").expect("a pattern"));

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#10;", "\n")
        .replace("&amp;", "&")
}

/// The elements of a screen, from the layout Android describes it by.
pub fn marks_of(xml: &str) -> Vec<Mark> {
    let mut marks = Vec::new();
    // For every element open: whether it is the list of messages or lies in it.
    let mut open: Vec<bool> = Vec::new();
    for tag in RE_TAG.captures_iter(xml) {
        if &tag[1] == "/" {
            open.pop();
            continue;
        }
        let mut mark = Mark {
            text: String::new(),
            label: String::new(),
            id: String::new(),
            package: String::new(),
            frame: Frame::default(),
            clickable: false,
            selected: false,
            in_list: open.last().copied().unwrap_or(false),
        };
        for attribute in RE_ATTRIBUTE.captures_iter(&tag[2]) {
            let value = &attribute[2];
            match &attribute[1] {
                "text" => mark.text = unescape(value).trim().to_string(),
                "content-desc" => mark.label = unescape(value).trim().to_string(),
                "resource-id" => {
                    mark.id = value.rsplit('/').next().unwrap_or(value).to_string();
                }
                "package" => mark.package = value.to_string(),
                "clickable" => mark.clickable = value == "true",
                "selected" | "checked" => mark.selected |= value == "true",
                "bounds" => {
                    if let Some(b) = RE_BOUNDS.captures(value) {
                        let n = |i: usize| b[i].parse::<f64>().unwrap_or(0.0);
                        mark.frame = Frame {
                            x: n(1),
                            y: n(2),
                            width: n(3) - n(1),
                            height: n(4) - n(2),
                        };
                    }
                }
                _ => {}
            }
        }
        let inside = mark.in_list || mark.id == LIST;
        marks.push(mark);
        if &tag[3] != "/" {
            open.push(inside);
        }
    }
    marks
}

/// A step of the way that is found by its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Menu,
    Settings,
    Background,
    Colours,
    Apply,
}

impl Step {
    fn name(self) -> &'static str {
        match self {
            Step::Menu => "the menu button of the chat",
            Step::Settings => "the settings of the chat",
            Step::Background => "the wallpaper of the chat",
            Step::Colours => "the tab of colours",
            Step::Apply => "the button that takes the colour",
        }
    }
}

fn of_line(mark: &Mark) -> bool {
    mark.package == LINE_PACKAGE
        && !mark.in_list
        && mark.frame.width > 0.0
        && mark.frame.height > 0.0
}

/// The one control with one of these words, by the first of them that any control has.
fn named(marks: &[Mark], names: &[&str], what: &str) -> Result<Frame, String> {
    for name in names {
        let found: Vec<&Mark> = marks
            .iter()
            .filter(|mark| of_line(mark) && (mark.text == *name || mark.label == *name))
            .collect();
        match found.len() {
            0 => continue,
            1 => return Ok(found[0].frame),
            more => {
                return Err(format!(
                    "{more} controls on the screen are called `{name}`, and which of them \
                     is {what} cannot be told"
                ));
            }
        }
    }
    Err(format!(
        "no control on the screen is called {} ({what})",
        names
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(" or ")
    ))
}

/// Where to touch for a step, if the screen shows it surely; else why not.
pub fn find(marks: &[Mark], step: Step) -> Result<Frame, String> {
    match step {
        Step::Menu => {
            if !marks.iter().any(|mark| mark.id == LIST) {
                return Err("the screen is not a chat".into());
            }
            let found: Vec<&Mark> = marks
                .iter()
                .filter(|mark| {
                    of_line(mark)
                        && mark.id == "header_button_layout"
                        && mark.label.to_lowercase().starts_with("menu")
                })
                .collect();
            match found.len() {
                1 => Ok(found[0].frame),
                0 => Err("the chat's header has no menu button".into()),
                more => Err(format!("the chat's header has {more} menu buttons")),
            }
        }
        Step::Settings => named(marks, SETTINGS, step.name()),
        Step::Background => named(marks, BACKGROUND, step.name()),
        Step::Colours => named(marks, COLOURS, step.name()),
        Step::Apply => named(marks, APPLY, step.name()),
    }
}

/// Whether the tab of colours is the one LINE shows as chosen.
pub fn shows_colours(marks: &[Mark]) -> bool {
    marks
        .iter()
        .any(|mark| of_line(mark) && mark.selected && COLOURS.iter().any(|name| mark.text == *name))
}

/// The pictures LINE offers on the screen, whole ones only: the edge of the screen cuts
/// the lowest row, and the list may stand anywhere.
pub fn cells(marks: &[Mark]) -> Vec<Frame> {
    let all: Vec<Frame> = marks
        .iter()
        .filter(|mark| of_line(mark) && mark.id == "thumbnail_image")
        .map(|mark| mark.frame)
        .collect();
    let high = all.iter().map(|frame| frame.height).fold(0.0, f64::max);
    let mut whole: Vec<Frame> = all
        .into_iter()
        .filter(|frame| frame.height >= high - 1.0)
        .collect();
    whole.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    whole
}

/// The colour of a picture LINE offers, if it is of one colour all over: the same within
/// a little at every one of a grid of places in it.
pub fn of_one_colour(picture: &Picture, cell: Frame) -> Option<[u8; 3]> {
    let at = |x: f64, y: f64| -> Option<[u8; 3]> {
        let (x, y) = (x.round() as usize, y.round() as usize);
        if x >= picture.width as usize || y >= picture.height as usize {
            return None;
        }
        let i = (y * picture.width as usize + x) * 3;
        Some([
            picture.pixels[i],
            picture.pixels[i + 1],
            picture.pixels[i + 2],
        ])
    };
    let first = at(cell.x + cell.width / 2.0, cell.y + cell.height / 2.0)?;
    for row in 0..9 {
        for column in 0..5 {
            // Clear of the edges, and of the mark LINE draws in the corner of the chosen.
            let x = cell.x + cell.width * (0.1 + 0.6 * column as f64 / 4.0);
            let y = cell.y + cell.height * (0.25 + 0.7 * row as f64 / 8.0);
            let here = at(x, y)?;
            if (0..3).any(|i| here[i].abs_diff(first[i]) > 3) {
                return None;
            }
        }
    }
    Some(first)
}

/// The blue LINE draws a chat on by default: bubbles and words are told on it.
const USUAL: [u8; 3] = [140, 171, 216];

/// Which of the colours of one colour on the screen to take: its number among them, where
/// it is, and what colour it is. Nothing if the screen does not show that many.
pub fn choose(plain: &[(Frame, [u8; 3])], colour: Colour) -> Option<(usize, Frame, [u8; 3])> {
    let at = match colour {
        Colour::Nth(nth) => nth.checked_sub(1)?,
        Colour::Auto => {
            let far = |c: &[u8; 3]| (0..3).map(|i| c[i].abs_diff(USUAL[i]) as u32).sum::<u32>();
            plain
                .iter()
                .enumerate()
                .min_by_key(|(_, (_, colour))| far(colour))?
                .0
        }
    };
    let (frame, colour) = plain.get(at)?;
    Some((at + 1, *frame, *colour))
}

/// What the way needs of a device.
pub trait Device {
    /// The layout of the screen as Android describes it.
    fn layout(&mut self) -> Result<String>;
    /// A picture of the screen.
    fn picture(&mut self) -> Result<Picture>;
    fn touch(&mut self, x: f64, y: f64) -> Result<()>;
    /// Move what is in this place up the screen by about this much.
    fn drag_up(&mut self, within: Frame, distance: f64) -> Result<()>;
    /// The key that goes back.
    fn back(&mut self) -> Result<()>;
    /// Whether the screen in front is a chat of LINE.
    fn shows_chat(&mut self) -> bool;
    /// Whether the screen in front is one of LINE's.
    fn shows_line(&mut self) -> bool;
    /// Give the screen time to change.
    fn wait(&mut self, time: Duration);
}

/// What was done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Set {
    /// Which of the colours of one colour the screen showed was taken, counted from 1.
    pub nth: usize,
    /// How many of them the screen showed.
    pub of: usize,
    /// The colour, as LINE showed it among the others.
    pub colour: [u8; 3],
}

/// Look at the screen until it shows the step, a few times; then where to touch for it.
fn await_step(device: &mut dyn Device, step: Step) -> Result<Frame, String> {
    let mut why = String::new();
    for _ in 0..8 {
        if !device.shows_line() {
            return Err("LINE is not in front any more".into());
        }
        let layout = device.layout().map_err(|error| error.to_string())?;
        match find(&marks_of(&layout), step) {
            Ok(frame) => return Ok(frame),
            Err(reason) => why = reason,
        }
        device.wait(Duration::from_millis(400));
    }
    Err(why)
}

/// Back to the chat: the key that goes back, while one of LINE's screens that is no chat is
/// in front, a few times at most.
fn to_chat(device: &mut dyn Device) -> bool {
    for _ in 0..6 {
        if device.shows_chat() {
            return true;
        }
        if !device.shows_line() || device.back().is_err() {
            return false;
        }
        device.wait(Duration::from_millis(600));
    }
    device.shows_chat()
}

/// Find a colour of one colour among what the tab of colours offers, moving the list on
/// while the screen shows too few: where it is, with its number and how many there were.
fn await_colour(device: &mut dyn Device, colour: Colour) -> Result<(Set, Frame), String> {
    let mut why = "the tab of colours is not shown as chosen".to_string();
    let mut before: Vec<[u8; 3]> = Vec::new();
    for _ in 0..10 {
        if !device.shows_line() {
            return Err("LINE is not in front any more".into());
        }
        let layout = device.layout().map_err(|error| error.to_string())?;
        let marks = marks_of(&layout);
        if !shows_colours(&marks) {
            device.wait(Duration::from_millis(400));
            continue;
        }
        let offered = cells(&marks);
        if offered.len() < 3 {
            why = "the tab of colours shows no row of colours".to_string();
            device.wait(Duration::from_millis(400));
            continue;
        }
        let picture = device.picture().map_err(|error| error.to_string())?;
        // The picture and the layout are of the same screen only if it stood still.
        let again = device.layout().map_err(|error| error.to_string())?;
        if cells(&marks_of(&again)) != offered {
            continue;
        }
        let plain: Vec<(Frame, [u8; 3])> = offered
            .iter()
            .filter_map(|cell| of_one_colour(&picture, *cell).map(|colour| (*cell, colour)))
            .collect();
        if let Some((nth, frame, colour)) = choose(&plain, colour) {
            let set = Set {
                nth,
                of: plain.len(),
                colour,
            };
            return Ok((set, frame));
        }
        why = format!(
            "of the colours LINE offers the screen showed {} of one colour at most",
            plain.len()
        );
        // The list did not move any more: its end.
        let now: Vec<[u8; 3]> = plain.iter().map(|(_, colour)| *colour).collect();
        let high = offered[0].height;
        let around = Frame {
            x: offered[0].x,
            y: offered[0].y,
            width: offered.last().map_or(0.0, |last| last.x + last.width) - offered[0].x,
            height: offered.last().map_or(0.0, |last| last.y + last.height) - offered[0].y,
        };
        if !before.is_empty() && before == now && !now.is_empty() {
            break;
        }
        before = now;
        device
            .drag_up(around, high)
            .map_err(|error| error.to_string())?;
        device.wait(Duration::from_millis(900));
    }
    Err(why)
}

/// Give the chat in front a background of one colour. On any doubt nothing is changed, the
/// chat is gone back to, and the error says at which step and why.
pub fn make_plain(device: &mut dyn Device, colour: Colour) -> Result<Set> {
    if !device.shows_chat() {
        bail!("No chat of LINE is in front on the device: its background was not touched");
    }
    // Until the last step is pressed LINE has taken nothing.
    let unsure = |device: &mut dyn Device, what: &str, why: String| -> anyhow::Error {
        let back = to_chat(device);
        anyhow::anyhow!(
            "The background of this chat was not changed: {what} was not found surely \
             ({why}). {}",
            if back {
                "The chat is in front again"
            } else {
                "The way back to the chat was not found either: look at the device"
            }
        )
    };
    let press = |device: &mut dyn Device, frame: Frame| -> Result<()> {
        device.touch(frame.x + frame.width / 2.0, frame.y + frame.height / 2.0)?;
        device.wait(Duration::from_millis(700));
        Ok(())
    };
    for step in [Step::Menu, Step::Settings, Step::Background, Step::Colours] {
        match await_step(device, step) {
            Ok(frame) => press(device, frame)?,
            Err(why) => return Err(unsure(device, step.name(), why)),
        }
    }
    let (set, frame) = match await_colour(device, colour) {
        Ok(found) => found,
        Err(why) => return Err(unsure(device, "a colour of one colour", why)),
    };
    press(device, frame)?;
    match await_step(device, Step::Apply) {
        Ok(frame) => press(device, frame)?,
        Err(why) => return Err(unsure(device, Step::Apply.name(), why)),
    }
    // LINE shows the colours again, with its mark on the one it has taken.
    let mut taken = false;
    for _ in 0..8 {
        let marks = marks_of(&device.layout()?);
        if marks
            .iter()
            .any(|mark| of_line(mark) && mark.id == "selected_check_mark" && mark.selected)
            && shows_colours(&marks)
        {
            taken = true;
            break;
        }
        device.wait(Duration::from_millis(400));
    }
    let back = to_chat(device);
    if !taken {
        bail!(
            "The colour was pressed and applied, and LINE did not show it as chosen \
             afterwards: whether the background of this chat changed is not known. {}",
            if back {
                "The chat is in front again"
            } else {
                "The way back to the chat was not found: look at the device"
            }
        );
    }
    if !back {
        bail!(
            "The colour was applied, and the way back to the chat was not found: look at \
             the device"
        );
    }
    Ok(set)
}

impl Device for crate::android::AndroidLine {
    fn layout(&mut self) -> Result<String> {
        self.dump()
    }

    fn picture(&mut self) -> Result<Picture> {
        crate::android::AndroidLine::picture(self)
    }

    fn touch(&mut self, x: f64, y: f64) -> Result<()> {
        self.tap(x, y)
    }

    fn drag_up(&mut self, within: Frame, distance: f64) -> Result<()> {
        crate::ui::Screen::scroll(self, within, -distance).map(drop)
    }

    fn back(&mut self) -> Result<()> {
        self.press_back()
    }

    fn shows_chat(&mut self) -> bool {
        crate::android::AndroidLine::shows_chat(self)
    }

    fn shows_line(&mut self) -> bool {
        self.shows_line_in_front()
    }

    fn wait(&mut self, time: Duration) {
        std::thread::sleep(time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The screens of the way as LINE for Android told them on an emulator (in English),
    // every word that is not LINE's own masked, the rows of the chat left out.
    const CHAT: &str = include_str!("../tests/android_plain/chat.xml");
    const MENU: &str = include_str!("../tests/android_plain/menu.xml");
    const SETTINGS_SCREEN: &str = include_str!("../tests/android_plain/settings.xml");
    const WALLPAPER: &str = include_str!("../tests/android_plain/wallpaper.xml");
    const COLOURS_TOP: &str = include_str!("../tests/android_plain/colours.xml");
    const COLOURS_LOWER: &str = include_str!("../tests/android_plain/colours_lower.xml");
    const PREVIEW: &str = include_str!("../tests/android_plain/preview.xml");
    const APPLIED: &str = include_str!("../tests/android_plain/applied.xml");

    const GREEN: [u8; 3] = [151, 197, 158];
    const TEAL: [u8; 3] = [107, 182, 152];
    const BLUE: [u8; 3] = [111, 143, 220];

    /// A picture of a screen of colours: every picture LINE offers runs from one colour
    /// into another, but the ones given here, by their place among the whole ones.
    fn painted(layout: &str, flat: &[(usize, [u8; 3])]) -> Picture {
        let (width, height) = (1080usize, 2400usize);
        let mut pixels = vec![255u8; width * height * 3];
        for (at, cell) in cells(&marks_of(layout)).iter().enumerate() {
            let of_one = flat.iter().find(|(nth, _)| *nth == at).map(|(_, c)| *c);
            for y in cell.y as usize..((cell.y + cell.height) as usize).min(height) {
                let colour = of_one.unwrap_or([200, (y % 256) as u8, 180]);
                for x in cell.x as usize..((cell.x + cell.width) as usize).min(width) {
                    let i = (y * width + x) * 3;
                    pixels[i..i + 3].copy_from_slice(&colour);
                }
            }
        }
        Picture {
            width: width as u32,
            height: height as u32,
            pixels,
        }
    }

    /// A device that shows the screens of the way, each going on to the next when touched
    /// where the way touches it.
    struct Shown {
        at: usize,
        touched: Vec<(f64, f64)>,
        dragged: usize,
        backs: usize,
        /// Whether the colours further down are of one colour.
        with_plain: bool,
    }

    const ORDER: [&str; 8] = [
        CHAT,
        MENU,
        SETTINGS_SCREEN,
        WALLPAPER,
        COLOURS_TOP,
        COLOURS_LOWER,
        PREVIEW,
        APPLIED,
    ];

    impl Shown {
        fn new(with_plain: bool) -> Self {
            Self {
                at: 0,
                touched: Vec::new(),
                dragged: 0,
                backs: 0,
                with_plain,
            }
        }
    }

    impl Device for Shown {
        fn layout(&mut self) -> Result<String> {
            Ok(ORDER[self.at].to_string())
        }

        fn picture(&mut self) -> Result<Picture> {
            let flat: &[(usize, [u8; 3])] = if self.at == 5 && self.with_plain {
                &[(3, GREEN), (4, TEAL), (5, BLUE)]
            } else {
                &[]
            };
            Ok(painted(ORDER[self.at], flat))
        }

        fn touch(&mut self, x: f64, y: f64) -> Result<()> {
            self.touched.push((x, y));
            let marks = marks_of(ORDER[self.at]);
            let inside = |frame: Frame| {
                x >= frame.x
                    && x <= frame.x + frame.width
                    && y >= frame.y
                    && y <= frame.y + frame.height
            };
            let goes = match self.at {
                0 => find(&marks, Step::Menu).is_ok_and(inside),
                1 => find(&marks, Step::Settings).is_ok_and(inside),
                2 => find(&marks, Step::Background).is_ok_and(inside),
                3 => find(&marks, Step::Colours).is_ok_and(inside),
                5 => cells(&marks).into_iter().any(inside),
                6 => find(&marks, Step::Apply).is_ok_and(inside),
                _ => false,
            };
            if goes {
                self.at += 1;
            }
            Ok(())
        }

        fn drag_up(&mut self, _: Frame, _: f64) -> Result<()> {
            self.dragged += 1;
            if self.at == 4 {
                self.at = 5;
            }
            Ok(())
        }

        fn back(&mut self) -> Result<()> {
            self.backs += 1;
            // As LINE went on the emulator: from the wallpaper to the menu, then the chat.
            self.at = match self.at {
                0 | 1 => 0,
                2 => 1,
                6 => 5,
                _ => 1,
            };
            Ok(())
        }

        fn shows_chat(&mut self) -> bool {
            self.at == 0
        }

        fn shows_line(&mut self) -> bool {
            true
        }

        fn wait(&mut self, _: Duration) {}
    }

    #[test]
    fn every_step_is_found_on_the_screen_lines_app_showed_for_it() {
        let menu = find(&marks_of(CHAT), Step::Menu).expect("the menu button");
        assert_eq!((menu.x, menu.y, menu.width), (956.0, 128.0, 100.0));
        assert!(find(&marks_of(MENU), Step::Settings).is_ok());
        assert!(find(&marks_of(SETTINGS_SCREEN), Step::Background).is_ok());
        assert!(find(&marks_of(WALLPAPER), Step::Colours).is_ok());
        assert!(find(&marks_of(PREVIEW), Step::Apply).is_ok());
        // And on no screen before its own.
        assert!(find(&marks_of(MENU), Step::Menu).is_err());
        assert!(find(&marks_of(CHAT), Step::Settings).is_err());
        assert!(find(&marks_of(MENU), Step::Background).is_err());
        assert!(find(&marks_of(SETTINGS_SCREEN), Step::Colours).is_err());
        assert!(find(&marks_of(COLOURS_LOWER), Step::Apply).is_err());
        // Which tab is the chosen one LINE tells.
        assert!(!shows_colours(&marks_of(WALLPAPER)));
        assert!(shows_colours(&marks_of(COLOURS_TOP)));
    }

    #[test]
    fn a_step_two_controls_could_be_is_not_taken() {
        let twice = MENU.replace("\"Notes\"", "\"Settings\"");
        assert!(find(&marks_of(&twice), Step::Settings).is_err());
        // Of another app: not LINE's control.
        let other = MENU.replace("jp.naver.line.android", "com.other");
        assert!(find(&marks_of(&other), Step::Settings).is_err());
    }

    #[test]
    fn only_what_is_of_one_colour_all_over_is_a_colour_to_take() {
        let marks = marks_of(COLOURS_LOWER);
        let whole = cells(&marks);
        // Three rows of three are whole; the rows the edges cut are left out.
        assert_eq!(whole.len(), 9);
        let picture = painted(COLOURS_LOWER, &[(3, GREEN), (4, TEAL), (5, BLUE)]);
        let plain: Vec<(Frame, [u8; 3])> = whole
            .iter()
            .filter_map(|cell| of_one_colour(&picture, *cell).map(|colour| (*cell, colour)))
            .collect();
        assert_eq!(plain.len(), 3);
        // By itself: the one nearest to the blue of a chat. By number: among these three.
        assert_eq!(
            choose(&plain, Colour::Auto).map(|c| (c.0, c.2)),
            Some((3, BLUE))
        );
        assert_eq!(
            choose(&plain, Colour::Nth(1)).map(|c| (c.0, c.2)),
            Some((1, GREEN))
        );
        assert_eq!(choose(&plain, Colour::Nth(4)), None);
        assert_eq!("auto".parse::<Colour>().unwrap(), Colour::Auto);
        assert_eq!("6".parse::<Colour>().unwrap(), Colour::Nth(6));
        assert!("0".parse::<Colour>().is_err());
    }

    #[test]
    fn the_way_is_gone_step_by_step_and_ends_in_the_chat() {
        let mut device = Shown::new(true);
        let set = make_plain(&mut device, Colour::Auto).expect("set");
        assert_eq!(
            set,
            Set {
                nth: 3,
                of: 3,
                colour: BLUE
            }
        );
        // Menu, settings, wallpaper, the tab of colours, the blue, apply; the list of
        // colours was moved on once, since its first screen has nothing of one colour.
        assert_eq!(device.touched.len(), 6);
        assert_eq!(device.dragged, 1);
        assert_eq!(device.touched[0], (1006.0, 199.0));
        assert_eq!(device.at, 0);
    }

    #[test]
    fn where_a_step_is_not_found_nothing_more_is_touched_and_the_chat_is_gone_back_to() {
        // Nothing LINE offers is of one colour.
        let mut device = Shown::new(false);
        let error = make_plain(&mut device, Colour::Auto).expect_err("not found");
        assert!(error.to_string().contains("was not changed"), "{error}");
        assert!(
            error.to_string().contains("The chat is in front again"),
            "{error}"
        );
        // Menu, settings, wallpaper, the tab: then no colour was pressed.
        assert_eq!(device.touched.len(), 4);
        assert_eq!(device.at, 0);
        // And with no chat in front nothing is touched at all.
        let mut elsewhere = Shown::new(true);
        elsewhere.at = 2;
        assert!(make_plain(&mut elsewhere, Colour::Auto).is_err());
        assert!(elsewhere.touched.is_empty());
        assert_eq!(elsewhere.backs, 0);
    }
}

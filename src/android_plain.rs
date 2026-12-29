//! Giving the chat LINE shows on an Android device a background of one colour, through
//! LINE's own screens: the menu button of the chat, its settings, the background, the
//! colours, one of them, apply. Asked for only (`--plain-background`, `aletsch background`).
//!
//! Every step is found in what the app tells of its screen (ids and the words of its
//! controls), and each screen is looked at again before it is touched. Where a step is not
//! found surely, nothing more is touched, the way back to the chat is taken, and the reason
//! is said. Nothing else is pressed, and the old background is not put back.
//!
//! Only the chat's own screen was seen as LINE tells it (the menu button). The screens
//! after it are known by the words the user of the device named; see [`SETTINGS`],
//! [`BACKGROUND`], [`COLOURS`] and [`APPLY`].

use crate::ui::Frame;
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
    /// The first one offered.
    Auto,
    /// Counted from 1, row by row from the left.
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
                    "`{told}` is no colour: `auto` (the first colour LINE offers) or its \
                     number, counted from 1, row by row from the left"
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

/// A step of the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Menu,
    Settings,
    Background,
    Colours,
    Swatch(Colour),
    Apply,
}

impl Step {
    fn name(self) -> &'static str {
        match self {
            Step::Menu => "the menu button of the chat",
            Step::Settings => "the settings of the chat",
            Step::Background => "the background of the chat",
            Step::Colours => "the colours",
            Step::Swatch(_) => "the colour",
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

/// The colours a screen offers: the controls without words that are square, of one size,
/// and at least four, row by row from the left.
pub fn swatches(marks: &[Mark]) -> Result<Vec<Frame>, String> {
    let widest = marks
        .iter()
        .map(|mark| mark.frame.x + mark.frame.width)
        .fold(0.0, f64::max);
    let square = |mark: &&Mark| {
        let frame = mark.frame;
        of_line(mark)
            && mark.clickable
            && mark.text.is_empty()
            && (frame.width - frame.height).abs() <= frame.width * 0.1
            && frame.width >= widest * 0.04
            && frame.width <= widest * 0.3
    };
    let mut groups: Vec<Vec<Frame>> = Vec::new();
    for mark in marks.iter().filter(square) {
        match groups.iter_mut().find(|group| {
            (group[0].width - mark.frame.width).abs() <= 2.0
                && (group[0].height - mark.frame.height).abs() <= 2.0
        }) {
            Some(group) => group.push(mark.frame),
            None => groups.push(vec![mark.frame]),
        }
    }
    groups.retain(|group| group.len() >= 4);
    match groups.len() {
        0 => Err("no row of colours is on the screen (four squares of one size or more)".into()),
        1 => {
            let mut colours = groups.remove(0);
            colours.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
            Ok(colours)
        }
        more => Err(format!(
            "{more} sets of squares are on the screen, and which of them is the colours \
             cannot be told"
        )),
    }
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
        Step::Swatch(colour) => {
            let colours = swatches(marks)?;
            let nth = match colour {
                Colour::Auto => 1,
                Colour::Nth(nth) => nth,
            };
            colours.get(nth - 1).copied().ok_or_else(|| {
                format!(
                    "LINE offers {} colours, and number {nth} was asked for",
                    colours.len()
                )
            })
        }
        Step::Apply => named(marks, APPLY, step.name()),
    }
}

/// What the way needs of a device.
pub trait Device {
    /// The layout of the screen as Android describes it.
    fn layout(&mut self) -> Result<String>;
    fn touch(&mut self, x: f64, y: f64) -> Result<()>;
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
    /// Which of the colours offered was taken, counted from 1.
    pub nth: usize,
    /// How many colours LINE offered.
    pub of: usize,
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

/// Give the chat in front a background of one colour. On any doubt nothing is changed, the
/// chat is gone back to, and the error says at which step and why.
pub fn make_plain(device: &mut dyn Device, colour: Colour) -> Result<Set> {
    if !device.shows_chat() {
        bail!("No chat of LINE is in front on the device: its background was not touched");
    }
    let steps = [
        Step::Menu,
        Step::Settings,
        Step::Background,
        Step::Colours,
        Step::Swatch(colour),
        Step::Apply,
    ];
    let mut set = Set { nth: 0, of: 0 };
    for step in steps {
        let frame = match await_step(device, step) {
            Ok(frame) => frame,
            Err(why) => {
                // Until the last step is pressed LINE has taken nothing.
                let back = to_chat(device);
                bail!(
                    "The background of this chat was not changed: {} was not found surely \
                     ({why}). {}",
                    step.name(),
                    if back {
                        "The chat is in front again"
                    } else {
                        "The way back to the chat was not found either: look at the device"
                    }
                );
            }
        };
        if let Step::Swatch(_) = step {
            // Which one it is, for the report: read from the same screen once more.
            let layout = device.layout()?;
            if let Ok(colours) = swatches(&marks_of(&layout)) {
                set.of = colours.len();
                set.nth = colours
                    .iter()
                    .position(|one| *one == frame)
                    .map_or(0, |at| at + 1);
            }
        }
        device.touch(frame.x + frame.width / 2.0, frame.y + frame.height / 2.0)?;
        device.wait(Duration::from_millis(700));
    }
    if !to_chat(device) {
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

    fn touch(&mut self, x: f64, y: f64) -> Result<()> {
        self.tap(x, y)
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

    /// The header of a chat as LINE for Android tells it (ids and labels as seen on a
    /// phone; the title and the messages masked), and after it screens made up from the
    /// words the way is known by: no layout of those was ever saved from a device.
    const CHAT: &str = r#"<hierarchy rotation="0">
<node class="android.widget.FrameLayout" package="jp.naver.line.android" bounds="[0,0][1008,2244]">
 <node class="android.widget.LinearLayout" resource-id="jp.naver.line.android:id/header_up_button_bg" package="jp.naver.line.android" content-desc="返回" clickable="true" bounds="[0,149][110,271]" />
 <node class="android.widget.TextView" resource-id="jp.naver.line.android:id/header_title" package="jp.naver.line.android" text="字字字字" clickable="true" bounds="[110,149][560,271]" />
 <node class="android.widget.FrameLayout" resource-id="jp.naver.line.android:id/header_button_layout" package="jp.naver.line.android" content-desc="搜尋 按鍵" clickable="true" bounds="[640,149][760,271]" />
 <node class="android.widget.FrameLayout" resource-id="jp.naver.line.android:id/header_button_layout" package="jp.naver.line.android" content-desc="通話 按鍵" clickable="true" bounds="[760,149][880,271]" />
 <node class="android.widget.FrameLayout" resource-id="jp.naver.line.android:id/header_button_layout" package="jp.naver.line.android" content-desc="Menu 按鍵" clickable="true" bounds="[880,149][1000,271]" />
 <node class="androidx.recyclerview.widget.RecyclerView" resource-id="jp.naver.line.android:id/chathistory_message_list" package="jp.naver.line.android" bounds="[0,271][1008,2075]">
  <node class="android.widget.TextView" resource-id="jp.naver.line.android:id/chat_ui_message_text" package="jp.naver.line.android" text="設定" clickable="true" bounds="[97,400][300,488]" />
  <node class="android.widget.TextView" resource-id="jp.naver.line.android:id/chat_ui_message_text" package="jp.naver.line.android" text="背景" clickable="true" bounds="[97,500][300,588]" />
 </node>
</node>
</hierarchy>"#;

    fn screen(inner: &str) -> String {
        format!(
            "<hierarchy rotation=\"0\"><node class=\"android.widget.FrameLayout\" \
             package=\"jp.naver.line.android\" bounds=\"[0,0][1008,2244]\">{inner}</node>\
             </hierarchy>"
        )
    }

    fn button(words: &str, y: usize) -> String {
        format!(
            "<node class=\"android.widget.TextView\" package=\"jp.naver.line.android\" \
             text=\"{words}\" clickable=\"true\" bounds=\"[40,{y}][900,{}]\" />",
            y + 120
        )
    }

    fn colours(count: usize) -> String {
        (0..count)
            .map(|at| {
                let (x, y) = (60 + (at % 4) * 230, 600 + (at / 4) * 230);
                format!(
                    "<node class=\"android.view.View\" package=\"jp.naver.line.android\" \
                     text=\"\" clickable=\"true\" bounds=\"[{x},{y}][{},{}]\" />",
                    x + 200,
                    y + 200
                )
            })
            .collect()
    }

    /// A device that shows one screen after the other as it is touched in the right place.
    struct Shown {
        screens: Vec<String>,
        at: usize,
        touched: Vec<(f64, f64)>,
        backs: usize,
        /// Where each screen goes on when touched: anywhere else changes nothing.
        targets: Vec<Step>,
    }

    impl Shown {
        fn new(screens: Vec<String>, targets: Vec<Step>) -> Self {
            Self {
                screens,
                at: 0,
                touched: Vec::new(),
                backs: 0,
                targets,
            }
        }
    }

    impl Device for Shown {
        fn layout(&mut self) -> Result<String> {
            Ok(self.screens[self.at].clone())
        }

        fn touch(&mut self, x: f64, y: f64) -> Result<()> {
            self.touched.push((x, y));
            let marks = marks_of(&self.screens[self.at]);
            let hit = self
                .targets
                .get(self.at)
                .and_then(|step| find(&marks, *step).ok());
            if let Some(frame) = hit
                && x >= frame.x
                && x <= frame.x + frame.width
                && y >= frame.y
                && y <= frame.y + frame.height
                && self.at + 1 < self.screens.len()
            {
                self.at += 1;
            }
            Ok(())
        }

        fn back(&mut self) -> Result<()> {
            self.backs += 1;
            self.at = self.at.saturating_sub(1);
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

    fn way(colour_screen: String) -> Shown {
        Shown::new(
            vec![
                CHAT.to_string(),
                screen(&(button("通知", 300) + &button("其他設定", 440))),
                screen(&(button("背景", 300) + &button("匯出聊天記錄", 440))),
                screen(&(button("顏色", 300) + &button("插圖", 440))),
                colour_screen.clone(),
                screen(&(colours(8) + &button("套用", 1900))),
                // Applied: LINE shows the chat's settings again.
                screen(&button("背景", 300)),
            ],
            vec![
                Step::Menu,
                Step::Settings,
                Step::Background,
                Step::Colours,
                Step::Swatch(Colour::Nth(6)),
                Step::Apply,
            ],
        )
    }

    #[test]
    fn the_menu_button_is_found_in_the_header_of_a_chat_and_nowhere_else() {
        let marks = marks_of(CHAT);
        let menu = find(&marks, Step::Menu).expect("the menu button");
        assert_eq!((menu.x, menu.y, menu.width), (880.0, 149.0, 120.0));
        // What a message says is no control, whatever it says.
        assert!(find(&marks, Step::Settings).is_err());
        assert!(find(&marks, Step::Background).is_err());
        // A screen without the list of a chat has no menu button to press.
        assert!(find(&marks_of(&screen(&button("背景", 300))), Step::Menu).is_err());
    }

    #[test]
    fn a_step_two_controls_could_be_is_not_taken() {
        let twice = marks_of(&screen(&(button("背景", 300) + &button("背景", 440))));
        assert!(find(&twice, Step::Background).is_err());
        // Of another app, or without a place on the screen: not LINE's control.
        let other = screen(&button("背景", 300)).replace("jp.naver.line.android", "com.other");
        assert!(find(&marks_of(&other), Step::Background).is_err());
    }

    #[test]
    fn the_colours_are_the_squares_of_one_size_counted_row_by_row() {
        let marks = marks_of(&screen(&(colours(8) + &button("套用", 1900))));
        let all = swatches(&marks).expect("eight colours");
        assert_eq!(all.len(), 8);
        assert_eq!((all[0].x, all[0].y), (60.0, 600.0));
        assert_eq!((all[5].x, all[5].y), (290.0, 830.0));
        assert!(find(&marks, Step::Swatch(Colour::Nth(9))).is_err());
        // Three squares are not a row of colours.
        assert!(swatches(&marks_of(&screen(&colours(3)))).is_err());
        assert_eq!("auto".parse::<Colour>().unwrap(), Colour::Auto);
        assert_eq!("6".parse::<Colour>().unwrap(), Colour::Nth(6));
        assert!("0".parse::<Colour>().is_err());
    }

    #[test]
    fn the_way_is_gone_step_by_step_and_ends_in_the_chat() {
        let mut device = way(screen(&colours(8)));
        let set = make_plain(&mut device, Colour::Nth(6)).expect("set");
        assert_eq!(set, Set { nth: 6, of: 8 });
        // Six touches, each on what the step was: menu, settings, background, colours,
        // the sixth colour, apply.
        assert_eq!(device.touched.len(), 6);
        assert_eq!(device.touched[0], (940.0, 210.0));
        assert_eq!(device.touched[4], (390.0, 930.0));
        assert_eq!(device.at, 0);
    }

    #[test]
    fn where_a_step_is_not_found_nothing_more_is_touched_and_the_chat_is_gone_back_to() {
        // The screen of colours shows no colours.
        let mut device = way(screen(&button("插圖", 440)));
        let error = make_plain(&mut device, Colour::Auto).expect_err("not found");
        assert!(error.to_string().contains("was not changed"), "{error}");
        assert!(
            error.to_string().contains("The chat is in front again"),
            "{error}"
        );
        // Menu, settings, background, colours: then nothing more.
        assert_eq!(device.touched.len(), 4);
        assert_eq!(device.backs, 4);
        assert_eq!(device.at, 0);
        // And with no chat in front nothing is touched at all.
        let mut elsewhere = way(screen(&colours(8)));
        elsewhere.at = 2;
        assert!(make_plain(&mut elsewhere, Colour::Auto).is_err());
        assert!(elsewhere.touched.is_empty());
        assert_eq!(elsewhere.backs, 0);
    }
}

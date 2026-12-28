//! A chat of LINE for Android read from pictures of the screen alone.
//!
//! Nothing the app tells about its screen is asked for here. A picture is taken apart by what
//! a chat looks like: a message stands on a bubble of one colour, the bubbles of the others
//! begin at one distance from the left edge and the user's own end at one distance from the
//! right, a time stands beside the foot of each bubble and a name over the first of a sender.
//! The lines of a bubble are cut where its rows are blank, and each line is read by a model
//! that reads one line at a time.
//!
//! What is found is handed on as the same tree of elements the app would tell
//! ([`crate::line::phone`] takes it apart), so that going through a chat and joining what
//! was seen is the same code for both ways of reading.

use crate::android::AndroidLine;
use crate::line::parse;
use crate::ocr::Recognizer;
use crate::ui::{Frame, Node, Role, Screen};
use crate::vlm::Picture;
use anyhow::{Result, bail};
use chrono::NaiveDate;
use std::time::{Duration, Instant};

/// A part of a picture: from (`x0`, `y0`) up to, not including, (`x1`, `y1`).
#[derive(Debug, Clone, serde::Serialize, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

impl Rect {
    pub fn width(&self) -> usize {
        self.x1.saturating_sub(self.x0)
    }

    pub fn height(&self) -> usize {
        self.y1.saturating_sub(self.y0)
    }

    fn overlaps(&self, other: &Rect) -> bool {
        self.x0.max(other.x0) < self.x1.min(other.x1)
            && self.y0.max(other.y0) < self.y1.min(other.y1)
    }

    fn frame(&self) -> Frame {
        Frame {
            x: self.x0 as f64,
            y: self.y0 as f64,
            width: self.width() as f64,
            height: self.height() as f64,
        }
    }
}

type Colour = [u8; 3];

fn near(a: Colour, b: Colour, by: u8) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= by)
}

fn key(c: Colour) -> usize {
    ((c[0] as usize >> 2) << 12) | ((c[1] as usize >> 2) << 6) | (c[2] as usize >> 2)
}

fn colour(key: usize) -> Colour {
    let part = |n: usize| (n & 63) as u8 * 4 + 2;
    [part(key >> 12), part(key >> 6), part(key)]
}

fn pixel(picture: &Picture, x: usize, y: usize) -> Colour {
    let at = (y * picture.width as usize + x) * 3;
    [
        picture.pixels[at],
        picture.pixels[at + 1],
        picture.pixels[at + 2],
    ]
}

/// The commonest colour of a part of a picture, to within four.
fn commonest(picture: &Picture, part: Rect) -> Colour {
    let mut counts = vec![0u32; 1 << 18];
    for y in part.y0..part.y1 {
        for x in part.x0..part.x1 {
            counts[key(pixel(picture, x, y))] += 1;
        }
    }
    let best = (0..counts.len()).max_by_key(|k| counts[*k]).unwrap_or(0);
    colour(best)
}

/// The stretches of true in a row of flags, as (start, end); stretches no further apart than
/// `gap` are one.
fn runs(flags: impl Iterator<Item = bool>, gap: usize) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut start = None;
    let mut length = 0;
    for (at, flag) in flags.enumerate() {
        length = at + 1;
        match (flag, start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                push_run(&mut out, (from, at), gap);
                start = None;
            }
            _ => {}
        }
    }
    if let Some(from) = start {
        push_run(&mut out, (from, length), gap);
    }
    out
}

fn push_run(out: &mut Vec<(usize, usize)>, run: (usize, usize), gap: usize) {
    match out.last_mut() {
        Some(last) if run.0 - last.1 <= gap => last.1 = run.1,
        _ => out.push(run),
    }
}

/// Which pixels of a picture are marked.
struct Mask {
    width: usize,
    height: usize,
    bits: Vec<bool>,
}

impl Mask {
    fn of(picture: &Picture, marked: impl Fn(Colour) -> bool) -> Self {
        let (width, height) = (picture.width as usize, picture.height as usize);
        let bits = picture
            .pixels
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| marked(*p))
            .collect();
        Self {
            width,
            height,
            bits,
        }
    }

    fn inside(&self, part: Rect) -> Rect {
        Rect {
            x0: part.x0.min(self.width),
            y0: part.y0.min(self.height),
            x1: part.x1.min(self.width),
            y1: part.y1.min(self.height),
        }
    }

    fn row(&self, y: usize, x0: usize, x1: usize) -> &[bool] {
        &self.bits[y * self.width + x0..y * self.width + x1]
    }

    fn row_any(&self, y: usize, x0: usize, x1: usize) -> bool {
        self.row(y, x0, x1).iter().any(|b| *b)
    }

    fn column_any(&self, x: usize, y0: usize, y1: usize) -> bool {
        (y0..y1).any(|y| self.bits[y * self.width + x])
    }

    fn clear(&mut self, part: Rect) {
        let part = self.inside(part);
        for y in part.y0..part.y1 {
            let from = y * self.width;
            self.bits[from + part.x0..from + part.x1].fill(false);
        }
    }

    /// How much of a part is marked.
    fn share(&self, part: Rect) -> f64 {
        let part = self.inside(part);
        let all = part.width() * part.height();
        if all == 0 {
            return 0.0;
        }
        let marked: usize = (part.y0..part.y1)
            .map(|y| self.row(y, part.x0, part.x1).iter().filter(|b| **b).count())
            .sum();
        marked as f64 / all as f64
    }

    /// The box of what is marked in a part.
    fn marked_box(&self, part: Rect) -> Option<Rect> {
        let part = self.inside(part);
        if part.width() == 0 {
            return None;
        }
        let y0 = (part.y0..part.y1).find(|y| self.row_any(*y, part.x0, part.x1))?;
        let y1 = (part.y0..part.y1).rfind(|y| self.row_any(*y, part.x0, part.x1))? + 1;
        let x0 = (part.x0..part.x1).find(|x| self.column_any(*x, y0, y1))?;
        let x1 = (part.x0..part.x1).rfind(|x| self.column_any(*x, y0, y1))? + 1;
        Some(Rect { x0, y0, x1, y1 })
    }
}

/// The fields of one colour between two rows of a picture: every stretch of pixels of that
/// colour that hang together, with its box and how many pixels it has.
fn fields(picture: &Picture, top: usize, bottom: usize, of: Colour) -> Vec<(Rect, usize)> {
    let width = picture.width as usize;
    // Each stretch in a row is a field of its own until it touches one of the row above.
    let mut parent: Vec<usize> = Vec::new();
    let mut boxes: Vec<(Rect, usize)> = Vec::new();
    fn root(parent: &mut [usize], mut at: usize) -> usize {
        while parent[at] != at {
            parent[at] = parent[parent[at]];
            at = parent[at];
        }
        at
    }
    let mut above: Vec<(usize, usize, usize)> = Vec::new();
    for y in top..bottom {
        let found = runs((0..width).map(|x| near(pixel(picture, x, y), of, 6)), 0);
        let mut now = Vec::with_capacity(found.len());
        let mut first = 0;
        for (x0, x1) in found {
            let label = parent.len();
            parent.push(label);
            boxes.push((
                Rect {
                    x0,
                    y0: y,
                    x1,
                    y1: y + 1,
                },
                x1 - x0,
            ));
            while first < above.len() && above[first].1 < x0 {
                first += 1;
            }
            let mut at = first;
            while at < above.len() && above[at].0 <= x1 {
                let (a, b) = (root(&mut parent, above[at].2), root(&mut parent, label));
                if a != b {
                    parent[b] = a;
                }
                at += 1;
            }
            now.push((x0, x1, label));
        }
        above = now;
    }
    let mut whole: std::collections::HashMap<usize, (Rect, usize)> =
        std::collections::HashMap::new();
    for (label, (part, size)) in boxes.into_iter().enumerate() {
        let of = root(&mut parent, label);
        whole
            .entry(of)
            .and_modify(|(all, sum)| {
                all.x0 = all.x0.min(part.x0);
                all.y0 = all.y0.min(part.y0);
                all.x1 = all.x1.max(part.x1);
                all.y1 = all.y1.max(part.y1);
                *sum += size;
            })
            .or_insert((part, size));
    }
    let mut all: Vec<_> = whole.into_values().collect();
    all.sort_by_key(|(part, _)| (part.y0, part.x0));
    all
}

/// What the device says of its screen that a picture does not show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    /// Dots to the inch. The lengths of LINE's screen are known at 420 and grow with it.
    pub density: f64,
    /// How high the bar at the top of the screen is, in pixels.
    pub status_bar: usize,
}

impl Default for Metrics {
    fn default() -> Self {
        Self {
            density: 420.0,
            status_bar: 63,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, Copy, PartialEq, Eq)]
pub enum Side {
    /// A message of somebody else.
    Left,
    /// One of the user's own.
    Right,
}

/// One thing a message is drawn as: a bubble with text, or a picture, a sticker, a card.
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct Part {
    pub frame: Rect,
    /// On a bubble of one colour, which holds text.
    pub text: bool,
    pub fill: Colour,
    /// Where the text of the message begins: under the line below what it answers.
    pub text_from: usize,
    /// Hangs under the message (who reacted to it), and is no part of what it says.
    pub under: bool,
    /// How much of the box is drawn on: a photo fills it, a sticker does not.
    pub solid: f64,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct Message {
    pub side: Side,
    pub frame: Rect,
    pub parts: Vec<Part>,
    pub time: Option<Rect>,
    /// What stands over the time of a message of one's own: how many have read it.
    pub read: Option<Rect>,
    /// Whether the picture of the sender stands beside it.
    pub avatar: bool,
    pub sender: Option<Rect>,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub enum Found {
    /// What stands in the middle between messages: a day, or a notice.
    Label {
        frame: Rect,
        fill: Colour,
    },
    Message(Message),
}

impl Found {
    pub fn frame(&self) -> Rect {
        match self {
            Found::Label { frame, .. } => *frame,
            Found::Message(message) => message.frame,
        }
    }
}

/// A chat screen taken apart.
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct Layout {
    /// The colour behind the messages.
    pub wall: Colour,
    /// How much of the left edge of the list is of that colour: a wallpaper that is a
    /// picture is not, and nothing is found on it by colour.
    pub plain: f64,
    /// How much of the list is drawn on and belongs to nothing that was found.
    pub stray: f64,
    /// What is drawn on no bubble and no label, square by square: a number for what each
    /// square shows, 0 where nothing is.
    #[serde(skip)]
    pub strays: Vec<u64>,
    /// The rows of the list of messages: under the header, over the field a message is
    /// written in.
    pub top: usize,
    pub bottom: usize,
    /// The first row of the list nothing lies over (an announcement pinned to its top does).
    pub free_from: usize,
    /// The button that goes to the newest message, when it is shown.
    pub to_newest: Option<Rect>,
    pub found: Vec<Found>,
}

impl Layout {
    pub fn of(picture: &Picture, metrics: Metrics) -> Self {
        let (width, height) = (picture.width as usize, picture.height as usize);
        let u = metrics.density / 420.0;
        let px = |length: f64| (length * u).round() as usize;
        let strip = px(10.0).max(4).min(width);
        let top = (metrics.status_bar + px(142.0)).min(height);

        let wall = commonest(
            picture,
            Rect {
                x0: 0,
                y0: top,
                x1: strip,
                y1: (height * 6 / 10).max(top),
            },
        );
        // The field a message is written in lies under the list, right across, in one colour.
        let foot = Rect {
            x0: 0,
            y0: height.saturating_sub(px(40.0)),
            x1: width,
            y1: height.saturating_sub(px(20.0)),
        };
        let bar = commonest(picture, foot);
        let mut bottom = height.saturating_sub(px(197.0)).max(top);
        if !near(bar, wall, 12) {
            for y in height / 2..height.saturating_sub(px(60.0)) {
                let same = (0..width)
                    .filter(|x| near(pixel(picture, *x, y), bar, 6))
                    .count();
                if same * 100 >= width * 99 {
                    bottom = y.max(top);
                    break;
                }
            }
        }

        let drawn = Mask::of(picture, |c| !near(c, wall, 12));
        // What lies over the top of the list (an announcement, an advertisement) reaches
        // across it, all but a narrow margin; the list itself draws nothing left of the
        // faces of the senders.
        let covered = |y: usize| {
            let beside = Rect {
                x0: px(12.0),
                y0: y,
                x1: px(20.0).max(px(12.0) + 1),
                y1: y + 1,
            };
            drawn.share(beside) > 0.5
        };
        let mut free_from = top;
        if let Some(begins) = (top..(top + px(40.0)).min(bottom)).find(|y| covered(*y)) {
            free_from = begins;
            while free_from < bottom && covered(free_from) {
                free_from += 1;
            }
        }
        let edge = Rect {
            x0: 0,
            y0: free_from,
            x1: strip,
            y1: bottom,
        };
        let plain = if bottom - free_from < px(200.0) {
            0.0
        } else {
            1.0 - drawn.share(edge)
        };

        // Fields of one colour: bubbles, and the labels between messages.
        let mut counts = vec![0u32; 1 << 18];
        for y in top..bottom {
            for x in 0..width {
                counts[key(pixel(picture, x, y))] += 1;
            }
        }
        let area = (bottom - top) * width;
        let mut common: Vec<usize> = (0..counts.len())
            .filter(|k| counts[*k] as usize * 10_000 >= area * 6 && counts[*k] > 0)
            .collect();
        common.sort_by_key(|k| std::cmp::Reverse(counts[*k]));
        common.truncate(32);
        let mut done: Vec<Colour> = Vec::new();
        let mut all: Vec<(Rect, Colour)> = Vec::new();
        for k in common {
            let fill = colour(k);
            if near(fill, wall, 12) || done.iter().any(|d| near(fill, *d, 8)) {
                continue;
            }
            done.push(fill);
            for (frame, size) in fields(picture, top, bottom, fill) {
                let (w, h) = (frame.width(), frame.height());
                if w < px(60.0) || h < px(30.0) || size * 2 < w * h {
                    continue;
                }
                if w * 10 > width * 9 {
                    continue;
                }
                all.push((frame, fill));
            }
        }
        all.retain(|(frame, _)| frame.y0 >= free_from);
        // The round button that goes to the newest message lies over the list, at its foot.
        let button = |frame: &Rect| {
            frame.width().abs_diff(px(95.0)) <= px(6.0)
                && frame.height().abs_diff(px(95.0)) <= px(6.0)
                && frame.x1.abs_diff(width.saturating_sub(px(21.0))) <= px(4.0)
                && frame.y1 + px(60.0) >= bottom
        };
        let to_newest = all.iter().map(|(frame, _)| *frame).find(button);
        all.retain(|(frame, _)| !button(frame));
        all.sort_by_key(|(f, _)| std::cmp::Reverse(f.width() * f.height()));
        let mut kept: Vec<(Rect, Colour)> = Vec::new();
        for (frame, fill) in all {
            if !kept.iter().any(|(other, _)| other.overlaps(&frame)) {
                kept.push((frame, fill));
            }
        }
        kept.sort_by_key(|(f, _)| (f.y0, f.x0));
        // A line across a bubble (under the message it answers) cuts its field in two.
        let mut whole: Vec<(Rect, Colour, usize)> = Vec::new();
        for (frame, fill) in kept {
            let upper = whole.iter_mut().find(|(other, colour, _)| {
                *colour == fill
                    && other.x0.abs_diff(frame.x0) <= 2
                    && other.x1.abs_diff(frame.x1) <= 2
                    && frame.y0 >= other.y1
                    && frame.y0 - other.y1 <= px(3.0)
            });
            match upper {
                Some((other, _, text_from)) => {
                    other.y1 = frame.y1;
                    *text_from = frame.y0;
                }
                None => whole.push((frame, fill, frame.y0)),
            }
        }

        let left_edge = px(114.0);
        let right_edge = width.saturating_sub(px(21.0));
        let side_of = |frame: &Rect| {
            if frame.x0.abs_diff(left_edge) <= px(4.0) {
                Some(Side::Left)
            } else if frame.x1.abs_diff(right_edge) <= px(4.0) {
                Some(Side::Right)
            } else {
                None
            }
        };
        let mut found = Vec::new();
        let mut parts: Vec<(Side, Part)> = Vec::new();
        // What is drawn where messages are and is on no bubble: pictures, stickers, cards.
        let mut rest = Mask {
            width: drawn.width,
            height: drawn.height,
            bits: drawn.bits.clone(),
        };
        let beside = px(108.0).min(width);
        rest.clear(Rect {
            x0: 0,
            y0: 0,
            x1: beside,
            y1: height,
        });
        let around = |frame: &Rect| Rect {
            x0: frame.x0.saturating_sub(2),
            y0: frame.y0.saturating_sub(2),
            x1: frame.x1 + 2,
            y1: frame.y1 + 2,
        };
        for (frame, fill, text_from) in whole {
            let middle = (frame.x0 + frame.x1) / 2;
            match side_of(&frame) {
                Some(side) if frame.width() >= px(100.0) => {
                    rest.clear(around(&frame));
                    parts.push((
                        side,
                        Part {
                            frame,
                            text: true,
                            fill,
                            text_from,
                            under: false,
                            solid: 1.0,
                        },
                    ));
                }
                _ if middle.abs_diff(width / 2) * 25 < width && frame.x0 * 100 > width * 12 => {
                    rest.clear(around(&frame));
                    found.push(Found::Label { frame, fill });
                }
                _ => {}
            }
        }
        let from = free_from.max(top);
        let rows = runs(
            (from..bottom).map(|y| rest.row_any(y, beside, width)),
            px(12.0),
        );
        for (y0, y1) in rows {
            let (y0, y1) = (y0 + from, y1 + from);
            if y1 - y0 < px(80.0) {
                continue;
            }
            let across = runs((beside..width).map(|x| rest.column_any(x, y0, y1)), px(8.0));
            let Some((first, last)) = across.first().zip(across.last()) else {
                continue;
            };
            let (side, (x0, x1)) = if (first.0 + beside).abs_diff(left_edge) <= px(4.0) {
                (Side::Left, (first.0 + beside, first.1 + beside))
            } else if (last.1 + beside).abs_diff(right_edge) <= px(4.0) {
                (Side::Right, (last.0 + beside, last.1 + beside))
            } else {
                continue;
            };
            let mut down = runs((y0..y1).map(|y| rest.row_any(y, x0, x1)), px(6.0));
            // A name over it is not part of it.
            if side == Side::Left
                && down.len() >= 2
                && down[0].1 - down[0].0 <= px(46.0)
                && down[1].0 - down[0].1 >= px(8.0)
            {
                down.remove(0);
            }
            let Some((start, end)) = down.first().zip(down.last()) else {
                continue;
            };
            let frame = Rect {
                x0,
                y0: y0 + start.0,
                x1,
                y1: y0 + end.1,
            };
            if frame.height() < px(80.0) || frame.width() < px(100.0) {
                continue;
            }
            parts.push((
                side,
                Part {
                    frame,
                    text: false,
                    fill: wall,
                    text_from: frame.y0,
                    under: false,
                    solid: drawn.share(frame),
                },
            ));
        }

        // The parts of one message stand right under each other.
        parts.sort_by_key(|(_, part)| part.frame.y0);
        let mut groups: Vec<(Side, Vec<Part>)> = Vec::new();
        for (side, part) in parts {
            match groups.last_mut() {
                Some((before, group))
                    if *before == side
                        && group.last().is_some_and(|last| {
                            part.frame.y0 + 2 >= last.frame.y1
                                && part.frame.y0 <= last.frame.y1 + px(16.0)
                        }) =>
                {
                    group.push(part)
                }
                _ => groups.push((side, vec![part])),
            }
        }
        for (side, mut group) in groups {
            let frame = Rect {
                x0: group.iter().map(|p| p.frame.x0).min().unwrap_or(0),
                y0: group[0].frame.y0,
                x1: group.iter().map(|p| p.frame.x1).max().unwrap_or(0),
                y1: group[group.len() - 1].frame.y1,
            };
            let mut message = Message {
                side,
                frame,
                parts: Vec::new(),
                time: None,
                read: None,
                avatar: false,
                sender: None,
            };
            // The time stands beside the foot of a part, outside it.
            for at in (0..group.len()).rev() {
                let part = group[at].frame;
                let foot = part.y1.saturating_sub(px(11.0));
                let rows = (foot.saturating_sub(px(34.0)), foot + px(3.0));
                let (x0, x1) = match side {
                    Side::Left => (part.x1 + px(9.0), part.x1 + px(138.0)),
                    Side::Right => (
                        part.x0.saturating_sub(px(138.0)),
                        part.x0.saturating_sub(px(9.0)),
                    ),
                };
                let tall = |found: &Rect| found.height() >= px(10.0);
                let time = drawn
                    .marked_box(Rect {
                        x0,
                        y0: rows.0,
                        x1,
                        y1: rows.1,
                    })
                    .filter(tall);
                let Some(time) = time else {
                    continue;
                };
                message.time = Some(time);
                if side == Side::Right {
                    message.read = drawn
                        .marked_box(Rect {
                            x0,
                            y0: rows.0.saturating_sub(px(36.0)),
                            x1,
                            y1: rows.0,
                        })
                        .filter(tall);
                }
                for later in &mut group[at + 1..] {
                    later.under = true;
                }
                break;
            }
            if side == Side::Left {
                let face = Rect {
                    x0: px(25.0),
                    y0: frame.y0.saturating_sub(px(49.0)).max(top),
                    x1: px(96.0),
                    y1: frame.y0 + px(20.0),
                };
                message.avatar = drawn.share(face) > 0.5;
                if message.avatar {
                    message.sender = drawn
                        .marked_box(Rect {
                            x0: px(110.0),
                            y0: frame.y0.saturating_sub(px(55.0)),
                            x1: width * 8 / 10,
                            y1: frame.y0.saturating_sub(px(11.0)),
                        })
                        .filter(|name| name.height() >= px(10.0));
                }
            }
            message.parts = group;
            found.push(Found::Message(message));
        }
        // What is drawn on no bubble and no label, square by square, each with a number for
        // what it shows: what is part of the wallpaper shows the same in the same place after
        // the list has moved, and a photo or a sticker of the chat does not.
        let mut strays = Vec::new();
        for y in (from..bottom.saturating_sub(SQUARE)).step_by(SQUARE) {
            for x in (beside..width.saturating_sub(SQUARE)).step_by(SQUARE) {
                let square = Rect {
                    x0: x,
                    y0: y,
                    x1: x + SQUARE,
                    y1: y + SQUARE,
                };
                let mut mark = 0u64;
                if rest.share(square) > 0.25 {
                    mark = 0xcbf2_9ce4_8422_2325;
                    for row in y..y + SQUARE {
                        let at = (row * width + x) * 3;
                        for byte in &picture.pixels[at..at + SQUARE * 3] {
                            mark = (mark ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
                        }
                    }
                    mark |= 1;
                }
                strays.push(mark);
            }
        }
        // What is drawn in the list and belongs to nothing found: little in a chat on a plain
        // wallpaper (a count of reactions, a button), much where the wallpaper has a picture.
        for one in &found {
            let frame = one.frame();
            rest.clear(Rect {
                x0: frame.x0.saturating_sub(px(150.0)),
                y0: frame.y0.saturating_sub(px(62.0)),
                x1: frame.x1 + px(150.0),
                y1: frame.y1 + px(70.0),
            });
        }
        let stray = rest.share(Rect {
            x0: beside,
            y0: from,
            x1: width,
            y1: bottom,
        });
        found.sort_by_key(|one| one.frame().y0);
        Self {
            stray,
            strays,
            wall,
            plain,
            top,
            bottom,
            free_from,
            to_newest,
            found,
        }
    }
}

/// The lines of text on a field of one colour, from the top down, each as its box in the
/// picture. `step` is about how far one line is below the one before: it only says how small
/// a gap or a stroke is; the lines need not be that far apart.
pub fn lines_of(picture: &Picture, field: Rect, fill: Colour, step: f64) -> Vec<Rect> {
    let (w, h) = (field.width(), field.height());
    if w == 0 || h == 0 {
        return Vec::new();
    }
    let mut ink: Vec<bool> = Vec::with_capacity(w * h);
    for y in field.y0..field.y1 {
        for x in field.x0..field.x1 {
            ink.push(!near(pixel(picture, x, y), fill, 48));
        }
    }
    // What is not the field itself is left out: the wallpaper past its round corners, from
    // each side inwards up to the first pixel of the field, and its frame, where it has one.
    let edge = (w / 12).max(4).min(w);
    for y in 0..h {
        let row = &mut ink[y * w..(y + 1) * w];
        let left = row.iter().position(|i| !*i).unwrap_or(w).min(edge);
        row[..left].fill(false);
        let right = row.iter().rposition(|i| !*i).map_or(0, |at| at + 1);
        row[right.max(w - edge)..].fill(false);
    }
    for x in 0..w {
        let down = (0..h).filter(|y| ink[y * w + x]).count();
        if down * 10 > h * 6 {
            (0..h).for_each(|y| ink[y * w + x] = false);
        }
    }
    let drawn: Vec<usize> = (0..h)
        .map(|y| ink[y * w..(y + 1) * w].iter().filter(|i| **i).count())
        .collect();
    let mut found: Vec<(usize, usize)> = runs(drawn.iter().map(|n| *n > 0), 0)
        .into_iter()
        // What is left of a frame at the edges.
        .filter(|(a, b)| !(b - a <= 3 && (*a == 0 || *b == h)))
        .collect();
    // A gap far smaller than a line is inside one (the dot of an i, the strokes of 二).
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for run in found.drain(..) {
        match merged.last_mut() {
            Some(last) if (run.0 - last.1) as f64 <= 0.12 * step => last.1 = run.1,
            _ => merged.push(run),
        }
    }
    // A low stretch (a stroke, a mark) belongs to the nearer line, if it fits in it.
    let mut lines = merged;
    loop {
        let mut joined = None;
        for (at, run) in lines.iter().enumerate() {
            if (run.1 - run.0) as f64 >= 0.35 * step || lines.len() == 1 {
                continue;
            }
            let mut nearest: Option<(usize, usize)> = None;
            if at > 0 {
                nearest = Some((run.0 - lines[at - 1].1, at - 1));
            }
            if at + 1 < lines.len() {
                let below = (lines[at + 1].0 - run.1, at + 1);
                if nearest.is_none_or(|n| below < n) {
                    nearest = Some(below);
                }
            }
            let Some((gap, other)) = nearest else {
                continue;
            };
            let both = (run.0.min(lines[other].0), run.1.max(lines[other].1));
            if gap as f64 <= 0.3 * step && (both.1 - both.0) as f64 <= 1.25 * step {
                joined = Some((at.min(other), at.max(other), both));
                break;
            }
        }
        match joined {
            Some((keep, drop, both)) => {
                lines[keep] = both;
                lines.remove(drop);
            }
            None => break,
        }
    }
    // Lines that touch: cut where least is drawn, near each even share.
    let mut cut: Vec<(usize, usize)> = Vec::new();
    for (a, b) in lines {
        let high = (b - a) as f64;
        let n = (high / step).round().max(1.0) as usize;
        if high <= 1.6 * step || n == 1 {
            cut.push((a, b));
            continue;
        }
        let mut at = vec![a];
        for k in 1..n {
            let middle = a as f64 + high * k as f64 / n as f64;
            let low = ((middle - step / 4.0) as usize).clamp(a, b - 1);
            let high = ((middle + step / 4.0) as usize).clamp(low + 1, b);
            let least = (low..high).min_by_key(|y| drawn[*y]).unwrap_or(low);
            at.push(least);
        }
        at.push(b);
        cut.extend(at.windows(2).filter(|w| w[1] > w[0]).map(|w| (w[0], w[1])));
    }
    cut.into_iter()
        .filter_map(|(a, b)| {
            let any = |x: &usize| (a..b).any(|y| ink[y * w + *x]);
            let x0 = (0..w).find(any)?;
            let x1 = (0..w).rfind(any)? + 1;
            Some(Rect {
                x0: field.x0 + x0,
                y0: field.y0 + a,
                x1: field.x0 + x1,
                y1: field.y0 + b,
            })
        })
        .collect()
}

/// What of the picture is read for each line: cut in the middle of the gaps to its
/// neighbours, with some room at the ends.
pub fn pieces_of(lines: &[Rect], field: Rect, step: f64) -> Vec<Rect> {
    let room = (step * 0.3) as usize;
    lines
        .iter()
        .enumerate()
        .map(|(at, line)| Rect {
            x0: line.x0.saturating_sub(room).max(field.x0),
            y0: match at {
                0 => line.y0.saturating_sub(room).max(field.y0),
                _ => (lines[at - 1].y1 + line.y0) / 2,
            },
            x1: (line.x1 + room).min(field.x1),
            y1: match lines.get(at + 1) {
                Some(next) => (line.y1 + next.y0) / 2,
                None => (line.y1 + room).min(field.y1),
            },
        })
        .collect()
}

fn wide(ch: char) -> bool {
    ch as u32 >= 0x2E80
}

/// The lines of a message as one text. A line that ends well before the right edge of the
/// widest one was ended by the writer: a line break follows it. Any other was only wrapped
/// by the screen: wrapped lines of Chinese have nothing between them, those of words a space.
pub fn joined(lines: &[(Rect, String)]) -> String {
    const CLOSING: &str = "./?&=_#%:;,)!]}";
    let lines: Vec<(Rect, &str)> = lines
        .iter()
        .map(|(at, text)| (*at, text.trim()))
        .filter(|(_, text)| !text.is_empty())
        .collect();
    let right = lines.iter().map(|(at, _)| at.x1).max().unwrap_or(0);
    let mut text = String::new();
    let mut before: Option<Rect> = None;
    for (at, line) in lines {
        if let Some(before) = before {
            let (last, first) = (text.chars().last(), line.chars().next());
            if (right - before.x1) as f64 > before.height() as f64 * 1.5 {
                text.push('\n');
            } else if let Some((last, first)) = last.zip(first)
                && !(wide(last) || wide(first) || CLOSING.contains(first))
            {
                text.push(' ');
            }
        }
        text.push_str(line);
        before = Some(at);
    }
    text
}

/// What is said of a chat whose wallpaper is not plain.
const PICTURED: &str = "The wallpaper of this chat has a picture in it, and messages are not \
    found on such a one by colour yet. Read this chat with --source tree, or give it a plain \
    wallpaper in LINE (the chat's menu > Other settings > Wallpaper)";
/// The side of the squares what strays is compared by, in pixels.
const SQUARE: usize = 16;
const LIST: &str = "chathistory_message_list";
/// How long a screen that keeps moving is waited for. The effects LINE plays over a chat
/// last a few seconds; a picture that never stops moving is taken as it is after this.
const STILL_WITHIN: Duration = Duration::from_secs(9);

/// LINE on an Android device, read from pictures of its screen alone.
pub struct SightPhone {
    phone: AndroidLine,
    recognizer: Box<dyn Recognizer>,
    metrics: Option<Metrics>,
    /// Where the elements of the latest reading are, by handle.
    frames: Vec<Frame>,
    /// The lowest bubble with text seen so far: it holds one line, and tells how far the
    /// lines of the chat are apart.
    lowest: usize,
    /// The latest picture, as long as nothing was done to the screen since.
    latest: Option<(Instant, Vec<u8>)>,
    /// What strayed in the look before, and in how many looks in a row much of it stood in
    /// the same place though the list had moved.
    strays: Vec<u64>,
    fixed: usize,
    /// How many looks were taken, and how long taking the pictures and reading them took.
    looks: usize,
    picturing: Duration,
    reading: Duration,
}

impl SightPhone {
    pub fn new(phone: AndroidLine, recognizer: Box<dyn Recognizer>) -> Self {
        Self {
            phone,
            recognizer,
            metrics: None,
            frames: Vec::new(),
            lowest: 0,
            latest: None,
            strays: Vec::new(),
            fixed: 0,
            looks: 0,
            picturing: Duration::ZERO,
            reading: Duration::ZERO,
        }
    }

    fn metrics(&mut self) -> Metrics {
        *self.metrics.get_or_insert_with(|| {
            let density = self.phone.density().unwrap_or(420.0);
            Metrics {
                density,
                status_bar: self
                    .phone
                    .status_bar()
                    .unwrap_or((24.0 * density / 160.0).round() as usize),
            }
        })
    }

    /// A picture of the screen once it stands still: the same twice in a row. What moves
    /// (a sticker, the effect LINE plays over the chat for a greeting) hides what is under
    /// it, so it is waited for, but not without end: see [`STILL_WITHIN`].
    fn still(&mut self) -> Result<Vec<u8>> {
        if let Some((at, png)) = self.latest.take()
            && at.elapsed() < Duration::from_millis(300)
        {
            return Ok(png);
        }
        let began = Instant::now();
        let mut before = self.phone.screenshot()?;
        while began.elapsed() < STILL_WITHIN {
            std::thread::sleep(Duration::from_millis(120));
            let now = self.phone.screenshot()?;
            if now == before {
                break;
            }
            before = now;
        }
        if began.elapsed() >= STILL_WITHIN && std::env::var_os("ALETSCH_TRACE").is_some() {
            eprintln!("sight: the screen kept moving");
        }
        self.picturing += began.elapsed();
        Ok(before)
    }

    fn node(&mut self, role: Role, id: &str, value: String, at: Rect, children: Vec<Node>) -> Node {
        let frame = at.frame();
        self.frames.push(frame);
        Node {
            role,
            native_role: format!("View#{id}"),
            label: String::new(),
            value,
            frame,
            handle: self.frames.len() - 1,
            children,
        }
    }

    /// How far the lines of the chat are apart, by the lowest bubble seen: a bubble with one
    /// line is as high as the line and the room over and under it.
    fn step(&self, metrics: Metrics) -> f64 {
        let u = metrics.density / 420.0;
        match self.lowest {
            0 => 56.0 * u,
            lowest => (lowest as f64 - 37.0 * u).max(20.0 * u),
        }
    }

    /// The rows of the list as elements, read from a picture.
    fn rows(&mut self, png: &[u8], picture: &Picture, layout: &Layout) -> Result<Vec<Node>> {
        let metrics = self.metrics();
        let u = metrics.density / 420.0;
        let px = |length: f64| (length * u).round() as usize;
        // How far the lines are apart is told by a bubble with one line, the lowest there is,
        // and is kept once known: lines cut another way read another way, and what was read
        // before would not be found again.
        let one_line = layout
            .found
            .iter()
            .filter_map(|one| match one {
                Found::Message(message) => Some(message),
                Found::Label { .. } => None,
            })
            .flat_map(|message| message.parts.iter())
            .filter(|p| p.text && !p.under && p.text_from == p.frame.y0)
            .map(|p| p.frame.height())
            .filter(|high| (px(84.0)..=px(140.0)).contains(high))
            .min();
        if let Some(high) = one_line {
            let known = match self.lowest {
                0 => px(93.0),
                lowest => lowest,
            };
            // The same but for a pixel or two is the same.
            if high.abs_diff(known) * 10 > known && (self.lowest == 0 || high < self.lowest) {
                self.lowest = high;
            }
        }
        let step = self.step(metrics);
        let from = layout.free_from.max(layout.top);
        // What the edge of the list cuts off is not whole: it is read when it is.
        let whole = |frame: &Rect| frame.y0 > from + 2 && frame.y1 + 2 < layout.bottom;

        // Everything to be read, asked for at once.
        enum What {
            /// A line of a text: of which thing found, and its box.
            Line(usize, Rect),
            Time(usize),
            Sender(usize),
        }
        let mut exact: Vec<(What, Rect)> = Vec::new();
        let mut roomy: Vec<(What, Rect)> = Vec::new();
        for (at, one) in layout.found.iter().enumerate() {
            if !whole(&one.frame()) {
                continue;
            }
            match one {
                Found::Label { frame, fill } => {
                    let lines = lines_of(picture, *frame, *fill, step);
                    for (line, piece) in lines.iter().zip(pieces_of(&lines, *frame, step)) {
                        exact.push((What::Line(at, *line), piece));
                    }
                }
                Found::Message(message) => {
                    for part in message.parts.iter().filter(|p| p.text && !p.under) {
                        let field = Rect {
                            y0: part.text_from,
                            ..part.frame
                        };
                        let lines = lines_of(picture, field, part.fill, step);
                        for (line, piece) in lines.iter().zip(pieces_of(&lines, field, step)) {
                            exact.push((What::Line(at, *line), piece));
                        }
                    }
                    if let Some(time) = message.time {
                        roomy.push((What::Time(at), time));
                    }
                    if let Some(sender) = message.sender {
                        roomy.push((What::Sender(at), sender));
                    }
                }
            }
        }
        let began = Instant::now();
        let frames =
            |all: &[(What, Rect)]| all.iter().map(|(_, at)| at.frame()).collect::<Vec<_>>();
        let no_reader = "reading a chat from pictures needs a recognition service that reads \
                         one line at a time (--ocr http://host:port)";
        let Some(lines) = self.recognizer.texts_in(png, &frames(&exact))? else {
            bail!(no_reader);
        };
        let Some(others) = self.recognizer.texts_at(png, &frames(&roomy))? else {
            bail!(no_reader);
        };
        self.reading += began.elapsed();

        let mut texts: Vec<Vec<(Rect, String)>> = vec![Vec::new(); layout.found.len()];
        let mut times: Vec<String> = vec![String::new(); layout.found.len()];
        let mut senders: Vec<String> = vec![String::new(); layout.found.len()];
        for ((what, _), text) in exact.into_iter().zip(lines) {
            if let What::Line(at, line) = what {
                texts[at].push((line, text));
            }
        }
        for ((what, _), text) in roomy.into_iter().zip(others) {
            match what {
                What::Time(at) => times[at] = text.trim().to_string(),
                What::Sender(at) => senders[at] = text.trim().to_string(),
                What::Line(..) => {}
            }
        }

        let today = self.phone.today();
        let mut rows = Vec::new();
        for (at, one) in layout.found.iter().enumerate() {
            if !whole(&one.frame()) {
                continue;
            }
            match one {
                Found::Label { frame, .. } => {
                    let text = joined(&texts[at]).replace('\n', " ");
                    if text.is_empty() {
                        continue;
                    }
                    let row = if parse::parse_day(&text, today).is_some() {
                        let words = self.node(
                            Role::Text,
                            "chat_ui_date_indicator_text",
                            text,
                            *frame,
                            vec![],
                        );
                        self.node(
                            Role::Other,
                            "chat_ui_row_date_indicator",
                            String::new(),
                            *frame,
                            vec![words],
                        )
                    } else {
                        let words = self.node(
                            Role::Text,
                            "chat_ui_row_system_msg_text",
                            text,
                            *frame,
                            vec![],
                        );
                        self.node(
                            Role::Row,
                            "chat_ui_row_swipeable_framelayout",
                            String::new(),
                            *frame,
                            vec![words],
                        )
                    };
                    rows.push(row);
                }
                Found::Message(message) => {
                    // Of a message of somebody else whose top is at the edge of the list,
                    // the name may be past the edge: who sent it is not to be told yet.
                    let named = !senders[at].is_empty();
                    if message.side == Side::Left && !named && message.frame.y0 < from + px(62.0) {
                        continue;
                    }
                    let mut inside = Vec::new();
                    if message.avatar {
                        let face = Rect {
                            x0: px(21.0),
                            y0: message.frame.y0.saturating_sub(px(49.0)),
                            x1: px(100.0),
                            y1: message.frame.y0 + px(30.0),
                        };
                        inside.push(self.node(
                            Role::Other,
                            "chat_ui_row_thumbnail",
                            String::new(),
                            face,
                            vec![],
                        ));
                    }
                    if let Some(sender) = message.sender.filter(|_| named) {
                        inside.push(self.node(
                            Role::Text,
                            "chat_ui_row_sender",
                            senders[at].clone(),
                            sender,
                            vec![],
                        ));
                    }
                    let mut bubble = Vec::new();
                    let text = joined(&texts[at]);
                    let spoken = message.parts.iter().any(|p| p.text && !p.under);
                    if spoken && !text.is_empty() {
                        bubble.push(self.node(
                            Role::Text,
                            "chat_ui_message_text",
                            text,
                            message.frame,
                            vec![],
                        ));
                    } else if let Some(part) = message.parts.iter().find(|p| !p.text) {
                        // A photo fills its box; a sticker has the wallpaper around it.
                        let kind = if part.solid >= 0.9 {
                            "chat_ui_row_image"
                        } else {
                            "chat_ui_row_sticker"
                        };
                        bubble.push(self.node(
                            Role::Other,
                            kind,
                            String::new(),
                            part.frame,
                            vec![],
                        ));
                    }
                    inside.push(self.node(
                        Role::Other,
                        "chat_ui_row_message_layout",
                        String::new(),
                        message.frame,
                        bubble,
                    ));
                    if let Some(time) = message.time {
                        // A reader of lines may take the colon of a time for another sign.
                        let told = times[at].replace(['：', '.', ';'], ":");
                        inside.push(self.node(
                            Role::Text,
                            "chat_ui_row_timestamp",
                            told,
                            time,
                            vec![],
                        ));
                    }
                    let top = match (message.side, named) {
                        (Side::Left, true) => message.frame.y0.saturating_sub(px(60.0)),
                        _ => message.frame.y0.saturating_sub(px(11.0)),
                    };
                    let row = Rect {
                        x0: 0,
                        y0: top.max(from + 3),
                        x1: picture.width as usize,
                        y1: (message.frame.y1 + px(11.0)).min(layout.bottom.saturating_sub(3)),
                    };
                    rows.push(self.node(
                        Role::Row,
                        "chat_ui_row_swipeable_framelayout",
                        String::new(),
                        row,
                        inside,
                    ));
                }
            }
        }
        self.looks += 1;
        if std::env::var_os("ALETSCH_TRACE").is_some() {
            // Each row by where it is and a number its words share, not by the words.
            let marks: Vec<String> = rows
                .iter()
                .map(|row| {
                    let words: String = row.walk().iter().map(|n| n.value.as_str()).collect();
                    let mark = words
                        .bytes()
                        .fold(0u32, |sum, b| sum.wrapping_mul(31).wrapping_add(b as u32));
                    format!(
                        "{:.0}+{:.0}:{}:{:04x}",
                        row.frame.y,
                        row.frame.height,
                        words.chars().count(),
                        mark & 0xffff
                    )
                })
                .collect();
            eprintln!("sight: rows {}", marks.join(" "));
            eprintln!(
                "sight: look {} found {} rows {} step {step:.0} plain {:.2} free from {} of {}..{}",
                self.looks,
                layout.found.len(),
                rows.len(),
                layout.plain,
                layout.free_from,
                layout.top,
                layout.bottom,
            );
        }
        Ok(rows)
    }
}

impl Screen for SightPhone {
    fn begin(&mut self) -> Result<()> {
        self.phone.begin()
    }

    fn end(&mut self) {
        if std::env::var_os("ALETSCH_TRACE").is_some() && self.looks > 0 {
            eprintln!(
                "sight: {} looks, pictures {} ms a look, reading {} ms a look",
                self.looks,
                self.picturing.as_millis() as usize / self.looks,
                self.reading.as_millis() as usize / self.looks,
            );
        }
        self.phone.end();
    }

    fn today(&self) -> NaiveDate {
        self.phone.today()
    }

    fn utc_offset_minutes(&self) -> Option<i32> {
        self.phone.utc_offset_minutes()
    }

    fn read(&mut self) -> Result<Node> {
        let metrics = self.metrics();
        let png = self.still()?;
        let picture = Picture::decode(&png)?;
        self.frames.clear();
        let screen = Rect {
            x0: 0,
            y0: 0,
            x1: picture.width as usize,
            y1: picture.height as usize,
        };
        // Which screen of LINE is in front is the one thing asked of the device: a chat and
        // the list of chats are not safely told apart by their looks.
        if !self.phone.shows_chat() {
            self.latest = Some((Instant::now(), png));
            return Ok(self.node(Role::Window, "", String::new(), screen, vec![]));
        }
        let layout = Layout::of(&picture, metrics);
        if layout.plain < 0.9 {
            bail!(PICTURED);
        }
        let u = metrics.density / 420.0;
        let px = |length: f64| (length * u).round() as usize;
        let title_at = Rect {
            x0: px(121.0),
            y0: metrics.status_bar + px(30.0),
            x1: px(650.0).min(screen.x1),
            y1: metrics.status_bar + px(112.0),
        };
        let title = self
            .recognizer
            .texts_at(&png, &[title_at.frame()])?
            .and_then(|mut texts| texts.pop())
            .unwrap_or_default();
        let mut children = vec![self.node(
            Role::Text,
            "header_title",
            title_of(&title),
            title_at,
            vec![],
        )];
        let list = Rect {
            x0: 0,
            y0: layout.free_from.max(layout.top),
            x1: screen.x1,
            y1: layout.bottom,
        };
        children.push(self.node(Role::List, LIST, String::new(), list, vec![]));
        if let Some(button) = layout.to_newest {
            children.push(self.node(
                Role::Button,
                "chat_ui_scroll_to_bottom_button",
                String::new(),
                button,
                vec![],
            ));
        }
        self.latest = Some((Instant::now(), png));
        Ok(self.node(Role::Window, "", String::new(), screen, children))
    }

    fn rows_in_view(&mut self, _list: Frame) -> Result<Vec<Node>> {
        let metrics = self.metrics();
        let png = self.still()?;
        let picture = Picture::decode(&png)?;
        self.frames.clear();
        let layout = Layout::of(&picture, metrics);
        if layout.stray > 0.25 {
            bail!(PICTURED);
        }
        // A picture in the wallpaper stays where it is while the messages move over it.
        if self.strays.len() == layout.strays.len() && self.strays != layout.strays {
            let same = self
                .strays
                .iter()
                .zip(&layout.strays)
                .filter(|(a, b)| **a != 0 && a == b)
                .count();
            if same * 100 >= layout.strays.len() {
                self.fixed += 1;
            } else {
                self.fixed = 0;
            }
            if self.fixed >= 2 {
                bail!(PICTURED);
            }
        }
        self.strays = layout.strays.clone();
        self.rows(&png, &picture, &layout)
    }

    fn press(&mut self, handle: usize) -> Result<()> {
        let Some(frame) = self.frames.get(handle).copied() else {
            bail!("that element is from an older look at the screen");
        };
        self.latest = None;
        self.phone
            .tap(frame.x + frame.width / 2.0, frame.y + frame.height / 2.0)
    }

    fn scroll(&mut self, list: Frame, distance: f64) -> Result<bool> {
        self.latest = None;
        self.phone.scroll(list, distance)
    }

    fn waits_for_rest(&self) -> bool {
        // Every look waits until two pictures in a row are the same.
        true
    }

    fn reading_chat(&mut self, title: &str) {
        self.phone.reading_chat(title);
    }

    fn describe(&self) -> String {
        format!(
            "{}, read from pictures by {}",
            self.phone.describe(),
            self.recognizer.describe()
        )
    }
}

/// The name of a chat as its header shows it: without the number of its members.
fn title_of(read: &str) -> String {
    let text = read.replace('\n', " ");
    let text = text.trim();
    let without = text
        .rfind(['(', '（'])
        .filter(|at| {
            let rest = text[*at..].trim_start_matches(['(', '（']);
            let digits = rest.trim_end_matches([')', '）']);
            !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
        })
        .map_or(text, |at| text[..at].trim_end());
    without.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: Colour = [142, 170, 218];
    const WHITE: Colour = [254, 254, 254];
    const GREEN: Colour = [158, 230, 146];
    const BLACK: Colour = [20, 20, 20];

    struct Canvas(Picture);

    impl Canvas {
        fn new() -> Self {
            let (width, height) = (1080u32, 2400u32);
            let mut canvas = Canvas(Picture {
                width,
                height,
                pixels: WALL.repeat((width * height) as usize),
            });
            // The field a message is written in.
            canvas.fill(0, 2203, 1080, 2400, WHITE);
            canvas
        }

        fn fill(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, with: Colour) {
            for y in y0..y1 {
                for x in x0..x1 {
                    let at = (y * self.0.width as usize + x) * 3;
                    self.0.pixels[at..at + 3].copy_from_slice(&with);
                }
            }
        }

        /// A bubble with lines of "text" 56 apart, as LINE draws them.
        fn bubble(&mut self, x0: usize, y0: usize, x1: usize, lines: usize, with: Colour) -> usize {
            let y1 = y0 + 37 + 56 * lines;
            self.fill(x0, y0, x1, y1, with);
            for line in 0..lines {
                let top = y0 + 16 + 56 * line + 8;
                self.fill(x0 + 32, top, x1 - 60 - 40 * (line % 2), top + 40, BLACK);
            }
            y1
        }
    }

    const METRICS: Metrics = Metrics {
        density: 420.0,
        status_bar: 128,
    };

    #[test]
    fn bubbles_times_and_names_are_found_by_where_they_stand() {
        let mut canvas = Canvas::new();
        // A day in the middle.
        canvas.fill(440, 300, 640, 366, [118, 146, 186]);
        // Somebody else: a face, a name, a bubble of two lines, the time to its right.
        canvas.fill(21, 400, 100, 479, [200, 90, 60]);
        canvas.fill(116, 410, 260, 436, BLACK);
        let foot = canvas.bubble(114, 449, 700, 2, WHITE);
        canvas.fill(713 + 4, foot - 11 - 25, 713 + 90, foot - 11 - 5, BLACK);
        // One's own: a bubble of one line that ends at the right, the time to its left.
        let own = canvas.bubble(700, foot + 22, 1059, 1, GREEN);
        canvas.fill(
            700 - 13 - 90,
            own - 11 - 25,
            700 - 13 - 4,
            own - 11 - 5,
            BLACK,
        );

        let layout = Layout::of(&canvas.0, METRICS);
        assert_eq!((layout.top, layout.bottom), (270, 2203));
        assert!(layout.plain > 0.99);
        assert_eq!(layout.found.len(), 3, "{:#?}", layout.found);
        assert!(matches!(layout.found[0], Found::Label { .. }));
        let Found::Message(other) = &layout.found[1] else {
            panic!("a message")
        };
        assert_eq!(other.side, Side::Left);
        assert!(other.avatar && other.sender.is_some() && other.time.is_some());
        assert_eq!(
            other.frame,
            Rect {
                x0: 114,
                y0: 449,
                x1: 700,
                y1: foot
            }
        );
        let Found::Message(mine) = &layout.found[2] else {
            panic!("a message")
        };
        assert_eq!(mine.side, Side::Right);
        assert!(mine.time.is_some() && mine.sender.is_none());

        let lines = lines_of(&canvas.0, other.frame, WHITE, 56.0);
        assert_eq!(lines.len(), 2);
        assert_eq!((lines[0].y0, lines[0].y1), (449 + 24, 449 + 64));
        let pieces = pieces_of(&lines, other.frame, 56.0);
        assert_eq!(pieces[0].y1, pieces[1].y0);
    }

    #[test]
    fn an_announcement_over_the_list_is_left_out() {
        let mut canvas = Canvas::new();
        canvas.fill(0, 270, 1080, 420, WHITE);
        canvas.bubble(114, 500, 600, 1, WHITE);
        let layout = Layout::of(&canvas.0, METRICS);
        assert_eq!(layout.free_from, 420);
        assert_eq!(layout.found.len(), 1);
    }

    #[test]
    fn lines_become_one_text_as_they_were_written() {
        let at = |x1, y0| Rect {
            x0: 0,
            y0,
            x1,
            y1: y0 + 40,
        };
        let lines = vec![
            (at(500, 0), "第一行寫滿了".to_string()),
            (at(200, 56), "接著的字".to_string()),
            (at(480, 112), "see you".to_string()),
            (at(300, 168), "there".to_string()),
        ];
        assert_eq!(joined(&lines), "第一行寫滿了接著的字\nsee you there");
    }

    #[test]
    fn a_title_loses_the_number_of_members() {
        assert_eq!(title_of("家人 (12)"), "家人");
        assert_eq!(title_of("家人（3）"), "家人");
        assert_eq!(title_of("計畫 (草稿)"), "計畫 (草稿)");
    }
}

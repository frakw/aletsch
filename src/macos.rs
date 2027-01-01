//! LINE for Mac, read through the accessibility interface of macOS.
//!
//! The program that runs this needs the user's permission under System Settings → Privacy &
//! Security → Accessibility. LINE's window may be covered by other windows, but it has to be
//! open: a closed window has nothing to read.

use crate::ui::{Frame, Kept, Node, Picture, Role, Screen};
use anyhow::{Context, Result, bail};
use std::ffi::{CString, c_char, c_void};
use std::process::Command;
use std::time::{Duration, Instant};

mod behind;
mod plain;

type CfRef = *const c_void;
const UTF8: u32 = 0x0800_0100;
const AX_VALUE_POINT: u32 = 1;
const AX_VALUE_SIZE: u32 = 2;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Pair {
    a: f64,
    b: f64,
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFBooleanTrue: CfRef;
    static kCFBooleanFalse: CfRef;
    fn CFRelease(cf: CfRef);
    fn CFRetain(cf: CfRef) -> CfRef;
    fn CFGetTypeID(cf: CfRef) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFArrayGetTypeID() -> usize;
    fn CFStringCreateWithCString(alloc: CfRef, text: *const c_char, encoding: u32) -> CfRef;
    fn CFStringGetLength(text: CfRef) -> isize;
    fn CFStringGetMaximumSizeForEncoding(length: isize, encoding: u32) -> isize;
    fn CFStringGetCString(text: CfRef, buffer: *mut c_char, size: isize, encoding: u32) -> u8;
    fn CFArrayGetCount(array: CfRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CfRef, index: isize) -> CfRef;
    fn CFDictionaryGetValue(dictionary: CfRef, key: CfRef) -> CfRef;
    fn CFNumberGetValue(number: CfRef, kind: isize, out: *mut c_void) -> u8;
    fn CFBooleanGetValue(boolean: CfRef) -> u8;
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> u8;
    fn AXUIElementCreateApplication(pid: i32) -> CfRef;
    fn AXUIElementCreateSystemWide() -> CfRef;
    fn AXUIElementGetPid(element: CfRef, pid: *mut i32) -> i32;
    fn AXUIElementCopyElementAtPosition(app: CfRef, x: f32, y: f32, element: *mut CfRef) -> i32;
    fn AXUIElementSetMessagingTimeout(element: CfRef, seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(element: CfRef, attribute: CfRef, value: *mut CfRef) -> i32;
    fn AXUIElementCopyAttributeNames(element: CfRef, names: *mut CfRef) -> i32;
    fn AXUIElementPerformAction(element: CfRef, action: CfRef) -> i32;
    fn AXUIElementSetAttributeValue(element: CfRef, attribute: CfRef, value: CfRef) -> i32;
    fn AXValueGetValue(value: CfRef, kind: u32, out: *mut c_void) -> u8;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    static kCGWindowOwnerPID: CfRef;
    static kCGWindowNumber: CfRef;
    static kCGWindowLayer: CfRef;
    static kCGWindowBounds: CfRef;
    fn CGRectMakeWithDictionaryRepresentation(dictionary: CfRef, rect: *mut [Pair; 2]) -> u8;
    fn CGEventCreateMouseEvent(source: CfRef, kind: u32, at: Pair, button: u32) -> CfRef;
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> CfRef;
    fn CGSessionCopyCurrentDictionary() -> CfRef;
    fn CGEventCreateScrollWheelEvent2(
        source: CfRef,
        units: u32,
        wheel_count: u32,
        wheel1: i32,
        wheel2: i32,
        wheel3: i32,
    ) -> CfRef;
    fn CGEventSetLocation(event: CfRef, location: Pair);
    fn CGEventSetIntegerValueField(event: CfRef, field: u32, value: i64);
    fn CGEventPostToPid(pid: i32, event: CfRef);
    fn CGEventPost(tap: u32, event: CfRef);
    fn CGWarpMouseCursorPosition(position: Pair) -> i32;
}

/// Where an event enters so that it reaches whatever has the keyboard.
const SESSION_TAP: u32 = 1;
/// Scroll by pixels.
const SCROLL_UNIT_PIXEL: u32 = 0;
/// The fields of a mouse event that name the window it is meant for.
const FIELD_WINDOW_UNDER_POINTER: u32 = 91;
const FIELD_WINDOW_THAT_CAN_HANDLE: u32 = 92;
/// The field of a scroll event that says which part of a movement of the fingers it is.
const FIELD_SCROLL_PHASE: u32 = 99;
/// `kCFNumberSInt64Type`
const NUMBER_I64: isize = 4;

/// An owned Core Foundation object.
struct Cf(CfRef);

impl Cf {
    fn new(raw: CfRef) -> Option<Self> {
        (!raw.is_null()).then(|| Self(raw))
    }

    /// The same object under a reference of its own.
    fn again(&self) -> Option<Self> {
        // SAFETY: the object is live; retaining gives a reference the new owner releases.
        Self::new(unsafe { CFRetain(self.0) })
    }

    fn string(text: &str) -> Self {
        let c = CString::new(text).expect("attribute names hold no NUL");
        // SAFETY: `c` is a valid C string for the duration of the call; the result is owned.
        Self(unsafe { CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), UTF8) })
    }
}

impl Drop for Cf {
    fn drop(&mut self) {
        // SAFETY: `self.0` is an object this value owns one reference of.
        unsafe { CFRelease(self.0) }
    }
}

fn to_string(raw: CfRef) -> Option<String> {
    // SAFETY: `raw` is a live Core Foundation object; the buffer is as large as CF asks for.
    unsafe {
        if raw.is_null() || CFGetTypeID(raw) != CFStringGetTypeID() {
            return None;
        }
        let size = CFStringGetMaximumSizeForEncoding(CFStringGetLength(raw), UTF8) + 1;
        let mut buffer = vec![0u8; size as usize];
        if CFStringGetCString(raw, buffer.as_mut_ptr().cast(), size, UTF8) == 0 {
            return None;
        }
        let end = buffer.iter().position(|b| *b == 0).unwrap_or(buffer.len());
        buffer.truncate(end);
        String::from_utf8(buffer).ok()
    }
}

fn attribute(element: CfRef, name: &str) -> Option<Cf> {
    let name = Cf::string(name);
    let mut value: CfRef = std::ptr::null();
    // SAFETY: both are live objects; on success `value` is an object the caller owns.
    let err = unsafe { AXUIElementCopyAttributeValue(element, name.0, &mut value) };
    if err == 0 { Cf::new(value) } else { None }
}

fn text_attribute(element: CfRef, name: &str) -> String {
    attribute(element, name)
        .and_then(|value| to_string(value.0))
        .unwrap_or_default()
}

fn pair_attribute(element: CfRef, name: &str, kind: u32) -> Pair {
    let mut pair = Pair::default();
    if let Some(value) = attribute(element, name) {
        // SAFETY: `pair` has the layout of both CGPoint and CGSize; a value of another kind
        // leaves it untouched and returns false.
        unsafe { AXValueGetValue(value.0, kind, (&raw mut pair).cast()) };
    }
    pair
}

/// The elements of an array attribute, each retained.
fn elements(array: &Cf) -> Vec<Cf> {
    // SAFETY: the array is live; every item is retained before the array can go away.
    unsafe {
        if CFGetTypeID(array.0) != CFArrayGetTypeID() {
            return Vec::new();
        }
        (0..CFArrayGetCount(array.0))
            .filter_map(|i| Cf::new(CFRetain(CFArrayGetValueAtIndex(array.0, i))))
            .collect()
    }
}

fn names(array: Option<Cf>) -> Vec<String> {
    let Some(array) = array else {
        return Vec::new();
    };
    // SAFETY: as in `elements`; the strings are only read while the array lives.
    unsafe {
        if CFGetTypeID(array.0) != CFArrayGetTypeID() {
            return Vec::new();
        }
        (0..CFArrayGetCount(array.0))
            .filter_map(|i| to_string(CFArrayGetValueAtIndex(array.0, i)))
            .collect()
    }
}

fn role_of(native: &str) -> Role {
    match native {
        "AXWindow" => Role::Window,
        "AXList" | "AXTable" | "AXOutline" => Role::List,
        "AXRow" | "AXCell" => Role::Row,
        "AXStaticText" => Role::Text,
        "AXButton" | "AXRadioButton" | "AXCheckBox" | "AXMenuButton" | "AXPopUpButton" => {
            Role::Button
        }
        "AXTextField" | "AXTextArea" | "AXSearchField" => Role::Edit,
        _ => Role::Other,
    }
}

/// How often a look at a list is taken again because the list moved meanwhile.
const LOOKS_AT_REST: usize = 25;
/// And how often because a row told nothing.
const LOOKS_AT_SILENT: usize = 12;

/// How far apart the points are at which a list is asked for its rows; less than a row is high.
const ROW_PROBE_STEP: f64 = 12.0;
/// How often a list that was moved is asked where its rows are.
const LOOK_FOR_REST: Duration = Duration::from_millis(8);
/// How long its rows have to stay where they are to count as at rest.
const CALM: Duration = Duration::from_millis(50);
/// How far across the list a row is asked for, as parts of its width.
const PROBE_ACROSS: [f64; 3] = [0.4, 0.85, 0.12];

/// Deeper than LINE's screens go; a guard against a tree that points back into itself.
const MAX_DEPTH: usize = 40;

/// LINE for Mac.
pub struct MacLine {
    app: Cf,
    pid: i32,
    /// The elements of the latest reading, by handle.
    handles: Vec<Cf>,
    /// The lists of the latest reading of the window.
    lists: Vec<(Frame, Cf)>,
    /// The app that was in front before LINE was brought forward, to put it back.
    was_in_front: Option<Cf>,
    /// For each list, by where its left edge is: whether its rows are found by asking the
    /// list itself at points (else by asking the app).
    ways: Vec<(f64, bool)>,
    /// How far the wheel is turned for each unit the list is to go: see [`Reach`].
    reach: Reach,
    /// Whether the list stands still, and is moved as by fingers on a trackpad: see
    /// [`strokes`].
    rouse: bool,
    /// Set where LINE's window stays behind others: see [`behind`].
    behind: Option<behind::Behind>,
    /// In how many looks a row told nothing however long it was waited for.
    wordless: usize,
    /// Some rows of the latest look and where they stood: whether the list moves is told by
    /// them.
    stood: Vec<(Cf, f64)>,
    /// What the rows of the look before told at the latest one.
    kept: Kept,
}

/// How far LINE's list goes for a turn of the wheel is LINE's matter (LINE 26 goes half as
/// far as it is told): learned from what the list did.
#[derive(Debug, Clone, Copy)]
struct Reach {
    factor: f64,
    /// How far the list went last, where that was far less than it was asked to.
    short: f64,
    /// How far the list was last asked to go.
    asked: f64,
}

impl Default for Reach {
    fn default() -> Self {
        Self {
            factor: 1.0,
            short: 0.0,
            asked: 0.0,
        }
    }
}

impl Reach {
    /// What to turn the wheel by for the list to go this far.
    fn turn(&mut self, distance: f64) -> f64 {
        self.asked = distance;
        distance * self.factor
    }

    /// The list went this far for the last turn. Where it stood, or hardly went (it came to
    /// its end), that tells nothing. It is turned no more than three times as much as was
    /// asked for, and no less than half: in some chats LINE goes half as far again as it is
    /// told, and too little of the look before would be left in view.
    fn went(&mut self, moved: f64) {
        let asked = std::mem::take(&mut self.asked);
        if asked.abs() < 50.0 || moved * asked <= 0.0 {
            return;
        }
        let share = moved / asked;
        // One that hardly goes came to its end, or LINE put older messages in. Twice in a row just
        // as far, it goes so far for the wheel now.
        let again = share >= 0.05 && (moved - std::mem::take(&mut self.short)).abs() < 3.0;
        if share < 0.3 && !again {
            self.short = moved;
        }
        if share >= 0.3 || again {
            self.factor = (self.factor / share).clamp(0.5, 3.0);
        }
    }
}

/// The events that move a list by so much: one turn of a wheel, or a whole movement of two
/// fingers on a trackpad. LINE was seen to do nothing for a wheel any more in all its lists, in
/// the background and in front, while it went on taking clicks and showing what is new; after
/// one whole movement of the fingers the wheel worked again.
fn strokes(pixels: i32, as_by_fingers: bool) -> Result<Vec<Cf>> {
    /// A movement begins, goes on, and ends.
    const MOVEMENT: [i64; 3] = [1, 2, 4];
    let event = |pixels: i32, phase: Option<i64>| {
        // SAFETY: creates an owned event, or null; it is live where its field is set.
        let event = Cf::new(unsafe {
            CGEventCreateScrollWheelEvent2(std::ptr::null(), SCROLL_UNIT_PIXEL, 1, pixels, 0, 0)
        })
        .context("could not create a scroll event")?;
        if let Some(phase) = phase {
            unsafe { CGEventSetIntegerValueField(event.0, FIELD_SCROLL_PHASE, phase) };
        }
        Ok(event)
    };
    if !as_by_fingers {
        return Ok(vec![event(pixels, None)?]);
    }
    MOVEMENT
        .into_iter()
        .map(|phase| event(if phase == 2 { pixels } else { 0 }, Some(phase)))
        .collect()
}

fn set_flag(element: CfRef, name: &str, on: bool) -> bool {
    let name = Cf::string(name);
    // SAFETY: all are live objects; the booleans are constants of the system.
    let value = unsafe { if on { kCFBooleanTrue } else { kCFBooleanFalse } };
    unsafe { AXUIElementSetAttributeValue(element, name.0, value) == 0 }
}

/// The number the window server knows the process's largest ordinary window by.
fn window_number(pid: i32) -> Option<i64> {
    // SAFETY: the list is an owned array of dictionaries that live as long as it does; the keys
    // are constants of the system and the values are read as numbers only if present.
    unsafe {
        let list = Cf::new(CGWindowListCopyWindowInfo(0, 0))?;
        let number = |dictionary: CfRef, key: CfRef| {
            let value = CFDictionaryGetValue(dictionary, key);
            let mut out: i64 = 0;
            (!value.is_null() && CFNumberGetValue(value, NUMBER_I64, (&raw mut out).cast()) != 0)
                .then_some(out)
        };
        (0..CFArrayGetCount(list.0))
            .map(|i| CFArrayGetValueAtIndex(list.0, i))
            .filter(|w| {
                number(*w, kCGWindowOwnerPID) == Some(i64::from(pid))
                    && number(*w, kCGWindowLayer) == Some(0)
            })
            .filter_map(|w| number(w, kCGWindowNumber))
            .next()
    }
}

/// What the rows of an earlier look say together: how far each of them went, `None` for one
/// that LINE does not know any more.
fn told_by(ways: &[Option<f64>]) -> Kept {
    let mut there = ways.iter().flatten();
    match there.next() {
        None if ways.is_empty() => Kept::Untold,
        None => Kept::Gone,
        Some(way) if there.all(|other| (other - way).abs() < 1.0) => Kept::Went(*way),
        Some(_) => Kept::Untold,
    }
}

fn top_of(element: &Cf) -> f64 {
    pair_attribute(element.0, "AXPosition", AX_VALUE_POINT).b
}

/// Whether every row of a look has words, and there is no room between two of them, where a
/// row did not answer: LINE's rows stand edge to edge.
fn tells_all(rows: &[Node]) -> bool {
    rows.iter().all(|row| crate::line::row_text(row).is_some())
        && rows
            .windows(2)
            .all(|two| two[1].frame.y - two[0].frame.bottom() <= 4.0)
}

/// The app that has the keyboard, unless it is the given process.
fn app_in_front(except: i32) -> Option<Cf> {
    // SAFETY: creates an owned reference to the system-wide accessibility object.
    let system = Cf::new(unsafe { AXUIElementCreateSystemWide() })?;
    let app = attribute(system.0, "AXFocusedApplication")?;
    let mut pid = 0;
    // SAFETY: `app` is a live accessibility element and `pid` a valid place to write to.
    unsafe { AXUIElementGetPid(app.0, &mut pid) };
    (pid != except).then_some(app)
}

/// Whether the screen of this Mac is locked. Behind a locked screen no app tells what its
/// windows show and none takes a click or a key: every question waits until it times out.
fn screen_is_locked() -> bool {
    // SAFETY: returns an owned dictionary about this login session, or null where there is
    // none (a program started over the network).
    let Some(session) = Cf::new(unsafe { CGSessionCopyCurrentDictionary() }) else {
        return false;
    };
    let key = Cf::string("CGSSessionScreenIsLocked");
    // SAFETY: both are live; the value is borrowed from the dictionary, which outlives its
    // use here, and where the key is there it is a boolean.
    unsafe {
        let locked = CFDictionaryGetValue(session.0, key.0);
        !locked.is_null() && CFBooleanGetValue(locked) != 0
    }
}

impl MacLine {
    /// Find the running LINE app.
    pub fn connect() -> Result<Self> {
        if screen_is_locked() {
            bail!(
                "The screen of this Mac is locked, and behind a locked screen LINE cannot be \
                 read. Unlock it, and keep it from locking while backups run"
            );
        }
        // SAFETY: takes no arguments and only reads the permission state.
        if unsafe { AXIsProcessTrusted() } == 0 {
            bail!(
                "macOS has not allowed this program to read other apps' windows. Allow it under \
                 System Settings → Privacy & Security → Accessibility, then try again"
            );
        }
        let pid = line_pid().context("LINE for Mac is not running")?;
        // SAFETY: creates an owned reference to the app's accessibility object; a wrong pid only
        // makes later calls fail.
        let app = Cf::new(unsafe { AXUIElementCreateApplication(pid) })
            .context("could not open LINE's accessibility object")?;
        // SAFETY: `app` is live. A busy LINE must not hang the reader for good.
        unsafe { AXUIElementSetMessagingTimeout(app.0, 10.0) };
        Ok(Self {
            app,
            pid,
            handles: Vec::new(),
            lists: Vec::new(),
            was_in_front: None,
            ways: Vec::new(),
            reach: Reach::default(),
            rouse: false,
            behind: None,
            wordless: 0,
            stood: Vec::new(),
            kept: Kept::Untold,
        })
    }

    fn main_window(&self) -> Result<Cf> {
        if let Some(window) = self.window_behind() {
            return Ok(window);
        }
        if let Some(window) = attribute(self.app.0, "AXMainWindow") {
            return Ok(window);
        }
        // Without a main window, the largest one: LINE also has small helper windows.
        let windows = attribute(self.app.0, "AXWindows")
            .map(|array| elements(&array))
            .unwrap_or_default();
        windows
            .into_iter()
            .max_by(|a, b| {
                let area = |w: &Cf| {
                    let size = pair_attribute(w.0, "AXSize", AX_VALUE_SIZE);
                    size.a * size.b
                };
                area(a).total_cmp(&area(b))
            })
            .context("LINE has no open window. Open LINE's main window and leave it open")
    }

    fn node(&mut self, element: Cf, depth: usize) -> Node {
        let raw = element.0;
        let mut native_role = text_attribute(raw, "AXRole");
        if native_role.is_empty() && std::env::var_os("ALETSCH_TRACE").is_some() {
            let name = Cf::string("AXRole");
            let mut value: CfRef = std::ptr::null();
            // SAFETY: as in `attribute`; a value that does come back is released.
            let err = unsafe { AXUIElementCopyAttributeValue(raw, name.0, &mut value) };
            drop(Cf::new(value));
            let mut names: CfRef = std::ptr::null();
            // SAFETY: as in `attributes`.
            let err2 = unsafe { AXUIElementCopyAttributeNames(raw, &mut names) };
            native_role = format!("!{err}/{err2}:{:?}", crate::macos::names(Cf::new(names)));
        }
        let mut label = text_attribute(raw, "AXTitle");
        if label.is_empty() {
            label = text_attribute(raw, "AXDescription");
        }
        let position = pair_attribute(raw, "AXPosition", AX_VALUE_POINT);
        let size = pair_attribute(raw, "AXSize", AX_VALUE_SIZE);
        // A list's rows are not read here: see `rows_in_view`.
        let children = if depth < MAX_DEPTH && role_of(&native_role) != Role::List {
            attribute(raw, "AXChildren")
                .map(|array| elements(&array))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let value = text_attribute(raw, "AXValue");
        if role_of(&native_role) == Role::List {
            // SAFETY: `raw` is live; the list is kept under a reference of its own.
            if let Some(list) = Cf::new(unsafe { CFRetain(raw) }) {
                let frame = Frame {
                    x: position.a,
                    y: position.b,
                    width: size.a,
                    height: size.b,
                };
                self.lists.push((frame, list));
            }
        }
        let handle = self.handles.len();
        self.handles.push(element);
        Node {
            role: role_of(&native_role),
            native_role,
            label,
            value,
            frame: Frame {
                x: position.a,
                y: position.b,
                width: size.a,
                height: size.b,
            },
            handle,
            children: children
                .into_iter()
                .map(|child| self.node(child, depth + 1))
                .collect(),
        }
    }

    /// The rows in view, found by asking what is at a point, down the list.
    fn rows_by_probing(&mut self, list: Frame) -> Vec<Node> {
        let at = std::env::var("ALETSCH_PROBE_X")
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.4);
        let x = (list.x + list.width * at) as f32;
        let trace = std::env::var_os("ALETSCH_TRACE").is_some();
        let mut rows: Vec<Node> = Vec::new();
        let mut y = list.y + 3.0;
        while y < list.bottom() - 1.0 {
            let mut raw: CfRef = std::ptr::null();
            // SAFETY: `app` is live; on success `raw` is an element the caller owns.
            let err =
                unsafe { AXUIElementCopyElementAtPosition(self.app.0, x, y as f32, &mut raw) };
            let found = if err == 0 { Cf::new(raw) } else { None };
            let Some(element) = found else {
                y += ROW_PROBE_STEP;
                continue;
            };
            let node = self.node(element, MAX_DEPTH - 2);
            let below = node.frame.bottom();
            if trace {
                eprintln!("  at {y:.0}: {} {:?}", node.native_role, node.frame);
            }
            let is_new = rows
                .last()
                .is_none_or(|last| (last.frame.y - node.frame.y).abs() > 0.5);
            // A point between rows answers with the pane around them.
            let is_row = matches!(node.role, Role::Row | Role::Button | Role::Text);
            let is_row = is_row && node.frame.height > 1.0;
            if is_new && is_row {
                rows.push(node);
            }
            y = if is_row && below > y {
                below + 2.0
            } else {
                y + ROW_PROBE_STEP
            };
        }
        rows
    }

    /// Whether a row is still where it was found.
    fn stands(&self, row: &Node) -> bool {
        self.handles
            .get(row.handle)
            .is_some_and(|element| (top_of(element) - row.frame.y).abs() < 0.5)
    }

    /// The rows of a list, once it stands still.
    fn rows_at_rest(&mut self, list: Frame) -> Vec<Node> {
        // The list glides on for a while after the wheel, and its rows are asked one after the
        // other: a look at a list that moves meanwhile can hold one row twice, at two heights,
        // or miss one. So a look counts only if every row still stands where it was found.
        // And a row that LINE has just put there may have its place before it has its words:
        // it gets some time, less where rows without words are usual (then they stay so).
        let trace = std::env::var_os("ALETSCH_TRACE").is_some();
        let patience = if self.wordless < 3 {
            LOOKS_AT_SILENT
        } else {
            2
        };
        let mut silent = 0;
        let mut rows = self.rows_now(list);
        for _ in 0..LOOKS_AT_REST {
            if !rows.iter().all(|row| self.stands(row)) {
                if trace {
                    eprintln!("  the list moved while it was looked at: again");
                }
                std::thread::sleep(std::time::Duration::from_millis(80));
            } else if tells_all(&rows) {
                break;
            } else if silent == patience {
                self.wordless += 1;
                if trace {
                    eprintln!("  a row goes on telling nothing");
                    // (Its shape only: nothing of what the chat says.)
                    for row in rows
                        .iter()
                        .filter(|row| crate::line::row_text(row).is_none())
                    {
                        let parts: Vec<_> = row
                            .walk()
                            .iter()
                            .map(|n| (n.native_role.clone(), n.label.len(), n.value.len()))
                            .collect();
                        eprintln!("    at {:?}: {parts:?}", row.frame);
                    }
                    for two in rows.windows(2) {
                        let room = two[1].frame.y - two[0].frame.bottom();
                        if room > 4.0 {
                            eprintln!("    room of {room} under {:?}", two[0].frame);
                        }
                    }
                }
                break;
            } else {
                silent += 1;
                if trace {
                    eprintln!("  a row tells nothing yet: again");
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            rows = self.rows_now(list);
        }
        self.remember(&rows);
        rows
    }

    /// Keep a few rows, from the top to the foot of the list, to see it move by.
    fn remember(&mut self, rows: &[Node]) {
        // Asked only now that the list stands still.
        let ways: Vec<Option<f64>> = self
            .stood
            .iter()
            .map(|(element, top)| {
                // (A row that is gone has no place, which reads as one at the top of the screen.)
                let there = pair_attribute(element.0, "AXSize", AX_VALUE_SIZE).b > 0.0;
                there.then(|| top_of(element) - top)
            })
            .collect();
        self.kept = told_by(&ways);
        if std::env::var_os("ALETSCH_TRACE").is_some() {
            eprintln!("  rows of the look before: {:?}", self.kept);
        }
        let mut some = vec![0, rows.len() / 2, rows.len().saturating_sub(1)];
        some.dedup();
        self.stood = some
            .into_iter()
            .filter_map(|at| rows.get(at))
            .filter_map(|row| self.handles.get(row.handle)?.again())
            .map(|element| {
                let top = top_of(&element);
                (element, top)
            })
            .collect();
    }

    /// The rows of a list as they are found right now, at rest or not.
    fn rows_now(&mut self, list: Frame) -> Vec<Node> {
        self.handles.clear();
        // Which of the two ways tells the rows of a list is the same for every look at it: the
        // first look that finds any row tries both, and the one that found more is kept. (The
        // app, asked at a point over the messages of a newer LINE, may still answer with a
        // label that floats over them, which is no row.)
        let known = self
            .ways
            .iter()
            .find(|(x, _)| (x - list.x).abs() < 1.0)
            .map(|way| way.1);
        match known {
            Some(true) => self.rows_at_points(list),
            Some(false) => self.rows_by_probing(list),
            None => {
                let by_app = self.rows_by_probing(list);
                let by_list = self.rows_at_points(list);
                if !by_app.is_empty() || !by_list.is_empty() {
                    self.ways.push((list.x, by_list.len() > by_app.len()));
                }
                if by_list.len() > by_app.len() {
                    by_list
                } else {
                    by_app
                }
            }
        }
    }

    /// The rows in view, found by asking the list itself what is at a point, down the list.
    ///
    /// Newer versions of LINE answer a point over a message with the pane around the list
    /// when the app is asked; the list still answers with what the row holds. The list is
    /// never asked for its rows, nor a row for what is around it: LINE keeps what it told of
    /// a row, and once the list has moved, a row that was asked that way answers nothing any
    /// more, at a point or otherwise, until LINE is started again.
    fn rows_at_points(&mut self, list: Frame) -> Vec<Node> {
        let near = |frame: &Frame| (frame.x - list.x).abs() + (frame.y - list.y).abs();
        let Some(from) = self
            .lists
            .iter()
            .min_by(|a, b| near(&a.0).total_cmp(&near(&b.0)))
            // SAFETY: the element is live; retaining gives a reference this function owns.
            .and_then(|(_, element)| Cf::new(unsafe { CFRetain(element.0) }))
        else {
            return Vec::new();
        };
        let trace = std::env::var_os("ALETSCH_TRACE").is_some();
        let mut rows: Vec<Node> = Vec::new();
        let mut silent = 0;
        let mut y = list.y + 3.0;
        while y < list.bottom() - 1.0 {
            let mut next = y + ROW_PROBE_STEP;
            for across in PROBE_ACROSS {
                let x = (list.x + list.width * across) as f32;
                let mut raw: CfRef = std::ptr::null();
                // SAFETY: `from` is live; on success `raw` is an element the caller owns.
                let err =
                    unsafe { AXUIElementCopyElementAtPosition(from.0, x, y as f32, &mut raw) };
                let Some(element) = (err == 0).then(|| Cf::new(raw)).flatten() else {
                    continue;
                };
                let top = pair_attribute(element.0, "AXPosition", AX_VALUE_POINT).b;
                let high = pair_attribute(element.0, "AXSize", AX_VALUE_SIZE).b;
                let native = text_attribute(element.0, "AXRole");
                if native.is_empty() {
                    silent += 1;
                }
                let is_row = matches!(role_of(&native), Role::Row | Role::Button | Role::Text)
                    && high > 1.0
                    && top <= y
                    && y < top + high;
                if is_row {
                    let is_new = rows
                        .last()
                        .is_none_or(|last| (last.frame.y - top).abs() > 0.5);
                    if is_new {
                        rows.push(self.node(element, MAX_DEPTH - 2));
                    }
                    next = top + high + 2.0;
                    break;
                }
            }
            y = next;
        }
        if trace {
            eprintln!(
                "  points told {} rows; {silent} answers were of rows gone",
                rows.len()
            );
        }
        rows
    }

    fn element(&self, handle: usize) -> Result<CfRef> {
        self.handles
            .get(handle)
            .map(|cf| cf.0)
            .context("that element is from an older reading of the screen")
    }

    /// Perform one of the system's actions on an element.
    pub fn perform(&self, handle: usize, action: &str) -> Result<()> {
        let element = self.element(handle)?;
        let name = Cf::string(action);
        // SAFETY: both objects are live.
        let err = unsafe { AXUIElementPerformAction(element, name.0) };
        if err != 0 {
            bail!("LINE did not accept {action} (accessibility error {err})");
        }
        Ok(())
    }
}

impl Screen for MacLine {
    fn read(&mut self) -> Result<Node> {
        self.handles.clear();
        self.lists.clear();
        let window = self.main_window()?;
        Ok(self.node(window, 0))
    }

    fn press(&mut self, handle: usize) -> Result<()> {
        self.perform(handle, "AXPress")
    }

    fn scroll(&mut self, list: Frame, pixels: f64) -> Result<bool> {
        // LINE's lists offer no scrolling of their own to the accessibility interface, and keys
        // would move the selection. So the wheel is turned for them, in an event that tells
        // where the middle of the list is: the pointer stays where it is. An event sent
        // straight to LINE's process moves nothing.
        if self.behind.is_some() {
            let pixels = self.reach.turn(pixels);
            return self.turn(list, pixels.round() as i32);
        }
        let Some(window) = window_number(self.pid) else {
            return Ok(false);
        };
        let pixels = self.reach.turn(pixels);
        let middle = Pair {
            a: list.x + list.width / 2.0,
            b: list.y + list.height / 2.0,
        };
        let mode = std::env::var("ALETSCH_SCROLL").unwrap_or_default();
        let events = strokes(pixels.round() as i32, self.rouse || pixels < 0.0)?;
        // SAFETY: `event` is live; posting copies it.
        let post_one = |event: &Cf, mark: i64| unsafe {
            CGEventSetIntegerValueField(event.0, crate::macpanel::FIELD_MARK, mark);
            if mode.contains("pid") {
                CGEventSetLocation(event.0, middle);
                CGEventSetIntegerValueField(event.0, FIELD_WINDOW_UNDER_POINTER, window);
                CGEventSetIntegerValueField(event.0, FIELD_WINDOW_THAT_CAN_HANDLE, window);
                CGEventPostToPid(self.pid, event.0);
            } else {
                if mode.contains("warp") {
                    CGWarpMouseCursorPosition(middle);
                    std::thread::sleep(std::time::Duration::from_millis(150));
                } else if !mode.contains("pointer") {
                    CGEventSetLocation(event.0, middle);
                }
                CGEventPost(if mode.contains("hid") { 0 } else { SESSION_TAP }, event.0);
            }
        };
        let post = |mark: i64| {
            events.iter().for_each(|event| post_one(event, mark));
            Ok(())
        };
        crate::macpanel::past_the_cover((middle.a, middle.b), post)?;
        Ok(true)
    }

    fn rows_in_view(&mut self, list: Frame) -> Result<Vec<Node>> {
        if self.behind.is_some() {
            return self.rows_behind(list);
        }
        Ok(self.rows_at_rest(list))
    }

    fn reading_chat(&mut self, title: &str) {
        self.reading_behind(title);
    }

    fn may_ignore_the_wheel(&self) -> bool {
        true
    }

    /// (LINE goes only so far for one event, however far it is told to.)
    fn turns_at_once(&self) -> usize {
        20
    }

    /// The list glides after the wheel, a little later than it was turned. It rests when its
    /// rows have left where they stood and stay where they are for a while. A list that does
    /// not go at all is given the whole time.
    fn rests(&mut self, most: Duration) -> bool {
        if self.stood.is_empty() {
            return false;
        }
        let began = Instant::now();
        let places = |rows: &[(Cf, f64)]| rows.iter().map(|row| top_of(&row.0)).collect::<Vec<_>>();
        let mut last: Vec<f64> = self.stood.iter().map(|row| row.1).collect();
        let first = last.clone();
        let mut since = began;
        while began.elapsed() < most {
            std::thread::sleep(LOOK_FOR_REST);
            let now = places(&self.stood);
            if now != last {
                last = now;
                since = Instant::now();
            } else if last != first && since.elapsed() >= CALM {
                break;
            }
        }
        true
    }

    fn rows_touch(&self) -> bool {
        true
    }

    fn kept(&self) -> Kept {
        self.kept
    }

    fn elsewhere(&self) -> bool {
        self.behind.as_ref().is_some_and(|behind| behind.left)
    }

    fn begin(&mut self) -> Result<()> {
        // The screen may have locked since the reader found LINE.
        if screen_is_locked() {
            bail!("The screen of this Mac is locked; LINE cannot be read until it is unlocked");
        }
        if self.behind.is_some() {
            return self.begin_behind();
        }
        // LINE only fills in its lists while its window is being drawn, and macOS stops the
        // drawing of a window that is covered completely. So LINE comes to the front for the
        // time of the reading.
        if self.was_in_front.is_none() {
            self.was_in_front = app_in_front(self.pid);
        }
        let window = self.main_window()?;
        set_flag(window.0, "AXMinimized", false);
        set_flag(self.app.0, "AXHidden", false);
        set_flag(self.app.0, "AXFrontmost", true);
        let raise = Cf::string("AXRaise");
        // SAFETY: both objects are live.
        unsafe { AXUIElementPerformAction(window.0, raise.0) };
        std::thread::sleep(std::time::Duration::from_millis(700));
        Ok(())
    }

    fn went(&mut self, moved: Option<f64>) {
        if let Some(moved) = moved {
            self.reach.went(moved);
            if moved.abs() >= 1.0 {
                self.rouse = false;
            }
        }
    }

    fn in_place(&mut self) -> bool {
        // A list that stands still is not at its end before it was moved as by fingers too.
        let tried = std::mem::replace(&mut self.rouse, true);
        if self.behind.is_some() {
            // A window that is gone altogether is told by the next look at the rows.
            return self.bring_back().unwrap_or(false) && tried;
        }
        let in_front = attribute(self.app.0, "AXFrontmost")
            // SAFETY: the value is a boolean of the system, alive as long as `value`.
            .is_some_and(|value| unsafe { CFBooleanGetValue(value.0) } != 0);
        if in_front {
            return tried;
        }
        // Something else came in front (the user turned to it): LINE comes back.
        if let Ok(window) = self.main_window() {
            set_flag(window.0, "AXMinimized", false);
            set_flag(self.app.0, "AXHidden", false);
            set_flag(self.app.0, "AXFrontmost", true);
            let raise = Cf::string("AXRaise");
            // SAFETY: both objects are live.
            unsafe { AXUIElementPerformAction(window.0, raise.0) };
            std::thread::sleep(std::time::Duration::from_millis(700));
        }
        false
    }

    fn end(&mut self) {
        if let Some(app) = self.was_in_front.take() {
            set_flag(app.0, "AXFrontmost", true);
        }
    }

    fn picture(&mut self, part: Frame) -> Result<Option<Picture>> {
        if self.behind.is_some() {
            return Ok(None);
        }
        picture_in_window(self.pid, part).map(Some)
    }

    /// A picture of LINE's window alone, not of that part of the screen: a notification or
    /// another window over it is not in it.
    fn shown(&mut self, list: Frame) -> Result<Option<crate::keep::Shown>> {
        if self.behind.is_some() {
            return Ok(None);
        }
        let Some((window, place)) = window_on_screen(self.pid) else {
            return Ok(None);
        };
        // The largest window of LINE may be another one (a photo that is open).
        if list.x < place.x - 1.0
            || list.y < place.y - 1.0
            || list.x + list.width > place.x + place.width + 1.0
            || list.bottom() > place.bottom() + 1.0
        {
            return Ok(None);
        }
        let picture = crate::vlm::Picture::decode(&window_png(window)?)?;
        let scale = f64::from(picture.width) / place.width.max(1.0);
        Ok(Some(crate::keep::Shown::of(
            crate::keep::Dots::Plain(picture),
            list,
            place.x,
            place.y,
            scale,
        )))
    }

    fn describe(&self) -> String {
        format!("LINE for Mac (process {})", self.pid)
    }
}

/// The process of LINE's main program.
pub(crate) fn line_pid() -> Option<i32> {
    let out = Command::new("/usr/bin/pgrep")
        .args(["-x", "LINE"])
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|line| line.trim().parse().ok())
}

impl Drop for MacLine {
    fn drop(&mut self) {
        Screen::end(self);
    }
}

/// A picture of a part of the screen. On a screen that draws two points for one, the
/// picture has twice as many points as the part has units.
fn picture_of(part: Frame) -> Result<Picture> {
    let file = std::env::temp_dir().join(format!("aletsch-{}.png", std::process::id()));
    let done = std::process::Command::new("/usr/sbin/screencapture")
        .args(["-x", "-t", "png", "-R"])
        .arg(format!(
            "{},{},{},{}",
            part.x.round(),
            part.y.round(),
            part.width.round(),
            part.height.round()
        ))
        .arg(&file)
        .status()
        .context("the system's tool for pictures of the screen did not start")?;
    let png = std::fs::read(&file);
    let _ = std::fs::remove_file(&file);
    if !done.success() {
        bail!(
            "no picture of the screen could be taken. Allow this program to record the screen \
             under System Settings → Privacy & Security → Screen & System Audio Recording"
        );
    }
    let png = png?;
    let width = png::Decoder::new(std::io::Cursor::new(&png))
        .read_info()?
        .info()
        .width;
    Ok(Picture {
        scale: f64::from(width) / part.width.round().max(1.0),
        left: part.x.round(),
        top: part.y.round(),
        png,
    })
}

/// A window that is on the screen, as the window server tells it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OnScreen {
    pub(crate) number: i64,
    pub(crate) process: i32,
    /// 0: an ordinary window.
    pub(crate) layer: i64,
    pub(crate) frame: Frame,
}

impl OnScreen {
    pub(crate) fn size(&self) -> f64 {
        self.frame.width * self.frame.height
    }

    /// Whether all of a part of the screen lies in it.
    fn holds(&self, part: Frame) -> bool {
        part.x >= self.frame.x - 1.0
            && part.y >= self.frame.y - 1.0
            && part.x + part.width <= self.frame.x + self.frame.width + 1.0
            && part.bottom() <= self.frame.bottom() + 1.0
    }
}

/// All windows on the screen, the front one first.
pub(crate) fn windows_on_screen() -> Vec<OnScreen> {
    /// `kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements`
    const ON_SCREEN: u32 = 1 | 16;
    windows(ON_SCREEN)
}

/// All windows, also those on another desktop.
fn all_windows() -> Vec<OnScreen> {
    windows(0)
}

fn windows(which: u32) -> Vec<OnScreen> {
    // SAFETY: as in `window_number`; the bounds are a dictionary the system made for a
    // rectangle, read into a rectangle of four numbers.
    unsafe {
        let Some(list) = Cf::new(CGWindowListCopyWindowInfo(which, 0)) else {
            return Vec::new();
        };
        let number = |dictionary: CfRef, key: CfRef| {
            let value = CFDictionaryGetValue(dictionary, key);
            let mut out: i64 = 0;
            (!value.is_null() && CFNumberGetValue(value, NUMBER_I64, (&raw mut out).cast()) != 0)
                .then_some(out)
        };
        (0..CFArrayGetCount(list.0))
            .map(|i| CFArrayGetValueAtIndex(list.0, i))
            .filter_map(|w| {
                let bounds = CFDictionaryGetValue(w, kCGWindowBounds);
                let mut rect = [Pair::default(); 2];
                (!bounds.is_null()
                    && CGRectMakeWithDictionaryRepresentation(bounds, &raw mut rect) != 0)
                    .then_some(())?;
                Some(OnScreen {
                    number: number(w, kCGWindowNumber)?,
                    process: i32::try_from(number(w, kCGWindowOwnerPID)?).ok()?,
                    layer: number(w, kCGWindowLayer)?,
                    frame: Frame {
                        x: rect[0].a,
                        y: rect[0].b,
                        width: rect[1].a,
                        height: rect[1].b,
                    },
                })
            })
            .collect()
    }
}

/// The largest ordinary window of a process that is on the screen: the number the window
/// server knows it by, and where it is, in the units of the screen.
fn window_on_screen(pid: i32) -> Option<(i64, Frame)> {
    windows_on_screen()
        .into_iter()
        .filter(|window| window.process == pid && window.layer == 0)
        .max_by(|a, b| a.size().total_cmp(&b.size()))
        .map(|window| (window.number, window.frame))
}

/// A picture of a part of the screen as LINE's own window shows it: what lies over it, the
/// cover too, is not in it.
fn picture_in_window(pid: i32, part: Frame) -> Result<Picture> {
    let window = windows_on_screen()
        .into_iter()
        .filter(|window| window.process == pid && window.holds(part))
        .min_by(|a, b| a.size().total_cmp(&b.size()));
    let Some(window) = window else {
        // It goes beyond the window: as the screen shows it.
        return picture_of(part);
    };
    let whole = crate::vlm::Picture::decode(&window_png(window.number)?)?;
    let scale = f64::from(whole.width) / window.frame.width.max(1.0);
    let place = |at: f64| (at * scale).round().max(0.0) as u32;
    let (left, top) = (
        place(part.x - window.frame.x),
        place(part.y - window.frame.y),
    );
    let (pixels, width, height) = whole.cut((left, top, place(part.width), place(part.height)));
    if width == 0 || height == 0 {
        bail!("that part of LINE's window has no size");
    }
    Ok(Picture {
        png: crate::vlm::encode(&pixels, width, height)?,
        left: window.frame.x + f64::from(left) / scale,
        top: window.frame.y + f64::from(top) / scale,
        scale,
    })
}

/// A picture of one window alone, as the window server holds it: the same whether other
/// windows cover it or not, and without its shadow.
fn window_png(window: i64) -> Result<Vec<u8>> {
    let file = std::env::temp_dir().join(format!("aletsch-w{}.png", std::process::id()));
    // The system now and then takes none ("could not create image from window") and takes
    // the next one all the same.
    for again in 0..4 {
        if again > 0 {
            std::thread::sleep(std::time::Duration::from_millis(300 * again));
        }
        let told = Command::new("/usr/sbin/screencapture")
            .args(["-x", "-o", "-t", "png", "-l"])
            .arg(window.to_string())
            .arg(&file)
            .output()
            .context("the system's tool for pictures of the screen did not start")?;
        let png = std::fs::read(&file);
        let _ = std::fs::remove_file(&file);
        if let Ok(png) = png
            && told.status.success()
            && !png.is_empty()
        {
            return Ok(png);
        }
    }
    if screen_is_locked() {
        bail!("The screen of this Mac was locked while LINE was read");
    }
    bail!(
        "no picture of LINE's window could be taken. Leave LINE's window open; if it is, allow \
         this program to record the screen under System Settings → Privacy & Security → Screen \
         & System Audio Recording, then try again"
    )
}

/// A place of a picture of a window as a place of the screen: the picture has `scale`
/// points for each unit of the screen, and `left` of its columns were cut away.
fn place_on_screen(window: Frame, scale: f64, left: usize, x: f64, y: f64) -> (f64, f64) {
    let scale = scale.max(0.1);
    (window.x + (left as f64 + x) / scale, window.y + y / scale)
}

/// LINE's window as what shows a chat to [`crate::sight::Sight`]: pictures of the window,
/// and the wheel turned over its list. Nothing the window tells of itself is asked for, so
/// the permission to read other apps' windows is not needed to read; the one to record the
/// screen is, and the one to control the computer for turning the wheel.
pub struct MacGlass {
    pid: i32,
    window: i64,
    /// Where the window was on the screen when its picture was last taken, how many points
    /// its picture has for a unit of the screen, and where the chat is in the picture.
    place: Frame,
    scale: f64,
    desk: Option<crate::sight::Desk>,
    /// The turn of the wheel, in 120ths of [`MacGlass::NOTCH`], after which two looks still
    /// share rows.
    turn: i32,
    stride: Stride,
    /// Whether a picture was seen to stay behind the messages at the last turn.
    behind: bool,
    /// The place of the screen the wheel was last turned over.
    at: Option<Pair>,
    /// The app that was in front before LINE was brought forward, to put it back.
    was_in_front: Option<String>,
    /// The colour a chat is given whose background is not of one colour, if that was asked
    /// for.
    plain: Option<crate::plain::Swatch>,
    /// How often in a row a list that stood still did not follow the wheel the other way
    /// either.
    deaf: usize,
}

impl MacGlass {
    /// How far the list is asked to go by a whole turn, in units of the screen.
    const NOTCH: f64 = 60.0;
    /// How many rows of the picture LINE 26 goes for a 120th of it, on a screen with two
    /// points for a unit: see [`Stride`].
    const USUAL: f64 = 0.5;

    /// Find the running LINE app and its window.
    pub fn connect() -> Result<Self> {
        if screen_is_locked() {
            bail!(
                "The screen of this Mac is locked, and behind a locked screen LINE cannot be \
                 read. Unlock it, and keep it from locking while backups run"
            );
        }
        let pid = line_pid().context("LINE for Mac is not running")?;
        let (window, place) = window_on_screen(pid).context(
            "LINE has no window on the screen. Open LINE's main window and leave it open \
             (not in the Dock, not on another desktop)",
        )?;
        Ok(Self {
            pid,
            window,
            place,
            scale: 1.0,
            desk: None,
            turn: 360,
            stride: Stride::default(),
            behind: false,
            at: None,
            was_in_front: None,
            plain: None,
            deaf: 0,
        })
    }

    /// Give a chat whose background is not of one colour this one of LINE's colours, through
    /// LINE's own window, before it is read.
    pub fn making_plain(mut self, swatch: Option<crate::plain::Swatch>) -> Self {
        self.plain = swatch;
        self
    }

    /// What each row of the list shows, once the list stands still.
    fn marks(&mut self) -> Result<Vec<u64>> {
        use crate::sight::{Glass, Layout};
        let mut before: Option<Vec<u64>> = None;
        for _ in 0..12 {
            std::thread::sleep(std::time::Duration::from_millis(90));
            let picture = self.picture()?;
            let measures = self.measures(&picture);
            let layout = Layout::by(&picture, &measures, None);
            let now = crate::sight::marks(&picture, &layout, false);
            if before.as_ref() == Some(&now) {
                return Ok(now);
            }
            before = Some(now);
        }
        Ok(before.unwrap_or_default())
    }

    fn to_front(&self) {
        let _ = Command::new("/usr/bin/open").args(["-a", "LINE"]).status();
        std::thread::sleep(std::time::Duration::from_millis(700));
    }

    /// See to it that LINE is what lies at a place of the screen: the wheel turns whatever
    /// is there, and nothing but LINE is ever to be turned.
    fn free(&self, at: Pair) -> Result<()> {
        for _ in 0..3 {
            if plain::owner_at(at) == Some(self.pid) {
                return Ok(());
            }
            self.to_front();
        }
        bail!(
            "something else lies over LINE's window: leave the window free while its chat is \
             read"
        )
    }

    fn on_screen(&self, x: f64, y: f64) -> Pair {
        let left = self.desk.map_or(0, |desk| desk.left);
        let (a, b) = place_on_screen(self.place, self.scale, left, x, y);
        Pair { a, b }
    }

    /// Turn the wheel over a place of the screen by so many 120ths of a notch (towards older
    /// messages if positive): an event that tells where it happens, so the pointer stays
    /// where it is.
    fn wheel(&self, at: Pair, turn: i32) -> Result<()> {
        let amount = (f64::from(turn) / 120.0 * Self::NOTCH).round() as i32;
        // SAFETY: creates an owned event, or null; the calls below get a live event.
        let event = Cf::new(unsafe {
            CGEventCreateScrollWheelEvent2(std::ptr::null(), SCROLL_UNIT_PIXEL, 1, amount, 0, 0)
        })
        .context("could not create a scroll event")?;
        // SAFETY: `event` is live; posting copies it.
        crate::macpanel::past_the_cover((at.a, at.b), |mark| unsafe {
            CGEventSetIntegerValueField(event.0, crate::macpanel::FIELD_MARK, mark);
            CGEventSetLocation(event.0, at);
            CGEventSetIntegerValueField(event.0, FIELD_WINDOW_UNDER_POINTER, self.window);
            CGEventSetIntegerValueField(event.0, FIELD_WINDOW_THAT_CAN_HANDLE, self.window);
            CGEventPost(SESSION_TAP, event.0);
            Ok(())
        })
    }
}

/// Whether something behind the messages stayed where it was between two pictures though the
/// list moved: of what is not of the commonest colour, at least so many of a hundred points
/// show the same in the same place, and some do not.
fn stays_behind(
    was: &crate::vlm::Picture,
    is: &crate::vlm::Picture,
    layout: &crate::sight::Layout,
    least: usize,
) -> bool {
    if (was.width, was.height) != (is.width, is.height) {
        return false;
    }
    let (width, height) = (is.width as usize, is.height as usize);
    let (mut drawn, mut same) = (0usize, 0usize);
    let from = layout.free_from.max(layout.top);
    for y in (from..layout.bottom.min(height)).step_by(3) {
        for x in (0..width.saturating_sub(layout.strip)).step_by(3) {
            let at = (y * width + x) * 3;
            let (one, other) = (&was.pixels[at..at + 3], &is.pixels[at..at + 3]);
            if one.iter().zip(layout.wall).any(|(a, b)| a.abs_diff(b) > 12) {
                drawn += 1;
                same += usize::from(one == other);
            }
        }
    }
    drawn > 500 && same * 100 >= drawn * least && (drawn - same) * 100 >= drawn * 3
}

/// How many rows of the picture LINE's list goes for a 120th of a turn of the wheel: the
/// most it was ever seen to go. A list seen before it came to rest, or at its end, went
/// less than that, and a turn worked out from such a look would go too far.
#[derive(Debug, Clone, Copy, Default)]
struct Stride(f64);

impl Stride {
    fn went(&mut self, turned: i32, by: f64) {
        if turned != 0 && by * f64::from(turned) > 0.0 {
            self.0 = self.0.max(by / f64::from(turned));
        }
    }

    fn unknown(self) -> bool {
        self.0 <= 0.05
    }

    fn turn_for(self, want: f64) -> Option<i32> {
        (!self.unknown()).then(|| (want / self.0).round() as i32)
    }

    fn falls_short(self, turned: i32, by: f64) -> bool {
        by.abs() < f64::from(turned).abs() * self.0 * 0.95
    }
}

/// The app in front, by the name macOS starts it by.
fn bundle_in_front() -> Option<String> {
    let front = Command::new("/usr/bin/lsappinfo")
        .arg("front")
        .output()
        .ok()?;
    let front = String::from_utf8_lossy(&front.stdout).trim().to_string();
    let told = Command::new("/usr/bin/lsappinfo")
        .args(["info", "-only", "bundleid", &front])
        .output()
        .ok()?;
    let told = String::from_utf8_lossy(&told.stdout);
    let id = told.split('"').rev().nth(1)?.to_string();
    (!id.is_empty()).then_some(id)
}

impl crate::sight::Glass for MacGlass {
    fn begin(&mut self) -> Result<()> {
        if screen_is_locked() {
            bail!("The screen of this Mac is locked; LINE cannot be read until it is unlocked");
        }
        // The wheel turns what is under the place it is told: LINE comes to the front for
        // the time of the reading.
        if self.was_in_front.is_none() {
            self.was_in_front = bundle_in_front().filter(|id| !id.contains("naver.line"));
        }
        self.to_front();
        let (window, place) = window_on_screen(self.pid)
            .context("LINE has no window on the screen. Open LINE's main window")?;
        self.window = window;
        self.place = place;
        Ok(())
    }

    fn end(&mut self) {
        if let Some(app) = self.was_in_front.take() {
            let _ = Command::new("/usr/bin/open").args(["-b", &app]).status();
        }
    }

    fn today(&self) -> chrono::NaiveDate {
        chrono::Local::now().date_naive()
    }

    fn picture(&mut self) -> Result<crate::vlm::Picture> {
        if let Some((window, place)) = window_on_screen(self.pid) {
            self.window = window;
            self.place = place;
        }
        let whole = crate::vlm::Picture::decode(&window_png(self.window)?)?;
        self.scale = (f64::from(whole.width) / self.place.width.max(1.0)).max(0.1);
        self.desk = crate::sight::Desk::of(&whole);
        Ok(match &self.desk {
            Some(desk) => desk.cut(&whole),
            None => whole,
        })
    }

    fn shows_chat(&mut self) -> bool {
        self.desk.is_some()
    }

    fn measures(&mut self, picture: &crate::vlm::Picture) -> crate::sight::Measures {
        let desk = self.desk.unwrap_or(crate::sight::Desk {
            left: 0,
            line: 0,
            bottom: picture.height as usize,
        });
        crate::sight::Measures::desk(&desk, self.scale)
    }

    fn tap(&mut self, x: f64, y: f64) -> Result<()> {
        /// `kCGEventLeftMouseDown`, `kCGEventLeftMouseUp`
        const DOWN_UP: [u32; 2] = [1, 2];
        let at = self.on_screen(x, y);
        for kind in DOWN_UP {
            // SAFETY: creates an owned event, or null; posting copies a live event.
            let event = Cf::new(unsafe { CGEventCreateMouseEvent(std::ptr::null(), kind, at, 0) })
                .context("could not create a click")?;
            unsafe { CGEventPost(SESSION_TAP, event.0) };
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
        Ok(())
    }

    /// How far LINE's list goes for a turn of the wheel is LINE's matter: the wheel is
    /// turned a little at a time and each turn measured on pictures, so that the list goes
    /// about as far as asked and two looks always share rows.
    fn scroll(&mut self, list: Frame, distance: f64) -> Result<bool> {
        // At the left edge of the list, where nothing of a message is drawn: LINE takes the
        // place the wheel is turned over for where the pointer is, and a bubble there shows
        // a button to answer with a sticker where its time stands.
        let at = self.on_screen(list.x + 3.0 * self.scale, list.y + list.height / 2.0);
        self.at = Some(at);
        self.free(at)?;
        // As far in one turn as the list is to go, by the furthest it ever went for its turn.
        let want = distance.abs().min(list.height * 0.5);
        let turn = self
            .stride
            .turn_for(want)
            .unwrap_or(self.turn)
            .clamp(30, 7200);
        // A picture behind the chat stays where it is while the chat moves, so no row tells
        // how far that was. Such a chat is only judged, never read as it is: one turn of
        // about the right size does. Asked until a list was once followed.
        if self.stride.unknown() {
            let turn = ((want / Self::USUAL).round() as i32).clamp(30, 7200);
            let turn = if distance < 0.0 { -turn } else { turn };
            let rest = std::time::Duration::from_millis(500);
            let was = self.picture()?;
            self.wheel(at, turn)?;
            std::thread::sleep(rest);
            let is = self.picture()?;
            let measures = self.measures(&is);
            let layout = crate::sight::Layout::by(&is, &measures, None);
            // Seen once, less of it has to be in view to be known again.
            let least = if self.behind { 12 } else { 40 };
            self.behind = stays_behind(&was, &is, &layout, least);
            if self.behind {
                return Ok(true);
            }
            self.wheel(at, -turn)?;
            std::thread::sleep(rest);
        }
        let glass = std::cell::RefCell::new(&mut *self);
        let last = std::cell::RefCell::new((Vec::<u64>::new(), 0i32));
        let (gone, turn) = crate::sight::turn_wheel(
            distance,
            turn,
            |turn| {
                last.borrow_mut().1 = turn;
                glass.borrow().wheel(at, turn)
            },
            || {
                let mut glass = glass.borrow_mut();
                let mut last = last.borrow_mut();
                let mut now = glass.marks()?;
                let turned = std::mem::take(&mut last.1);
                if turned != 0 && !last.0.is_empty() {
                    // The list glides, and may be pictured alike twice before it is there:
                    // where it went less far than it can, it is looked at once more.
                    let short = |now: &[u64], glass: &Self| {
                        crate::sight::moved_by(&last.0, now)
                            .is_none_or(|by| glass.stride.falls_short(turned, by))
                    };
                    if short(&now, &glass) {
                        std::thread::sleep(std::time::Duration::from_millis(250));
                        now = glass.marks()?;
                    }
                    let by = crate::sight::moved_by(&last.0, &now);
                    if std::env::var_os("ALETSCH_TRACE").is_some() {
                        eprintln!(
                            "wheel: turned {turned}, went {by:?}, {} rows tell",
                            now.iter().filter(|mark| **mark != 0).count()
                        );
                    }
                    if let Some(by) = by {
                        glass.stride.went(turned, by);
                    }
                }
                last.0.clone_from(&now);
                Ok(now)
            },
        )?;
        self.turn = turn;
        Ok(gone != 0.0)
    }

    /// A list that stands still is at its beginning only if it does follow the wheel: it is
    /// turned a little the other way and back. Where it goes neither way (something took
    /// the wheel, or the whole chat is in view), LINE is brought to the front and the list
    /// tried again, twice.
    fn in_place(&mut self) -> bool {
        let Some(at) = self.at else { return true };
        let covered = plain::owner_at(at) != Some(self.pid);
        let follows = !covered && {
            let try_it = |glass: &mut Self| -> Result<bool> {
                let before = glass.marks()?;
                glass.wheel(at, -240)?;
                std::thread::sleep(std::time::Duration::from_millis(200));
                let moved = glass.marks()? != before;
                glass.wheel(at, 240)?;
                glass.marks()?;
                Ok(moved)
            };
            try_it(self).unwrap_or(false)
        };
        if follows || self.deaf >= 2 {
            self.deaf = 0;
            return true;
        }
        self.deaf += 1;
        if std::env::var_os("ALETSCH_TRACE").is_some() {
            eprintln!("sight: the list does not follow the wheel (covered: {covered})");
        }
        self.to_front();
        false
    }

    /// Through what LINE's windows tell of themselves: the permission to control the
    /// computer, which turning the wheel needs, is the one to read other apps' windows too.
    fn make_plain(&mut self, _reader: &mut dyn crate::ocr::Recognizer) -> Result<bool> {
        let Some(swatch) = self.plain else {
            return Ok(false);
        };
        let set = MacLine::connect()?
            .plain_by_tree(swatch)
            .context("the background of this chat could not be set to one colour")?;
        let [r, g, b] = set.colour;
        eprintln!(
            "aletsch: the background of this chat was set to colour {} of the eight LINE \
             offers (#{r:02x}{g:02x}{b:02x}): it is kept by LINE for this chat, on this \
             computer",
            set.nth
        );
        Ok(true)
    }

    fn describe(&self) -> String {
        format!("LINE for Mac (process {})", self.pid)
    }
}

impl Drop for MacGlass {
    fn drop(&mut self) {
        crate::sight::Glass::end(self);
    }
}

#[cfg(test)]
mod glass_tests {
    use super::*;

    #[test]
    fn a_place_of_the_picture_is_found_on_the_screen() {
        let window = Frame {
            x: 100.0,
            y: 50.0,
            width: 1000.0,
            height: 700.0,
        };
        // Two points of the picture for a unit of the screen, 600 columns cut away.
        assert_eq!(
            place_on_screen(window, 2.0, 600, 200.0, 300.0),
            (500.0, 200.0)
        );
        assert_eq!(place_on_screen(window, 1.0, 0, 0.0, 0.0), (100.0, 50.0));
    }

    /// With `ALETSCH_TEST_PID` set to a process that has a window on the screen: its window
    /// is found and a picture of it taken (needs the permission to record the screen).
    #[test]
    #[ignore = "needs a window on the screen and the permission to record it"]
    fn a_window_of_this_mac_is_pictured() {
        let pid: i32 = std::env::var("ALETSCH_TEST_PID").unwrap().parse().unwrap();
        let (window, place) = window_on_screen(pid).unwrap();
        let picture = crate::vlm::Picture::decode(&window_png(window).unwrap()).unwrap();
        let scale = f64::from(picture.width) / place.width;
        eprintln!(
            "window {window} at {place:?}, picture {}x{}, scale {scale}",
            picture.width, picture.height
        );
        assert!(scale >= 1.0 && (f64::from(picture.height) / place.height - scale).abs() < 0.05);
    }

    #[test]
    fn kept_rows_tell_the_way_only_where_they_agree() {
        assert_eq!(told_by(&[]), Kept::Untold);
        assert_eq!(told_by(&[None, None]), Kept::Gone);
        assert_eq!(
            told_by(&[Some(253.0), None, Some(253.0)]),
            Kept::Went(253.0)
        );
        assert_eq!(told_by(&[Some(253.0), Some(200.0)]), Kept::Untold);
    }

    #[test]
    fn the_wheel_is_turned_further_where_the_list_goes_half_as_far() {
        let mut reach = Reach::default();
        assert_eq!(reach.turn(300.0), 300.0);
        reach.went(150.0);
        assert_eq!(reach.turn(300.0), 600.0);
        // Then it goes as far as asked; at its end it goes a little or not at all.
        reach.went(300.0);
        assert_eq!(reach.turn(300.0), 600.0);
        reach.went(20.0);
        assert_eq!(reach.turn(300.0), 600.0);
        reach.went(0.0);
        assert_eq!(reach.turn(-300.0), -600.0);
        // Half as far again as it is told: turned less.
        let mut reach = Reach::default();
        reach.turn(282.0);
        reach.went(423.0);
        assert_eq!(reach.turn(282.0), 188.0);
        // Twice as far once, and then as told again: turned half as much for good, it would go a
        // quarter of the way each time.
        let mut reach = Reach::default();
        reach.turn(282.0);
        reach.went(564.0);
        assert_eq!(reach.turn(282.0), 141.0);
        reach.went(70.0);
        assert_eq!(reach.turn(282.0), 141.0);
        reach.went(71.0);
        assert!(reach.turn(282.0) > 400.0);
        // Older versions go as far as they are told.
        let mut reach = Reach::default();
        reach.turn(300.0);
        reach.went(300.0);
        assert_eq!(reach.turn(300.0), 300.0);
    }

    /// A picture of a chat 300 by 400: a background, and a bubble whose top is at `y`.
    fn chat(y: usize, pictured: bool) -> crate::vlm::Picture {
        let mut pixels = Vec::new();
        for row in 0..400usize {
            for x in 0..300usize {
                let bubble = (60..200).contains(&x) && (y..y + 80).contains(&row);
                pixels.extend_from_slice(&match (bubble, pictured) {
                    (true, _) => [240, 240, (row - y) as u8],
                    (false, true) => [(x % 200) as u8, (row % 200) as u8, 90],
                    (false, false) => [40, 40, 40],
                });
            }
        }
        crate::vlm::Picture {
            width: 300,
            height: 400,
            pixels,
        }
    }

    #[test]
    fn a_picture_behind_the_messages_is_known_by_staying_when_they_move() {
        let measures = crate::sight::Measures::desk(
            &crate::sight::Desk {
                left: 0,
                line: 0,
                bottom: 400,
            },
            1.0,
        );
        let tell = |was: &crate::vlm::Picture, is: &crate::vlm::Picture| {
            let layout = crate::sight::Layout::by(is, &measures, None);
            stays_behind(was, is, &layout, 40)
        };
        assert!(tell(&chat(150, true), &chat(250, true)));
        assert!(!tell(&chat(150, false), &chat(250, false)));
        // The list did not move: nothing is told of what is behind it.
        assert!(!tell(&chat(150, true), &chat(150, true)));
    }

    #[test]
    fn a_turn_is_worked_out_from_the_furthest_the_list_went() {
        let mut stride = Stride::default();
        assert_eq!(stride.turn_for(620.0), None);
        stride.went(360, 180.0);
        assert_eq!(stride.turn_for(620.0), Some(1240));
        // Pictured on its way, or stopped at its end: no reason to turn further next time.
        assert!(stride.falls_short(1240, 300.0));
        assert!(stride.falls_short(-1240, 0.0));
        stride.went(1240, 300.0);
        stride.went(-1240, 0.0);
        assert_eq!(stride.turn_for(620.0), Some(1240));
        assert!(!stride.falls_short(-1240, -620.0));
    }
}

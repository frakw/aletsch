//! The small panel aletsch shows over LINE's window on a Mac while it reads a chat.
//!
//! It says that a backup is running, how far it is and how to end it. It takes no clicks (they
//! go through it) and is never the window in front, so LINE stays as it is. AppKit is spoken
//! to through the Objective-C runtime directly, as Vision is in `macocr.rs`.

use crate::ui::Frame;
use std::ffi::{CStr, CString, c_char, c_void};

type Id = *mut c_void;
type Sel = *const c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[link(name = "objc")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Id;
    fn sel_registerName(name: *const c_char) -> Sel;
    fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    static NSDefaultRunLoopMode: Id;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGMainDisplayID() -> u32;
    fn CGDisplayBounds(display: u32) -> Rect;
    fn CGColorCreateGenericRGB(red: f64, green: f64, blue: f64, alpha: f64) -> *const c_void;
    fn CGColorRelease(color: *const c_void);
}

/// A message with these arguments and this answer.
macro_rules! send {
    ($answer:ty; $to:expr, $name:expr $(, $argument:expr => $kind:ty)*) => {{
        let message: unsafe extern "C" fn(Id, Sel $(, $kind)*) -> $answer =
            std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        message($to, sel_registerName($name.as_ptr()) $(, $argument)*)
    }};
}

const WIDTH: f64 = 268.0;
const HEIGHT: f64 = 148.0;
const EDGE: f64 = 14.0;

/// # Safety
/// Called where an autorelease pool is open.
unsafe fn string(text: &str) -> Id {
    let text = CString::new(text.replace('\0', " ")).unwrap_or_default();
    // SAFETY: the bytes are a C string that outlives the call, which copies them.
    unsafe {
        send!(Id; objc_getClass(c"NSString".as_ptr()), c"stringWithUTF8String:",
            text.as_ptr() => *const c_char)
    }
}

/// Whether the user reads Chinese first, by the languages the system is set to.
pub fn reads_chinese() -> bool {
    // SAFETY: plain questions to Foundation inside a pool of their own.
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let languages = send!(Id; objc_getClass(c"NSLocale".as_ptr()), c"preferredLanguages");
        let first = send!(Id; languages, c"firstObject");
        let mut chinese = false;
        if !first.is_null() {
            let bytes = send!(*const c_char; first, c"UTF8String");
            chinese = !bytes.is_null() && CStr::from_ptr(bytes).to_string_lossy().starts_with("zh");
        }
        objc_autoreleasePoolPop(pool);
        chinese
    }
}

/// The panel. Made, moved and written to on the first thread of the program only.
pub struct Panel {
    app: Id,
    window: Id,
    label: Id,
    placed: bool,
    alone: bool,
}

impl Panel {
    /// For a program of the terminal: it becomes a helper without an icon in the Dock, and
    /// has to call [`Panel::turn`] for the panel to be drawn. `None` where there is no screen.
    pub fn new() -> Option<Self> {
        Self::make(true)
    }

    /// For a program that has windows of its own and answers the system itself.
    pub fn within_app() -> Option<Self> {
        Self::make(false)
    }

    fn make(alone: bool) -> Option<Self> {
        // SAFETY: AppKit is used on the thread that calls this, which is to be the first one;
        // every object is kept by the window or by AppKit itself.
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let app = send!(Id; objc_getClass(c"NSApplication".as_ptr()), c"sharedApplication");
            if app.is_null() {
                objc_autoreleasePoolPop(pool);
                return None;
            }
            // No icon in the Dock and no menu bar: a helper of the program in the terminal.
            if alone {
                send!(i8; app, c"setActivationPolicy:", 1 => isize);
                send!((); app, c"finishLaunching");
            }
            let rect = Rect {
                x: 0.0,
                y: 0.0,
                width: WIDTH,
                height: HEIGHT,
            };
            let window = send!(Id; objc_getClass(c"NSPanel".as_ptr()), c"alloc");
            // Without a frame of its own, and never the window the keys go to.
            let window = send!(Id; window, c"initWithContentRect:styleMask:backing:defer:",
                rect => Rect, 128 => usize, 2 => usize, 0 => i8);
            if window.is_null() {
                objc_autoreleasePoolPop(pool);
                return None;
            }
            send!((); window, c"setReleasedWhenClosed:", 0 => i8);
            send!((); window, c"setLevel:", 3 => isize);
            send!((); window, c"setOpaque:", 0 => i8);
            send!((); window, c"setHasShadow:", 1 => i8);
            send!((); window, c"setIgnoresMouseEvents:", 1 => i8);
            send!((); window, c"setHidesOnDeactivate:", 0 => i8);
            // On every desktop, and left out of pictures of the screen where the system
            // still honours that.
            send!((); window, c"setCollectionBehavior:", 1 | 16 => usize);
            if std::env::var_os("ALETSCH_PANEL_IN_PICTURES").is_none() {
                send!((); window, c"setSharingType:", 0 => usize);
            }
            let clear = send!(Id; objc_getClass(c"NSColor".as_ptr()), c"clearColor");
            send!((); window, c"setBackgroundColor:", clear => Id);
            let view = send!(Id; window, c"contentView");
            send!((); view, c"setWantsLayer:", 1 => i8);
            let layer = send!(Id; view, c"layer");
            let dark = CGColorCreateGenericRGB(0.09, 0.10, 0.12, 0.93);
            send!((); layer, c"setBackgroundColor:", dark => *const c_void);
            CGColorRelease(dark);
            send!((); layer, c"setCornerRadius:", 12.0 => f64);
            let label = send!(Id; objc_getClass(c"NSTextField".as_ptr()),
                c"wrappingLabelWithString:", string("") => Id);
            let white = send!(Id; objc_getClass(c"NSColor".as_ptr()), c"whiteColor");
            send!((); label, c"setTextColor:", white => Id);
            let font = send!(Id; objc_getClass(c"NSFont".as_ptr()), c"systemFontOfSize:",
                13.0 => f64);
            send!((); label, c"setFont:", font => Id);
            send!((); label, c"setSelectable:", 0 => i8);
            let inner = Rect {
                x: EDGE,
                y: EDGE - 4.0,
                width: WIDTH - 2.0 * EDGE,
                height: HEIGHT - 2.0 * EDGE + 4.0,
            };
            send!((); label, c"setFrame:", inner => Rect);
            send!((); view, c"addSubview:", label => Id);
            objc_autoreleasePoolPop(pool);
            Some(Self {
                app,
                window,
                label,
                placed: false,
                alone,
            })
        }
    }

    /// Put the panel where it covers no message: at the foot of the column of chats, left of
    /// the messages; where there is no room for it there, at the top of the window. `window`
    /// and `messages` are LINE's window and its list of messages, as the app tells them.
    pub fn place(&mut self, window: Frame, messages: Frame) {
        let room = messages.x - window.x;
        let (x, top) = if room >= WIDTH + 2.0 * EDGE {
            (
                window.x + (room - WIDTH) / 2.0,
                window.bottom() - HEIGHT - EDGE,
            )
        } else if window.x >= WIDTH + EDGE {
            // Beside the window.
            (window.x - WIDTH - 6.0, window.y + EDGE)
        } else {
            // Above the messages there is only the head of the chat.
            (window.x + EDGE, (messages.y - HEIGHT - 4.0).max(0.0))
        };
        if std::env::var_os("ALETSCH_TRACE").is_some() {
            eprintln!("panel at {x:.0},{top:.0} {WIDTH}x{HEIGHT}");
        }
        // SAFETY: the window is live; the main display tells its size.
        unsafe {
            // AppKit counts from the lower left corner of the main display.
            let screen = CGDisplayBounds(CGMainDisplayID());
            let rect = Rect {
                x,
                y: screen.height - top - HEIGHT,
                width: WIDTH,
                height: HEIGHT,
            };
            send!((); self.window, c"setFrame:display:", rect => Rect, 1 => i8);
            if !self.placed {
                send!((); self.window, c"orderFrontRegardless");
                self.placed = true;
            }
        }
    }

    pub fn say(&self, text: &str) {
        // SAFETY: the label is live; the string is made in a pool that is let go right after.
        unsafe {
            let pool = objc_autoreleasePoolPush();
            send!((); self.label, c"setStringValue:", string(text) => Id);
            objc_autoreleasePoolPop(pool);
        }
    }

    /// Let the panel be drawn and the system be answered, for this long.
    pub fn turn(&self, seconds: f64) {
        // SAFETY: AppKit's own loop, on the thread the panel was made on.
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let until = send!(Id; objc_getClass(c"NSDate".as_ptr()),
                c"dateWithTimeIntervalSinceNow:", seconds => f64);
            loop {
                let event = send!(Id; self.app,
                    c"nextEventMatchingMask:untilDate:inMode:dequeue:",
                    u64::MAX => u64, until => Id, NSDefaultRunLoopMode => Id, 1 => i8);
                if event.is_null() {
                    break;
                }
                send!((); self.app, c"sendEvent:", event => Id);
            }
            objc_autoreleasePoolPop(pool);
        }
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        // SAFETY: the window is live until here.
        unsafe {
            send!((); self.window, c"orderOut:", std::ptr::null_mut::<c_void>() => Id);
            send!((); self.window, c"close");
        }
        if self.alone {
            self.turn(0.05);
        }
    }
}

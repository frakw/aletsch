//! aletsch backs up the text of one LINE chat: the one LINE is showing.
//!
//! It looks at LINE's screen the way a screen reader does, moves the chat back to its
//! beginning a part of a screen at a time, and joins what it saw into one transcript. Beside
//! that it takes pictures of the screen and has a reader of text read them, so that what the
//! app told is checked against what the app drew (on a computer), or taken from the picture
//! in the first place (on a phone). Photos, videos and files are not backed up.
//!
//! Each kind of device (Mac, Windows, Android) is one small reader behind the same
//! [`ui::Screen`]; everything else is shared.

pub mod android;
pub mod android_plain;
pub mod check;
pub mod control;
pub mod helper;
pub mod job;
pub mod keep;
pub mod lang;
pub mod line;
pub mod ocr;
pub mod plain;
pub mod shelf;
pub mod sight;
pub mod ui;
pub mod vlm;

#[cfg(windows)]
pub mod cover;
#[cfg(windows)]
pub mod front;
#[cfg(target_os = "macos")]
pub mod ipad;
#[cfg(target_os = "macos")]
pub mod macocr;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
pub mod macpanel;
#[cfg(windows)]
pub mod windows;
// The part of it that needs no Windows is tested on every system.
#[cfg(all(test, not(windows)))]
#[path = "windows/looks.rs"]
mod looks;
#[cfg(windows)]
pub mod winocr;

/// Text with its letters and digits replaced, so that a screen can be shown for diagnosis
/// without showing what the chats say. Punctuation stays: it is what the formats are told by.
pub fn mask(text: &str) -> String {
    let mut out = String::new();
    let mut run = (' ', 0usize);
    for ch in text.chars() {
        let masked = if ch.is_numeric() {
            '9'
        } else if ch.is_alphabetic() {
            if (ch as u32) > 0x2E80 { '字' } else { 'x' }
        } else if ch == '\n' {
            '⏎'
        } else {
            ch
        };
        if masked == run.0 && matches!(masked, 'x' | '字') {
            run.1 += 1;
            if run.1 == 5 {
                out.push('…');
            }
            if run.1 >= 5 {
                continue;
            }
        } else {
            run = (masked, 1);
        }
        out.push(masked);
    }
    out
}

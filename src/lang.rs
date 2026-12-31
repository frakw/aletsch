//! The language aletsch speaks in its window and on the cover: that of the system, until the
//! user chooses one in the window. The choice is kept for the next time.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

/// 0: as the system; 1: Chinese; 2: English.
static CHOSEN: AtomicU8 = AtomicU8::new(0);

/// The language that was chosen, as systems name it; none: as the system.
pub fn chosen() -> Option<&'static str> {
    match CHOSEN.load(Ordering::SeqCst) {
        1 => Some("zh"),
        2 => Some("en"),
        _ => None,
    }
}

fn set(language: &str) {
    let number = match language.trim() {
        "zh" => 1,
        "en" => 2,
        _ => 0,
    };
    CHOSEN.store(number, Ordering::SeqCst);
}

/// Where the choice is kept, in the user's own folder for settings.
fn place() -> Option<PathBuf> {
    let folder = if cfg!(windows) {
        PathBuf::from(std::env::var_os("APPDATA")?)
    } else {
        let home = PathBuf::from(std::env::var_os("HOME")?);
        home.join(if cfg!(target_os = "macos") {
            "Library/Application Support"
        } else {
            ".config"
        })
    };
    Some(folder.join("aletsch").join("language"))
}

/// Take up what was chosen the last time.
pub fn recall() {
    if let Some(language) = place().and_then(|place| std::fs::read_to_string(place).ok()) {
        set(&language);
    }
}

/// Speak this language from now on. Where the choice cannot be kept, it holds for this time.
pub fn choose(chinese: bool) {
    let language = if chinese { "zh" } else { "en" };
    set(language);
    if let Some(place) = place()
        && let Some(folder) = place.parent()
    {
        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::write(&place, language);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_the_languages_there_are_can_be_chosen() {
        super::set("en\n");
        assert_eq!(super::chosen(), Some("en"));
        super::set("something else");
        assert_eq!(super::chosen(), None);
    }
}

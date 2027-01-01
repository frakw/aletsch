//! The backups that lie in a folder: what each holds and how much room it takes, its content to
//! be shown, and its removal.

use anyhow::{Context, Result};
use chrono::NaiveDate;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A backup as it was written (see [`crate::line::Transcript`]), read again.
#[derive(Debug, Clone, Deserialize)]
pub struct Written {
    pub format: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub title: String,
    /// What ended the reading; a word of a later version is none.
    #[serde(default)]
    pub ended: String,
    #[serde(default)]
    pub gaps: usize,
    #[serde(default)]
    pub screens: Option<String>,
    pub lines: Vec<Said>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Said {
    pub date: NaiveDate,
    #[serde(default)]
    pub time: Option<String>,
    /// Empty for the user's own message. None for a notice, and for a message LINE does not
    /// tell the sender of: that one has a time.
    #[serde(default)]
    pub sender: Option<String>,
    pub text: String,
    #[serde(default)]
    pub screens: Vec<String>,
    #[serde(default)]
    pub cut: bool,
}

impl Said {
    pub fn is_notice(&self) -> bool {
        self.sender.is_none() && self.time.is_none()
    }

    pub fn is_own(&self) -> bool {
        self.sender.as_deref() == Some("")
    }
}

/// One backup in the folder.
#[derive(Debug, Clone)]
pub struct Entry {
    /// What its files are called, without what tells them apart.
    pub name: String,
    pub title: String,
    pub source: String,
    pub ended: String,
    pub json: PathBuf,
    pub text: Option<PathBuf>,
    pub page: Option<PathBuf>,
    /// The folder of its screens, and how many are in it.
    pub screens: Option<(PathBuf, usize)>,
    pub written: SystemTime,
    pub messages: usize,
    pub first: Option<NaiveDate>,
    pub last: Option<NaiveDate>,
    /// What all of its files take.
    pub bytes: u64,
}

const BEGINS: &str = "[LINE] ";
const FORMATS: &str = "aletsch-transcript/";

pub fn read(json: &Path) -> Result<Written> {
    let text = std::fs::read_to_string(json)
        .with_context(|| format!("{} could not be read", json.display()))?;
    let written: Written = serde_json::from_str(&text)
        .with_context(|| format!("{} is no backup of this program", json.display()))?;
    anyhow::ensure!(
        written.format.starts_with(FORMATS),
        "{} is no backup of this program",
        json.display()
    );
    Ok(written)
}

/// The backups in a folder, the newest first. What is not one of ours is passed over.
pub fn all(folder: &Path) -> Vec<Entry> {
    let Ok(files) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut entries: Vec<Entry> = files
        .flatten()
        .filter_map(|file| entry(&file.path()))
        .collect();
    entries.sort_by(|a, b| b.written.cmp(&a.written).then(a.name.cmp(&b.name)));
    entries
}

fn entry(json: &Path) -> Option<Entry> {
    let name = json
        .file_name()?
        .to_str()?
        .strip_prefix(BEGINS)?
        .strip_suffix(".json")?
        .to_string();
    let about = std::fs::metadata(json).ok()?;
    let written = read(json).ok()?;
    let folder = json.parent()?;
    let beside = |ending: &str| {
        let path = folder.join(format!("{BEGINS}{name}{ending}"));
        path.is_file().then_some(path)
    };
    let (text, page) = (beside(".txt"), beside(".html"));
    let pictures = folder.join(crate::keep::folder_name(&name));
    let pictures = ours(&pictures).map(|files| (pictures, files));
    let size = |path: &Path| std::fs::metadata(path).map_or(0, |about| about.len());
    let bytes = about.len()
        + [&text, &page]
            .into_iter()
            .flatten()
            .map(|path| size(path))
            .sum::<u64>()
        + pictures
            .iter()
            .flat_map(|(_, files)| files)
            .map(|path| size(path))
            .sum::<u64>();
    Some(Entry {
        title: if written.title.is_empty() {
            name.clone()
        } else {
            written.title
        },
        name,
        source: written.source,
        ended: written.ended,
        json: json.to_path_buf(),
        text,
        page,
        screens: pictures.map(|(folder, files)| (folder, files.len())),
        written: about.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        messages: written
            .lines
            .iter()
            .filter(|line| !line.is_notice())
            .count(),
        first: written.lines.iter().map(|line| line.date).min(),
        last: written.lines.iter().map(|line| line.date).max(),
        bytes,
    })
}

/// The pictures this program wrote into a folder, in their order; none where there is no such
/// folder. A link is not followed: what it leads to is not ours.
fn ours(folder: &Path) -> Option<Vec<PathBuf>> {
    if !std::fs::symlink_metadata(folder).ok()?.is_dir() {
        return None;
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter(|file| file.file_name().to_str().is_some_and(crate::keep::is_ours))
        .map(|file| file.path())
        .collect();
    files.sort();
    Some(files)
}

impl Entry {
    /// The screens that were kept, the oldest first.
    pub fn pictures(&self) -> Vec<PathBuf> {
        self.screens
            .as_ref()
            .and_then(|(folder, _)| ours(folder))
            .unwrap_or_default()
    }

    /// Take the backup away for good: its own files only. A folder that holds something else
    /// besides the screens stays, with that in it.
    pub fn remove(&self) -> Result<()> {
        let gone = |path: &Path| match std::fs::remove_file(path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                Err(error).with_context(|| format!("{} could not be deleted", path.display()))
            }
            _ => Ok(()),
        };
        for picture in self.pictures() {
            gone(&picture)?;
        }
        if let Some((folder, _)) = &self.screens {
            let _ = std::fs::remove_dir(folder);
        }
        for path in [&self.page, &self.text].into_iter().flatten() {
            gone(path)?;
        }
        // Last: as long as it is there the backup stands in the list, and can be tried again.
        gone(&self.json)
    }
}

/// A size in words.
pub fn size(bytes: u64) -> String {
    match bytes {
        0..1_000_000 => format!("{} KB", bytes.div_ceil(1000)),
        1_000_000..1_000_000_000 => format!("{:.1} MB", bytes as f64 / 1e6),
        _ => format!("{:.1} GB", bytes as f64 / 1e9),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("aletsch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    const WRITTEN: &str = r#"{"format":"aletsch-transcript/2","source":"line-mac","title":"A/B",
        "reached_start":false,"ended":"stopped","read_back_to":"2026-03-01","gaps":0,
        "lines":[{"date":"2026-03-01","text":"Alice joined"},
        {"date":"2026-03-01","time":"09:00","sender":"Alice","text":"hello","screens":["0001.png"]},
        {"date":"2026-03-02","time":"09:01","sender":"","text":"hi"},
        {"date":"2026-03-02","time":"09:02","sender":null,"text":"who"}]}"#;

    #[test]
    fn the_backups_of_a_folder_are_told_and_nothing_else() {
        let at = folder("shelf");
        std::fs::write(at.join("[LINE] A_B.json"), WRITTEN).unwrap();
        std::fs::write(at.join("[LINE] A_B.txt"), "text").unwrap();
        std::fs::write(at.join("[LINE] other.json"), r#"{"format":"x","lines":[]}"#).unwrap();
        std::fs::write(at.join("[LINE] broken.json"), "{").unwrap();
        std::fs::write(at.join("notes.json"), WRITTEN).unwrap();
        let all = all(&at);
        assert_eq!(all.len(), 1);
        let one = &all[0];
        assert_eq!((one.title.as_str(), one.messages), ("A/B", 3));
        assert_eq!(one.first.unwrap().to_string(), "2026-03-01");
        assert_eq!(one.last.unwrap().to_string(), "2026-03-02");
        assert_eq!(one.bytes, WRITTEN.len() as u64 + 4);
        assert!(one.screens.is_none() && one.text.is_some() && one.page.is_none());
        let lines = read(&one.json).unwrap().lines;
        assert!(lines[0].is_notice() && lines[2].is_own());
        assert!(!lines[3].is_notice() && lines[3].sender.is_none());
        std::fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn what_is_written_is_read_again_the_same() {
        let line = crate::line::Line {
            date: NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            time: Some("09:00".to_string()),
            sender: None,
            text: "t".to_string(),
            seen: Some(90),
            screens: vec!["0001.png".to_string()],
            cut: true,
        };
        let said: Said = serde_json::from_str(&serde_json::to_string(&line).unwrap()).unwrap();
        assert_eq!(
            (
                said.date,
                said.time,
                said.sender,
                said.text,
                said.screens,
                said.cut
            ),
            (
                line.date,
                line.time,
                line.sender,
                line.text,
                line.screens,
                line.cut
            )
        );
    }

    #[test]
    fn a_backup_is_removed_with_its_own_files_only() {
        let at = folder("removed");
        for name in ["A_B", "A_B (2)"] {
            std::fs::write(at.join(format!("[LINE] {name}.json")), WRITTEN).unwrap();
            std::fs::write(at.join(format!("[LINE] {name}.txt")), "text").unwrap();
            std::fs::write(at.join(format!("[LINE] {name}.html")), "page").unwrap();
            let screens = at.join(format!("[LINE] {name} screens"));
            std::fs::create_dir(&screens).unwrap();
            std::fs::write(screens.join("0001.png"), "picture").unwrap();
        }
        // Something the user put there.
        std::fs::write(at.join("[LINE] A_B screens/mine.txt"), "mine").unwrap();
        let entries = all(&at);
        assert_eq!(entries.len(), 2);
        let one = entries.iter().find(|one| one.name == "A_B").unwrap();
        assert_eq!(one.pictures().len(), 1);
        one.remove().unwrap();
        let mut left: Vec<String> = std::fs::read_dir(&at)
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(
            left,
            [
                "[LINE] A_B (2) screens",
                "[LINE] A_B (2).html",
                "[LINE] A_B (2).json",
                "[LINE] A_B (2).txt",
                "[LINE] A_B screens",
            ]
        );
        assert!(at.join("[LINE] A_B screens/mine.txt").exists());
        assert!(!at.join("[LINE] A_B screens/0001.png").exists());
        let other = entries.iter().find(|one| one.name != "A_B").unwrap();
        other.remove().unwrap();
        assert!(!at.join("[LINE] A_B (2) screens").exists());
        std::fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn a_size_is_told_in_words() {
        assert_eq!(size(1), "1 KB");
        assert_eq!(size(2_340_000), "2.3 MB");
        assert_eq!(size(7_200_000_000), "7.2 GB");
    }
}

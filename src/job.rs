//! One run of a backup, started and watched from outside: by the command line or a window.

use crate::control::Control;
use crate::line::{Ended, Options, Progress, Reader, Transcript, as_export};
use crate::ocr::Recognizer;
use crate::ui::{Frame, Screen};
use anyhow::{Context, Result};
use chrono::NaiveDate;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What to back up and how.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Read LINE on an Android device reached through `adb` (empty: the only one connected),
    /// not the LINE app of this computer.
    pub android: Option<String>,
    /// Read LINE on an iPad connected to this Mac (empty: the only one connected).
    pub ipad: Option<String>,
    /// With `ipad`: Xcode may make a certificate with the user's Apple account and register the
    /// iPad there.
    pub ipad_setup: bool,
    /// The folder the backup is written to.
    pub out: PathBuf,
    pub since: Option<NaiveDate>,
    /// The name the user's own messages are written under in the text file.
    pub me: String,
    /// `system`, the address of a recognition service, or `off`.
    pub ocr: String,
    pub languages: String,
    pub minutes: Option<u64>,
    /// What tells the chat on an Android device: `tree` (what the app tells of its screen,
    /// checked by pictures) or `picture` (pictures of the screen alone).
    pub source: String,
    /// With `--source picture`: a chat whose background is not of one colour is given this
    /// one of LINE's colours through LINE itself (the screens of the app on an Android
    /// device, its window on a computer), then read.
    pub plain_background: Option<crate::android_plain::Colour>,
    /// Tell what kind of chat it is (LINE on this computer, `--source tree`).
    pub kind: bool,
    /// Leave the chat out if it is an official account (implies `kind`).
    pub no_official: bool,
    /// Read an official account from pictures of LINE's window all the same: without
    /// this it is left out there.
    pub with_official: bool,
    /// Keep the screens the chat was read from beside the transcript, with a page to look
    /// at both.
    pub keep_screens: bool,
    /// Show nothing over LINE's window while it is read (LINE on this computer).
    pub no_panel: bool,
    /// Begin with the cover over LINE shrunk to its bar, so that the reading can be watched.
    pub watch: bool,
    /// Read LINE where it is in nobody's way: on a second screen of the Android device that
    /// nobody sees, or in its window behind the others on a Mac.
    pub background: bool,
    /// Only try whether the chat can be read, for some seconds: nothing is written.
    pub trial: bool,
}

/// How long a trial reads.
const TRIAL: Duration = Duration::from_secs(15);

impl Default for Settings {
    fn default() -> Self {
        Self {
            android: None,
            ipad: None,
            ipad_setup: false,
            out: PathBuf::from("."),
            since: None,
            me: "我".to_string(),
            ocr: "system".to_string(),
            languages: "chi_tra+eng".to_string(),
            minutes: None,
            source: "tree".to_string(),
            plain_background: None,
            kind: false,
            no_official: false,
            with_official: false,
            keep_screens: false,
            no_panel: false,
            watch: false,
            background: false,
            trial: false,
        }
    }
}

impl Settings {
    /// Whether the reading shows itself over LINE's window: not where that is behind others.
    pub fn covers(&self) -> bool {
        let behind = self.background && self.android.is_none();
        !self.no_panel && !behind && self.ipad.is_none()
    }
}

fn recognizer(how: &str, languages: &str) -> Result<Option<Box<dyn Recognizer>>> {
    let how = how.trim();
    if how.eq_ignore_ascii_case("off") {
        return Ok(None);
    }
    if how.starts_with("http://") || how.starts_with("https://") {
        return Ok(Some(Box::new(crate::vlm::VisionModel::new(how)?)));
    }
    if how.eq_ignore_ascii_case("system") {
        #[cfg(target_os = "macos")]
        return Ok(Some(Box::new(crate::macocr::Vision::new(languages)?)));
        #[cfg(windows)]
        return Ok(Some(Box::new(crate::winocr::System::new(languages)?)));
    }
    let _ = languages;
    anyhow::bail!(
        "`--ocr {how}` is not known here: `system` (on a Mac or on Windows), the address of a \
         recognition service (http://host:port), or `off`"
    )
}

/// Where a run stands, shared between the reading and what shows it.
#[derive(Default, Clone, Copy)]
pub struct Status {
    pub progress: Progress,
    /// LINE's window and its list of messages, once found.
    pub window: Option<(Frame, Frame)>,
}

/// What a run came to.
pub struct Outcome {
    pub transcript: Transcript,
    pub text: PathBuf,
    pub json: PathBuf,
    /// Characters the app told and the picture showed too, of how many.
    pub agreed: Option<(usize, usize)>,
    pub reader: String,
    /// The screens that were kept, where that was wanted.
    pub kept: Option<crate::keep::Kept>,
}

/// A name for a file from the title of a chat.
pub(crate) fn file_name(title: &str) -> String {
    let name: String = title
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let name = name.trim().trim_matches('.').to_string();
    if name.is_empty() {
        "chat".to_string()
    } else {
        name
    }
}

/// The name a backup of this chat is written under: one that nothing in the folder has yet. An
/// earlier backup may hold more than the new one, or be of another chat with the same title, so
/// it is never written over.
pub(crate) fn free_name(out: &std::path::Path, title: &str) -> String {
    let name = file_name(title);
    let taken = |name: &str| {
        [".txt", ".json", ".html", " screens"]
            .iter()
            .any(|ending| out.join(format!("[LINE] {name}{ending}")).exists())
    };
    let mut free = name.clone();
    let mut nth = 2;
    while taken(&free) {
        free = format!("{name} ({nth})");
        nth += 1;
    }
    free
}

/// Pictures kept in a folder to be read in place of a device (`ALETSCH_REPLAY`), in the order
/// of their names, the newest end of the chat first. `ALETSCH_REPLAY_KIND` says what they
/// are of: `desk` or `desk:1.25` (LINE's window on a computer, and how much larger than at
/// 100 % it is drawn) or `phone:420:128` (dots to the inch, and the height of the bar at the
/// top); `ALETSCH_REPLAY_TODAY` the day they were taken on. `ALETSCH_REPLAY_ORDER=taken` says
/// that they are every look of one reading in the order it took them, the looks after a move
/// back among them: see [`crate::sight::Replay::in_the_order_taken`].
pub fn kept_pictures() -> Result<Option<crate::sight::Replay>> {
    let Some(folder) = std::env::var_os("ALETSCH_REPLAY") else {
        return Ok(None);
    };
    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
        .with_context(|| format!("the folder {} could not be read", folder.display()))?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|ending| ending == "png"))
        .collect();
    files.sort();
    let kind = std::env::var("ALETSCH_REPLAY_KIND").unwrap_or_else(|_| "desk".to_string());
    let today = match std::env::var("ALETSCH_REPLAY_TODAY") {
        Ok(day) => day.trim().parse()?,
        Err(_) => chrono::Local::now().date_naive(),
    };
    let replay = crate::sight::Replay::new(files, kind_of(&kind)?, today);
    let taken = std::env::var("ALETSCH_REPLAY_ORDER").is_ok_and(|order| order.trim() == "taken");
    Ok(Some(if taken {
        replay.in_the_order_taken()
    } else {
        replay
    }))
}

/// What kept pictures are of, as it is written (see [`kept_pictures`]).
pub fn kind_of(kind: &str) -> Result<crate::sight::Kind> {
    let mut parts = kind.trim().split(':');
    let number = |part: Option<&str>, or: f64| -> Result<f64> {
        Ok(match part {
            Some(part) => part.trim().parse()?,
            None => or,
        })
    };
    match parts.next() {
        Some("desk") => Ok(crate::sight::Kind::Desk(number(parts.next(), 1.0)?)),
        Some("phone") => Ok(crate::sight::Kind::Phone(crate::sight::Metrics {
            density: number(parts.next(), 420.0)?,
            status_bar: number(parts.next(), 63.0)? as usize,
        })),
        _ => anyhow::bail!("pictures are of `desk` or of `phone`, not of `{kind}`"),
    }
}

/// What reads the pictures, as `--ocr` names it.
pub fn reader_of_pictures(how: &str, languages: &str) -> Result<Option<Box<dyn Recognizer>>> {
    recognizer(how, languages)
}

fn read(cli: &Settings, control: Arc<Control>, status: Arc<Mutex<Status>>) -> Result<Outcome> {
    let by_sight = cli.source.trim().eq_ignore_ascii_case("picture");
    let Some(colour) = cli.plain_background else {
        return read_once(cli, control, status);
    };
    if !by_sight {
        anyhow::bail!(
            "`--plain-background` gives a chat a colour when `--source picture` finds its \
             background not to be of one colour (on an Android device, or in LINE's \
             window on this computer). To give the open chat a colour before reading it another way, run \
             `aletsch background`"
        );
    }
    // In LINE's window on this computer the chat is given its colour while it is judged:
    // see `Glass::make_plain`.
    let Some(serial) = cli.android.as_ref() else {
        return read_once(cli, control, status);
    };
    match read_once(cli, Arc::clone(&control), Arc::clone(&status)) {
        // The one place a chat is refused for its background: here it is given a colour,
        // once, and judged and read again.
        Err(refused) if refused.downcast_ref::<crate::sight::NotPlain>().is_some() => {
            let serial = (!serial.is_empty()).then(|| serial.clone());
            let mut phone = crate::android::AndroidLine::connect(serial)?;
            let set = crate::android_plain::make_plain(&mut phone, colour)?;
            eprintln!(
                "aletsch: the background of this chat was not of one colour; it is now \
                 #{:02x}{:02x}{:02x}, number {} of the {} colours of one colour LINE's screen \
                 showed",
                set.colour[0], set.colour[1], set.colour[2], set.nth, set.of
            );
            drop(phone);
            read_once(cli, control, status)
        }
        other => other,
    }
}

fn read_once(cli: &Settings, control: Arc<Control>, status: Arc<Mutex<Status>>) -> Result<Outcome> {
    let recognizer = match &cli.ipad {
        Some(_) => None,
        None => recognizer(&cli.ocr, &cli.languages)?,
    };
    let by_sight = match cli.source.trim().to_lowercase().as_str() {
        "tree" | "" => false,
        "picture" => true,
        other => anyhow::bail!(
            "`--source {other}` is not known: `tree` (what the app tells of its \
             screen) or `picture` (pictures of the screen alone)"
        ),
    };
    if cli.ipad.is_some() {
        refuse_for_ipad(cli, by_sight)?;
    }
    if cli.background && by_sight {
        anyhow::bail!("--in-background works with `--source tree` only");
    }
    if cli.background && cli.android.is_none() {
        if cfg!(not(target_os = "macos")) {
            anyhow::bail!(
                "--in-background is for --android and for LINE for Mac. LINE for Windows is \
                 read behind other windows as it is"
            );
        }
        if cli.keep_screens {
            anyhow::bail!(
                "--keep-screens does not work with --in-background on a Mac: LINE does not \
                 draw its window while others cover it"
            );
        }
        if asks_kind(cli, false) {
            anyhow::bail!(
                "--in-background cannot tell the kind of the chat on a Mac: for that LINE's \
                 window has to come to the front"
            );
        }
    }
    let second = (cli.background && cli.android.is_some())
        .then(|| Arc::new(std::sync::atomic::AtomicI32::new(0)));
    let no_reader = "`--source picture` reads the chat from pictures of the screen, and \
                     needs a recognition service to read them: --ocr http://host:port";
    let kept = if by_sight { kept_pictures()? } else { None };
    // Pictures kept in files are read without the device they came from.
    let replayed = kept.is_some();
    // LINE's own window on this computer, read from pictures of it: the kind of the chat is
    // still told by the tabs over the list of chats.
    let window = by_sight
        && kept.is_none()
        && cli.android.is_none()
        && cfg!(any(windows, target_os = "macos"));
    let kind = if asks_kind(cli, window) {
        kind_of_open_chat(cli, by_sight && !window)?
    } else {
        None
    };
    if kind == Some(crate::plain::ChatKind::Official) {
        if cli.no_official {
            anyhow::bail!(
                "This chat is an official account, and official accounts were to be left out \
                 (--no-official): nothing was read"
            );
        }
        if window && !cli.with_official {
            anyhow::bail!(
                "This chat is an official account, and `--source picture` leaves official \
                 accounts out: their cards and announcements are not read well from pictures \
                 yet, and came out without their times. Nothing was read. Read it with \
                 `--source tree`, or try it from pictures all the same with `--with-official`"
            );
        }
    }
    let (mut screen, source, check): (Box<dyn Screen>, &str, Option<Box<dyn Recognizer>>) =
        match &cli.android {
            _ if kept.is_some() => {
                let kept = kept.context("kept pictures")?;
                let recognizer = recognizer.context(no_reader)?;
                let source = if cli.android.is_some() {
                    "line-android"
                } else {
                    "line-windows"
                };
                (
                    Box::new(crate::sight::Sight::new(kept, recognizer)),
                    source,
                    None,
                )
            }
            Some(serial) => {
                let serial = (!serial.is_empty()).then(|| serial.clone());
                let mut phone = crate::android::AndroidLine::connect(serial)?;
                if let Some(second) = &second {
                    phone = phone.on_second_screen(Arc::clone(second));
                }
                match recognizer {
                    // The pictures alone: nothing the app tells of its screen is asked for.
                    Some(recognizer) if by_sight => (
                        Box::new(crate::sight::SightPhone::new(phone, recognizer)),
                        "line-android",
                        None,
                    ),
                    None if by_sight => anyhow::bail!(no_reader),
                    // The app tells the chat, and the picture is what it is checked by.
                    Some(recognizer) => (
                        Box::new(crate::ocr::HybridPhone::new(phone, recognizer)),
                        "line-android",
                        None,
                    ),
                    None => (Box::new(phone), "line-android", None),
                }
            }
            None if cli.ipad.is_some() => (ipad(cli)?, "line-ipad", None),
            None if by_sight => {
                let (screen, source) =
                    desktop_by_sight(recognizer.context(no_reader)?, cli.plain_background)?;
                (screen, source, None)
            }
            None => {
                let (screen, source) = desktop(cli.background)?;
                // LINE does not draw a window that is covered: a picture of it would show
                // what was there before.
                let recognizer = recognizer.filter(|_| !cli.background);
                (screen, source, recognizer)
            }
        };
    let reader_name = match &check {
        Some(recognizer) => format!(
            "{}, checked by {}",
            screen.describe(),
            recognizer.describe()
        ),
        None => screen.describe(),
    };
    let options = Options {
        since: cli.since,
        limit: if cli.trial {
            Some(TRIAL)
        } else {
            cli.minutes.map(|minutes| Duration::from_secs(minutes * 60))
        },
    };
    let for_progress = Arc::clone(&status);
    let for_window = Arc::clone(&status);
    let mut reader = Reader::new(screen.as_mut(), source, options, control)
        .on_progress(move |progress| {
            if let Ok(mut status) = for_progress.lock() {
                status.progress = progress;
            }
        })
        .on_window(move |window, messages| {
            if let Ok(mut status) = for_window.lock() {
                status.window = Some((window, messages));
            }
        });
    if let Some(recognizer) = check {
        reader = reader.check_with(recognizer);
    }
    let device = cli.android.as_ref().filter(|_| !replayed);
    if let Some(beside) = watched(device, |serial| {
        let phone = crate::android::AndroidLine::connect(serial)?;
        Ok(match &second {
            Some(second) => Box::new(phone.on_second_screen(Arc::clone(second))),
            None => Box::new(phone),
        })
    }) {
        reader = reader.beside(beside);
    }
    if cli.keep_screens && !cli.trial {
        reader = reader.keep_screens(crate::keep::Keeper::new(&cli.out));
    }
    let read = reader.read_open_chat();
    let mut keeper = reader.keeper();
    // What was kept until a reading broke off stays, and the user is told where it is: it is
    // readable chat content.
    let left = |keeper: &mut Option<crate::keep::Keeper>, error: anyhow::Error| match keeper
        .as_mut()
        .and_then(crate::keep::Keeper::broken_off)
    {
        Some(folder) => error.context(format!(
            "The reading broke off. The screens kept until then are in {}",
            folder.display()
        )),
        None => error,
    };
    let mut transcript = match read {
        Ok(transcript) => transcript,
        Err(error) => return Err(left(&mut keeper, error)),
    };
    transcript.kind = kind;
    if let Some(trouble) = reader.trouble() {
        eprintln!(
            "aletsch: the reading broke off, and what was read until then is kept: {trouble:#}"
        );
    }
    // Pictures that showed nothing readable are no sign of an empty chat: a chat read from
    // them with nothing found was not understood, and is not written as if it were whole.
    if by_sight && transcript.lines.is_empty() {
        let error = anyhow::anyhow!(
            "Nothing could be read from the pictures of this chat: its looks (theme, font \
             size, wallpaper) are not understood by `--source picture` yet. Read it with \
             `--source tree`"
        );
        return Err(left(&mut keeper, error));
    }
    let agreed = reader
        .agreement()
        .filter(|agreement| agreement.characters > 0)
        .filter(|_| cli.trial || !transcript.lines.is_empty())
        .map(|agreement| (agreement.found, agreement.characters));
    drop(reader);

    if cli.trial {
        return Ok(Outcome {
            transcript,
            text: PathBuf::new(),
            json: PathBuf::new(),
            agreed,
            reader: reader_name,
            kept: None,
        });
    }
    // A chat of which messages were read, but none could be written, is not given out as read.
    let seen = status.lock().map_or(0, |status| status.progress.messages);
    if transcript.lines.is_empty() && seen > 0 {
        let error = anyhow::anyhow!(
            "{seen} messages were read, but not the day they are of, so nothing was saved. Read \
             on for longer, or scroll the chat in LINE a little and try again"
        );
        return Err(left(&mut keeper, error));
    }
    std::fs::create_dir_all(&cli.out)
        .with_context(|| format!("the folder {} could not be made", cli.out.display()))?;
    // (The screens were given their name when the reading began, and the transcript tells it.)
    let name = match &keeper {
        Some(keeper) => keeper.name().to_string(),
        None => free_name(&cli.out, &transcript.title),
    };
    let text = cli.out.join(format!("[LINE] {name}.txt"));
    let json = cli.out.join(format!("[LINE] {name}.json"));
    std::fs::write(&text, as_export(&transcript, &cli.me))?;
    std::fs::write(&json, serde_json::to_string_pretty(&transcript)?)?;
    let kept = match &mut keeper {
        Some(keeper) => Some(keeper.finish(&transcript, &cli.me).context(
            "The transcript is written, but its screens could not all be put beside it",
        )?),
        None => None,
    };
    Ok(Outcome {
        transcript,
        text,
        json,
        agreed,
        reader: reader_name,
        kept,
    })
}

/// What cannot be had of an iPad is said before anything is begun.
fn refuse_for_ipad(cli: &Settings, by_sight: bool) -> Result<()> {
    let wanted = [
        (cli.android.is_some(), "--android"),
        (by_sight, "--source picture"),
        (cli.background, "--in-background"),
        (cli.keep_screens, "--keep-screens"),
        (cli.kind, "--chat-kind"),
        (cli.no_official, "--no-official"),
    ];
    match wanted.iter().find(|(wanted, _)| *wanted) {
        Some((_, option)) => anyhow::bail!("{option} does not work with --ipad"),
        None => Ok(()),
    }
}

fn ipad(cli: &Settings) -> Result<Box<dyn Screen>> {
    #[cfg(target_os = "macos")]
    {
        let id = cli.ipad.as_deref().unwrap_or_default();
        Ok(Box::new(crate::ipad::PadLine::connect(id, cli.ipad_setup)?))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = cli;
        anyhow::bail!("--ipad works only on a Mac with Xcode")
    }
}

fn desktop(background: bool) -> Result<(Box<dyn Screen>, &'static str)> {
    #[cfg(not(target_os = "macos"))]
    let _ = background;
    #[cfg(target_os = "macos")]
    {
        let mut line = crate::macos::MacLine::connect()?;
        if background {
            line = line.behind()?;
        }
        Ok((Box::new(line), "line-mac"))
    }
    #[cfg(windows)]
    {
        Ok((
            Box::new(crate::windows::WinLine::connect()?),
            "line-windows",
        ))
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        anyhow::bail!("LINE has no app for this system. Read LINE on an Android device (--android)")
    }
}

/// What tells of LINE's memory while the chat is read: a second connection to the device, where
/// there is one. The chat can be read without it, so where it fails that is only said.
fn watched(
    device: Option<&String>,
    connect: impl FnOnce(Option<String>) -> Result<Box<dyn crate::line::Beside>>,
) -> Option<Box<dyn crate::line::Beside>> {
    let serial = device?;
    connect((!serial.is_empty()).then(|| serial.clone()))
        .inspect_err(|error| {
            eprintln!(
                "aletsch: LINE's memory is not watched during this reading (no second \
                 connection to the device: {error:#}); of a very long chat LINE may use up \
                 its memory and close"
            );
        })
        .ok()
}

/// Whether the kind of the open chat is asked for before it is read: where that was wanted,
/// and where LINE's window is read from pictures, which leaves official accounts out.
fn asks_kind(cli: &Settings, window_by_sight: bool) -> bool {
    cli.kind || cli.no_official || (window_by_sight && !cli.with_official)
}

/// What kind of chat LINE's window shows, as LINE itself sorts its chats.
fn kind_of_open_chat(cli: &Settings, by_sight: bool) -> Result<Option<crate::plain::ChatKind>> {
    let how = "What kind a chat is (--chat-kind, --no-official) is told by what LINE's window \
               on a computer tells of itself";
    if cli.android.is_some() {
        anyhow::bail!("{how}: not on an Android device");
    }
    if by_sight {
        anyhow::bail!("{how}: not from pictures of an Android device or kept in files");
    }
    #[cfg(any(windows, target_os = "macos"))]
    {
        #[cfg(windows)]
        let kind = crate::windows::WinLine::connect()?.kind_of_open_chat()?;
        #[cfg(target_os = "macos")]
        let kind = crate::macos::MacLine::connect()?.kind_of_open_chat()?;
        if kind.is_none() && cli.no_official {
            anyhow::bail!(
                "What kind this chat is could not be told (no tab over the chat list shows \
                 it, or more than one does), and official accounts were to be left out \
                 (--no-official): nothing was read"
            );
        }
        if kind.is_none() && !cli.kind {
            eprintln!(
                "aletsch: what kind this chat is could not be told (no tab over the chat \
                 list shows it, or more than one does); it is read as it is"
            );
        }
        Ok(kind)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        anyhow::bail!("{how}: not on this system")
    }
}

/// LINE's window on this computer, read from pictures of it alone.
fn desktop_by_sight(
    recognizer: Box<dyn Recognizer>,
    plain: Option<crate::android_plain::Colour>,
) -> Result<(Box<dyn Screen>, &'static str)> {
    #[cfg(windows)]
    {
        let plain = plain.map(crate::plain::Swatch::try_from).transpose()?;
        let glass =
            crate::windows::WinGlass::new(crate::windows::WinLine::connect()?).making_plain(plain);
        Ok((
            Box::new(crate::sight::Sight::new(glass, recognizer)),
            "line-windows",
        ))
    }
    #[cfg(target_os = "macos")]
    {
        let plain = plain.map(crate::plain::Swatch::try_from).transpose()?;
        Ok((
            Box::new(crate::sight::Sight::new(
                crate::macos::MacGlass::connect()?.making_plain(plain),
                recognizer,
            )),
            "line-mac",
        ))
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = (recognizer, plain);
        anyhow::bail!(
            "`--source picture` reads LINE on an Android device (--android), LINE for \
             Windows or LINE for Mac"
        )
    }
}

/// A run that goes on by itself until it is done or asked to end.
pub struct Job {
    control: Arc<Control>,
    status: Arc<Mutex<Status>>,
    worker: Option<std::thread::JoinHandle<Result<Outcome>>>,
}

impl Job {
    pub fn start(settings: Settings) -> Self {
        let control = Arc::new(Control::default());
        control.hide_cover(settings.watch);
        if !settings.covers() {
            control.without_cover();
        }
        let status = Arc::new(Mutex::new(Status::default()));
        let worker = {
            let (control, status) = (Arc::clone(&control), Arc::clone(&status));
            std::thread::spawn(move || read(&settings, control, status))
        };
        Self {
            control,
            status,
            worker: Some(worker),
        }
    }

    /// What the cover over LINE shows, and what its buttons act on.
    pub fn control(&self) -> Arc<Control> {
        Arc::clone(&self.control)
    }

    /// End the run; what was read is kept and written.
    pub fn stop(&self) {
        self.control.want_stop();
    }

    pub fn stopping(&self) -> bool {
        self.control.stopping()
    }

    pub fn status(&self) -> Status {
        self.status.lock().map(|status| *status).unwrap_or_default()
    }

    pub fn finished(&self) -> bool {
        self.worker
            .as_ref()
            .is_none_or(|worker| worker.is_finished())
    }

    /// What the run came to; waits for it if it still goes.
    pub fn outcome(&mut self) -> Result<Outcome> {
        self.worker
            .take()
            .context("the run was asked for its outcome twice")?
            .join()
            .map_err(|_| anyhow::anyhow!("the reading broke off"))?
    }
}

fn size(bytes: usize) -> String {
    format!("{:.1} MB", bytes as f64 / 1e6)
}

/// What a finished run is to tell the user, line by line.
pub fn report(outcome: &Outcome, chinese: bool) -> Vec<String> {
    let transcript = &outcome.transcript;
    let days = match (transcript.lines.first(), transcript.lines.last()) {
        (Some(first), Some(last)) => format!("{} – {}", first.date, last.date),
        _ => "—".to_string(),
    };
    let seen = |least: u8| {
        transcript
            .lines
            .iter()
            .filter(|line| line.seen.is_some_and(|seen| seen < least))
            .count()
    };
    let (checked, doubtful) = (seen(101), seen(50));
    let cut = transcript.lines.iter().filter(|line| line.cut).count();
    let mut lines = Vec::new();
    if chinese {
        lines.push(format!("讀取方式：{}", outcome.reader));
        if let Some(kind) = transcript.kind {
            lines.push(format!("聊天種類：{}", kind.name(true)));
        }
        lines.push(format!(
            "訊息與通知：{} 則（{days}）",
            transcript.lines.len()
        ));
        lines.push(format!(
            "是否讀到聊天開頭：{}",
            match (transcript.ended.why(true), transcript.read_back_to) {
                (None, _) => "是".to_string(),
                (Some(why), Some(day)) if transcript.ended == Ended::ThisComputer => {
                    format!("不知道，往回讀到 {day}（{why}）")
                }
                (Some(why), Some(day)) => format!("否，不完整，只往回讀到 {day}（{why}）"),
                (Some(why), None) => format!("否，不完整（{why}）"),
            }
        ));
        if transcript.gaps > 0 {
            lines.push(format!(
                "接不上的地方：{} 處，那裡可能少了訊息",
                transcript.gaps
            ));
        }
        if cut > 0 {
            lines.push(format!(
                "只有開頭的訊息：{cut} 則，LINE 在畫面上沒有顯示全文（JSON 內 cut 欄位）"
            ));
        }
        if let Some((found, all)) = outcome.agreed {
            lines.push(format!(
                "畫面對照：{checked} 則訊息對照過，文字相符 {:.1}%，其中 {doubtful} 則相符不到一半（JSON 內 seen 欄位）",
                found as f64 * 100.0 / all as f64
            ));
        }
        lines.push(format!("文字檔：{}", outcome.text.display()));
        lines.push(format!("JSON：{}", outcome.json.display()));
        if let Some(kept) = &outcome.kept {
            lines.push(format!("對照頁（用瀏覽器打開）：{}", kept.page.display()));
            lines.push(format!(
                "畫面：{} 張，共 {}，在 {}。這些是看得懂的聊天內容；不要了就刪掉這個資料夾和對照頁",
                kept.pictures,
                size(kept.bytes),
                kept.folder.display()
            ));
            if kept.failed > 0 {
                lines.push(format!(
                    "有 {} 張畫面沒有存成：{}",
                    kept.failed,
                    kept.error.as_deref().unwrap_or("")
                ));
            }
        }
    } else {
        lines.push(format!("Read by: {}", outcome.reader));
        if let Some(kind) = transcript.kind {
            lines.push(format!("Kind of chat: {}", kind.name(false)));
        }
        lines.push(format!(
            "Messages and notices: {} ({days})",
            transcript.lines.len()
        ));
        lines.push(format!(
            "Reached the beginning of the chat: {}",
            match (transcript.ended.why(false), transcript.read_back_to) {
                (None, _) => "yes".to_string(),
                (Some(why), Some(day)) if transcript.ended == Ended::ThisComputer => {
                    format!("not known, read back to {day} ({why})")
                }
                (Some(why), Some(day)) => format!("no, incomplete, read back to {day} ({why})"),
                (Some(why), None) => format!("no, incomplete ({why})"),
            }
        ));
        if transcript.gaps > 0 {
            lines.push(format!(
                "Places that could not be joined: {}; messages may be missing there",
                transcript.gaps
            ));
        }
        if cut > 0 {
            lines.push(format!(
                "Messages with only their beginning: {cut}; LINE did not show the rest (`cut` in the JSON)"
            ));
        }
        if let Some((found, all)) = outcome.agreed {
            lines.push(format!(
                "Against the screen: {checked} messages checked, {:.1}% of their text agrees, {doubtful} agree less than half (`seen` in the JSON)",
                found as f64 * 100.0 / all as f64
            ));
        }
        lines.push(format!("Text: {}", outcome.text.display()));
        lines.push(format!("JSON: {}", outcome.json.display()));
        if let Some(kept) = &outcome.kept {
            lines.push(format!(
                "Page to look at both (open it in a browser): {}",
                kept.page.display()
            ));
            lines.push(format!(
                "Screens: {} pictures, {}, in {}. They are readable chat content; delete this folder and the page when you no longer want them",
                kept.pictures,
                size(kept.bytes),
                kept.folder.display()
            ));
            if kept.failed > 0 {
                lines.push(format!(
                    "{} screens could not be saved: {}",
                    kept.failed,
                    kept.error.as_deref().unwrap_or("")
                ));
            }
        }
    }
    lines
}

/// What a trial came to: whether anything was read, and a few lines on it. `seen` is how many
/// messages were read on the way: so short a reading may not come to a day, and messages whose
/// day is not known are not in the transcript.
pub fn trial_report(outcome: &Outcome, seen: usize, chinese: bool) -> (bool, Vec<String>) {
    let messages = outcome
        .transcript
        .lines
        .iter()
        .filter(|line| line.time.is_some())
        .count()
        .max(seen);
    let good = messages > 0;
    let mut told = vec![match (good, chinese) {
        (true, true) => format!("讀到 {} 則訊息。", crate::helper::grouped(messages)),
        (true, false) => format!("{} messages were read.", crate::helper::grouped(messages)),
        (false, true) => "沒有讀到訊息。請確認 LINE 開著要備份的聊天。".to_string(),
        (false, false) => {
            "No message was read. Make sure LINE shows the chat to back up.".to_string()
        }
    }];
    if let Some((found, of)) = outcome.agreed {
        let percent = found * 100 / of.max(1);
        told.push(if chinese {
            format!("和畫面截圖對照，{percent}% 的字相符。")
        } else {
            format!("{percent}% of the characters agree with the picture of the screen.")
        });
    }
    told.push(if chinese {
        "這次只是試讀，沒有存下任何內容。".to_string()
    } else {
        "This was only a trial: nothing was saved.".to_string()
    });
    (good, told)
}

/// One line of where a run stands.
pub fn progress_line(progress: Progress, chinese: bool) -> String {
    if progress.rows == 0 {
        return (if chinese {
            "正在準備…"
        } else {
            "Getting ready…"
        })
        .to_string();
    }
    // (Not before a day was reached.)
    let back_to = progress
        .oldest
        .map(|day| {
            let day = day.format("%Y-%m-%d");
            if chinese {
                format!("，讀到 {day}")
            } else {
                format!(", back to {day}")
            }
        })
        .unwrap_or_default();
    let messages = crate::helper::grouped(progress.messages);
    let checked = match (progress.checked, chinese) {
        (0, _) => String::new(),
        (checked, true) => format!("，已核對 {checked} 則"),
        (checked, false) => format!(", {checked} checked against the screen"),
    };
    if chinese {
        format!("已讀 {messages} 則訊息{back_to}{checked}")
    } else {
        format!("{messages} messages read{back_to}{checked}")
    }
}

/// Whether the user reads Chinese first.
pub fn chinese() -> bool {
    if let Some(language) = crate::lang::chosen() {
        return language == "zh";
    }
    #[cfg(target_os = "macos")]
    {
        crate::macpanel::reads_chinese()
    }
    #[cfg(windows)]
    {
        // The language Windows itself is shown in, as the cover over LINE goes by.
        // SAFETY: a plain call without arguments.
        unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() & 0x3ff == 0x04 }
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        std::env::var("LANG").is_ok_and(|lang| lang.starts_with("zh"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Quiet;
    impl crate::line::Beside for Quiet {
        fn memory(&mut self) -> Option<crate::line::Memory> {
            None
        }
        fn chat_in_front(&mut self) -> Option<bool> {
            None
        }
    }

    #[test]
    fn a_backup_never_takes_the_place_of_an_earlier_one() {
        let out = std::env::temp_dir().join(format!("aletsch-names-{}", std::process::id()));
        std::fs::create_dir_all(&out).unwrap();
        assert_eq!(free_name(&out, "a/b"), "a_b");
        std::fs::write(out.join("[LINE] a_b.txt"), "").unwrap();
        assert_eq!(free_name(&out, "a/b"), "a_b (2)");
        // Also where only one of its files, or its screens, are left.
        std::fs::write(out.join("[LINE] a_b (2).json"), "").unwrap();
        std::fs::create_dir_all(out.join("[LINE] a_b (3) screens")).unwrap();
        assert_eq!(free_name(&out, "a/b"), "a_b (4)");
        assert_eq!(free_name(&out, "b"), "b");
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn where_kept_pictures_are_read_no_device_is_asked_for_lines_memory() {
        let watch = watched(None, |_| panic!("there is no device"));
        assert!(watch.is_none());
    }

    #[test]
    fn a_reading_goes_on_where_lines_memory_cannot_be_watched() {
        let some = String::from("a serial");
        assert!(watched(Some(&some), |_| anyhow::bail!("no answer")).is_none());
        let none = String::new();
        let watch = watched(Some(&none), |serial| {
            assert_eq!(serial, None);
            Ok(Box::new(Quiet))
        });
        assert!(watch.is_some());
    }

    #[test]
    fn the_kind_of_a_chat_is_asked_for_where_pictures_of_the_window_leave_official_accounts_out() {
        let plain = Settings::default();
        // By its tree, nothing is asked unless it was wanted.
        assert!(!asks_kind(&plain, false));
        // From pictures of LINE's window it is, so that an official account is left out.
        assert!(asks_kind(&plain, true));
        let anyway = Settings {
            with_official: true,
            ..Settings::default()
        };
        assert!(!asks_kind(&anyway, true));
        let wanted = Settings {
            no_official: true,
            ..Settings::default()
        };
        assert!(asks_kind(&wanted, false));
    }

    #[test]
    fn a_trial_that_came_to_no_day_still_tells_what_was_read() {
        let outcome = Outcome {
            transcript: Transcript {
                format: crate::line::FORMAT,
                source: "line-macos".to_string(),
                title: String::new(),
                reached_start: false,
                ended: crate::line::Ended::Time,
                read_back_to: None,
                gaps: 0,
                kind: None,
                screens: None,
                lines: Vec::new(),
            },
            text: PathBuf::new(),
            json: PathBuf::new(),
            agreed: None,
            reader: String::new(),
            kept: None,
        };
        let (good, told) = trial_report(&outcome, 47, true);
        assert!(good && told[0].contains("47"), "{told:?}");
        assert!(!trial_report(&outcome, 0, true).0);
        let on_the_way = Progress {
            rows: 50,
            messages: 47,
            ..Progress::default()
        };
        assert_eq!(progress_line(on_the_way, true), "已讀 47 則訊息");
    }
}

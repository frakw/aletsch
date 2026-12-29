//! aletsch: back up the text of the chat LINE is showing.

#[cfg(target_os = "macos")]
use aletsch::job::panel_text;
use aletsch::job::{Job, Settings, chinese, progress_line, report};
use anyhow::Result;
use chrono::NaiveDate;
use clap::{Parser, Subcommand};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[cfg(feature = "gui")]
mod gui;

#[derive(Parser)]
#[command(
    name = "aletsch",
    version,
    about = "Backs up the text of the chat LINE is showing. Open the chat in LINE, run this, and leave LINE alone until it is done. Photos, videos and files are not backed up."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    /// Read LINE on an Android device connected through adb, not the LINE app of this
    /// computer; with a serial number if several devices are connected
    #[arg(global = true, long, value_name = "SERIAL", num_args = 0..=1, default_missing_value = "")]
    android: Option<String>,
    /// The folder the backup is written to
    #[arg(global = true, short, long, default_value = ".")]
    out: PathBuf,
    /// Only messages from this day on (2026-01-31)
    #[arg(global = true, long)]
    since: Option<NaiveDate>,
    /// The name your own messages are written under in the text file
    #[arg(global = true, long, default_value = "我")]
    me: String,
    /// What reads the pictures of the screen: `system` (the text recognition of macOS or
    /// Windows), the address of a recognition service (http://host:port), or
    /// `off` for no pictures at all
    #[arg(global = true, long, default_value = "system")]
    ocr: String,
    /// What tells the chat on an Android device: `tree` (what the app tells of its screen,
    /// checked against pictures of it) or `picture` (pictures of the screen alone, read by
    /// the recognition service given with --ocr)
    #[arg(global = true, long, default_value = "tree")]
    source: String,
    /// The languages the chat is mostly in, the main one first
    #[arg(global = true, long, default_value = "chi_tra+eng")]
    languages: String,
    /// Stop after this many minutes, keeping what was read
    #[arg(global = true, long)]
    minutes: Option<u64>,
    /// Show nothing over LINE's window while reading
    #[arg(global = true, long)]
    no_panel: bool,
    /// With `--android --source picture`: when the background of the chat is not of one
    /// colour, set it to one of the colours LINE offers, through LINE's own screens, and
    /// read the chat then. `auto` (the first colour LINE offers) or its number, counted
    /// from 1. LINE keeps the colour for that chat; aletsch does not put the old
    /// background back
    #[arg(global = true, long, value_name = "COLOUR", num_args = 0..=1, default_missing_value = "auto")]
    plain_background: Option<String>,
}

#[derive(Subcommand)]
enum Command {
    /// Open a small window with a Start and a Stop button instead of running in the terminal
    #[cfg(feature = "gui")]
    Gui,
    /// Read the text in one PNG picture given on standard input and write its lines as JSON:
    /// what aletsch runs when a picture has to be read by a program of its own
    #[command(hide = true)]
    Recognize {
        #[arg(long, default_value = "chi_tra+eng")]
        languages: String,
        #[arg(long)]
        apart: bool,
    },
    /// Take one PNG picture of a chat of LINE for Android apart and write what was found
    /// where as JSON: boxes only, nothing is read
    #[command(hide = true)]
    Layout {
        picture: PathBuf,
        #[arg(long, default_value_t = 420.0)]
        density: f64,
        #[arg(long, default_value_t = 128)]
        status_bar: usize,
        /// Other pictures of the same chat, to learn a wallpaper that is not plain from
        #[arg(long, num_args = 1..)]
        wallpaper_from: Vec<PathBuf>,
        /// A picture of the look before: how far the list went since is written as well
        #[arg(long)]
        moved_from: Option<PathBuf>,
    },
    /// Set the background of the chat LINE shows on an Android device (`--android`) to one
    /// of the colours LINE offers, through LINE's own screens, found by what they tell of
    /// themselves. Nothing is read. LINE keeps the colour for that chat; the old
    /// background is not put back
    Background {
        /// `auto` (the first colour LINE offers) or its number, counted from 1, row by row
        /// from the left
        #[arg(default_value = "auto")]
        colour: String,
    },
}

/// Set when the user asks the run to end (Ctrl-C): what was read is kept.
static INTERRUPTED: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
fn listen_for_interrupt() {
    unsafe extern "C" {
        fn signal(signal: i32, handler: extern "C" fn(i32)) -> usize;
    }
    extern "C" fn interrupted(_: i32) {
        INTERRUPTED.store(true, Ordering::SeqCst);
    }
    // SAFETY: the handler only stores a flag.
    unsafe { signal(2, interrupted) };
}

#[cfg(windows)]
fn listen_for_interrupt() {
    use windows::Win32::System::Console::SetConsoleCtrlHandler;
    use windows::core::BOOL;
    unsafe extern "system" fn interrupted(_: u32) -> BOOL {
        INTERRUPTED.store(true, Ordering::SeqCst);
        BOOL(1)
    }
    // SAFETY: the handler only stores a flag.
    let _ = unsafe { SetConsoleCtrlHandler(Some(interrupted), true) };
}

fn settings(cli: &Cli) -> Settings {
    Settings {
        android: cli.android.clone(),
        out: cli.out.clone(),
        since: cli.since,
        me: cli.me.clone(),
        ocr: cli.ocr.clone(),
        languages: cli.languages.clone(),
        minutes: cli.minutes,
        source: cli.source.clone(),
        plain_background: cli
            .plain_background
            .as_deref()
            .and_then(|colour| colour.parse().ok()),
    }
}

/// See [`Command::Background`].
fn background(cli: &Cli, colour: &str) -> Result<()> {
    let colour: aletsch::android_plain::Colour = colour.parse()?;
    let Some(serial) = &cli.android else {
        anyhow::bail!(
            "`aletsch background` sets the background of the chat LINE shows on an Android \
             device: give `--android`"
        );
    };
    let serial = (!serial.is_empty()).then(|| serial.clone());
    let mut phone = aletsch::android::AndroidLine::connect(serial)?;
    let set = aletsch::android_plain::make_plain(&mut phone, colour)?;
    println!(
        "This chat's background is now colour {} of the {} LINE offers: the colour was \
         pressed and applied, by what LINE's screens tell of themselves",
        set.nth, set.of
    );
    Ok(())
}

fn run(cli: Cli) -> Result<()> {
    listen_for_interrupt();
    let chinese = chinese();
    let with_panel = !cli.no_panel && cli.android.is_none();
    let mut job = Job::start(settings(&cli));
    #[cfg(target_os = "macos")]
    let mut panel = with_panel.then(aletsch::macpanel::Panel::new).flatten();
    #[cfg(target_os = "macos")]
    let mut placed = None;
    #[cfg(not(target_os = "macos"))]
    let _ = with_panel;
    let mut shown = String::new();
    while !job.finished() {
        let ending = INTERRUPTED.load(Ordering::SeqCst);
        if ending {
            job.stop();
        }
        let status = job.status();
        #[cfg(target_os = "macos")]
        if let Some(panel) = &mut panel {
            if let Some((window, messages)) = status.window
                && placed != status.window
            {
                panel.place(window, messages);
                placed = status.window;
            }
            let hint = (
                "要停止：在終端機按 Ctrl-C",
                "To stop: Ctrl-C in the terminal",
            );
            panel.say(&panel_text(status.progress, chinese, ending, hint));
            panel.turn(0.2);
        } else {
            std::thread::sleep(Duration::from_millis(200));
        }
        #[cfg(not(target_os = "macos"))]
        std::thread::sleep(Duration::from_millis(200));
        let line = progress_line(status.progress, chinese);
        if line != shown && status.progress.rows > 0 {
            eprint!("\r\x1b[2K{line}");
            let _ = std::io::stderr().flush();
            shown = line;
        }
    }
    #[cfg(target_os = "macos")]
    drop(panel);
    if !shown.is_empty() {
        eprintln!();
    }
    let outcome = job.outcome()?;
    for line in report(&outcome, chinese) {
        println!("{line}");
    }
    Ok(())
}

/// Whether the program was opened the way an app is (from the Finder, by a double click in
/// Explorer) and not from a terminal: then it shows its window instead of starting to read.
#[cfg(feature = "gui")]
fn opened_as_app() -> bool {
    if std::env::args_os().count() > 1 {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        std::env::current_exe()
            .is_ok_and(|path| path.to_string_lossy().contains(".app/Contents/MacOS/"))
    }
    #[cfg(windows)]
    {
        use windows::Win32::System::Console::{FreeConsole, GetConsoleProcessList};
        // A console of its own, made for this program alone: nobody typed its name.
        let mut ids = [0u32; 2];
        // SAFETY: the list is ours and as long as told.
        let alone = unsafe { GetConsoleProcessList(&mut ids) } == 1;
        if alone {
            // SAFETY: the console is not used any more.
            let _ = unsafe { FreeConsole() };
        }
        alone
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        false
    }
}

fn layout(
    picture: &std::path::Path,
    density: f64,
    status_bar: usize,
    wallpaper_from: &[std::path::PathBuf],
    moved_from: Option<&std::path::Path>,
) -> Result<()> {
    use aletsch::sight::{Layout, Wallpaper};
    let png = std::fs::read(picture)?;
    let picture = aletsch::vlm::Picture::decode(&png)?;
    let metrics = aletsch::sight::Metrics {
        density,
        status_bar,
    };
    // The wallpaper as other pictures of the same chat show it, the list standing elsewhere.
    let mut wallpaper = Wallpaper::default();
    for other in wallpaper_from {
        let other = aletsch::vlm::Picture::decode(&std::fs::read(other)?)?;
        wallpaper.add(&other, &Layout::of(&other, metrics, None));
    }
    wallpaper.settle();
    // For study: the wallpaper as it was learned, as a picture.
    if let Some(to) = std::env::var_os("ALETSCH_SIGHT_WALLPAPER") {
        std::fs::write(to, wallpaper.as_ppm())?;
    }
    let wallpaper = (!wallpaper_from.is_empty()).then_some(&wallpaper);
    let found = Layout::of(&picture, metrics, wallpaper);
    if std::env::var_os("ALETSCH_TRACE").is_some() {
        eprintln!("fields {:?}", found.fields);
    }
    if let Some(before) = moved_from {
        let before = aletsch::vlm::Picture::decode(&std::fs::read(before)?)?;
        let was = Layout::of(&before, metrics, wallpaper);
        let pictured = wallpaper.is_some();
        let moved = aletsch::sight::moved_by(
            &aletsch::sight::marks(&before, &was, pictured),
            &aletsch::sight::marks(&picture, &found, pictured),
        );
        eprintln!("moved {moved:?}");
        // What the reader goes by when it judges whether the background has a picture.
        eprintln!(
            "stays {}",
            aletsch::sight::stays(
                &Layout::of(&before, metrics, None).strays,
                &Layout::of(&picture, metrics, None).strays
            )
        );
    }
    println!("{}", serde_json::to_string(&found)?);
    Ok(())
}

fn main() {
    let cli = Cli::parse();
    if let Some(colour) = &cli.plain_background
        && let Err(error) = colour.parse::<aletsch::android_plain::Colour>()
    {
        eprintln!("aletsch: {error}");
        std::process::exit(2);
    }
    let outcome = match cli.command {
        Some(Command::Background { ref colour }) => background(&cli, colour),
        Some(Command::Recognize {
            ref languages,
            apart,
        }) => recognize(languages, apart),
        Some(Command::Layout {
            ref picture,
            density,
            status_bar,
            ref wallpaper_from,
            ref moved_from,
        }) => layout(
            picture,
            density,
            status_bar,
            wallpaper_from,
            moved_from.as_deref(),
        ),
        #[cfg(feature = "gui")]
        Some(Command::Gui) => {
            gui::run(settings(&cli));
            Ok(())
        }
        #[cfg(feature = "gui")]
        None if opened_as_app() => {
            // An app has no folder it was started in: the backups go to Documents/aletsch.
            let mut settings = settings(&cli);
            if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
            {
                settings.out = PathBuf::from(home).join("Documents").join("aletsch");
            }
            gui::run(settings);
            Ok(())
        }
        None => run(cli),
    };
    if let Err(error) = outcome {
        eprintln!("aletsch: {error:#}");
        std::process::exit(1);
    }
}

fn recognize(languages: &str, apart: bool) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        use std::io::Read;
        let mut png = Vec::new();
        std::io::stdin().read_to_end(&mut png)?;
        let lines = aletsch::macocr::Vision::new(languages)?.here(&png, apart)?;
        println!("{}", aletsch::macocr::to_json(&lines));
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (languages, apart);
        anyhow::bail!("only on a Mac")
    }
}

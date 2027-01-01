//! aletsch: back up the text of the chat LINE is showing.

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
    about = "Back up the text of the chat open in LINE. Open the chat, run aletsch, and leave LINE alone until it finishes. Photos, videos and files are not backed up."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    /// Back up a chat from an Android phone connected with adb. Add the serial number if more
    /// than one device is connected
    #[arg(global = true, long, value_name = "SERIAL", num_args = 0..=1, default_missing_value = "")]
    android: Option<String>,
    /// On a Mac with Xcode: back up a chat from an iPad connected by cable. Add the ID of the
    /// iPad if more than one device is connected
    #[arg(global = true, long, value_name = "ID", num_args = 0..=1, default_missing_value = "", conflicts_with = "android")]
    ipad: Option<String>,
    /// With `--ipad`, the first time and when the signature has run out: let Xcode create a
    /// certificate with your Apple account and register the iPad there
    #[arg(global = true, long, requires = "ipad")]
    ipad_setup: bool,
    /// Folder to save the backup in
    #[arg(global = true, short, long, default_value = ".")]
    out: PathBuf,
    /// Only back up messages from this date on, for example 2026-01-31
    #[arg(global = true, long)]
    since: Option<NaiveDate>,
    /// Your own name in the text file
    #[arg(global = true, long, default_value = "我")]
    me: String,
    /// Text recognition used to check the messages: `system` (built into macOS and Windows),
    /// the address of a recognition service (http://host:port), or `off`
    #[arg(global = true, long, default_value = "system")]
    ocr: String,
    /// How to read the chat: `tree` (the text LINE provides to screen readers, recommended)
    /// or `picture` (screenshots only, experimental, needs a recognition service in --ocr)
    #[arg(global = true, long, default_value = "tree")]
    source: String,
    /// Main languages of the chat, most used first
    #[arg(global = true, long, default_value = "chi_tra+eng")]
    languages: String,
    /// Stop after this many minutes and keep what was read
    #[arg(global = true, long)]
    minutes: Option<u64>,
    /// Do not cover LINE's window during the backup, and show no progress over it
    #[arg(global = true, long)]
    no_panel: bool,
    /// Keep LINE visible during the backup: show only a small bar instead of the cover
    #[arg(global = true, long, conflicts_with = "no_panel")]
    watch: bool,
    /// Back up while you use other apps. On a Mac, LINE's window can stay behind the others;
    /// this is what happens by itself there. Experimental with `--android`: LINE runs on an
    /// invisible screen (Android 11 or later)
    #[arg(global = true, long)]
    in_background: bool,
    /// On a Mac: bring LINE to the front during the backup, and check the text against
    /// screenshots. Happens by itself where another option needs it, such as `--keep-screens`
    #[arg(global = true, long, conflicts_with = "in_background")]
    in_foreground: bool,
    /// Experimental, with `--source picture`: if the chat background is not a single color,
    /// change it in LINE first. Takes `auto` or a color number. The old background is not restored
    #[arg(global = true, long, value_name = "COLOUR", num_args = 0..=1, default_missing_value = "auto")]
    plain_background: Option<String>,
    /// Experimental, LINE on a computer: save the chat type (friend, group, community or
    /// official account) in the JSON file
    #[arg(global = true, long)]
    chat_kind: bool,
    /// Experimental, LINE on a computer: skip the chat if it is an official account
    #[arg(global = true, long)]
    no_official: bool,
    /// Experimental, with `--source picture` on a computer: read official accounts too
    #[arg(global = true, long, conflicts_with = "no_official")]
    with_official: bool,
    /// Also save the chat screens as images, with a web page to view them next to the text.
    /// The images are not encrypted and take more time and space
    #[arg(global = true, long)]
    keep_screens: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Open the aletsch window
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
        /// The pictures are of LINE's window on a computer, drawn this much larger than at
        /// 100 %, not of a phone
        #[arg(long)]
        desk: Option<f64>,
    },
    /// Read one kept picture of a chat as `--source picture` would, the wallpaper learned
    /// from the other pictures given, and write what was found with its words as JSON: for
    /// measuring the reading against a chat that is known
    #[command(hide = true)]
    Look {
        picture: PathBuf,
        /// Other pictures of the same chat, the list standing elsewhere
        #[arg(long, num_args = 1..)]
        others: Vec<PathBuf>,
        /// What the pictures are of: `desk`, `desk:1.25`, `phone:420:128`
        #[arg(long, default_value = "desk")]
        kind: String,
        /// The day the pictures were taken on
        #[arg(long)]
        today: Option<NaiveDate>,
    },
    /// Experimental: change the background of the open chat to a single color, without backing
    /// it up. The old background is not restored
    Background {
        /// `auto` or the number of the colour, counted from 1, row by row from the left
        /// (`auto`: the first colour on Android; on a computer the one that suits LINE's
        /// theme, of eight)
        #[arg(default_value = "auto")]
        colour: String,
    },
    /// Experimental, LINE on a computer: count your chats by type
    #[cfg(any(windows, target_os = "macos"))]
    Kinds {
        /// Also list the titles of the chats of each kind
        #[arg(long)]
        titles: bool,
    },
    /// Save pictures of LINE's window with what the window tells of itself, chat by chat and
    /// going back in each: what the layout of LINE for Windows is measured on
    #[cfg(windows)]
    #[command(hide = true)]
    Collect {
        #[arg(long)]
        to: PathBuf,
        /// How many chats, from the top of the chat list; none: only the window as it is.
        #[arg(long, default_value_t = 0)]
        chats: usize,
        #[arg(long, default_value_t = 0)]
        skip: usize,
        #[arg(long, default_value_t = 20)]
        screens: usize,
        /// A chat whose row matches this is left alone (it has something unread).
        #[arg(long)]
        unread: Option<String>,
        /// Only the chat whose name is in this file, wherever it stands in the list; if it is
        /// left alone no other one is opened in its place.
        #[arg(long, conflicts_with_all = ["skip", "chats"])]
        only: Option<PathBuf>,
        /// How many notches of the wheel the list is turned between two pictures.
        #[arg(long, default_value_t = 2)]
        notches: usize,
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

fn settings(cli: &Cli) -> Result<Settings> {
    Ok(Settings {
        plain_background: cli
            .plain_background
            .as_deref()
            .map(str::parse)
            .transpose()?,
        kind: cli.chat_kind,
        no_official: cli.no_official,
        with_official: cli.with_official,
        android: cli.android.clone(),
        ipad: cli.ipad.clone(),
        ipad_setup: cli.ipad_setup,
        out: cli.out.clone(),
        since: cli.since,
        me: cli.me.clone(),
        ocr: cli.ocr.clone(),
        languages: cli.languages.clone(),
        minutes: cli.minutes,
        source: cli.source.clone(),
        keep_screens: cli.keep_screens,
        no_panel: cli.no_panel,
        watch: cli.watch,
        background: cli.in_background || (!cli.in_foreground && goes_behind(cli)),
        trial: false,
    })
}

/// Whether LINE is read behind other windows though nobody asked for either: on a Mac, unless
/// something else that was asked for needs LINE in front.
fn goes_behind(cli: &Cli) -> bool {
    let needs_front = cli.keep_screens
        || cli.watch
        || cli.chat_kind
        || cli.no_official
        || !matches!(cli.source.trim().to_lowercase().as_str(), "tree" | "");
    cfg!(target_os = "macos") && cli.android.is_none() && cli.ipad.is_none() && !needs_front
}

/// See [`Command::Background`].
fn background(cli: &Cli, colour: &str) -> Result<()> {
    let colour: aletsch::android_plain::Colour = colour.parse()?;
    if cli.ipad.is_some() {
        anyhow::bail!("the background of a chat is not changed on an iPad");
    }
    let Some(serial) = &cli.android else {
        return background_on_desk(cli, colour);
    };
    let serial = (!serial.is_empty()).then(|| serial.clone());
    let mut phone = aletsch::android::AndroidLine::connect(serial)?;
    let set = aletsch::android_plain::make_plain(&mut phone, colour)?;
    println!(
        "This chat's background is now #{:02x}{:02x}{:02x}, number {} of the {} colours of one \
         colour LINE's screen showed: it was pressed and applied, and LINE shows it as \
         chosen",
        set.colour[0], set.colour[1], set.colour[2], set.nth, set.of
    );
    Ok(())
}

fn run(cli: Cli) -> Result<()> {
    listen_for_interrupt();
    let chinese = chinese();
    let settings = settings(&cli)?;
    #[cfg(target_os = "macos")]
    let covers = settings.covers() && settings.android.is_none();
    let mut job = Job::start(settings);
    #[cfg(target_os = "macos")]
    let mut panel = covers
        .then(|| aletsch::macpanel::Panel::new(job.control()))
        .flatten();
    let mut shown = String::new();
    while !job.finished() {
        if INTERRUPTED.load(Ordering::SeqCst) {
            job.stop();
        }
        let status = job.status();
        #[cfg(target_os = "macos")]
        if let Some(panel) = &mut panel {
            for _ in 0..4 {
                // Not before LINE's window and a chat in it were found.
                if status.window.is_some() {
                    panel.look();
                }
                panel.turn(0.05);
            }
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

/// Close a console that Windows made for this program alone, as it does when nobody typed its
/// name in one. Whether that is how it was started. (From Windows 11 24H2 on none is made, for
/// the manifest says so.)
#[cfg(all(feature = "gui", windows))]
fn leave_own_console() -> bool {
    use windows::Win32::System::Console::{FreeConsole, GetConsoleProcessList};
    let mut ids = [0u32; 2];
    // SAFETY: the list is ours and as long as told.
    let here = unsafe { GetConsoleProcessList(&mut ids) };
    if here == 1 {
        // SAFETY: the console is not used any more.
        let _ = unsafe { FreeConsole() };
    }
    here <= 1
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
        leave_own_console()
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
    desk: Option<f64>,
) -> Result<()> {
    use aletsch::sight::{Desk, Layout, Measures, Metrics, Wallpaper};
    use anyhow::Context;
    // A picture and the lengths its chat is laid out by: of a window, the chat cut out.
    let open = |path: &std::path::Path| -> Result<(aletsch::vlm::Picture, Measures)> {
        let whole = aletsch::vlm::Picture::decode(&std::fs::read(path)?)?;
        match desk {
            None => Ok((
                whole,
                Measures::phone(Metrics {
                    density,
                    status_bar,
                }),
            )),
            Some(scale) => {
                let at = Desk::of(&whole).context("the window shows no chat")?;
                Ok((at.cut(&whole), Measures::desk(&at, scale)))
            }
        }
    };
    let (picture, metrics) = open(picture)?;
    // The wallpaper as other pictures of the same chat show it, the list standing elsewhere.
    let mut wallpaper = Wallpaper::default();
    for other in wallpaper_from {
        let (other, metrics) = open(other)?;
        wallpaper.add(&other, &Layout::by(&other, &metrics, None));
    }
    wallpaper.settle();
    // For study: the wallpaper as it was learned, as a picture.
    if let Some(to) = std::env::var_os("ALETSCH_SIGHT_WALLPAPER") {
        std::fs::write(to, wallpaper.as_ppm())?;
    }
    let wallpaper = (!wallpaper_from.is_empty()).then_some(&wallpaper);
    let found = Layout::by(&picture, &metrics, wallpaper);
    if std::env::var_os("ALETSCH_TRACE").is_some() {
        eprintln!("fields {:?}", found.fields);
    }
    if let Some(before) = moved_from {
        let (before, metrics) = open(before)?;
        let was = Layout::by(&before, &metrics, wallpaper);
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
                &Layout::by(&before, &metrics, None).strays,
                &Layout::by(&picture, &metrics, None).strays
            )
        );
    }
    println!("{}", serde_json::to_string(&found)?);
    Ok(())
}

/// See [`Command::Look`].
fn look(
    cli: &Cli,
    picture: &std::path::Path,
    others: &[PathBuf],
    kind: &str,
    today: Option<NaiveDate>,
) -> Result<()> {
    use aletsch::sight::{Replay, Sight};
    use aletsch::ui::{Role, Screen};
    use anyhow::Context;
    let recognizer = aletsch::job::reader_of_pictures(&cli.ocr, &cli.languages)?
        .context("reading a picture needs a recognition service: --ocr http://host:port")?;
    let mut files = vec![picture.to_path_buf()];
    files.extend(others.iter().cloned());
    let today = today.unwrap_or_else(|| chrono::Local::now().date_naive());
    let mut sight = Sight::new(
        Replay::new(files, aletsch::job::kind_of(kind)?, today),
        recognizer,
    );
    let window = sight.read()?;
    let all = window.walk();
    let list = all
        .iter()
        .find(|node| node.role == Role::List)
        .context("the picture shows no chat")?;
    let title = all
        .iter()
        .find(|node| node.id() == "header_title")
        .map(|node| node.value.clone());
    let rows = sight.rows_in_view(list.frame)?;
    let told: Vec<Vec<serde_json::Value>> = rows
        .iter()
        .map(|row| {
            row.walk()
                .iter()
                .map(|node| {
                    serde_json::json!({
                        "id": node.id(),
                        "frame": [node.frame.x, node.frame.y, node.frame.width, node.frame.height],
                        "value": node.value,
                    })
                })
                .collect()
        })
        .collect();
    println!(
        "{}",
        serde_json::json!({ "title": title, "layout": sight.seen(), "rows": told })
    );
    Ok(())
}

#[cfg(windows)]
fn told(node: &aletsch::ui::Node) -> serde_json::Value {
    serde_json::json!({
        "role": format!("{:?}", node.role),
        "class": node.native_role,
        "label": node.label,
        "frame": [node.frame.x, node.frame.y, node.frame.width, node.frame.height],
        "children": node.children.iter().map(told).collect::<Vec<_>>(),
    })
}

#[cfg(windows)]
fn collect(
    to: &std::path::Path,
    chats: usize,
    skip: usize,
    screens: usize,
    unread: Option<&str>,
    only: Option<&std::path::Path>,
    notches: usize,
) -> Result<()> {
    use aletsch::line::Window;
    use aletsch::ui::Screen;
    use std::time::Duration;
    let unread = unread.map(regex::Regex::new).transpose()?;
    let only = only.map(std::fs::read_to_string).transpose()?;
    // The name stands first in what a row tells.
    let named = |row: &aletsch::ui::Node, name: &str| {
        let first = row.text().split('\n').next().unwrap_or_default();
        first.split(", ").next() == Some(name)
    };
    let mut line = aletsch::windows::WinLine::connect()?;
    std::fs::create_dir_all(to)?;
    let save = |line: &mut aletsch::windows::WinLine,
                name: &std::path::Path|
     -> Result<(Vec<u8>, Option<aletsch::ui::Frame>)> {
        let root = line.read()?;
        let (png, frame) = line.window_png()?;
        let window = Window::of(&root);
        let list = |n: Option<&aletsch::ui::Node>| {
            n.map(|n| vec![n.frame.x, n.frame.y, n.frame.width, n.frame.height])
        };
        // What the rows in view offer to be acted on with.
        let offered: Vec<_> = window
            .message_list
            .map(|l| {
                l.children
                    .iter()
                    .filter(|r| r.frame.bottom() > l.frame.y && r.frame.y < l.frame.bottom())
                    .map(|r| serde_json::json!({"y": r.frame.y, "patterns": line.patterns(r.handle)}))
                    .collect()
            })
            .unwrap_or_default();
        let tree = serde_json::json!({
            "window": [frame.x, frame.y, frame.width, frame.height],
            "chat_list": list(window.chat_list),
            "message_list": list(window.message_list),
            "title": window.title,
            "offered": offered,
            "root": told(&root),
        });
        std::fs::write(name.with_extension("json"), serde_json::to_vec(&tree)?)?;
        std::fs::write(name.with_extension("png"), &png)?;
        Ok((png, window.message_list.map(|n| n.frame)))
    };
    save(&mut line, &to.join("window"))?;
    enum Step {
        Done,
        Left,
        End,
    }
    let chat = |line: &mut aletsch::windows::WinLine, index: usize| -> Result<Step> {
        let root = line.read()?;
        let Some(chat_list) = Window::of(&root).chat_list.map(|n| n.frame) else {
            anyhow::bail!("no chat list");
        };
        let rows = line.rows_in_view(chat_list)?;
        let index = match &only {
            None => index,
            Some(name) => {
                let mut at = (0..rows.len()).filter(|at| named(&rows[*at], name));
                match (at.next(), at.next()) {
                    (Some(at), None) => at,
                    (at, _) => {
                        let why = if at.is_none() {
                            "no row"
                        } else {
                            "several rows"
                        };
                        eprintln!("the chat asked for: {why} of that name, left alone");
                        return Ok(Step::Left);
                    }
                }
            }
        };
        let Some(row) = rows.get(index) else {
            return Ok(Step::End);
        };
        let label = row.text().to_string();
        if unread.as_ref().is_some_and(|u| u.is_match(&label)) {
            eprintln!("chat {index}: left alone, by what its row tells");
            return Ok(Step::Left);
        }
        line.show(row.handle)?;
        std::thread::sleep(Duration::from_millis(500));
        // Read again: where the row is now, and what lies over the list.
        let root = line.read()?;
        let rows = line.rows_in_view(chat_list)?;
        let Some(row) = rows.get(index).filter(|r| r.text() == label) else {
            eprintln!("chat {index}: the list changed, left alone");
            return Ok(Step::Left);
        };
        let over = root
            .walk()
            .into_iter()
            .find(|n| {
                n.role == aletsch::ui::Role::Button
                    && (n.frame.width - 60.0).abs() < 2.0
                    && (n.frame.height - 60.0).abs() < 2.0
                    && n.frame.x > chat_list.x
                    && n.frame.x < chat_list.x + chat_list.width
            })
            .map(|n| n.frame);
        // Under the time at the right of a row is where the number of unread messages is.
        let mark = aletsch::ui::Frame {
            x: row.frame.x + row.frame.width - 58.0,
            y: row.frame.y + 32.0,
            width: 48.0,
            height: row.frame.height - 42.0,
        };
        let (drawn, all) = line.drawn_over(mark, over)?;
        if all < 600 || drawn * 50 > all {
            eprintln!(
                "chat {index}: left alone, its row is not plain at the right ({drawn}/{all})"
            );
            return Ok(Step::Left);
        }
        line.press(row.handle)?;
        std::thread::sleep(Duration::from_millis(1800));
        let folder = to.join(format!("c{index:02}"));
        std::fs::create_dir_all(&folder)?;
        let mut before = Vec::new();
        let mut same = 0;
        for screen in 0..screens {
            let (png, list) = save(line, &folder.join(format!("s{screen:02}")))?;
            same = if png == before { same + 1 } else { 0 };
            if same >= 2 {
                break;
            }
            before = png;
            let Some(list) = list else {
                break;
            };
            line.scroll(list, notches as f64 * 100.0 - 1.0)?;
            std::thread::sleep(Duration::from_millis(800));
        }
        Ok(Step::Done)
    };
    let (mut done, chats) = (0, if only.is_some() { 1 } else { chats });
    'chats: for index in skip.. {
        if done >= chats {
            break;
        }
        // The window may say once that something it told of is gone (while LINE draws its
        // lists anew): the chat is tried again, and left out if that does not help.
        for attempt in 1..=3 {
            match chat(&mut line, index) {
                Ok(Step::Done) => {
                    eprintln!("chat {index}: done");
                    done += 1;
                    break;
                }
                Ok(Step::Left) => break,
                Ok(Step::End) => break 'chats,
                Err(error) if attempt < 3 => {
                    eprintln!("chat {index}: {error:#}, tried again");
                    std::thread::sleep(Duration::from_millis(1500));
                }
                Err(error) => eprintln!("chat {index}: {error:#}, left out"),
            }
        }
        if only.is_some() {
            break;
        }
    }
    Ok(())
}

/// See [`Command::Background`]: without a device, the chat LINE shows on this computer.
#[cfg(not(any(windows, target_os = "macos")))]
fn background_on_desk(_cli: &Cli, _colour: aletsch::android_plain::Colour) -> Result<()> {
    anyhow::bail!(
        "`aletsch background` sets the background of the chat LINE shows on an Android \
         device (`--android`) or in LINE for Windows; on this system give `--android`"
    )
}

/// See [`Command::Background`]: without a device, the chat LINE shows on this computer. On a
/// Mac there is one way, by what LINE's windows tell of themselves.
#[cfg(any(windows, target_os = "macos"))]
fn background_on_desk(cli: &Cli, colour: aletsch::android_plain::Colour) -> Result<()> {
    let swatch = aletsch::plain::Swatch::try_from(colour)?;
    let hex = |[r, g, b]: [u8; 3]| format!("#{r:02x}{g:02x}{b:02x}");
    #[cfg(target_os = "macos")]
    let mut line = aletsch::macos::MacLine::connect()?;
    #[cfg(target_os = "macos")]
    let (set, how) = {
        let _ = cli;
        (
            line.plain_by_tree(swatch)?,
            "by what LINE's windows tell of themselves",
        )
    };
    #[cfg(windows)]
    use anyhow::Context;
    #[cfg(windows)]
    let mut line = aletsch::windows::WinLine::connect()?;
    #[cfg(windows)]
    let (set, how) = match cli.source.trim() {
        "picture" => {
            let mut reader = aletsch::job::reader_of_pictures(&cli.ocr, &cli.languages)?.context(
                "by pictures alone, the words of LINE's menu are read by a recognition \
                     service: --ocr http://host:port",
            )?;
            (
                line.plain_by_picture(swatch, reader.as_mut())?,
                "by pictures of LINE's windows",
            )
        }
        _ => (
            line.plain_by_tree(swatch)?,
            "by what LINE's windows tell of themselves",
        ),
    };
    if set.had_it {
        println!(
            "Colour {} of the eight LINE offers ({}) is this chat's background already: \
             nothing was pressed ({how})",
            set.nth,
            hex(set.colour)
        );
    } else {
        println!(
            "This chat's background is now colour {} of the eight LINE offers ({}): LINE \
             shows it as chosen ({how})",
            set.nth,
            hex(set.colour)
        );
    }
    std::thread::sleep(Duration::from_millis(600));
    let (ground, share) = line.ground_of_chat()?;
    println!(
        "The chat shows {} on {:.0} % of its list",
        hex(ground),
        share * 100.0
    );
    Ok(())
}

/// See [`Command::Kinds`].
#[cfg(any(windows, target_os = "macos"))]
fn kinds(titles: bool) -> Result<()> {
    use aletsch::line::Window;
    use aletsch::ui::Screen;
    #[cfg(windows)]
    let mut line = aletsch::windows::WinLine::connect()?;
    #[cfg(target_os = "macos")]
    let mut line = aletsch::macos::MacLine::connect()?;
    let root = line.read()?;
    let open = Window::of(&root).title;
    drop(root);
    let found = line.kinds()?;
    let mut of_open = Vec::new();
    for (kind, rows) in &found {
        println!("{}: {} chats", kind.name(false), rows.len());
        if titles {
            for row in rows {
                println!("  {}", aletsch::plain::title_of_row(row));
            }
        }
        if let Some(open) = &open
            && rows.iter().any(|row| aletsch::plain::is_row_of(row, open))
        {
            of_open.push(*kind);
        }
    }
    match (open.is_some(), of_open.as_slice()) {
        (false, _) => println!("No chat is open"),
        (true, [one]) => println!("The open chat: {}", one.name(false)),
        (true, []) => println!("The open chat: under none of the tabs"),
        (true, _) => println!("The open chat: under more than one tab, a title is there twice"),
    }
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
            desk,
        }) => layout(
            picture,
            density,
            status_bar,
            wallpaper_from,
            moved_from.as_deref(),
            desk,
        ),
        Some(Command::Look {
            ref picture,
            ref others,
            ref kind,
            today,
        }) => look(&cli, picture, others, kind, today),
        #[cfg(any(windows, target_os = "macos"))]
        Some(Command::Kinds { titles }) => kinds(titles),
        #[cfg(windows)]
        Some(Command::Collect {
            ref to,
            chats,
            skip,
            screens,
            ref unread,
            ref only,
            notches,
        }) => collect(
            to,
            chats,
            skip,
            screens,
            unread.as_deref(),
            only.as_deref(),
            notches,
        ),
        #[cfg(feature = "gui")]
        Some(Command::Gui) => {
            #[cfg(windows)]
            leave_own_console();
            settings(&cli).map(gui::run)
        }
        #[cfg(feature = "gui")]
        None if opened_as_app() => {
            // An app has no folder it was started in: the backups go to Documents/aletsch.
            settings(&cli).map(|mut settings| {
                if let Some(home) =
                    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
                {
                    settings.out = PathBuf::from(home).join("Documents").join("aletsch");
                }
                gui::run(settings);
            })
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

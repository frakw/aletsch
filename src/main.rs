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
    /// What tells the chat: `tree` (what the app tells of its screen, checked against
    /// pictures of it) or `picture` (pictures of the screen alone, read by the recognition
    /// service given with --ocr: LINE on an Android device, or LINE on this computer)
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
    /// With `--source picture`, on an Android device (`--android`) or this computer:
    /// when the background of the chat is not of one colour, set it to one of the colours
    /// LINE offers, through LINE itself, and read the chat then. `auto` or the number of
    /// the colour, counted from 1, row by row from the left (`auto`: the first colour on
    /// Android; on a computer the one that suits LINE's theme, of eight). LINE keeps the
    /// colour for that chat; aletsch does not put the old background back. Experimental:
    /// the README says what was run on a real LINE
    #[arg(global = true, long, value_name = "COLOUR", num_args = 0..=1, default_missing_value = "auto")]
    plain_background: Option<String>,
    /// Experimental. Tell what kind of chat it is (friend,
    /// group, community, official account) and write it into the backup: LINE on this computer,
    /// `--source tree`
    #[arg(global = true, long)]
    chat_kind: bool,
    /// Experimental. Do not read the chat if it is an official
    /// account: LINE on this computer (`--source picture` leaves official accounts out without
    /// being told to)
    #[arg(global = true, long)]
    no_official: bool,
    /// Experimental. With `--source picture` on this computer: read the chat from
    /// pictures even if it is an official account (their cards are not read well yet)
    #[arg(global = true, long, conflicts_with = "no_official")]
    with_official: bool,
    /// Also keep the screens the chat was read from, as pictures in a folder beside the
    /// transcript, with a page (HTML) that shows for every message the screen it was seen
    /// in. Off by default: these pictures are readable chat content, with names and photos,
    /// and are not encrypted. About 0.2 MB a picture on a phone (6 to 7 MB for a hundred
    /// messages, more with many photos), much less in a window. Reading LINE for Windows by its tree becomes
    /// slower, since every screen is gone to. To be rid of them delete the folder
    /// `[LINE] <name> screens` and the page `[LINE] <name>.html`
    #[arg(global = true, long)]
    keep_screens: bool,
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
    /// Set the background of the chat LINE shows to one of the colours LINE offers,
    /// through LINE itself, and read nothing. On an Android device (`--android`): through
    /// LINE's screens, found by what they tell of themselves. On this computer: through
    /// LINE's window, by what it tells of itself (`--source tree`) or by pictures of it
    /// alone (`--source picture`, with `--ocr`; Windows only). LINE keeps the colour for that chat; the
    /// old background is not put back. Experimental: the README says what was run on a real LINE
    Background {
        /// `auto` or the number of the colour, counted from 1, row by row from the left
        /// (`auto`: the first colour on Android; on a computer the one that suits LINE's
        /// theme, of eight)
        #[arg(default_value = "auto")]
        colour: String,
    },
    /// Experimental. Count the chats of LINE on this computer by
    /// kind (friends, groups, communities, official
    /// accounts), as the tabs over LINE's chat list sort them, and tell the kind of the
    /// open chat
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
        out: cli.out.clone(),
        since: cli.since,
        me: cli.me.clone(),
        ocr: cli.ocr.clone(),
        languages: cli.languages.clone(),
        minutes: cli.minutes,
        source: cli.source.clone(),
        keep_screens: cli.keep_screens,
    })
}

/// See [`Command::Background`].
fn background(cli: &Cli, colour: &str) -> Result<()> {
    let colour: aletsch::android_plain::Colour = colour.parse()?;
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
    let with_panel = !cli.no_panel && cli.android.is_none();
    let mut job = Job::start(settings(&cli)?);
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
        Some(Command::Gui) => settings(&cli).map(gui::run),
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

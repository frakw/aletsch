//! LINE on an iPad connected to this Mac.
//!
//! No app on an iPad can read another one. What can is a UI test that Xcode starts from a Mac:
//! it is told the tree of elements of any installed app, and can drag a finger over it. The one
//! in `ipad-runner/` is built and signed here with the user's own Apple account, put on the
//! iPad by Xcode, and then answers this program over the cable, one look or one drag at a time.
//! It cannot tap or type: `ipad-runner/check.sh` holds its source to that.

use crate::control::Control;
use crate::line::pad::{self, Look};
use crate::ocr::Recognizer;
use crate::ui::{Frame, Node, Screen};
use anyhow::{Context, Result, bail};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The runner, as it is built on the user's Mac.
const RUNNER: [(&str, &str); 4] = [
    (
        "Look.xcodeproj/project.pbxproj",
        include_str!("../ipad-runner/Look.xcodeproj/project.pbxproj"),
    ),
    (
        "Look.xcodeproj/xcshareddata/xcschemes/Look.xcscheme",
        include_str!("../ipad-runner/Look.xcodeproj/xcshareddata/xcschemes/Look.xcscheme"),
    ),
    (
        "Look/Look.swift",
        include_str!("../ipad-runner/Look/Look.swift"),
    ),
    (
        "Look/Serve.swift",
        include_str!("../ipad-runner/Look/Serve.swift"),
    ),
];

/// The service of macOS that knows the devices on the cable and opens a way to a port of one.
const MUX: &str = "/var/run/usbmuxd";

fn mux(message: &str) -> Result<UnixStream> {
    let mut way = UnixStream::connect(MUX).context("macOS does not tell of connected devices")?;
    way.set_read_timeout(Some(Duration::from_secs(10)))?;
    let plist = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict>{message}\
         <key>ClientVersionString</key><string>aletsch</string>\
         <key>ProgName</key><string>aletsch</string></dict></plist>"
    );
    // Length, version, kind (a property list), a number for the answer: each of 4 bytes.
    for number in [plist.len() as u32 + 16, 1, 8, 1] {
        way.write_all(&number.to_le_bytes())?;
    }
    way.write_all(plist.as_bytes())?;
    Ok(way)
}

fn mux_answer(way: &mut UnixStream) -> Result<String> {
    let mut head = [0; 16];
    way.read_exact(&mut head)?;
    let length = u32::from_le_bytes([head[0], head[1], head[2], head[3]]) as usize;
    if !(16..1 << 20).contains(&length) {
        bail!("macOS told of connected devices in a way that is not understood");
    }
    let mut body = vec![0; length - 16];
    way.read_exact(&mut body)?;
    Ok(String::from_utf8_lossy(&body).into_owned())
}

/// A device on the cable: the number macOS gives it while it is connected, and its id.
#[derive(Debug, Clone, PartialEq)]
struct Device {
    number: u32,
    id: String,
}

fn devices_in(told: &str) -> Vec<Device> {
    let value = |part: &str, key: &str| {
        let after = part.split_once(&format!("<key>{key}</key>"))?.1;
        let after = after.trim_start().split_once('>')?.1;
        Some(after.split_once('<')?.0.to_string())
    };
    told.split("<key>MessageType</key>")
        .skip(1)
        .filter(|part| value(part, "ConnectionType").as_deref() == Some("USB"))
        .filter_map(|part| {
            let id = value(part, "SerialNumber")?;
            Some(Device {
                number: value(part, "DeviceID")?.parse().ok()?,
                // Newer devices have a line after the eighth sign, left out by some versions.
                id: if id.len() == 24 && !id.contains('-') {
                    format!("{}-{}", &id[..8], &id[8..])
                } else {
                    id
                },
            })
        })
        .collect()
}

fn find(id: &str) -> Result<Device> {
    let mut way = mux("<key>MessageType</key><string>ListDevices</string>")?;
    let mut found = devices_in(&mux_answer(&mut way)?);
    if !id.is_empty() {
        found.retain(|device| device.id.eq_ignore_ascii_case(id));
    }
    match found.len() {
        0 => bail!(
            "No iPad answers. Connect it to this Mac with a cable, unlock it and trust this Mac"
        ),
        1 => Ok(found.remove(0)),
        _ => bail!(
            "More than one iPad or iPhone is connected. Leave only the one to back up, or name it: \
             --ipad ID (Xcode shows the ID under Window, Devices and Simulators)"
        ),
    }
}

/// A way to a port of the device. `None`: nothing listens there (yet).
fn reach(device: &Device, port: u16) -> Result<Option<UnixStream>> {
    let mut way = mux(&format!(
        "<key>MessageType</key><string>Connect</string>\
         <key>DeviceID</key><integer>{}</integer>\
         <key>PortNumber</key><integer>{}</integer>",
        device.number,
        port.to_be()
    ))?;
    let told = mux_answer(&mut way)?;
    Ok(told.contains("<integer>0</integer>").then_some(way))
}

/// The signing teams of the accounts Xcode knows.
fn teams_in(told: &str) -> Vec<String> {
    Regex::new(r#"teamID = "?([A-Z0-9]{10})\b"#)
        .map(|re| re.captures_iter(told).map(|c| c[1].to_string()).collect())
        .unwrap_or_default()
}

fn team() -> Result<String> {
    if let Ok(team) = std::env::var("ALETSCH_IPAD_TEAM") {
        return Ok(team);
    }
    let out = Command::new("defaults")
        .args([
            "read",
            "com.apple.dt.Xcode",
            "IDEProvisioningTeamByIdentifier",
        ])
        .output()?;
    teams_in(&String::from_utf8_lossy(&out.stdout))
        .into_iter()
        .next()
        .context(
            "Xcode knows no Apple account. Open Xcode, Settings, Accounts, and add yours (a \
             free one is enough)",
        )
}

/// A folder of the user's own, which nobody else can look into.
fn private_folder(path: &Path) -> Result<()> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .with_context(|| format!("the folder {} could not be made", path.display()))
}

fn random(bytes: usize) -> Result<Vec<u8>> {
    let mut some = vec![0; bytes];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut some)?;
    Ok(some)
}

/// What Xcode said that tells the user what to do.
fn trouble(log: &str) -> Option<&'static str> {
    [
        (
            "invalid code signature, inadequate entitlements or its profile has not been explicitly trusted",
            "The iPad does not trust the test program yet: on the iPad open Settings, General, \
             VPN & Device Management, choose your Apple account and trust it. Then start again",
        ),
        (
            "not been explicitly trusted",
            "The iPad does not trust the test program yet: on the iPad open Settings, General, \
             VPN & Device Management, choose your Apple account and trust it. Then start again",
        ),
        (
            "enabling automation mode",
            "The iPad waited for you to allow the automation: keep it unlocked, start again, and \
             enter its passcode when it asks",
        ),
        (
            "Developer Mode",
            "Developer Mode is off on the iPad: turn it on in Settings, Privacy & Security, \
             Developer Mode. Then start again",
        ),
        (
            "Unlock",
            "The iPad is locked. Unlock it, leave it unlocked, and start again",
        ),
        (
            "device is locked",
            "The iPad is locked. Unlock it, leave it unlocked, and start again",
        ),
        (
            "No profiles for",
            "The test program for the iPad is not signed yet, or its signature ran out (with a \
             free Apple account it lasts 7 days). Run this once with --ipad-setup: Xcode then \
             makes a certificate with your Apple account and registers the iPad there",
        ),
        (
            "requires a provisioning profile",
            "The test program for the iPad is not signed yet, or its signature ran out (with a \
             free Apple account it lasts 7 days). Run this once with --ipad-setup: Xcode then \
             makes a certificate with your Apple account and registers the iPad there",
        ),
        (
            "No Account for Team",
            "Xcode is not signed in to your Apple account. Open Xcode, Settings, Accounts, and \
             sign in. Then start again",
        ),
    ]
    .into_iter()
    .find(|(said, _)| log.contains(said))
    .map(|(_, what)| what)
}

/// LINE on one iPad.
pub struct PadLine {
    device: Device,
    setup: bool,
    control: Option<Arc<Control>>,
    /// Xcode's tool while it runs the test, and the folder of this run.
    running: Option<(Child, PathBuf)>,
    way: Option<BufReader<UnixStream>>,
    /// The latest look, while nothing was moved since, and when it was taken.
    latest: Option<(Instant, Look)>,
    title: Option<String>,
    elsewhere: bool,
    /// Reads the days, which LINE only draws.
    eyes: Option<crate::macocr::Vision>,
    /// What stands in the places between rows, by [`pad::Room::between`].
    rooms: HashMap<String, Stands>,
    passed: Passed,
}

/// What is known of a place between two rows.
#[derive(Debug, Clone, PartialEq)]
enum Stands {
    Day(String),
    /// Looked at, and no day could be read there.
    Unread,
}

/// The part of the list where the place of a day can be looked at. (Under the upper edge LINE
/// lays the day of what is in view.)
fn looked_at(list: Frame) -> std::ops::Range<f64> {
    list.y + 50.0..list.bottom() - 4.0
}

/// The places of days that came near from above and were not looked at yet.
#[derive(Default)]
struct Passed {
    waiting: HashSet<String>,
    /// How many went by and out of the tree: what stands over them would be under a wrong day.
    lost: usize,
}

impl Passed {
    /// Takes note of the places in a look. Tells how far the list has to go back for one that
    /// went by.
    fn note(
        &mut self,
        rooms: &[pad::Room],
        known: &HashMap<String, Stands>,
        list: Frame,
    ) -> Option<f64> {
        self.waiting.retain(|between| !known.contains_key(between));
        let gone = |between: &String| !rooms.iter().any(|room| room.between == *between);
        let before = self.waiting.len();
        self.waiting.retain(|between| !gone(between));
        self.lost += before - self.waiting.len();
        self.over(rooms, known, list);
        self.under(rooms, list)
    }

    fn over(&mut self, rooms: &[pad::Room], known: &HashMap<String, Stands>, list: Frame) {
        let over = rooms.iter().filter(|room| {
            room.for_a_day()
                && !room.first()
                && !known.contains_key(&room.between)
                && room.frame.y < looked_at(list).start
        });
        self.waiting.extend(over.map(|room| room.between.clone()));
    }

    /// How far a place that was waited for stands under what can be looked at, and some more.
    fn under(&self, rooms: &[pad::Room], list: Frame) -> Option<f64> {
        rooms
            .iter()
            .filter(|room| self.waiting.contains(&room.between))
            .map(|room| room.frame.bottom() - looked_at(list).end)
            .filter(|under| *under > 0.0)
            .max_by(f64::total_cmp)
            .map(|under| under + 120.0)
    }
}

impl PadLine {
    /// Find the iPad (`id` is needed when more than one device is connected). `setup`: Xcode
    /// may make a certificate with the user's Apple account and register the iPad there.
    pub fn connect(id: &str, setup: bool) -> Result<Self> {
        Ok(Self {
            device: find(id)?,
            setup,
            control: None,
            running: None,
            way: None,
            latest: None,
            title: None,
            elsewhere: false,
            eyes: None,
            rooms: HashMap::new(),
            passed: Passed::default(),
        })
    }

    fn stopped(&self) -> bool {
        self.control.as_ref().is_some_and(|c| c.stopping())
    }

    /// Run one of Xcode's tools to its end, and tell what it said if it failed.
    fn xcode(&self, command: &mut Command, log: &Path) -> Result<Option<String>> {
        let out = write_private(log)?;
        let mut child = command
            .stdin(Stdio::null())
            .stdout(out.try_clone()?)
            .stderr(out)
            .spawn()
            .context("Xcode is needed to read an iPad, and was not found")?;
        loop {
            if let Some(status) = child.try_wait()? {
                let said = String::from_utf8_lossy(&std::fs::read(log)?).into_owned();
                return Ok((!status.success()).then_some(said));
            }
            if self.stopped() {
                let _ = child.kill();
                let _ = child.wait();
                bail!("stopped before the reading began");
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// The built runner: built now, unless this very source was built for this iPad already.
    fn built(&self, anew: bool) -> Result<PathBuf> {
        use std::hash::{Hash, Hasher};
        let team = team()?;
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        (RUNNER, &self.device.id, &team).hash(&mut hash);
        let home = std::env::var_os("HOME").context("no home folder")?;
        let folder = Path::new(&home)
            .join("Library/Caches/aletsch/ipad")
            .join(format!("{:016x}", hash.finish()));
        let products = folder.join("build/Build/Products");
        let run = || -> Option<PathBuf> {
            std::fs::read_dir(&products)
                .ok()?
                .filter_map(|entry| Some(entry.ok()?.path()))
                .find(|path| path.extension().is_some_and(|e| e == "xctestrun"))
        };
        if let Some(run) = run().filter(|_| !anew && !self.setup) {
            return Ok(run);
        }
        eprintln!("aletsch: building the test program for the iPad, which takes a minute…");
        private_folder(&folder)?;
        for (name, text) in RUNNER {
            let path = folder.join("source").join(name);
            private_folder(path.parent().context("a folder")?)?;
            std::fs::write(path, text)?;
        }
        let mut command = Command::new("xcodebuild");
        command
            .args(["build-for-testing", "-quiet", "-scheme", "Look", "-project"])
            .arg(folder.join("source/Look.xcodeproj"))
            .args(["-destination", &format!("id={}", self.device.id)])
            .arg("-derivedDataPath")
            .arg(folder.join("build"))
            .arg(format!("DEVELOPMENT_TEAM={team}"));
        if self.setup {
            command.args([
                "-allowProvisioningUpdates",
                "-allowProvisioningDeviceRegistration",
            ]);
        }
        let log = folder.join("build.log");
        if let Some(said) = self.xcode(&mut command, &log)? {
            if let Some(what) = trouble(&said) {
                bail!("{what}");
            }
            bail!(
                "Xcode could not build the test program for the iPad. What it said is in {}",
                log.display()
            );
        }
        run().context("Xcode built no test program for the iPad")
    }

    /// Start the runner on the iPad and wait until it answers.
    fn start(&mut self, run: &Path) -> Result<()> {
        let some = random(18)?;
        let port = 20_000 + u16::from_le_bytes([some[0], some[1]]) % 40_000;
        let key: String = some[2..].iter().map(|b| format!("{b:02x}")).collect();
        let folder = std::env::temp_dir().join(format!("aletsch-ipad-{}", &key[..12]));
        private_folder(&folder)?;
        let log = folder.join("run.log");
        let out = write_private(&log)?;
        let child = Command::new("xcodebuild")
            .arg("test-without-building")
            .arg("-xctestrun")
            .arg(run)
            .args(["-destination", &format!("id={}", self.device.id)])
            .arg("-only-testing:Look/Look/testServe")
            .arg("-derivedDataPath")
            .arg(folder.join("data"))
            .args(["-collect-test-diagnostics", "never"])
            .env("TEST_RUNNER_LOOK_PORT", port.to_string())
            .env("TEST_RUNNER_LOOK_KEY", &key)
            .stdin(Stdio::null())
            .stdout(out.try_clone()?)
            .stderr(out)
            .spawn()
            .context("Xcode is needed to read an iPad, and was not found")?;
        self.running = Some((child, folder));
        let began = Instant::now();
        let way = loop {
            if self.stopped() {
                bail!("stopped before the reading began");
            }
            let said =
                || String::from_utf8_lossy(&std::fs::read(&log).unwrap_or_default()).into_owned();
            let ended = match &mut self.running {
                Some((child, _)) => child.try_wait()?.is_some(),
                None => true,
            };
            if ended {
                match trouble(&said()) {
                    Some(what) => bail!("{what}"),
                    None => bail!("the test program did not start on the iPad"),
                }
            }
            if let Some(way) = reach(&self.device, port)? {
                break way;
            }
            if began.elapsed() > Duration::from_secs(150) {
                match trouble(&said()) {
                    Some(what) => bail!("{what}"),
                    None => bail!(
                        "The test program on the iPad does not answer. Unlock the iPad, leave it \
                         unlocked, and start again"
                    ),
                }
            }
            std::thread::sleep(Duration::from_millis(300));
        };
        way.set_read_timeout(Some(Duration::from_secs(90)))?;
        self.way = Some(BufReader::new(way));
        let hello = self.ask(&key)?;
        if std::env::var_os("ALETSCH_TRACE").is_some() && hello["quick"] != true {
            eprintln!("ipad: XCTest waits around each touch, for its switch is gone");
        }
        if hello["front"] != true {
            bail!("LINE did not come to the front on the iPad. Is it installed and signed in?");
        }
        Ok(())
    }

    fn ask(&mut self, line: &str) -> Result<serde_json::Value> {
        let began = Instant::now();
        let way = self.way.as_mut().context("the iPad is not connected")?;
        writeln!(way.get_mut(), "{line}")?;
        let mut answer = String::new();
        let lost = "the test program on the iPad answers no more: it ended, or the cable came off";
        if way.read_line(&mut answer).context(lost)? == 0 {
            bail!(lost);
        }
        if std::env::var_os("ALETSCH_TRACE").is_some() && !self.greeting(line) {
            eprintln!("ipad: {line}: {} ms", began.elapsed().as_millis());
        }
        let told: serde_json::Value = serde_json::from_str(&answer)?;
        if let Some(error) = told["error"].as_str() {
            bail!("the iPad: {error}");
        }
        // For study: every look as it came. It holds the words of the chat.
        if line == "look"
            && let Some(folder) = std::env::var_os("ALETSCH_IPAD_KEEP")
        {
            let mut to = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .mode(0o600)
                .open(Path::new(&folder).join("looks.jsonl"))?;
            to.write_all(answer.as_bytes())?;
        }
        Ok(told)
    }

    /// Whether this line is the word of this run, which is not to be written anywhere.
    fn greeting(&self, line: &str) -> bool {
        !["look", "drag ", "picture "]
            .iter()
            .any(|asked| line.starts_with(asked))
    }

    fn look(&mut self) -> Result<Look> {
        if let Some((taken, look)) = &self.latest
            && taken.elapsed() < Duration::from_secs(1)
        {
            return Ok(look.clone());
        }
        let look: Look = serde_json::from_value(self.ask("look")?)
            .context("what the iPad told is not understood")?;
        let title = pad::title(&look);
        self.elsewhere = !look.front
            || look.list.is_none()
            || self.title.is_some() && title.is_some() && title != self.title;
        self.latest = Some((Instant::now(), look.clone()));
        Ok(look)
    }

    /// What a strip of the screen says, line by line.
    fn words_in(&mut self, part: Frame) -> Result<String> {
        let told = self.ask(&format!(
            "picture {:.0} {:.0} {:.0} {:.0}",
            part.x, part.y, part.width, part.height
        ))?;
        let png = unpacked(told["png"].as_str().unwrap_or_default());
        if png.is_empty() {
            return Ok(String::new());
        }
        if let Some(folder) = std::env::var_os("ALETSCH_IPAD_KEEP") {
            let name = format!("strip-{:03}.png", self.rooms.len());
            write_private(&Path::new(&folder).join(name))?.write_all(&png)?;
        }
        if self.eyes.is_none() {
            self.eyes = Some(crate::macocr::Vision::new("chi_tra+eng")?);
        }
        let eyes = self.eyes.as_mut().context("the reader of pictures")?;
        let lines = eyes.lines(&png)?;
        Ok(lines
            .iter()
            .map(|line| line.text.trim())
            .collect::<Vec<_>>()
            .join(" "))
    }

    /// Whether a place between rows is in view that was not looked at yet.
    fn has_new_place(&self, look: &Look, list: Frame) -> bool {
        pad::rooms(look).iter().any(|room| {
            !self.rooms.contains_key(&room.between)
                && room.frame.bottom() > list.y
                && room.frame.y < list.bottom()
        })
    }

    /// What one place between rows shows. LINE may still be drawing it, so it gets three looks.
    fn stands_in(&mut self, room: &pad::Room, today: chrono::NaiveDate) -> Result<Stands> {
        // LINE puts a day in the middle. What a picture behind the chat says beside it would be
        // read as one line with the day, so the middle is looked at first, and narrower then.
        for (tried, width) in [180.0, 110.0, room.frame.width].into_iter().enumerate() {
            let text = self.words_in(room.middle(width))?;
            let day = pad::day_in(&text, today);
            if std::env::var_os("ALETSCH_TRACE").is_some() {
                let what = day.clone().unwrap_or_else(|| crate::mask(&text));
                eprintln!(
                    "ipad: a place {:.0} high, look {tried}: {} {what}",
                    room.frame.height,
                    if day.is_some() { "the day" } else { "no day:" }
                );
            }
            if let Some(day) = day {
                return Ok(Stands::Day(day));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        Ok(Stands::Unread)
    }

    /// The days that stand between the rows of a look. They are read from the screen once, as
    /// soon as the place of one is well in view, and known from then on.
    fn days(&mut self, look: &Look, list: Frame) -> Result<Vec<Node>> {
        let view = looked_at(list);
        let today = self.today();
        let mut days = Vec::new();
        for room in pad::rooms(look) {
            let stands = match self.rooms.get(&room.between) {
                Some(stands) => stands.clone(),
                None if room.frame.y < view.start || room.frame.bottom() > view.end => continue,
                None => {
                    let stands = self.stands_in(&room, today)?;
                    self.rooms.insert(room.between.clone(), stands.clone());
                    stands
                }
            };
            match stands {
                Stands::Day(day) => days.push(room.day(&day)),
                // Over the first row there may be nothing yet. Elsewhere a day that is not
                // known would put all that is older under a wrong one: the reading ends there.
                Stands::Unread if room.for_a_day() && !room.first() => days.push(room.day("?")),
                Stands::Unread => {}
            }
        }
        Ok(days)
    }

    fn finish(&mut self) {
        if let Some(mut way) = self.way.take() {
            let _ = writeln!(way.get_mut(), "end");
        }
        if let Some((mut child, folder)) = self.running.take() {
            let began = Instant::now();
            while matches!(child.try_wait(), Ok(None)) {
                if began.elapsed() > Duration::from_secs(20) {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            // Xcode's own report of the run: nothing of it is needed.
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// Base64, as the runner sends a picture.
fn unpacked(text: &str) -> Vec<u8> {
    const SIGNS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut out, mut held, mut bits) = (Vec::with_capacity(text.len() * 3 / 4), 0u32, 0);
    for sign in text.bytes().take_while(|sign| *sign != b'=') {
        let Some(value) = SIGNS.iter().position(|known| *known == sign) else {
            continue;
        };
        held = (held << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits) as u8);
            held &= (1 << bits) - 1;
        }
    }
    out
}

fn write_private(path: &Path) -> Result<std::fs::File> {
    Ok(std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?)
}

impl Drop for PadLine {
    fn drop(&mut self) {
        self.finish();
    }
}

impl Screen for PadLine {
    fn attach(&mut self, control: Arc<Control>) {
        self.control = Some(control);
    }

    fn begin(&mut self) -> Result<()> {
        let run = self.built(false)?;
        let Err(error) = self.start(&run) else {
            return Ok(());
        };
        self.finish();
        // The signature of a runner built days ago may have run out: built anew, it is signed
        // anew, where that can be done without asking Apple.
        let old = std::fs::metadata(&run)
            .and_then(|m| m.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age > Duration::from_secs(600)));
        if !old || self.stopped() {
            return Err(error);
        }
        let run = self.built(true)?;
        self.start(&run)
    }

    fn end(&mut self) {
        self.finish();
    }

    fn reading_chat(&mut self, title: &str) {
        self.title = Some(title.to_string());
    }

    fn read(&mut self) -> Result<Node> {
        Ok(pad::window(&self.look()?))
    }

    fn rows_in_view(&mut self, list: Frame) -> Result<Vec<Node>> {
        let mut look = self.look()?;
        // The list may have gone by the place of a day without a look at it: back to it.
        let mut back = self.passed.note(&pad::rooms(&look), &self.rooms, list);
        for _ in 0..3 {
            let Some(way) = back else { break };
            if std::env::var_os("ALETSCH_TRACE").is_some() {
                eprintln!("ipad: a place went by: back {way:.0}");
            }
            self.ask(&format!("drag {:.0} held", -way))?;
            self.latest = None;
            look = self.look()?;
            back = self.passed.under(&pad::rooms(&look), list);
        }
        // A picture is taken later than the look that says where: the list, which still glides
        // on a little after a drag, has to stand still first.
        for _ in 0..8 {
            if self.elsewhere || !self.has_new_place(&look, list) {
                break;
            }
            self.latest = None;
            let again = self.look()?;
            let still = pad::rooms(&again) == pad::rooms(&look);
            look = again;
            if still {
                break;
            }
        }
        if self.elsewhere {
            bail!("the chat is not on the screen of the iPad any more");
        }
        let mut rows = pad::rows(&look);
        rows.extend(self.days(&look, list)?);
        rows.sort_by(|a, b| a.frame.y.total_cmp(&b.frame.y));
        Ok(rows)
    }

    fn press(&mut self, _handle: usize) -> Result<()> {
        bail!("nothing is tapped on an iPad")
    }

    fn scroll(&mut self, list: Frame, distance: f64) -> Result<bool> {
        self.latest = None;
        if distance < 0.0 {
            self.passed.waiting.clear();
        }
        // A finger has to stay within the list. Where the list only has to get to its end, it
        // is thrown.
        let most = list.height - 150.0;
        let thrown = distance.abs() > list.height;
        let way = distance.abs().clamp(50.0, most).copysign(distance);
        let how = if thrown { "thrown" } else { "held" };
        let told = self.ask(&format!("drag {way:.0} {how}"))?;
        if told["front"] != true {
            self.elsewhere = true;
        }
        Ok(true)
    }

    fn whole_rows(&self) -> bool {
        true
    }

    fn sways(&self) -> f64 {
        8.0
    }

    fn lost(&self) -> usize {
        // A place where neither a day could be read nor a row told anything.
        self.rooms
            .iter()
            .filter(|(between, stands)| {
                matches!(stands, Stands::Unread) && !between.starts_with('\n')
            })
            .count()
            + self.passed.lost
    }

    fn elsewhere(&self) -> bool {
        self.elsewhere
    }

    fn rests(&mut self, _most: Duration) -> bool {
        // A drag ends with the finger held still, and is answered once it is over.
        true
    }

    fn describe(&self) -> String {
        "LINE on an iPad, read by a UI test".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_of_a_day_that_went_by_is_gone_back_to_or_told() {
        let list = Frame {
            x: 320.0,
            y: 90.0,
            width: 514.0,
            height: 1024.0,
        };
        let room = |between: &str, y: f64| pad::Room {
            between: between.to_string(),
            frame: Frame {
                y,
                height: 41.0,
                ..list
            },
        };
        let known = HashMap::from([("read".to_string(), Stands::Day("今天".to_string()))]);
        let mut passed = Passed::default();
        // Under the view from the start, in view, over the view; the place before the first row.
        let rooms = [
            room("a", 1100.0),
            room("b", 500.0),
            room("c", 100.0),
            room("\nd", 90.0),
            room("read", 95.0),
        ];
        assert_eq!(passed.note(&rooms, &known, list), None);
        assert_eq!(passed.waiting, HashSet::from(["c".to_string()]));
        // It went by, and is still told under the list.
        assert_eq!(passed.note(&[room("c", 1080.0)], &known, list), Some(131.0));
        assert_eq!(passed.under(&[room("c", 900.0)], list), None);
        // It went out of what is told.
        assert_eq!(passed.note(&[room("e", 500.0)], &known, list), None);
        assert_eq!((passed.lost, passed.waiting.len()), (1, 0));
    }

    #[test]
    fn devices_on_the_cable_are_told_from_those_on_the_network() {
        let one = |number: u32, how: &str, id: &str| {
            format!(
                "<dict><key>DeviceID</key><integer>{number}</integer><key>MessageType</key>\
                 <string>Attached</string><key>Properties</key><dict><key>ConnectionType</key>\n\
                 <string>{how}</string><key>DeviceID</key>\n\t<integer>{number}</integer>\
                 <key>SerialNumber</key><string>{id}</string></dict></dict>"
            )
        };
        let told = one(3, "Network", "00001111-000A")
            + &one(7, "USB", "00001111000A222233334444")
            + &one(8, "USB", "0123456789012345678901234567890123456789");
        assert_eq!(
            devices_in(&told),
            [
                Device {
                    number: 7,
                    id: "00001111-000A222233334444".into()
                },
                Device {
                    number: 8,
                    id: "0123456789012345678901234567890123456789".into()
                }
            ]
        );
        assert!(devices_in("<dict></dict>").is_empty());
    }

    #[test]
    fn a_picture_comes_over_as_text() {
        for (text, is) in [
            ("", ""),
            ("QQ==", "A"),
            ("QUI=", "AB"),
            ("QUJDRA==", "ABCD"),
        ] {
            assert_eq!(unpacked(text), is.as_bytes());
        }
        assert_eq!(unpacked("/+8="), [0xff, 0xef]);
    }

    #[test]
    fn the_team_is_taken_from_what_xcode_keeps() {
        let told = "{ \"x\" = ( { isFreeProvisioningTeam = 1; teamID = AB12CD34EF; }, \
                    { teamID = \"1234567890\"; } ); }";
        assert_eq!(teams_in(told), ["AB12CD34EF", "1234567890"]);
    }

    #[test]
    fn what_xcode_says_becomes_what_to_do() {
        assert!(
            trouble("error: No profiles for 'x' were found")
                .is_some_and(|t| t.contains("--ipad-setup"))
        );
        assert!(
            trouble("initialize for UI testing: Timed out while enabling automation mode.")
                .is_some_and(|what| what.contains("passcode"))
        );
        assert!(trouble("something else").is_none());
    }
}

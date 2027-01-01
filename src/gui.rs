//! A small window for those who would rather press a button than type a command: Start, Stop,
//! how far the run is, and what it came to. It runs the same backup as the command line.

use aletsch::job::{Job, Settings, Status, chinese, progress_line, report, trial_report};
use gpui::{
    App, Bounds, Context, Div, FontWeight, Image, ImageFormat, SharedString, Stateful,
    TitlebarOptions, Window, WindowAppearance, WindowBounds, WindowOptions, div, img, prelude::*,
    px, rgb, size,
};
use gpui_platform::application;
use std::sync::Arc;
use std::time::Duration;

mod pages;
use pages::{Open, Page};

/// Where the program comes from.
const HOME_PAGE: &str = "https://github.com/frakw/aletsch";

struct Backup {
    settings: Settings,
    /// The phone that was named when the window was opened, if one was.
    serial: String,
    /// The iPad that was named then.
    pad: String,
    logo: Arc<Image>,
    /// The mark of GitHub, for a light and for a dark window.
    github: [Arc<Image>; 2],
    /// What leads to the light and to the dark window.
    lamps: [Arc<Image>; 2],
    /// Whether the window is dark, where the user chose; else it goes by the system.
    dark: Option<bool>,
    page: Page,
    /// The backups in the folder, once it was looked at.
    shelf: Option<Vec<aletsch::shelf::Entry>>,
    open: Option<Open>,
    /// The backup that is about to be deleted, by its file, until that is confirmed.
    asking: Option<std::path::PathBuf>,
    /// What an export or a removal came to.
    note: Option<String>,
    /// Whether the run is, or was, only a trial.
    trial: bool,
    trial_good: bool,
    /// The backup the last run made.
    made: Option<std::path::PathBuf>,
    chinese: bool,
    job: Option<Job>,
    status: Status,
    /// What the last run came to, line by line.
    result: Vec<String>,
    failed: Option<String>,
    #[cfg(target_os = "macos")]
    panel: Option<aletsch::macpanel::Panel>,
}

impl Backup {
    fn words(&self, chinese: &'static str, english: &'static str) -> &'static str {
        if self.chinese { chinese } else { english }
    }

    /// Whether LINE is read where it does not draw its window: behind others on a Mac.
    fn draws_nothing(&self) -> bool {
        cfg!(target_os = "macos")
            && self.settings.android.is_none()
            && self.settings.ipad.is_none()
            && self.settings.background
    }

    fn start(&mut self, trial: bool, cx: &mut Context<Self>) {
        if self.job.is_some() {
            return;
        }
        self.trial = trial;
        self.result.clear();
        self.failed = None;
        self.made = None;
        self.status = Status::default();
        let mut settings = self.settings.clone();
        settings.keep_screens &= !self.draws_nothing() && settings.ipad.is_none();
        settings.background &= settings.ipad.is_none();
        settings.trial = trial;
        let job = Job::start(settings);
        #[cfg(target_os = "macos")]
        if self.settings.android.is_none() && self.settings.covers() {
            self.panel = aletsch::macpanel::Panel::within_app(job.control());
        }
        self.job = Some(job);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                let going = this.update(cx, |this, cx| {
                    this.look();
                    cx.notify();
                    this.job.is_some()
                });
                if !going.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(job) = &self.job {
            job.stop();
        }
        cx.notify();
    }

    /// Take in where the run stands, and what it came to once it is done.
    fn look(&mut self) {
        let Some(job) = &mut self.job else { return };
        self.status = job.status();
        #[cfg(target_os = "macos")]
        if self.status.window.is_some()
            && let Some(panel) = &mut self.panel
        {
            panel.look();
        }
        if job.finished() {
            match job.outcome() {
                Ok(outcome) if self.trial => {
                    let (good, told) =
                        trial_report(&outcome, self.status.progress.messages, self.chinese);
                    self.trial_good = good;
                    self.result = told;
                }
                Ok(outcome) => {
                    self.result = report(&outcome, self.chinese);
                    self.made = Some(outcome.json);
                }
                Err(error) => self.failed = Some(format!("{error:#}")),
            }
            self.job = None;
            #[cfg(target_os = "macos")]
            {
                self.panel = None;
            }
        }
    }
}

/// What to do about an error that is met often, in Chinese.
fn hint(error: &str) -> Option<&'static str> {
    [
        (
            "No Android device answers",
            "找不到手機。請接上 USB 線、打開「USB 偵錯」，並在手機上按「允許」。",
        ),
        (
            "The Android device is not ready",
            "手機還沒準備好。請解鎖手機，並在詢問時按「允許」。",
        ),
        (
            "platform-tools",
            "找不到 Android 的 platform-tools。請把 aletsch 放進 platform-tools 資料夾。",
        ),
        (
            "more than one device",
            "接了不只一支手機，請只留下要備份的那一支。",
        ),
        (
            "needs Android 11",
            "背景備份需要 Android 11 以上，請改用「前景」。",
        ),
        (
            "in the background. Try again",
            "這個版本的 macOS 不能背景備份，請改用「前景」。",
        ),
        ("second screen", "這支手機不能背景備份，請改用「前景」。"),
        ("LINE is not installed", "手機上沒有安裝 LINE。"),
        (
            "No iPad answers",
            "找不到 iPad。請用線接上這台 Mac、解鎖，並在 iPad 上按「信任」。",
        ),
        (
            "More than one iPad",
            "接了不只一台 iPad 或 iPhone，請只留下要備份的那一台。",
        ),
        (
            "--ipad-setup",
            "iPad 上的測試程式還沒有簽章，或簽章已過期。請打開下面的「第一次設定，或簽章過期」再開始一次。",
        ),
        (
            "does not trust the test program",
            "iPad 還沒信任測試程式。請到 iPad 的「設定 › 一般 › VPN 與裝置管理」，點你的 Apple 帳號並信任，再開始一次。",
        ),
        (
            "Developer Mode is off",
            "iPad 的開發者模式沒有打開。請到「設定 › 隱私權與安全性 › 開發者模式」打開，再開始一次。",
        ),
        (
            "allow the automation",
            "iPad 正在等你允許自動化。請保持解鎖，再開始一次，並在 iPad 詢問時輸入密碼。",
        ),
        (
            "The iPad is locked",
            "iPad 鎖住了。請解鎖並保持亮著，再開始一次。",
        ),
        (
            "on the iPad does not answer",
            "iPad 沒有回應。請解鎖並保持亮著，再開始一次。",
        ),
        (
            "Xcode knows no Apple account",
            "Xcode 還沒有登入 Apple 帳號。請打開 Xcode 的「設定 › 帳號」加入，免費帳號就可以。",
        ),
        (
            "Xcode is not signed in",
            "Xcode 的 Apple 帳號需要重新登入。請打開 Xcode 的「設定 › 帳號」。",
        ),
        (
            "Xcode is needed",
            "讀 iPad 需要 Xcode。請先從 App Store 安裝。",
        ),
        (
            "but not the day they are of",
            "讀到了訊息，但還沒讀到日期，所以沒有存檔。請讓它讀久一點，或在 LINE 捲動一下聊天再試一次。",
        ),
        (
            "LINE tells nothing of its chat",
            "讀不到 LINE 的聊天。如果聊天已經開著，請結束 LINE 再重新打開，然後再試一次。",
        ),
        (
            "LINE shows no chat",
            "LINE 沒有開著聊天。請先打開要備份的聊天。",
        ),
        (
            "LINE for Mac is not running",
            "LINE 沒有開啟。請先打開 LINE 並登入。",
        ),
        (
            "LINE's window is not open",
            "LINE 沒有開啟。請先打開 LINE 並登入，視窗不要縮小。",
        ),
        (
            "LINE has no window",
            "找不到 LINE 的視窗。請打開 LINE，視窗不要縮小。",
        ),
        (
            "LINE has no open window",
            "找不到 LINE 的視窗。請打開 LINE，視窗不要縮小。",
        ),
        ("screen of this Mac", "Mac 的螢幕鎖住了，請解鎖後再試一次。"),
    ]
    .into_iter()
    .find(|(told, _)| error.contains(told))
    .map(|(_, hint)| hint)
}

/// The colours of the logo, light and dark: the same as in the Android app and on the cover.
#[derive(Clone, Copy)]
struct Look {
    /// Behind everything, on the cards, and on what stands on a card.
    ground: u32,
    card: u32,
    well: u32,
    ink: u32,
    soft: u32,
    line: u32,
    terra: u32,
    on_terra: u32,
}

impl Look {
    fn is_dark(self) -> bool {
        self.ground < 0x80_0000
    }

    fn of(window: &Window, chosen: Option<bool>) -> Self {
        let dark = chosen.unwrap_or(matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        match dark {
            true => Self {
                ground: 0x1b1512,
                card: 0x2a211d,
                well: 0x3a2f29,
                ink: 0xf5ece6,
                soft: 0xbcaca2,
                line: 0x43372f,
                terra: 0xdd957a,
                on_terra: 0x2a1610,
            },
            false => Self {
                ground: 0xf7f2ee,
                card: 0xfffdfb,
                well: 0xf3e9e2,
                ink: 0x2a211d,
                soft: 0x6f625b,
                line: 0xe6dbd3,
                terra: 0xb86248,
                on_terra: 0xffffff,
            },
        }
    }

    fn card(self) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_5()
            .rounded(px(18.0))
            .bg(rgb(self.card))
            .border_1()
            .border_color(rgb(self.line))
    }

    fn small(self, words: impl Into<SharedString>) -> Div {
        div()
            .text_xs()
            .text_color(rgb(self.soft))
            .child(words.into())
    }

    /// `main` for what is to be done next, else one of the quieter ones.
    fn button(
        self,
        id: &'static str,
        label: &'static str,
        main: bool,
        live: bool,
    ) -> Stateful<Div> {
        let button = div()
            .id(id)
            .flex_1()
            .py_3()
            .rounded(px(14.0))
            .text_center()
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(if main { self.on_terra } else { self.terra }))
            .bg(rgb(if main { self.terra } else { self.well }))
            .child(label);
        if live {
            button.cursor_pointer().hover(|style| style.opacity(0.88))
        } else {
            button.opacity(0.4)
        }
    }

    /// One of two things to choose from, side by side.
    fn choice(
        self,
        id: &'static str,
        label: &'static str,
        chosen: bool,
        live: bool,
    ) -> Stateful<Div> {
        let choice = div()
            .id(id)
            .flex_1()
            .py_2()
            .rounded(px(10.0))
            .text_center()
            .text_color(rgb(if chosen { self.on_terra } else { self.terra }))
            .when(chosen, |style| {
                style.bg(rgb(self.terra)).font_weight(FontWeight::BOLD)
            })
            .child(label);
        if live {
            choice.cursor_pointer()
        } else {
            choice.opacity(0.5)
        }
    }

    /// What the choices stand in.
    fn choices(self) -> Div {
        div()
            .flex()
            .gap_1()
            .p_1()
            .rounded(px(14.0))
            .bg(rgb(self.well))
    }

    /// A setting that is on or off, with a word on what it does.
    fn switch(
        self,
        id: &'static str,
        label: &'static str,
        about: &'static str,
        on: bool,
        live: bool,
    ) -> Stateful<Div> {
        let knob =
            div()
                .size(px(18.0))
                .rounded_full()
                .bg(rgb(if on { self.on_terra } else { self.card }));
        let track = div()
            .flex()
            .flex_none()
            .items_center()
            .w(px(42.0))
            .h(px(24.0))
            .p(px(3.0))
            .rounded_full()
            .bg(rgb(if on { self.terra } else { self.line }))
            .when(on, |style| style.justify_end())
            .child(knob);
        let switch = div()
            .id(id)
            .flex()
            .items_center()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(label)
                    .child(self.small(about)),
            )
            .child(track);
        if live {
            switch.cursor_pointer()
        } else {
            switch.opacity(0.5)
        }
    }
}

impl Render for Backup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = Look::of(window, self.dark);
        let other = match self.page {
            Page::Home => None,
            Page::Shelf => Some(self.shelf_page(look, cx)),
            Page::Help => Some(self.help_page(look, cx)),
            Page::Chat => Some(self.chat_page(look, cx)),
            Page::Screen(at) => Some(self.screen_page(look, at, cx)),
        };
        if let Some(other) = other {
            return div()
                .size_full()
                .bg(rgb(look.ground))
                .text_color(rgb(look.ink))
                .text_sm()
                .child(other)
                .into_any_element();
        }
        let running = self.job.is_some();
        let stopping = self.job.as_ref().is_some_and(Job::stopping);
        let phone = self.settings.android.is_some();
        let pad = self.settings.ipad.is_some();
        // LINE for Windows is read behind other windows as it is.
        let grounds = phone || (cfg!(target_os = "macos") && !pad);
        let background = grounds && self.settings.background;
        let done = !running && !self.result.is_empty();
        let title = if stopping {
            self.words("正在停止", "Stopping")
        } else if running && self.trial {
            self.words("試讀中", "Trying it out")
        } else if running {
            self.words("備份進行中", "Backing up")
        } else if self.failed.is_some() && self.trial {
            self.words("試讀失敗", "The trial failed")
        } else if self.failed.is_some() {
            self.words("備份沒有完成", "The backup did not finish")
        } else if done && self.trial && self.trial_good {
            self.words("試讀成功", "The trial worked")
        } else if done && self.trial {
            self.words("試讀沒有讀到訊息", "The trial read nothing")
        } else if done {
            self.words("備份結束", "The backup has ended")
        } else {
            self.words("打開要備份的聊天", "Open the chat to back up")
        };
        let next = if stopping {
            self.words("已讀到的內容會存下來。", "What was read will be saved.")
        } else if running && background && !phone {
            self.words(
                "電腦可以照常使用，但請不要關閉 LINE，也不要切換聊天。",
                "You can use the computer, but please do not close LINE or open another chat in it.",
            )
        } else if running && background {
            self.words(
                "手機可以照常使用，但請先不要打開 LINE。",
                "You can use the phone, but please do not open LINE.",
            )
        } else if running && pad && self.status.progress.rows == 0 {
            self.words(
                "正在準備 iPad，第一次需要幾分鐘。請解鎖 iPad，並先不要操作。",
                "Preparing the iPad, which takes some minutes the first time. Please unlock it and leave it alone.",
            )
        } else if running && pad {
            self.words(
                "請先不要操作 iPad，也不要拔掉線。",
                "Please do not use the iPad or unplug it until it finishes.",
            )
        } else if running {
            self.words(
                "請先不要操作 LINE。",
                "Please do not use LINE until it finishes.",
            )
        } else if pad {
            self.words(
                "在 iPad 的 LINE 打開聊天，捲到最新訊息，然後按「開始備份」。",
                "Open it in LINE on your iPad, go to the newest message, then press Start backup.",
            )
        } else if phone {
            self.words(
                "在手機的 LINE 打開聊天，然後按「開始備份」。",
                "Open it in LINE on your phone, then press Start backup.",
            )
        } else {
            self.words(
                "在 LINE 打開聊天，然後按「開始備份」。",
                "Open it in LINE, then press Start backup.",
            )
        };

        let header = div()
            .flex()
            .items_center()
            .gap_3()
            .child(img(self.logo.clone()).size(px(48.0)).flex_none())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .child("Aletsch"),
                    )
                    .child(look.small(self.words("阿萊奇備份器", "LINE chat backup"))),
            )
            .child(
                look.quiet("backups", self.words("備份列表", "Backups"))
                    .on_click(cx.listener(|this, _, _, cx| this.show_shelf(cx))),
            )
            .child(
                div()
                    .id("lamp")
                    .flex_none()
                    .p_1()
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.7))
                    .child(img(self.lamps[usize::from(!look.is_dark())].clone()).size(px(24.0)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let dark = !look.is_dark();
                        this.dark = Some(dark);
                        aletsch::lang::choose_dark(dark);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("github")
                    .flex_none()
                    .p_1()
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.7))
                    .child(img(self.github[usize::from(look.is_dark())].clone()).size(px(24.0)))
                    .on_click(|_, _, cx| cx.open_url(HOME_PAGE)),
            );

        let mut now = look
            .card()
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(look.terra))
                    .child(title),
            )
            .child(div().child(next));
        if running {
            now = now.child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(progress_line(self.status.progress, self.chinese)),
            );
        }
        if let Some(failed) = &self.failed {
            // In plain Chinese first where it is known what to do; what the program said stays.
            if let Some(hint) = self.chinese.then(|| hint(failed)).flatten() {
                now = now.child(div().child(hint));
                now = now.child(look.small(failed.clone()));
            } else {
                now = now.child(div().child(failed.clone()));
            }
        }
        if done {
            let mut lines = div()
                .flex()
                .flex_col()
                .gap_1()
                .p_3()
                .rounded(px(12.0))
                .bg(rgb(look.well))
                .text_xs();
            for line in &self.result {
                lines = lines.child(div().child(line.clone()));
            }
            now = now.child(lines);
        }
        if done && self.made.is_some() {
            now = now.child(
                div().flex().child(
                    look.button(
                        "view",
                        self.words("檢視備份", "View the backup"),
                        false,
                        true,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.show_last(cx))),
                ),
            );
        }
        let now = now.child(if running {
            div().flex().child(
                look.button("stop", self.words("停止", "Stop"), true, !stopping)
                    .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
            )
        } else {
            // The trial stands beside it: below the settings it went out of view.
            div()
                .flex()
                .gap_3()
                .child(
                    look.button("start", self.words("開始備份", "Start backup"), true, true)
                        .on_click(cx.listener(|this, _, _, cx| this.start(false, cx))),
                )
                .child(
                    look.button("trial", self.words("試讀", "Try it out"), false, true)
                        .flex_none()
                        .w(px(120.0))
                        .on_click(cx.listener(|this, _, _, cx| this.start(true, cx))),
                )
        });

        // Where LINE is, and for a phone whether its own screen is used.
        let mut from = look.choices();
        for (id, label, chosen) in [
            (
                "computer",
                self.words("這台電腦", "This computer"),
                !phone && !pad,
            ),
            ("phone", self.words("Android 手機", "Android phone"), phone),
            ("ipad", "iPad", pad),
        ] {
            // An iPad is read by Xcode, which there is only on a Mac.
            if id == "ipad" && !cfg!(target_os = "macos") {
                continue;
            }
            let one = look.choice(id, label, chosen, !running);
            from = from.child(if running {
                one
            } else {
                one.on_click(cx.listener(move |this, _, _, cx| {
                    if !chosen {
                        // The usual way of each: behind other windows here, in front there.
                        this.settings.background = id == "computer" && cfg!(target_os = "macos");
                    }
                    this.settings.android = (id == "phone").then(|| this.serial.clone());
                    this.settings.ipad = (id == "ipad").then(|| this.pad.clone());
                    cx.notify();
                }))
            });
        }
        let setup = pad.then(|| {
            let on = self.settings.ipad_setup;
            let switch = look.switch(
                "setup",
                self.words("第一次設定，或簽章過期", "First-time setup, or the signature expired"),
                self.words(
                    "iPad 備份是實驗性功能，需要 Xcode。會用你的 Apple 帳號建立憑證、註冊這台 iPad，並安裝測試程式。免費帳號的簽章 7 天後要重做。",
                    "iPad backup is experimental and needs Xcode. This creates a certificate with your Apple account, registers the iPad there and installs a test program. With a free account this has to be done again after 7 days.",
                ),
                on,
                !running,
            );
            if running {
                switch
            } else {
                switch.on_click(cx.listener(move |this, _, _, cx| {
                    this.settings.ipad_setup = !on;
                    cx.notify();
                }))
            }
        });
        let ground = grounds.then(|| {
            let mut both = look.choices();
            for (id, label, behind) in [
                ("front", self.words("前景", "Foreground"), false),
                (
                    "back",
                    if phone {
                        self.words("背景（實驗性）", "Background (experimental)")
                    } else {
                        self.words("背景", "Background")
                    },
                    true,
                ),
            ] {
                let one = look.choice(id, label, background == behind, !running);
                both = both.child(if running {
                    one
                } else {
                    one.on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.background = behind;
                        cx.notify();
                    }))
                });
            }
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(both)
                .child(look.small(if background && !phone {
                    self.words(
                        "LINE 可以被其他視窗蓋住，備份時電腦可以照常使用。切換聊天會讓備份停下，已讀到的內容會存下來。",
                        "Other windows can cover LINE, and you can use the computer meanwhile. Opening another chat ends the backup and saves what was read.",
                    )
                } else if !phone {
                    self.words(
                        "LINE 會移到最前面，備份時請不要操作 LINE。",
                        "LINE comes to the front. Please do not use it meanwhile.",
                    )
                } else if background {
                    self.words(
                        "備份時手機可以用其他 App。途中打開 LINE 會讓備份停下，已讀到的內容會存下來。需要 Android 11 以上。",
                        "You can use other apps on the phone meanwhile. Opening LINE ends the backup and saves what was read. Needs Android 11 or later.",
                    )
                } else {
                    self.words(
                        "手機會顯示 LINE 捲動的過程，備份時請不要使用手機。",
                        "The phone shows LINE scrolling. Please do not use the phone meanwhile.",
                    )
                }))
        });

        // A bar over LINE in place of the cover; it follows the cover's own buttons.
        let watches = match &self.job {
            Some(job) => job.control().cover_hidden(),
            None => self.settings.watch,
        };
        let watch = (!phone && !pad && self.settings.covers()).then(|| {
            look.switch(
                "cover",
                self.words("讀取時顯示遮罩", "Cover LINE while reading"),
                self.words(
                    "關掉可以直接看讀取過程。",
                    "Turn it off to watch the reading.",
                ),
                !watches,
                true,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.settings.watch = !watches;
                if let Some(job) = &this.job {
                    job.control().hide_cover(!watches);
                }
                cx.notify();
            }))
        });
        let drawn = !self.draws_nothing() && !pad;
        let keep = look.switch(
            "keep",
            self.words("同時保留聊天畫面", "Also keep the screens"),
            if drawn {
                self.words(
                    "留下照片縮圖和貼圖的樣子，不含原檔。圖片沒有加密，每一百則約占 6 到 7 MB，照片多時會更大。",
                    "Shows photo thumbnails and stickers as they looked, not the original files. The images are not encrypted. Expect 6 to 7 MB per hundred messages, more with many photos.",
                )
            } else if pad {
                self.words("iPad 還不能保留畫面。", "Not possible on an iPad yet.")
            } else {
                self.words(
                    "可以留下照片縮圖和貼圖的樣子。背景備份不能保留畫面，需要時請改用「前景」。",
                    "Shows photo thumbnails and stickers as they looked. Not possible in the background. Choose Foreground for this.",
                )
            },
            self.settings.keep_screens && drawn,
            !running && drawn,
        );
        let keep = if running || !drawn {
            keep
        } else {
            keep.on_click(cx.listener(|this, _, _, cx| {
                this.settings.keep_screens = !this.settings.keep_screens;
                cx.notify();
            }))
        };
        // Each language by its own name, for whoever does not read the other.
        let mut tongues = look.choices();
        for (id, label, chinese) in [("zh", "中文", true), ("en", "English", false)] {
            tongues = tongues.child(
                look.choice(id, label, self.chinese == chinese, true)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.chinese = chinese;
                        aletsch::lang::choose(chinese);
                        cx.notify();
                    })),
            );
        }
        let folder =
            std::path::absolute(&self.settings.out).unwrap_or_else(|_| self.settings.out.clone());
        let settings = look
            .card()
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(self.words("設定", "Settings")),
            )
            .child(look.small(self.words(
                "要備份哪裡的 LINE？手機和 iPad 要先用線接上電腦。",
                "Which LINE to back up? Connect a phone or an iPad by cable first.",
            )))
            .child(from)
            .children(ground)
            .children(setup)
            .children(watch)
            .child(div().h(px(1.0)).bg(rgb(look.line)))
            .child(keep)
            .child(div().h(px(1.0)).bg(rgb(look.line)))
            .child(tongues);

        let foot = div().flex().child(
            look.button("help", self.words("說明", "Help"), false, true)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.page = Page::Help;
                    cx.notify();
                })),
        );

        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .bg(rgb(look.ground))
            .text_color(rgb(look.ink))
            .text_sm()
            .child(header)
            .child(now)
            .child(settings)
            .child(foot)
            .child(look.small(format!(
                "{} {}",
                self.words("存到：", "Saved to:"),
                folder.display()
            )))
            .child(look.small(self.words(
                "只備份文字，不包含照片、影片和檔案。",
                "Text only. Photos, videos and files are not backed up.",
            )))
            .into_any_element()
    }
}

/// Open the window and stay until it is closed.
pub fn run(settings: Settings) {
    aletsch::lang::recall();
    let chinese = chinese();
    application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(520.0), px(720.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Aletsch".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|cx| {
                    let mut backup = Backup {
                        serial: settings.android.clone().unwrap_or_default(),
                        pad: settings.ipad.clone().unwrap_or_default(),
                        settings,
                        logo: Arc::new(Image::from_bytes(
                            ImageFormat::Svg,
                            include_bytes!("../assets/logo.svg").to_vec(),
                        )),
                        github: ["#2a211d", "#f5ece6"].map(|ink| {
                            let mark = include_str!("../assets/github.svg").replace("#2a211d", ink);
                            Arc::new(Image::from_bytes(ImageFormat::Svg, mark.into_bytes()))
                        }),
                        lamps: [
                            include_str!("../assets/sun.svg"),
                            include_str!("../assets/moon.svg"),
                        ]
                        .map(|lamp| {
                            let lamp = lamp.as_bytes().to_vec();
                            Arc::new(Image::from_bytes(ImageFormat::Svg, lamp))
                        }),
                        dark: aletsch::lang::dark(),
                        page: Page::Home,
                        shelf: None,
                        open: None,
                        asking: None,
                        note: None,
                        trial: false,
                        trial_good: false,
                        made: None,
                        chinese,
                        job: None,
                        status: Status::default(),
                        result: Vec::new(),
                        failed: None,
                        #[cfg(target_os = "macos")]
                        panel: None,
                    };
                    // For trying the window out without a hand on the mouse.
                    if std::env::var_os("ALETSCH_GUI_START").is_some() {
                        backup.start(false, cx);
                    }
                    if let Some(page) = std::env::var_os("ALETSCH_GUI_PAGE") {
                        backup.try_page(&page.to_string_lossy(), cx);
                    }
                    backup
                })
            },
        )
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}

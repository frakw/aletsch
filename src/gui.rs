//! A small window for those who would rather press a button than type a command: Start, Stop,
//! how far the run is, and what it came to. It runs the same backup as the command line.

use aletsch::job::{Job, Settings, Status, chinese, progress_line, report};
use gpui::{
    App, Bounds, Context, Div, Stateful, TitlebarOptions, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};
use gpui_platform::application;
use std::time::Duration;

struct Backup {
    settings: Settings,
    /// The phone that was named when the window was opened, if one was.
    serial: String,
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

    fn start(&mut self, cx: &mut Context<Self>) {
        if self.job.is_some() {
            return;
        }
        self.result.clear();
        self.failed = None;
        self.status = Status::default();
        let job = Job::start(self.settings.clone());
        #[cfg(target_os = "macos")]
        if self.settings.android.is_none() && !self.settings.no_panel {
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
                Ok(outcome) => self.result = report(&outcome, self.chinese),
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

fn button(id: &'static str, label: &'static str, live: bool) -> Stateful<Div> {
    let button = div()
        .id(id)
        .px_5()
        .py_2()
        .rounded_md()
        .text_color(rgb(if live { 0xffffff } else { 0x8a8f98 }))
        .bg(rgb(if live { 0x2f6fed } else { 0x2b2e35 }))
        .child(label);
    if live {
        button
            .cursor_pointer()
            .hover(|style| style.bg(rgb(0x4a84f5)))
            .active(|style| style.bg(rgb(0x1f57c8)))
    } else {
        button
    }
}

/// One of a few things to choose from, side by side.
fn choice(id: &'static str, label: &'static str, chosen: bool, live: bool) -> Stateful<Div> {
    let choice = div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_md()
        .bg(rgb(if chosen { 0x2f6fed } else { 0x2b2e35 }))
        .text_color(rgb(if chosen { 0xffffff } else { 0xb5bac2 }))
        .child(label);
    if live {
        choice.cursor_pointer()
    } else {
        choice.opacity(0.5)
    }
}

impl Render for Backup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let running = self.job.is_some();
        let stopping = self.job.as_ref().is_some_and(Job::stopping);
        let phone = self.settings.android.is_some();
        let second = self.settings.second_screen;
        let state = if stopping {
            self.words(
                "正在停止，已讀到的內容會存下來…",
                "Stopping. What was read will be saved…",
            )
        } else if running && phone && second {
            self.words(
                "正在背景備份。手機可以照常使用，但請先不要打開 LINE",
                "Backing up in the background. You can use the phone, but please do not open LINE",
            )
        } else if running {
            self.words(
                "備份進行中，請先不要操作 LINE",
                "Backing up. Please do not use LINE until it finishes",
            )
        } else if self.settings.android.is_some() {
            self.words(
                "在手機的 LINE 打開要備份的聊天，然後按「開始」",
                "Open the chat in LINE on your phone, then press Start",
            )
        } else {
            self.words(
                "在 LINE 打開要備份的聊天，然後按「開始」",
                "Open the chat in LINE, then press Start",
            )
        };
        let progress = if running || self.status.progress.rows > 0 {
            progress_line(self.status.progress, self.chinese)
        } else {
            self.words(
                "只備份文字，不包含照片、影片和檔案",
                "Text only. Photos, videos and files are not backed up",
            )
            .to_string()
        };
        let folder = format!(
            "{} {}",
            self.words("存到：", "Saved to:"),
            self.settings.out.display()
        );
        let keeps = self.settings.keep_screens;
        let keep = div()
            .id("keep")
            .flex()
            .flex_col()
            .gap_1()
            .child(format!(
                "{} {}",
                if keeps { "☑" } else { "☐" },
                self.words(
                    "同時保留聊天畫面，方便日後對照",
                    "Also keep the screens, to look back at later",
                )
            ))
            .child(div().text_xs().text_color(rgb(0x9aa0a8)).child(self.words(
                "圖片沒有加密，打開就看得到聊天內容。手機的聊天每一百則大約占 6 到 7 MB，照片多時會更大。",
                "The images are not encrypted and show the chat in full. Expect 6 to 7 MB per hundred messages from a phone, more with many photos.",
            )));
        let keep = if running {
            keep.opacity(0.5)
        } else {
            keep.cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings.keep_screens = !this.settings.keep_screens;
                    cx.notify();
                }))
        };
        // Where LINE is, and for a phone whether its own screen is used.
        let from = div()
            .flex()
            .gap_2()
            .child({
                let this = choice(
                    "computer",
                    self.words("這台電腦的 LINE", "LINE on this computer"),
                    !phone,
                    !running,
                );
                if running {
                    this
                } else {
                    this.on_click(cx.listener(|this, _, _, cx| {
                        this.settings.android = None;
                        this.settings.second_screen = false;
                        cx.notify();
                    }))
                }
            })
            .child({
                let this = choice(
                    "phone",
                    self.words("接著電腦的 Android 手機", "Connected Android phone"),
                    phone,
                    !running,
                );
                if running {
                    this
                } else {
                    this.on_click(cx.listener(|this, _, _, cx| {
                        if this.settings.android.is_none() {
                            this.settings.android = Some(this.serial.clone());
                        }
                        cx.notify();
                    }))
                }
            });
        let ground = phone.then(|| {
            let mut both = div().flex().gap_2();
            for (id, label, background) in [
                ("front", self.words("前景", "Foreground"), false),
                ("back", self.words("背景（實驗性）", "Background (experimental)"), true),
            ] {
                let one = choice(id, label, second == background, !running);
                both = both.child(if running {
                    one
                } else {
                    one.on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.second_screen = background;
                        cx.notify();
                    }))
                });
            }
            div().flex().flex_col().gap_1().child(both).child(
                div()
                    .text_xs()
                    .text_color(rgb(0x9aa0a8))
                    .child(if second {
                        self.words(
                            "備份時手機可以用其他 App。途中打開 LINE 會讓備份停下，已讀到的內容會存下來。需要 Android 11 以上。",
                            "You can use other apps on the phone meanwhile. Opening LINE ends the backup and saves what was read. Needs Android 11 or later.",
                        )
                    } else {
                        self.words(
                            "手機會顯示 LINE 捲動的過程，備份時請不要使用手機。",
                            "The phone shows LINE scrolling. Please do not use the phone meanwhile.",
                        )
                    }),
            )
        });
        // A bar over LINE in place of the cover; what is ticked follows the cover's own buttons.
        let watches = match &self.job {
            Some(job) => job.control().cover_hidden(),
            None => self.settings.watch,
        };
        let watch = (self.settings.android.is_none() && !self.settings.no_panel).then(|| {
            div()
                .id("watch")
                .cursor_pointer()
                .child(format!(
                    "{} {}",
                    if watches { "☑" } else { "☐" },
                    self.words("讀取時顯示 LINE 畫面", "Show LINE while reading")
                ))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings.watch = !watches;
                    if let Some(job) = &this.job {
                        job.control().hide_cover(!watches);
                    }
                    cx.notify();
                }))
        });
        let mut page = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_5()
            .bg(rgb(0x17191d))
            .text_color(rgb(0xe6e8eb))
            .text_sm()
            .child(div().text_xl().child("aletsch"))
            .child(from)
            .children(ground)
            .child(div().child(state))
            .child(div().text_color(rgb(0x9aa0a8)).child(progress))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        button("start", self.words("開始", "Start"), !running)
                            .on_click(cx.listener(|this, _, _, cx| this.start(cx))),
                    )
                    .child(
                        button("stop", self.words("停止", "Stop"), running && !stopping)
                            .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
                    ),
            )
            .children(watch)
            .child(keep)
            .child(div().text_xs().text_color(rgb(0x9aa0a8)).child(folder));
        if let Some(failed) = &self.failed {
            page = page.child(div().text_color(rgb(0xff7b72)).child(failed.clone()));
        }
        if !self.result.is_empty() {
            let mut lines = div()
                .flex()
                .flex_col()
                .gap_1()
                .p_3()
                .rounded_md()
                .bg(rgb(0x20232a));
            for line in &self.result {
                lines = lines.child(div().child(line.clone()));
            }
            page = page.child(lines);
        }
        page
    }
}

/// Open the window and stay until it is closed.
pub fn run(settings: Settings) {
    let chinese = chinese();
    application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(580.0), px(700.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("aletsch".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|cx| {
                    let mut backup = Backup {
                        serial: settings.android.clone().unwrap_or_default(),
                        settings,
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
                        backup.start(cx);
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

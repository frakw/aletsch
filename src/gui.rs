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
        self.job = Some(Job::start(self.settings.clone()));
        #[cfg(target_os = "macos")]
        if self.settings.android.is_none() {
            self.panel = aletsch::macpanel::Panel::within_app();
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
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
        let before = self.status.window;
        self.status = job.status();
        #[cfg(target_os = "macos")]
        if let Some(panel) = &mut self.panel {
            if let Some((window, messages)) = self.status.window
                && before != self.status.window
            {
                panel.place(window, messages);
            }
            let hint = (
                "要停止：按 aletsch 視窗的「停止」",
                "To stop: Stop in aletsch's window",
            );
            panel.say(&aletsch::job::panel_text(
                self.status.progress,
                self.chinese,
                job.stopping(),
                hint,
            ));
        }
        #[cfg(not(target_os = "macos"))]
        let _ = before;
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

impl Render for Backup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let running = self.job.is_some();
        let stopping = self.job.as_ref().is_some_and(Job::stopping);
        let state = if stopping {
            self.words(
                "正在結束，已讀到的會保留…",
                "Ending; what was read is kept…",
            )
        } else if running {
            self.words(
                "備份進行中，請先不要操作 LINE",
                "Backing up. Please leave LINE alone",
            )
        } else if self.settings.android.is_some() {
            self.words(
                "在手機的 LINE 打開要備份的聊天，然後按「開始」",
                "Open the chat to back up in LINE on the phone, then press Start",
            )
        } else {
            self.words(
                "在 LINE 打開要備份的聊天，然後按「開始」",
                "Open the chat to back up in LINE, then press Start",
            )
        };
        let progress = if running || !self.result.is_empty() {
            progress_line(self.status.progress, self.chinese)
        } else {
            self.words(
                "只備份文字；照片、影片、檔案不備份",
                "Text only: photos, videos and files are not backed up",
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
                    "同時保留聊天畫面，之後可以對照原本的樣子",
                    "Also keep the screens, to look at the original later",
                )
            ))
            .child(div().text_xs().text_color(rgb(0x9aa0a8)).child(self.words(
                "畫面是看得懂的聊天內容（沒有加密），存在文字檔旁邊；手機聊天每一百則約 6–7 MB，照片多的更大。不要了就刪除名稱結尾是 screens 的資料夾和同名的 .html",
                "Screens are readable chat content (not encrypted), saved beside the text: 6–7 MB for a hundred messages of a phone, more with many photos. To be rid of them delete the folder ending in “screens” and the .html of the same name",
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
        let bounds = Bounds::centered(None, size(px(580.0), px(620.0)), cx);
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

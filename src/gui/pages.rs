//! The pages beside the first one: the backups there are, one of them as a chat, and the
//! screens that were kept with it.

use super::{Backup, Look};
use aletsch::shelf::{self, Entry, Said, Written};
use chrono::{DateTime, Datelike, Local, NaiveDate};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, ListAlignment, ListOffset, ListState, ObjectFit,
    SharedString, WeakEntity, div, image_cache, img, list, prelude::*, px, retain_all, rgb,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Home,
    Shelf,
    Help,
    Chat,
    /// One of the kept screens, counted from 0.
    Screen(usize),
}

/// A backup that is being looked at.
pub(super) struct Open {
    entry: Entry,
    written: Arc<Written>,
    rows: Arc<Vec<Row>>,
    list: ListState,
    pictures: Vec<PathBuf>,
}

/// What stands under each other in a chat: the days, and the lines by their number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Day(NaiveDate),
    /// Whether the sender is told: not again while the same one goes on.
    Line(usize, bool),
}

fn rows(lines: &[Said]) -> Vec<Row> {
    let mut rows = Vec::with_capacity(lines.len() + 64);
    let mut before: Option<&Said> = None;
    for (at, line) in lines.iter().enumerate() {
        let same_day = before.is_some_and(|before| before.date == line.date);
        if !same_day {
            rows.push(Row::Day(line.date));
        }
        let goes_on = same_day
            && before.is_some_and(|before| !before.is_notice() && before.sender == line.sender);
        rows.push(Row::Line(at, !goes_on));
        before = Some(line);
    }
    rows
}

fn day(date: NaiveDate, chinese: bool) -> String {
    const ZH: [&str; 7] = ["一", "二", "三", "四", "五", "六", "日"];
    if chinese {
        let weekday = ZH[date.weekday().num_days_from_monday() as usize];
        format!("{}（{weekday}）", date.format("%Y/%m/%d"))
    } else {
        date.format("%a, %Y-%m-%d").to_string()
    }
}

/// Which LINE a backup was read from.
fn from(source: &str, chinese: bool) -> &'static str {
    let (zh, en) = match source {
        source if source.starts_with("line-mac") => ("Mac", "Mac"),
        source if source.starts_with("line-windows") => ("Windows", "Windows"),
        source if source.starts_with("line-android") => ("Android", "Android"),
        source if source.starts_with("line-ipad") => ("iPad", "iPad"),
        _ => ("其他", "Other"),
    };
    if chinese { zh } else { en }
}

/// How far back a backup goes, in a word.
fn whole(entry: &Entry, chinese: bool) -> &'static str {
    let (zh, en) = match entry.ended.as_str() {
        "beginning" => ("完整", "Complete"),
        "this_computer" => ("這台裝置有的都讀完了", "All this device has"),
        _ => ("只備份到一部分", "A part of the chat"),
    };
    if chinese { zh } else { en }
}

fn count(number: usize) -> String {
    aletsch::helper::grouped(number)
}

fn days(entry: &Entry) -> String {
    match (entry.first, entry.last) {
        (Some(first), Some(last)) if first != last => format!("{first} – {last}"),
        (Some(day), _) => day.to_string(),
        _ => String::new(),
    }
}

/// A quiet colour for a name, always the same one.
fn colour_of(name: &str) -> u32 {
    const COLOURS: [u32; 7] = [
        0x8c6d5a, 0x5f7f79, 0x7d6a92, 0x9a7440, 0x57779a, 0x93606c, 0x6c7f52,
    ];
    let sum = name
        .chars()
        .fold(7u32, |sum, c| sum.wrapping_mul(31).wrapping_add(c as u32));
    COLOURS[sum as usize % COLOURS.len()]
}

/// Where a file is saved to first.
fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// A copy of a file; onto itself it would be lost.
fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if to.exists() && from.canonicalize()? == to.canonicalize()? {
        return Ok(());
    }
    std::fs::copy(from, to).map(|_| ())
}

impl Look {
    /// A small button for what is done now and then.
    pub(super) fn quiet(
        self,
        id: impl Into<gpui::ElementId>,
        label: impl Into<SharedString>,
    ) -> gpui::Stateful<Div> {
        div()
            .id(id)
            .flex_none()
            .px_3()
            .py(px(6.0))
            .rounded(px(10.0))
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(self.terra))
            .bg(rgb(self.well))
            .cursor_pointer()
            .hover(|style| style.opacity(0.8))
            .child(label.into())
    }

    fn tag(self, words: impl Into<SharedString>) -> Div {
        div()
            .flex_none()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .text_xs()
            .text_color(rgb(self.soft))
            .bg(rgb(self.well))
            .child(words.into())
    }
}

impl Backup {
    /// Look at what is in the folder, without holding up the window.
    pub(super) fn show_shelf(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Shelf;
        self.open = None;
        self.asking = None;
        self.note = None;
        self.fill_shelf(cx);
        cx.notify();
    }

    pub(super) fn fill_shelf(&mut self, cx: &mut Context<Self>) {
        let folder = self.settings.out.clone();
        let found = cx
            .background_executor()
            .spawn(async move { shelf::all(&folder) });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |this, cx| {
                this.shelf = Some(found);
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn show_chat(&mut self, entry: Entry, cx: &mut Context<Self>) {
        self.note = None;
        self.asking = None;
        let read = cx.background_executor().spawn(async move {
            let written = shelf::read(&entry.json)?;
            let rows = rows(&written.lines);
            let pictures = entry.pictures();
            anyhow::Ok((entry, written, rows, pictures))
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            let _ = this.update(cx, |this, cx| {
                match read {
                    Ok((entry, written, rows, pictures)) => {
                        // The newest message first in sight, as in LINE.
                        let list = ListState::new(rows.len(), ListAlignment::Bottom, px(600.0));
                        this.open = Some(Open {
                            entry,
                            written: Arc::new(written),
                            rows: Arc::new(rows),
                            list,
                            pictures,
                        });
                        this.page = Page::Chat;
                    }
                    Err(error) => this.note = Some(format!("{error:#}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Open a page without a hand on the mouse: `shelf`, `chat`, or `screen`, the last two of
    /// the newest backup in the folder.
    pub(super) fn try_page(&mut self, page: &str, cx: &mut Context<Self>) {
        if page == "help" {
            self.page = Page::Help;
            return;
        }
        self.show_shelf(cx);
        if page == "shelf" {
            return;
        }
        let Some(first) = shelf::all(&self.settings.out).into_iter().next() else {
            return;
        };
        self.show_chat(first, cx);
        if page == "screen" {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(1))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.page = Page::Screen(0);
                    cx.notify();
                });
            })
            .detach();
        }
    }

    /// The backup that was just made.
    pub(super) fn show_last(&mut self, cx: &mut Context<Self>) {
        let Some(json) = self.made.clone() else {
            return;
        };
        let folder = self.settings.out.clone();
        let found = cx
            .background_executor()
            .spawn(async move { shelf::all(&folder).into_iter().find(|one| one.json == json) });
        cx.spawn(async move |this, cx| {
            if let Some(entry) = found.await {
                let _ = this.update(cx, |this, cx| this.show_chat(entry, cx));
            }
        })
        .detach();
    }

    fn export(&mut self, file: PathBuf, cx: &mut Context<Self>) {
        let name = file
            .file_name()
            .map(|name| name.to_string_lossy().to_string());
        let asked = cx.prompt_for_new_path(&home(), name.as_deref());
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(to))) = asked.await else {
                return;
            };
            let done = copy(&file, &to);
            let _ = this.update(cx, |this, cx| {
                this.note = Some(match done {
                    Ok(()) => format!(
                        "{}{}",
                        this.words("已匯出到 ", "Exported to "),
                        to.display()
                    ),
                    Err(error) => format!(
                        "{}{error}",
                        this.words("匯出失敗：", "It could not be exported: ")
                    ),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn delete(&mut self, entry: &Entry, cx: &mut Context<Self>) {
        self.asking = None;
        self.note = Some(match entry.remove() {
            Ok(()) => format!(
                "{} {}",
                self.words("已刪除，釋放", "Deleted. Freed"),
                shelf::size(entry.bytes)
            ),
            Err(error) => format!("{error:#}"),
        });
        if self.made.as_ref() == Some(&entry.json) {
            self.made = None;
        }
        if let Some(shelf) = &mut self.shelf {
            shelf.retain(|one| one.json != entry.json || one.json.exists());
        }
        self.open = None;
        self.page = Page::Shelf;
        cx.notify();
    }

    fn top(&self, look: Look, title: String, back: Page, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                look.quiet("back", self.words("‹ 返回", "‹ Back"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.note = None;
                        this.asking = None;
                        match back {
                            Page::Shelf => this.show_shelf(cx),
                            page => this.page = page,
                        }
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .child(title),
            )
    }

    fn told(&self, look: Look) -> Option<Div> {
        self.note.as_ref().map(|note| {
            div()
                .p_3()
                .rounded(px(12.0))
                .bg(rgb(look.well))
                .text_xs()
                .child(note.clone())
        })
    }

    /// What can be done with a backup; before one is deleted that is asked once more.
    fn deeds(
        &self,
        look: Look,
        at: usize,
        entry: &Entry,
        opens: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let deeds = div().flex().flex_wrap().items_center().gap_2();
        if self.asking.as_ref() == Some(&entry.json) {
            let gone = entry.clone();
            return deeds
                .child(div().w_full().text_xs().child(format!(
                    "{}（{}）",
                    self.words(
                        "確定刪除這份備份和它的截圖？刪除後無法復原。",
                        "Delete this backup and its screens? This cannot be undone.",
                    ),
                    shelf::size(entry.bytes)
                )))
                .child(
                    look.quiet(("sure", at), self.words("刪除", "Delete"))
                        .bg(rgb(look.terra))
                        .text_color(rgb(look.on_terra))
                        .on_click(cx.listener(move |this, _, _, cx| this.delete(&gone, cx))),
                )
                .child(
                    look.quiet(("keep", at), self.words("取消", "Cancel"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.asking = None;
                            cx.notify();
                        })),
                );
        }
        let shown = entry.clone();
        let json = entry.json.clone();
        let asked = entry.json.clone();
        deeds
            .when(opens, |deeds| {
                deeds.child(
                    look.quiet(("open", at), self.words("檢視", "View"))
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.show_chat(shown.clone(), cx)),
                        ),
                )
            })
            .when(!opens, |deeds| {
                deeds.when(
                    entry.screens.as_ref().is_some_and(|(_, n)| *n > 0),
                    |deeds| {
                        deeds.child(
                            look.quiet(("screens", at), self.words("截圖", "Screens"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.page = Page::Screen(0);
                                    cx.notify();
                                })),
                        )
                    },
                )
            })
            .when_some(entry.text.clone(), |deeds, text| {
                deeds.child(
                    look.quiet(("txt", at), self.words("匯出 TXT", "Export TXT"))
                        .on_click(cx.listener(move |this, _, _, cx| this.export(text.clone(), cx))),
                )
            })
            .child(
                look.quiet(("json", at), self.words("匯出 JSON", "Export JSON"))
                    .on_click(cx.listener(move |this, _, _, cx| this.export(json.clone(), cx))),
            )
            .child(
                look.quiet(("delete", at), self.words("刪除", "Delete"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.asking = Some(asked.clone());
                        cx.notify();
                    })),
            )
    }

    pub(super) fn shelf_page(&self, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let all = self.shelf.as_deref().unwrap_or_default();
        let total: u64 = all.iter().map(|one| one.bytes).sum();
        let mut page = div()
            .id("shelf")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .child(self.top(
                look,
                self.words("備份列表", "Backups").to_string(),
                Page::Home,
                cx,
            ))
            .children(self.told(look));
        if self.shelf.is_none() {
            return page
                .child(look.small(self.words("讀取中…", "Reading…")))
                .into_any_element();
        }
        if all.is_empty() {
            return page
                .child(look.small(self.words("這裡還沒有備份。", "There is no backup here yet.")))
                .into_any_element();
        }
        page = page.child(look.small(format!(
            "{} {} · {}",
            count(all.len()),
            self.words("份備份", if all.len() == 1 { "backup" } else { "backups" }),
            shelf::size(total)
        )));
        for (at, entry) in all.iter().enumerate() {
            let when: DateTime<Local> = entry.written.into();
            let pictures = entry.screens.as_ref().map_or(0, |(_, pictures)| *pictures);
            page = page.child(
                look.card()
                    .flex_none()
                    .gap_2()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .truncate()
                            .child(entry.title.clone()),
                    )
                    .child(look.small(format!(
                        "{}{}",
                        self.words("備份於 ", "Made "),
                        when.format("%Y-%m-%d %H:%M")
                    )))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1()
                            .child(look.tag(format!(
                                "{} {}",
                                count(entry.messages),
                                self.words("則", "messages")
                            )))
                            .child(look.tag(days(entry)))
                            .child(look.tag(from(&entry.source, self.chinese)))
                            .child(look.tag(whole(entry, self.chinese)))
                            .when(pictures > 0, |tags| {
                                tags.child(look.tag(format!(
                                    "{} {}",
                                    count(pictures),
                                    self.words("張截圖", "screens")
                                )))
                            })
                            .child(look.tag(shelf::size(entry.bytes))),
                    )
                    .child(self.deeds(look, at, entry, true, cx)),
            );
        }
        page.into_any_element()
    }

    pub(super) fn help_page(&self, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let on_mac = cfg!(target_os = "macos");
        let parts = [
            (
                self.words("怎麼用", "How to use it"),
                if on_mac {
                    self.words(
                        "在 LINE 打開要備份的聊天，按「開始備份」，等它讀完。LINE 可以被其他視窗蓋住，但不要縮到最小或關閉，也不要切換聊天。按「停止」會保留已經讀到的內容。",
                        "Open the chat in LINE, press Start backup, and wait until it finishes. Other windows may cover LINE, but do not minimize or close it, or open another chat in it. If you press Stop, everything read so far is kept.",
                    )
                } else {
                    self.words(
                        "在 LINE 打開要備份的聊天，按「開始備份」，等它讀完。LINE 可以被其他視窗蓋住，但不要關閉它，也不要切換聊天。按「停止」會保留已經讀到的內容。",
                        "Open the chat in LINE, press Start backup, and wait until it finishes. Other windows may cover LINE, but do not close it or open another chat in it. If you press Stop, everything read so far is kept.",
                    )
                },
            ),
            (
                self.words("第一次使用", "The first time"),
                if on_mac {
                    self.words(
                        "Mac 會要求「輔助使用」和「螢幕與系統錄音」權限：到「系統設定 → 隱私權與安全性」打開 Aletsch，再重新開啟它。",
                        "macOS asks for Accessibility and Screen Recording: turn Aletsch on in System Settings, Privacy & Security, then open it again.",
                    )
                } else {
                    self.words(
                        "不需要另外設定權限。LINE 要先登入，並打開聊天視窗。",
                        "No permission has to be set. LINE must be signed in, with its chat window open.",
                    )
                },
            ),
            (
                self.words("手機和 iPad", "Phones and iPads"),
                if on_mac {
                    self.words(
                        "用線接上電腦，再選「Android 手機」或「iPad」。Android 要開啟「USB 偵錯」，iPad 需要安裝 Xcode。",
                        "Connect it by cable, then choose Android phone or iPad. Android needs USB debugging turned on, an iPad needs Xcode on this Mac.",
                    )
                } else {
                    self.words(
                        "用線接上電腦，再選「Android 手機」。手機要先開啟「USB 偵錯」。",
                        "Connect it by cable, then choose Android phone. USB debugging must be turned on.",
                    )
                },
            ),
            (
                self.words("備份什麼", "What is backed up"),
                self.words(
                    "只備份文字。照片、貼圖和檔案只會留下 [照片] 這類標記。電腦版 LINE 通常只有一部分的舊訊息，要最完整的內容請用 Android 手機備份。",
                    "Text only. Photos, stickers and files are noted with marks such as [照片] (photo). LINE on a computer often has only a part of the older messages. An Android phone gives the most complete backup.",
                ),
            ),
            (
                self.words("試讀", "Try it out"),
                self.words(
                    "讀目前打開的聊天約 15 秒，看看能不能正常讀取，不會存下任何內容。",
                    "Reads the open chat for about 15 seconds to see whether it works. Nothing is saved.",
                ),
            ),
            (
                self.words("隱私", "Privacy"),
                self.words(
                    "Aletsch 只會捲動聊天，不打字、不傳送，內容也不會離開這台電腦。備份檔沒有加密，請自己保管好。",
                    "Aletsch only scrolls the chat. It never types or sends anything, and nothing leaves this computer. The backup files are not encrypted, so keep them safe.",
                ),
            ),
        ];
        let mut card = look.card().flex_none().gap_4();
        for (title, words) in parts {
            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().font_weight(FontWeight::BOLD).child(title))
                    .child(div().text_color(rgb(look.soft)).child(words)),
            );
        }
        div()
            .id("help-page")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .child(self.top(look, self.words("說明", "Help").to_string(), Page::Home, cx))
            .child(card)
            .child(look.small(format!("Aletsch {}", env!("CARGO_PKG_VERSION"))))
            .into_any_element()
    }

    pub(super) fn chat_page(&self, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let Some(open) = &self.open else {
            return self.shelf_page(look, cx);
        };
        let entry = &open.entry;
        let about = [
            format!(
                "{} {}",
                count(entry.messages),
                self.words("則訊息", "messages")
            ),
            days(entry),
            from(&entry.source, self.chinese).to_string(),
            whole(entry, self.chinese).to_string(),
        ]
        .join(" · ");
        let head = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap_3()
            .p_5()
            .pb_3()
            .bg(rgb(look.card))
            .border_b_1()
            .border_color(rgb(look.line))
            .child(self.top(look, entry.title.clone(), Page::Shelf, cx))
            .child(look.small(about))
            .when(open.written.gaps > 0, |head| {
                head.child(look.small(format!(
                    "{} {} {}",
                    self.words("有", "Messages may be missing in"),
                    open.written.gaps,
                    self.words("處可能少了訊息", "places"),
                )))
            })
            .child(self.deeds(look, 0, entry, false, cx))
            .children(self.told(look));
        let (oldest, newest) = (open.list.clone(), open.list.clone());
        let last = open.rows.len();
        let ways = div()
            .flex()
            .flex_none()
            .justify_center()
            .gap_2()
            .py_2()
            .bg(rgb(look.card))
            .border_t_1()
            .border_color(rgb(look.line))
            .child(
                look.quiet("oldest", self.words("↑ 最舊", "↑ Oldest"))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        oldest.scroll_to(ListOffset {
                            item_ix: 0,
                            offset_in_item: px(0.0),
                        });
                        cx.notify();
                    })),
            )
            .child(
                look.quiet("newest", self.words("↓ 最新", "↓ Newest"))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        newest.scroll_to(ListOffset {
                            item_ix: last,
                            offset_in_item: px(0.0),
                        });
                        cx.notify();
                    })),
            );
        let (written, rows) = (Arc::clone(&open.written), Arc::clone(&open.rows));
        let (this, chinese) = (cx.weak_entity(), self.chinese);
        let pictures = Arc::new(open.pictures.clone());
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(head)
            .child(
                div().flex_1().min_h_0().child(
                    list(open.list.clone(), move |at, _, _| match rows.get(at) {
                        Some(Row::Day(date)) => div()
                            .flex()
                            .w_full()
                            .justify_center()
                            .py_3()
                            .child(look.tag(day(*date, chinese)))
                            .into_any_element(),
                        Some(Row::Line(line, named)) => bubble(
                            look,
                            (*line, *named),
                            &written.lines[*line],
                            line.checked_sub(1)
                                .and_then(|before| written.lines[before].screens.first()),
                            chinese,
                            &pictures,
                            this.clone(),
                        ),
                        None => div().into_any_element(),
                    })
                    .size_full(),
                ),
            )
            .child(ways)
            .into_any_element()
    }

    pub(super) fn screen_page(&self, look: Look, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some((open, picture)) = self
            .open
            .as_ref()
            .and_then(|open| Some((open, open.pictures.get(at)?)))
        else {
            return self.chat_page(look, cx);
        };
        let of = open.pictures.len();
        let step = |id: &'static str, label, to: Option<usize>| {
            let button = look.quiet(id, label);
            match to {
                Some(to) => button.on_click(cx.listener(move |this, _, _, cx| {
                    this.page = Page::Screen(to);
                    cx.notify();
                })),
                None => button.opacity(0.4).cursor_default(),
            }
        };
        let steps = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_3()
            .child(step(
                "older",
                self.words("‹ 較舊", "‹ Older"),
                at.checked_sub(1),
            ))
            .child(look.small(format!("{} / {}", at + 1, of)))
            .child(step(
                "newer",
                self.words("較新 ›", "Newer ›"),
                (at + 1 < of).then_some(at + 1),
            ));
        let file = picture.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_5()
            .child(
                self.top(
                    look,
                    self.words("截圖", "Screens").to_string(),
                    Page::Chat,
                    cx,
                )
                .child(
                    look.quiet("file", self.words("開啟圖片", "Open image"))
                        .on_click(move |_, _, cx| cx.open_with_system(&file)),
                ),
            )
            .child(
                // Each picture is let go of when the next one is shown.
                image_cache(retain_all(("screen", at)))
                    .flex_1()
                    .min_h_0()
                    .child(
                        img(picture.clone())
                            .size_full()
                            .object_fit(ObjectFit::Contain),
                    ),
            )
            .child(steps)
            .into_any_element()
    }
}

/// One line of the chat as LINE would show it: one's own at the right.
fn bubble(
    look: Look,
    (at, named): (usize, bool),
    line: &Said,
    before: Option<&String>,
    chinese: bool,
    pictures: &Arc<Vec<PathBuf>>,
    this: WeakEntity<Backup>,
) -> AnyElement {
    let say = |zh: &'static str, en: &'static str| if chinese { zh } else { en };
    if line.is_notice() {
        return div()
            .flex()
            .w_full()
            .justify_center()
            .px_5()
            .py_1()
            .child(
                div()
                    .max_w(px(440.0))
                    .text_xs()
                    .text_center()
                    .text_color(rgb(look.soft))
                    .child(line.text.clone()),
            )
            .into_any_element();
    }
    let own = line.is_own();
    let (ground, ink) = if own {
        (look.terra, look.on_terra)
    } else {
        (look.card, look.ink)
    };
    // "[照片]", "[貼圖]": what stands for something that is no text.
    let stands_in = line.text.starts_with('[') && line.text.ends_with(']');
    let words = div()
        .min_w_0()
        .px_3()
        .py_2()
        .rounded(px(16.0))
        .bg(rgb(ground))
        .text_color(rgb(ink))
        .when(!own, |bubble| {
            bubble.border_1().border_color(rgb(look.line))
        })
        .child(
            div()
                .when(stands_in, |words| words.opacity(0.7))
                .child(line.text.clone()),
        )
        .when(line.cut, |bubble| {
            bubble.child(div().text_xs().opacity(0.7).child(say(
                "LINE 只顯示了開頭，後面還有",
                "LINE showed only the beginning",
            )))
        });
    // At the first message of each screen only.
    let first = line.screens.first().filter(|name| before != Some(name));
    let screen = first.and_then(|name| {
        pictures
            .iter()
            .position(|file| file.file_name().is_some_and(|file| *file == **name))
    });
    let side = div()
        .flex()
        .flex_col()
        .flex_none()
        .justify_end()
        .when(own, |side| side.items_end())
        .text_xs()
        .text_color(rgb(look.soft))
        .when_some(screen, |side, screen| {
            side.child(
                div()
                    .id(("seen", at))
                    .cursor_pointer()
                    .text_color(rgb(look.terra))
                    .child(say("截圖", "Screen"))
                    .on_click(move |_, _, cx: &mut App| {
                        let _ = this.update(cx, |this, cx| {
                            this.page = Page::Screen(screen);
                            cx.notify();
                        });
                    }),
            )
        })
        .child(line.time.clone().unwrap_or_default());
    let row = div().flex().w_full().min_w_0().gap_2();
    if own {
        return row
            .justify_end()
            .px_5()
            .when(named, |row| row.pt_2())
            .pb_1()
            .child(div().w(px(40.0)).flex_none())
            .child(side)
            .child(words)
            .into_any_element();
    }
    let name = line
        .sender
        .as_deref()
        .unwrap_or(say("LINE 沒有說是誰", "LINE does not say who"));
    let face = div().flex_none().size(px(34.0)).when(named, |face| {
        face.flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(rgb(colour_of(name)))
            .text_color(rgb(0xffffff))
            .font_weight(FontWeight::BOLD)
            .child(match &line.sender {
                Some(name) => name.chars().next().unwrap_or('?').to_string(),
                None => "?".to_string(),
            })
    });
    row.px_5()
        .when(named, |row| row.pt_2())
        .pb_1()
        .child(face)
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap_1()
                .when(named, |column| column.child(look.small(name.to_string())))
                .child(div().flex().min_w_0().gap_2().child(words).child(side)),
        )
        .child(div().w(px(24.0)).flex_none())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(day: u32, time: Option<&str>, sender: Option<&str>) -> Said {
        Said {
            date: NaiveDate::from_ymd_opt(2026, 3, day).unwrap(),
            time: time.map(str::to_string),
            sender: sender.map(str::to_string),
            text: "text".to_string(),
            screens: Vec::new(),
            cut: false,
        }
    }

    #[test]
    fn a_day_stands_over_its_lines_and_a_name_over_the_first_of_its_messages() {
        let lines = [
            said(1, None, None),
            said(1, Some("09:00"), Some("Alice")),
            said(1, Some("09:01"), Some("Alice")),
            said(1, Some("09:02"), Some("")),
            said(2, Some("09:03"), Some("")),
        ];
        let day = |day| Row::Day(NaiveDate::from_ymd_opt(2026, 3, day).unwrap());
        assert_eq!(
            rows(&lines),
            [
                day(1),
                Row::Line(0, true),
                Row::Line(1, true),
                Row::Line(2, false),
                Row::Line(3, true),
                day(2),
                Row::Line(4, true),
            ]
        );
    }

    #[test]
    fn a_file_that_is_exported_onto_itself_is_not_lost() {
        let file = std::env::temp_dir().join(format!("aletsch-copy-{}", std::process::id()));
        std::fs::write(&file, "text").unwrap();
        copy(&file, &file).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "text");
        std::fs::remove_file(file).unwrap();
    }
}

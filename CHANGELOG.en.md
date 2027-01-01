# Changelog

[中文](CHANGELOG.md)

## 0.3.0

- **The same backup screen on Windows and Mac**: LINE's window is covered during a backup so you cannot click it by accident. The cover shows the progress and a Stop button.
- **You can hide the cover and watch**: the backup keeps running. Turn off **Cover LINE while reading** or add `--watch` to start that way.
- **On a Mac, backups now run in the background**: other windows can cover LINE while you use the computer. To keep the screens or check the text against screenshots, use the foreground (`--in-foreground`).
- **Reading on a Mac is about five times as fast**: a chat of more than 14,000 lines now takes 12 minutes instead of 59.
- **Long chats on Windows are read faster**: only what was newly loaded is read, instead of the whole chat again each time, and the waits adapt to the speed of the computer and of LINE.
- **Back up an iPad** (experimental, `--ipad`): connect it to a Mac by cable. Needs Xcode and an Apple account. See the [user guide](docs/en/usage.md#ipad-with-a-mac).
- **Switch between Chinese and English** in the settings of the window and the Android app.
- **Background backup for Android phones** (experimental, `--in-background`): LINE is read on an invisible screen while you use other apps. Needs Android 11 or later.
- **The window has a new look** that matches the Android app and supports dark mode.
- **The window can back up an Android phone** and lets you choose foreground or background.
- **The Android app has a new look**: it tells you what to do next, can start from a day you choose, and covers LINE while reading (you can hide the cover).
- Fixed: messages could be missing or doubled in chats that repeat the same short texts with expired photos in between.
- Android app: when a backup ends, the result is shown at the top of the screen. Before, the cover just went away. If a backup does not begin, the reason is shown there too.
- Android app: after you tap Start, it waits three minutes for you to open a chat instead of one.
- Fixed: on a Mac, a chat standing far back was sometimes not read from its newest message.
- Fixed: LINE sometimes shows the place of a message without its text. Such messages were left out without notice. They are now waited for, and otherwise marked as a possible gap.
- Fixed: if the chat was left during a backup, the file could wrongly say that the beginning was reached.
- Fixed: backing up the same chat again, or another chat with the same name, overwrote the earlier files. A new file is now made, such as `(2)`.
- Fixed: on Windows, the screenshot check often counted correct messages as "agree less than 80%". Photos are no longer checked, nothing is compared while the list is moving, and only messages that agree less than half are pointed out.
- The window has a list of your backups: view them, export TXT or JSON, look at the kept screens, or delete them to free space.
- The window shows a backup as chat bubbles, and has Try it out, Help, a light or dark look, and a link to GitHub.
- Fixed: on a Mac, LINE sometimes stopped following the wheel, and the backup ended too early or was saved empty. The list is now moved another way and tried again. If messages were read but not their day, you are told so and no empty file is saved.
- Fixed: on a Mac, a few messages were saved twice while older ones were being loaded.
- Fixed: many identical notices in a row could be taken for the newest end of the chat, and everything newer was missing.
- Fixed: many identical notices in a row were not counted rightly on a Mac. Where their number stays uncertain, the backup marks the place as a possible gap.
- Fixed: on a Mac reading could go on at a quarter of its speed after LINE had once scrolled further than asked.
- Fixed: in the foreground on a Mac, LINE at times ignores scrolling for a moment, which was taken for the newest message, so newer messages were missed. aletsch now makes sure first that the list can be scrolled.
- Fixed: with an Android phone on a computer, the finger could land on an announcement and the chat did not scroll.
- Backing up an Android phone from a computer is faster.
- When the iPad is waiting for you to allow automation, aletsch says what to do.
- The Android app now comes as a ready-made installer.
- With an Android phone on a computer, only some of the messages are checked against screenshots, so that this takes a quarter of the time at most.
- The guide explains that keeping the chat screens saves photo thumbnails.
- LINE's line "Unread messages below" is no longer saved.
- Fixed: a trial that did not come to a day said that no message was read.
- Mac: after it has run for long, LINE may stop telling what is in its chat. You are now told to open LINE again, not only that no chat is open.
- **Try it out** in the window now stands beside **Start backup**.
- The Android app has the list of backups, the chat view, the light or dark look and the link to GitHub too.
- Windows: a backup begins sooner where the chat stands far back: LINE's own button to the newest message is pressed.
- Windows: Stop no longer waits for the whole list while the backup is only starting.
- Windows: no black console window is left beside the app window.
- `--no-panel` now works on Windows too.

## 0.2.0

### New

- **Backups now say whether they are complete**: how far back they go and why reading stopped.
- **Reading on Windows is about twice as fast.**
- **Keep the chat screens** (`--keep-screens`) alongside the text, to look back at later.
- **Android app** (experimental): back up without a computer, and read very long chats in parts. For now you need to build it yourself.
- **Picture mode** (experimental): back up from screenshots alone, on all three platforms.
- **Changing chat backgrounds and telling chat types apart** (experimental).

### Fixed

- Messages that were missing or written twice.
- On Android, reading now stops and saves before LINE runs out of memory and crashes.
- When the sender is unclear, the backup says that LINE did not say who, instead of guessing.
- Long messages that LINE shows only in part are now marked.
- A backup no longer ends when the recognition service briefly fails to respond.
- More date and time formats in Thai and English are understood.

### When upgrading

The JSON format is now `aletsch-transcript/2`, and notices no longer have a `time` field. See [Backup file format](examples/README.en.md).

## 0.1.0

First release: back up the text of LINE chats on Windows, Mac and Android (with a computer).

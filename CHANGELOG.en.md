# Changelog

[中文](CHANGELOG.md)

## 0.3.0

**New**

- **The Android app can be downloaded and installed** (experimental), with no computer needed. Its new look tells you what to do next, and you can choose the day to start from. See [Android app](docs/en/android-app.md).
- **Back up an iPad** (experimental, `--ipad`): connect it to a Mac by cable. Needs Xcode and an Apple account. See the [user guide](docs/en/usage.md#ipad-with-a-mac).
- **A Mac backs up in the background by default**: other windows can cover LINE while you use the computer. To keep the chat screens or check the text against screenshots, use the foreground (`--in-foreground`).
- **Background backup for an Android phone on a computer** (experimental, `--in-background`): you can use other apps on the phone meanwhile. Needs Android 11 or later.
- **The window has a new look**: it can back up an Android phone and an iPad, and has a trial, help, Chinese and English, and a light and a dark look. On Windows, no black console window appears beside it.
- **A list of your backups** (window and Android app): view them as a chat, export TXT or JSON, or delete them to free space.
- **A cover during the backup**: on Windows, on a Mac in the foreground and in the Android app, LINE is covered to prevent accidental clicks, and the progress is shown. You can hide the cover at any time to watch.

**Speed**

- Mac: a chat of more than 14,000 lines now takes 12 minutes instead of 59.
- Long chats on Windows and Android phones on a computer are also read faster. With an Android phone on a computer, only some of the messages are now checked against screenshots.

**Fixed**

- Backing up the same chat again, or another chat with the same name, could overwrite the earlier files. On a computer, a new file is now always made. The Android app joins the new messages to the earlier backup, and makes a separate file for a different chat with the same name.
- Messages could be missing without notice when a chat had been scrolled far back, when it had many identical notices, or when LINE had not provided the text yet. They are now read, or the backup says that messages may be missing.
- Android app: when no message was read, or an earlier backup could not be opened, that backup could be overwritten. It is now left alone.
- Some messages were saved twice in chats that repeat the same short texts, or while older messages were loading.
- When LINE on a Mac ignored scrolling, the backup ended too early or was saved empty.
- If you left the chat during a backup, the file could wrongly say that the beginning was reached.
- On Windows, the screenshot check often listed correct messages as not matching.

**Other**

- LINE's line "Unread messages below" is no longer saved.
- `--no-panel` now works on Windows too, and the new `--watch` starts without covering LINE.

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

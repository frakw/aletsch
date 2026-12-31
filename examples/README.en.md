# Backup file format

[← Home](../README.en.md) · [中文](README.md)

Each backup creates two files, named after the chat:

- [`example.txt`](example.txt) is for reading. Its format is close to LINE's own chat history file.
- [`example.json`](example.json) is for programs and holds more detail.

The chat and names in the samples are made up. The samples are deliberately incomplete, to show what that looks like.

## TXT

One line per message: time, sender and text, separated by tabs. A date line comes before each day.

- Your own messages appear under 我 ("me"). Change this with `--me`.
- Photos, stickers and the like are written as `[照片]` (photo) or `[貼圖]` (sticker).
- "Incomplete" below the title means the start of the chat was not reached, or some parts could not be joined.
- Notices such as "someone joined" have no sender. LINE does not show their time, so the time of the previous message is used.
- Messages you unsent yourself are left out of the TXT file but are in the JSON file.

## JSON

### The whole backup

| Field | Meaning |
|---|---|
| `format` | Format version, currently `aletsch-transcript/2` |
| `source` | `line-windows`, `line-mac`, `line-android` (with a computer) or `line-android-app` |
| `title` | Chat name |
| `reached_start` | Whether the start of the whole chat was definitely reached. Always `false` for LINE on a computer, which cannot tell whether the phone has older messages |
| `ended` | Why reading stopped; see below |
| `read_back_to` | The oldest day read, if the start was not reached |
| `gaps` | Number of places that could not be joined, where messages may be missing |
| `kind` | Chat type; only with `--chat-kind` |
| `screens` | Folder with the saved screens; only with `--keep-screens` |
| `lines` | All messages, oldest first |

### Each message

| Field | Meaning |
|---|---|
| `date`, `time` | Date and time. Notices have no `time` |
| `sender` | The sender. An empty string is you; `null` means LINE did not say who. Notices do not have this field |
| `text` | The message |
| `seen` | Check score, 0 to 100 |
| `cut` | `true` if LINE showed only the start of the message |
| `screens` | Images showing this message; only with `--keep-screens` |

### The check score, `seen`

How much of the message was also found in the screenshot. `100` means all of it. It is not an accuracy score for the whole backup.

**A low score does not mean the text is wrong.** `text` comes from LINE and is usually correct. Low scores mostly come from recognition struggling with things like links and emoji. If there is no `seen`, the message was not checked.

### Why reading stopped, `ended`

| Value | Meaning |
|---|---|
| `beginning` | Reached the start of the chat |
| `this_computer` | LINE on this computer has nothing older; the phone may |
| `since` | Reached the date given with `--since` |
| `time` | Reached the limit set with `--minutes` |
| `stopped` | Stopped by the user |
| `memory` | LINE was running out of memory |
| `lines` | Reached the Android app's limit for one run |
| `left` | The chat was left, or LINE was closed |
| `stuck` | The chat would not scroll |
| `words` | A date or time could not be understood |
| `failed` | Something went wrong |

## Moving from format version 1

`aletsch-transcript/1` gave notices the time of the previous message. Version 2 leaves `time` out, so programs reading the JSON must accept messages without it.

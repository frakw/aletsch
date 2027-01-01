# Accuracy and known limits

[← Home](../../README.en.md) · [中文](../accuracy.md)

## How aletsch reads a chat

LINE provides the text, sender and time of each message on screen to screen readers. The default mode reads this same information rather than recognizing text in images, so recognition cannot introduce typos. LINE does sometimes shorten or leave out content; see [Known limits](#known-limits).

When it runs on a computer, aletsch also runs text recognition on screenshots to point out messages worth a second look. This never changes the text in the backup. With an Android phone on a computer, only some messages are checked. Background backups on a Mac, the iPad and the Android app do not have this check.

This page does not cover [picture mode](picture-mode.md), which relies on screenshots alone.

## Compared with LINE's own chat history

We exported chats with LINE's own chat history feature on the phone and compared them, message by message, with backups made by aletsch 0.2.0 and the versions leading up to it (December 2026). These results come from a few devices and chats and may differ on yours.

LINE's history counts each photo in a group sent together; aletsch counts the group as one message. A lower count does not always mean something is missing.

| Platform | Chat | LINE's history | Result |
|---|---|---|---|
| Android app | One very long chat | 15,890 messages | No messages missing; all senders, times and order correct; 16 texts differ, mostly unnamed LINE emoji |
| Mac | Friend | 448 messages | All found, with correct senders and times |
| Mac | Community, last 33 days | 1,373 messages | 1,278 found, 1 wrong sender (since fixed) |
| Windows | Friend | 451 messages | LINE for Windows had only 328; all were read correctly |
| Windows | Community, last month | 1,311 messages | 1,222 found, with correct senders and times |

More than 90% of the difference in the two communities comes from photos sent together.

## Android app

The test in the table was read in five parts. LINE on that phone had already loaded those messages before. When old messages were loaded for the first time, an earlier version missed or misread a few of them. The causes are fixed. We then tested two chats again. One was compared with the file LINE exports: all 451 messages were correct. The other repeats the same short texts with expired photos in between: the app and the computer read the same 664 lines. Agreement between the two does not prove that nothing is missing, but it shows that the result is stable.

All of these tests were done on one phone. For important chats, we suggest also keeping a copy made with LINE's own chat history feature.

## iPad

We read the same 13 days of one community chat on an iPad and on a Mac. Both gave 1,094 lines. 1,092 matched, all with the same time; 2 messages were read wrongly, and the cause has been fixed.

We read another chat, with a friend, to its beginning and compared it with the history exported from LINE on the phone. All 113 messages on the iPad were correct, including the user's own. The export has 451 messages; LINE on the iPad does not show the other 338. That is why backups from an iPad are also marked as possibly incomplete.

LINE on an iPad can also lack a long stretch in the middle. In one chat, two messages next to each other on the iPad were more than a year apart, while the phone had messages in between. When you read a backup, watch for dates that suddenly jump.

This is one iPad. Holding the iPad sideways, and an iPhone, have not been tested.

## LINE on a computer may be missing messages

LINE on a computer does not always have every message. In the Windows friend chat above, 123 messages existed only on the phone, and nothing on screen showed that they were missing. That is why every backup made from a computer is marked "may be incomplete".

## Speed

| Method | Lines per minute (approx.) |
|---|---|
| Mac (background) | About 1,200 |
| Windows | 400 to 630 |
| Android app (phone) | 400 to 700 |
| Android with a computer (phone) | 330 to 470 |
| iPad with a Mac | About 120 |

On Windows, LINE itself loads old messages more slowly as the chat gets longer, and reading slows down with it. On a Mac, a community chat of more than 14,000 lines took 12 minutes, with no slowdown.

## Known limits

- Old messages that LINE has not loaded, and unsent or deleted messages, cannot be read.
- For notes and albums, only the text on the card in the chat is saved.
- Notices such as "someone joined" have no time on screen. The TXT file uses the time of the previous message; the JSON file leaves it out.
- On Windows, line breaks inside a message become spaces.
- LINE on a computer shows only the start of messages longer than about a thousand characters. The rest cannot be read, and the backup says so.
- LINE for Mac does not say who made a call. The backup shows `[LINE 沒有說是誰]` ("LINE does not say who").
- If many new messages arrive during a backup, some parts may not join up. The backup notes how many.
- After a LINE update, aletsch may need an update too. This is a personal project, and updates are not guaranteed.

## Tested on

| Platform | Setup |
|---|---|
| Windows | Windows 10, LINE 26.6.0, dark theme, 100% display scale |
| Mac | Apple silicon, macOS 27.2, LINE 26.7.0, dark theme |
| Android phone | One Pixel, Android 17, LINE 26.20.0, dark theme |
| Android emulator | Android 14, LINE 26.20.0 |
| iPad (experimental) | One iPad Pro 11-inch, iPadOS 27.2, LINE 26.20.0, held upright |

LINE was mostly in Traditional Chinese, and in English on the emulator.

On the emulator we also tried different font sizes, screen sizes, the dark theme, a tablet layout, and Chinese, Japanese and Thai. The default mode read the same chat content every time.

Not yet tested: phones from other makers, real Android tablets, and the light theme or other display scales on Windows.

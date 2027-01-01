# Picture mode (experimental)

[← Home](../../README.en.md) · [中文](../picture-mode.md)

aletsch normally reads the text LINE provides to screen readers, which is more accurate than recognizing text in screenshots. Picture mode does not use that text at all. It relies only on screenshots and text recognition.

**Use the default mode for normal backups.** Picture mode makes reading mistakes and can miss messages.

## How to use it

Set up the [PPOCRv6_Line](https://github.com/frakw/PPOCRv6_Line) recognition service, started with the environment variable `PPOCR_LINE=400`. Then run:

```
aletsch --source picture --ocr http://HOST:PORT              # LINE on a computer
aletsch --android --source picture --ocr http://HOST:PORT    # Android phone with a computer
```

Replace `HOST` and `PORT` with the address of your service. On a Mac, put `./` before the command; see [Using the terminal](usage.md#using-the-terminal).

Screenshots are sent to the service you choose. Please read the [privacy notes](privacy.md) first.

## Accuracy

A program compares each message with the text from the default mode, not counting spaces, punctuation and emoji. A message meets the mark when at least 85% is the same. 99% in the table means that about 99 of 100 messages meet the mark, not that 1 character in 100 is wrong.

| Platform | Tested on | Messages that meet the mark | Missed messages |
|---|---|---|---|
| Windows | 4 chats, 57 to 268 messages | 98% to 99% | At most 1 per chat |
| Mac | 4 chats, 70 to 184 messages | 96% to 99% | 0.5% to 1.4% |
| Android phone | 10 chats | 78% to 99%; 6 chats reached 95% | Not counted for each chat |

All of these chats had a plain background, and each platform was tested on one device only.

## Requirements

- **The chat background must be a single color.** Chats with photos, patterns or clear gradients are refused, with an explanation.
- **Turn off seasonal effects such as falling snow.** They may interfere with recognition; we have not tested this. On a phone the switch is in LINE under Settings → Chats → Background animations.
- On Android, the system font size can be at most 1.15×. The two-column tablet layout is not supported.
- On a computer, official accounts are skipped by default because their cards are not read well. Add `--with-official` to try anyway.

## Common mistakes

- Photos, videos and stickers may be mistaken for one another. A photo of text may be read as a text message.
- Emoji in names are often misread, so one person may appear under two spellings.
- Long messages are read only as far as LINE shows them, and are marked as cut off.
- Messages that cannot be read are written as `[未能讀出的內容]` ("content that could not be read").

## Switching to a plain background

**This changes your chat background and does not change it back.** Only your own view changes; other people see no difference.

With `--plain-background`, aletsch uses LINE's own menus to switch a chat to a single-color background before reading. To change the background without backing up, use `aletsch background`.

```
aletsch --source picture --ocr http://HOST:PORT --plain-background
aletsch background                # LINE on a computer
aletsch --android background      # Android phone
```

- You can add a color number, for example `--plain-background 2`.
- If a menu cannot be found, aletsch stops, explains why, and changes nothing.
- On Windows, changing the background of a group or community requires picture mode and moves the mouse.

## Telling chat types apart

Only for LINE on a computer:

- `aletsch kinds` counts your chats with friends, groups, communities and official accounts.
- `--chat-kind` writes the chat type to the JSON file.
- `--no-official` skips official accounts.

# <img src="assets/logo.svg" width="34" height="34" align="top" alt=""> aletsch

Backs up the **text** of one LINE chat: the one LINE is showing. In Chinese: 阿萊奇備份器. [aletsch.frakw.work](https://aletsch.frakw.work) · [中文](README.md)

<p align="center"><img src="assets/demo.svg" alt="aletsch reads a chat: it moves the chat back, takes the rows from the UI tree, reads the picture of the screen, lays the two on each other, and writes the transcript" width="100%"></p>

<p align="center"><sub>The chat in the demo is made up. One look at the screen, five things:
move back → read the UI tree → read the picture → lay them together → write.</sub></p>

Open the chat in LINE, run `aletsch`, and leave LINE alone until it is done. aletsch moves
the chat back to its beginning a part of a screen at a time, reads each screen, and joins what
it saw into one transcript. Nothing is typed, sent or changed in LINE, and nothing leaves your
computer.

Photos, videos, stickers and files are **not** backed up: only what LINE writes in their
place ("Photo", a file's name).

## How it reads

Two ways at once, each making up for the other:

* **The app's own description of its screen** (the accessibility tree a screen reader uses):
  exact text, who wrote it, when.
* **A picture of the screen, read by text recognition**: what the app actually drew.

On all three the description is what is kept, and each message is laid against
the picture: the JSON says for every message how much of it the picture showed too (`seen`,
0–100), so a message the app described wrongly stands out. A low
mark does not say the text is wrong: mostly the recognizer read it badly (emoji, very short
messages).

| | reads | recognition | shown while it runs |
|---|---|---|---|
| macOS | LINE for Mac, through Accessibility | Vision (built in) | a small panel beside the chat |
| Windows 10/11 | LINE for Windows, through UI Automation | Windows.Media.Ocr (built in) | a cover over LINE's window with a Stop button |
| Android | LINE on a device reached with `adb` | a recognition service (`--ocr http://…`) | nothing on the phone; progress in the terminal |

### The recognition model

On a Mac and on Windows the text recognition the system brings along is used. For chat
screens there is a model tuned for exactly this: **[PPOCRv6_Line](https://github.com/frakw/PPOCRv6_Line)**, a PP-OCRv6 recognizer
fine-tuned on LINE's screens. Run it as a service and point aletsch at it with
`--ocr http://host:port`; on Android it is the recognizer to use.


### Android: from pictures alone (`--source picture`)

On Android there is a second way to read: nothing is asked of the app about its screen, only
pictures of it are taken. aletsch takes a picture apart by what a chat looks like (a message
stands on a bubble of one colour, the bubbles of the others on the left and your own on the
right, a time beside the foot of each bubble, a name over it), cuts the text of a bubble into
its lines and has the recognition service read them one by one. Moving through the chat,
joining what was seen and writing it out are the same code as for the other way.

```
aletsch --android --source picture --ocr http://host:port
```

The service has to read a small picture as one line: with
[PPOCRv6_Line](https://github.com/frakw/PPOCRv6_Line), start it with `PPOCR_LINE=400`.

This way of reading is young, and its text comes from recognition alone, with no second
source to check it against (no `seen` in the JSON). What it cannot do yet:

* A chat whose wallpaper has a pattern or a photo: before it is read, the chat is moved back
  a few screens and forth again, and the wallpaper is learned from that (messages move, the
  wallpaper stands still; about half a minute more for each chat). Only then can it be told
  what is drawn on the wallpaper. Where it cannot be learned (the chat is too short to move,
  or messages hide too much of it), aletsch says so and stops. Where the wallpaper has exactly
  the colour of a bubble (a white picture under a white bubble, a very dark photo in dark
  mode), a bubble may not be found there.
* How far the list went is measured from the two pictures themselves (where the same rows
  of dots are found again), not from the same message reading the same twice. Where that
  can be measured and two looks at the same stretch do not show the same messages, what
  either of them read is kept and the place is counted among the "places that could not be
  joined". Where it cannot be measured and the messages do not fit together either, aletsch
  stops and says so rather than give out a part of the chat as all of it; the same when
  nothing at all could be read. Then use `--source tree`, or give the chat a plain wallpaper
  in LINE.
* On a plain wallpaper, something large that is drawn in the list and is not made out as
  any kind of message (a card as wide as the screen, say) is written as a line
  `[未能讀出的內容]` in its place rather than passed over. On a wallpaper with a picture
  this cannot be done yet: what is not made out there is still left out without a word.
* Stickers (drawn inside a box that is not seen, with nothing around them) are found on
  plain wallpapers only, and their time is looked for beside what is drawn. A message whose
  time is not found is kept, with the time of the message before it.
* A text and the preview card of the address in it, right under it, are one message; only
  the text is kept.
* Where reading stops before a day divider was seen, the messages older than the oldest
  divider have no day and are not written; a chat in which no divider was read at all (on a
  wallpaper with a picture they may not be found) is reported as not read.
* Dark mode: bubbles are not found by fixed colours, and days and notices on a ground as dark
  as the wallpaper are found by their words. The layout was measured on screens of a phone in
  dark mode, but no whole chat has been read there from end to end yet.
* Times and names: on a wallpaper with a picture, a time is read from the fixed place beside
  the foot of the bubble and counts only if what is read is a time; a name still has to be
  seen on the wallpaper first, and one the wallpaper hides is missed (the message then has no
  sender).
* With a font size in LINE other than the default, how far lines are apart is measured on
  the screen, but times and names are still looked for where the default size puts them.
* Photos, stickers, videos and files are told apart by their shape only, and not well; some
  are taken for text.
* A message higher than the screen is not read.
* A title too long for the header is read as the header shortens it.
* The names of senders are read from the picture too: one person may come out spelled two ways.

`--source tree` stays the default.

## Download

Built programs are under [Releases](https://github.com/frakw/aletsch/releases):

* **Windows**: `aletsch-windows-x64.zip`. Unpack it and double-click `aletsch.exe` for the
  window; run it in a terminal for the command line. The program is not signed, so Windows may
  warn the first time: "More info → Run anyway".
* **macOS (Apple silicon)**: `aletsch-macos-arm64.tar.gz` holds `Aletsch.app` (the window) and
  `aletsch` (the command line). It has no Apple developer signature: run
  `xattr -dr com.apple.quarantine Aletsch.app aletsch` before opening it the first time, or
  macOS refuses it. `Aletsch.app` itself then has to be allowed Accessibility and Screen
  Recording.

Opened with its window, backups go to Documents/aletsch.

## Use

```
aletsch                      # the chat LINE shows on this computer, into the current folder
aletsch -o ~/backups         # into another folder
aletsch --since 2026-01-01   # only from that day on
aletsch --android            # the chat LINE shows on the Android device connected with adb
aletsch --ocr off            # the app's description only, no pictures
aletsch --ocr http://host:port   # pictures read by a recognition service
aletsch --android --source picture --ocr http://host:port   # Android: pictures alone, no layout tree
```

Ctrl-C ends the run and keeps what was read.

### With a window

The downloaded programs have a window: a double click, or `aletsch gui`, opens a small one
with Start, Stop, how far the run is, and what it came to. The options above work with it too
(`aletsch gui -o ~/backups`). Building it yourself takes `--features gui`.

It writes two files named after the chat:

* `[LINE] <title>.txt` — the chat in the format LINE's own "export chat" writes, which other
  tools read.
* `[LINE] <title>.json` — the same with, for each message, how far the picture agreed, and for
  the whole chat whether its beginning was reached and how often two screens could not be
  joined (messages may be missing there).

### What it needs

* **macOS**: allow the terminal under System Settings → Privacy & Security → *Accessibility*
  (to read LINE) and *Screen & System Audio Recording* (for the pictures). The screen must
  not be locked.
* **Windows**: LINE's window open (it may be behind other windows, not closed to the
  notification area).
* **Android**: `adb` on the path, USB debugging allowed, the chat open on the phone.

## Limits

* LINE only holds what it has fetched; a chat is read as far back as LINE gives it.
* A message of several photos is one row on the screen; it is written as LINE describes it.
* Text messages read the same on all three systems. What is not text (photos, stickers,
  files) is written as LINE names it there: `[照片]`, `[貼圖]` on Android, LINE's own
  description on a computer.
* Times are written as LINE shows them on the device, so in the device's time zone.
* What the text recognition misreads lowers `seen` for a message that is in fact right; the
  number says where to look, not what is wrong.
* Not every message gets a `seen`: only those that stood whole on the screen when a picture was
  taken. On Windows the list is moved several screens at a time, so far fewer messages have
  one than on a Mac. A run stopped in its first ten seconds or so may have read nothing yet.
* On Android checking makes a run several times slower (one more screenshot per screen).
* A new version of LINE can change what its screen tells. aletsch is published as it is and
  is not developed further.

## Build

```
cargo build --release                  # the command line
cargo build --release --features gui   # with the window (GPUI)
```

`assets/make_demo.py` draws the animated demo above; `site/` is the web page.

`android-helper/` holds the small program that is put on an Android device to read its screen
quickly, with its source and how to build it.

## Licence

MIT.

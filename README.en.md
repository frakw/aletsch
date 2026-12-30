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

* **Only chats on a background of one colour are read.** Where the background of a chat
  has a pattern, a photo or a gradient (an OpenChat shows the cover its admin chose by default), aletsch
  says so within the first looks and stops, rather than read it badly. There are two ways
  out: set a plain colour as the background of that chat in LINE (in the chat's own
  settings; this changes what your device shows and nothing for anybody else, and aletsch
  never changes it for you unless `--plain-background` is given, see below), or use `--source tree`. How it is judged: the left edge of the
  list is not of one colour (a gradient counts: a stretch of rows at the edge leaves the
  commonest colour step by step and gets further from it than what is still taken for
  background. One so slight that every row stays within that is read as plain; the default
  background of LINE's light theme is like that, and is read right on the emulator), or something stays where it is
  twice in a row while the list moves. A gradient has a unit test only: no collected screen
  has one. Measured again on 30 more chats collected from the same phone (up to 8 screens
  each): all 6 with a picture in the background were told by the second look, and none of
  23 plain ones was taken for one (1 more has a single screen and cannot be judged); that
  set has no gradient, and its plain ones are all the default colour of the dark theme. Measured on the screens collected from a phone and an emulator: all 21 chats with
  a picture in the background were told within the first three looks, and none of 16 chats
  on a plain background was taken for one. The plain backgrounds measured are the default
  ones of the dark and the light theme; other plain colours a user may pick have unit tests
  only (13 colours, 5 of them measured on another device where a user had picked them). Setting `ALETSCH_SIGHT_PICTURED=1` makes aletsch try such a chat all the same (it
  moves the chat a few screens back and forth to learn the picture first). That is an
  experiment: much is missed or misread there, and nothing takes that path by default.
* How far the list went is measured from the two pictures themselves (where the same rows
  of dots are found again), not from the same message reading the same twice. Where that
  can be measured and two looks at the same stretch do not show the same messages, what
  either of them read is kept and the place is counted among the "places that could not be
  joined". Where it cannot be measured and the messages do not fit together either, aletsch
  stops and says so rather than give out a part of the chat as all of it; the same when
  nothing at all could be read. Then use `--source tree`.
* Something large that is drawn in the list and is not made out as any kind of message (a
  card as wide as the screen, say) is written as a line `[未能讀出的內容]` in its place
  rather than passed over.
* The time of a sticker (drawn inside a box that is not seen, with nothing around it) is
  looked for beside what is drawn. A message whose
  time is not found is kept; see below for the time it takes.
* **Measured live on an emulator** (Android 14, 1080x2400, LINE in English, light theme;
  three OpenChats with a plain background, each read from pictures and then from the tree,
  the last 5 minutes' worth each): of 208, 197 and 133 messages, 206 (99.0 %), 194
  (98.5 %) and 124 (93.2 %) can be followed in the picture reading (the same words but for
  spaces, signs, emoji and a slip or two); none was missed; date and time are right for
  all 538; the sender for all but 2. In the third chat 6 photos or cards came out as
  words and one text as a mark, and it stays under the 95 % aimed at. Three further chats
  were refused within 4 to 8 seconds for a pictured background. Not measured on a phone
  with this version.
* Where an announcement lies over the top of the list, the day LINE lets float there while
  the list moves is the day of what is under the announcement, and is not taken for a day
  divider (it used to give a whole day of messages the date before). At the very
  start of such a chat: three plain chats with an announcement were read on an emulator
  (13, 54 and 102 messages), all to their beginning, with the first day's messages under
  their day; the same looks read again with the version before lose the first 7 and the
  first 1 message of two of them. Where at the beginning messages still stand over the
  first divider that was read (the divider lay under the announcement and was not seen),
  they have no day and cannot be written: that is counted in `gaps`, not passed over.
* A message that no look shows as a whole (cut by the top or the bottom of the list or by
  an announcement over it: a long text with a preview card, or a message higher than the
  list) is put together from what each look shows of it, by how far the pictures say the
  list went: the name from the look that shows its top, the time from the one that shows
  its bottom. Its words are written only where no line can be missing (what it says is in
  full view in one look, or it is a single bubble of text and the looks share more than a
  line); otherwise it is written as `[未能讀出的內容]`, with its sender and time, and
  counted in `gaps`. So is a message whose lower part was seen and whose top never came into view:
  it is not dropped, and no half of it is written as a message. Where how far the list
  went could not be told twice in a row, a message seen in part may be missing, and that
  is counted in `gaps`. On the looks kept of five chats of
  one phone, the one message that used to be lost (999 pixels high, seen in three looks) is
  now read, with the right words, time and sender; in ten chats read again no count of
  messages fell. Not verified: a plain text much higher than the list, pieced line by line
  (no kept look has one; there is a unit test only).
* A message with no time beside it (LINE shows the time of several messages sent within a
  minute beside the last of them only) takes the time of the message after it; no time is
  made up.
* A sticker sent in answer to a message: the bubble over it, which holds only what is
  answered, and the sticker are one message, written as `[貼圖]`. Where the sticker is
  large and runs into the day divider under it, it is still written as `[未能讀出的內容]`
  and what it answers as a line of its own.
* A text and the preview card of the address in it, right under it, are one message; only
  the text is kept.
* The round button beside a photo or a sticker (pass it on, keep it), where it happens to
  stand in the middle of the screen, used to be written as a notice, and made the photo or
  sticker beside it count as that line read again, so that it was lost; it is now told by
  its size and shape and left out. In one chat on the emulator the 2 stickers lost that way
  are back.
* Where the same thing stands several times in a row (photos not yet fetched, cards of one
  kind), the rows of the picture fit several distances the list may have gone. The one the
  finger went decides: it is taken if exactly one distance is near that and the others are
  far from it. Otherwise none is taken and the rows read are joined instead, and where
  those fit more than one distance too, that is counted in `gaps` (rows may be missing or
  twice there) rather than joined without a word. A distance the pictures tell is no longer
  changed by rows found again. Unit tests only: when kept looks of three chats of a phone
  are read again, how far the finger went is not what it was then, so this still has to be
  run on a phone to count as verified.
* A message higher than the screen with the card of an address hanging under it has its
  text put together from several looks like any other (it was written as
  `[未能讀出的內容]` before). The card of a poll (a field under a picture) is read as a
  whole; of a note the beginning the screen shows and the name of the card are read. The
  rest of a note is not on the screen and cannot be read.
* Where reading stops before a day divider was seen, the messages older than the oldest
  divider have no day and are not written; a chat in which no divider was read at all is reported as not read.
* Dark mode: bubbles are not found by fixed colours, and days and notices on a ground as dark
  as the background are found by their words. The looks kept from reading five chats on plain
  backgrounds on a phone in dark mode were read again and compared with `--source tree`: of
  537 messages both read, none had another time or day and 1 another sender (the
  punctuation at the end of a name misread); 89 to
  99 % of the characters of the texts were the same. Of 77 photos, videos and stickers 16
  were told as something else (5 photos or videos as text, 4 stickers as text or as a photo,
  1 photo as a sticker; the other 6 are ones the tree itself can only call "photo, sticker
  or file"). A message that
  is a file is written as `[檔案]` with its name, until when it can be fetched and how
  large it is, as `--source tree` writes it (the name is recognised and may be misread). On the
  collected screens of plain chats 29 of 32 cards in full view are told, and nothing else is
  taken for one; a card that is not told is still read as the words on it.
* With a font size in LINE other than the default, how far lines are apart is measured on
  the screen, but times and names are still looked for where the default size puts them.
* Photos, stickers, videos and files are told apart by their shape only, and not well; some
  are taken for text.
* A message higher than the screen is not read.
* A title too long for the header is read as the header shortens it.
* The names of senders are read from the picture too: one person may come out spelled two ways.

`--source tree` stays the default.

#### Letting aletsch give a chat a plain background on Android (`--plain-background`, off by default; experimental)

`--plain-background` and `aletsch background` are one option and one command for both
kinds of LINE: with `--android` they go through LINE's screens on the device (this
section), without it through the window of LINE for Windows (its own section below). The
colour is named the same way on both: `auto`, or the number of the colour counted from 1,
row by row from the left.

A chat on a background with a picture or a gradient is refused. With `--plain-background`,
aletsch sets the background itself once it has found it not to be of one colour, through
LINE's own screens: the menu button at the right end of the chat's header, "Settings",
"Chat wallpaper", the tab "Colors", one of the colours that is of one colour, "Apply", and
back to the chat. Then it judges the chat again, and reads it only if it is of one colour
now.

```
aletsch --android --source picture --ocr http://host:port --plain-background
aletsch --android --source picture --ocr http://host:port --plain-background 2
aletsch --android background        # set it and read nothing
aletsch --android background 2
```

* **Run on an emulator with LINE in English only** (Android 14, 1080x2400, OpenChats).
  The layouts of all the screens of the way were saved there, and the tests run on them
  (`tests/android_plain/`, every word that is not LINE's own masked). Not run on a phone,
  not with LINE in Chinese or Japanese: the words of those languages in the tables at the
  top of `src/android_plain.rs` were never seen on a screen, and where they are wrong the
  step is not found and nothing is changed. The settings of a chat that is not an OpenChat
  were not seen either.
* Each step is looked for in what LINE tells of its screen, again before each touch. It
  has to be exactly one control of LINE's with the word, outside the list of messages.
* Most of what LINE's tab "Colors" offers runs from one colour into another, which
  aletsch would refuse again. So a picture of that screen is taken, and only the offers
  that are the same colour all over count; the list is moved on until the screen shows
  some (they stand further down). `auto` takes the one nearest to the blue LINE draws a
  chat on by default; a number takes the n-th of those the screen shows, row by row from
  the left.
* Where a step is not found surely, nothing more is touched, the key that goes back is
  pressed until the chat is in front again, the reason is said, and the chat is not read.
  Until "Apply" is pressed LINE has taken nothing.
* Only the menu button, the three words, one colour and "Apply" are touched, the list of
  colours is moved, and the key that goes back is pressed. After "Apply" LINE shows the
  colours again with its mark on the chosen one: that is looked for, and the chat is
  judged again from its pictures.
* **LINE keeps the colour for the chat, and aletsch does not put the old background back.**
  An OpenChat no longer follows the cover its admin set. Only your own view on this
  device changes; nobody else sees a difference.
* aletsch reads one chat a run: a run that refuses a chat for its background ends with
  that reason, and a caller that reads many chats can tell this refusal from a failure
  (the error `NotPlain`) and list the chats left out.
### Windows: from pictures of LINE's window alone (`--source picture`)

The same way of reading works on the window of LINE for Windows:

```
aletsch --source picture --ocr http://host:port
```

The lengths of the layout were measured on LINE's dark theme at a display scaling of 100 %.
It was verified on kept pictures of the window, and on a running LINE for Windows (Chinese,
dark theme) a handful of chats were read both ways and compared, a few minutes each: in
two chats of 54 and 246 messages, each read twice, a person could follow 98 % of the
messages the tree reader told, 0 to 2 were missing, and every time was right. What was seen there
and is not solved:

* An official account came out without any time and could not be compared at all.
* In a busy chat the list moved by itself while it was read (new messages came in): a
  stretch already read was written a second time, under the wrong day, with gaps told.
* One chat on a plain colour was refused as not of one colour.
* A run of a few minutes that does not reach the divider of the day before writes only the
  messages under a divider it saw.

What differs from Android:

* Only chats on a background of one colour are read. Whether it is one is told by moving the
  chat back ten screens and seeing what stays in its place (a few seconds before each chat),
  never by one picture. A chat on a background with a picture, or on one that fades from
  one colour into another, is refused with the way out:
  set a plain colour for the chat in LINE, or use `--source tree`.
* Of several messages of one minute LINE shows the time at the last one only; the others
  are given that time.
* Call records, stickers, photos and other messages without text are told as a message,
  not by their kind.
* The wide picture cards of official accounts are told as `[未能讀出的內容]`, or the whole
  chat is refused as one with a picture behind it; they are not told message for message.
* A preview of an address without a bubble and a call record are told as a message,
  without their words.
* That a message was read is sometimes not seen.
* Of an answer to a message only the answer is written, not what was answered.
* A message higher than the list is not read; the list is lower where an announcement or
  an advertisement lies over its top.
* How far a notch of the wheel moves LINE's list is not fixed, so every turn is measured
  on pictures.
* A notice (somebody joined) shows no time on the screen: it is written with the time of
  the message after it.
* A light theme and other scalings were not measured.

#### Letting aletsch give a chat a plain background on Windows (`--plain-background`, off by default; experimental)

The same option and the same command as on Android (above), without `--android`.

**Experimental.** Run on a real LINE for Windows (Chinese, dark theme) on three chats only: by what LINE's windows tell, a chat with one friend was given a colour; by pictures,
an OpenChat was given one through its settings; and in a run with `--plain-background` a
chat that was refused was given a colour and judged again. No chat with a picture behind
it was at hand, so a run that sets a colour and then reads the chat was not seen.

A chat on a background with a picture or a gradient is refused. With `--plain-background`,
aletsch sets the background itself once it has found it not to be of one colour, through
LINE's own window: the menu button at the right end of the chat's header, "背景設定"
(background settings), the tab "顏色" (colour), one of the eight colours, close. In a group
or an OpenChat the menu has no "背景設定": there it is "設定" (settings) first, and
"背景設定" in the window that opens. Then it judges the chat again, and reads it only if
it is of one colour now.

```
aletsch --source picture --ocr http://host:port --plain-background
aletsch --source picture --ocr http://host:port --plain-background 5
aletsch background            # set it and read nothing: by what LINE's windows tell
aletsch --source picture --ocr http://host:port background 7   # the same by pictures alone
```

* The colour: `auto` or its number, counted from 1, row by row from the left, as on
  Android. LINE for Windows offers eight (1 to 8); `auto` takes the eighth (dark) in the
  dark theme and the fifth (light blue) otherwise.
* A chat refused for its background ends the run with the same error as on Android
  (`NotPlain`), so a caller that reads many chats tells it alike on both.
* **LINE keeps this for the chat, and aletsch does not and cannot put the old background
  back.** An OpenChat no longer follows the cover its admin set. Only your own view on
  this computer changes; nobody else sees a difference.
* By pictures alone the pointer is really moved and clicked (LINE's menu takes no click
  told to its window as a message), so LINE's window has to be in front and free. Before
  each click it is checked that one of LINE's windows is what lies there; if not, nothing
  is clicked. The pointer is put back afterwards.
* By what LINE's windows tell (`aletsch background` without `--source picture`) only a
  chat whose menu has "背景設定" itself can be set (a chat with one friend). The settings
  of a group or an OpenChat tell nothing of what is in them: there it stops with that
  reason and changes nothing, and the way by pictures has to be taken.
* Only the menu button, "背景設定" (in a group "設定" before it), the colour tab, one
  colour and the button that closes are touched; never the illustrations, the pictures
  or any other control. Where a step
  is not found surely, what was opened is closed, nothing is changed, the reason is said,
  and the chat is not read.
* Which colour is chosen LINE shows by a green frame only; aletsch takes the colour as
  set when it sees that frame.
* The names of the menu item and the tab were seen on LINE in Chinese (Taiwan) only; the
  English and Japanese ones are guesses (the table at the top of `src/plain.rs`).

#### The kind of a chat (`--chat-kind`, `--no-official`, `aletsch kinds`; experimental)

**Experimental.** Run on one real LINE for Windows (Chinese): `aletsch kinds` counted the
chats under the four tabs, and the kind of the open chat was told for chats of all four
kinds (for a friend and an OpenChat it was checked against what the chat is). `--no-official` was not run
there.

Over LINE's chat list are tabs: all, friends, groups, communities (OpenChat), official
accounts. With `--chat-kind`, each tab is chosen in turn before the chat is read, to see under
which the open chat is listed; the kind is written into the report and the JSON (`kind`:
`friend`, `group`, `community`, `official`), and the tab with all chats is chosen again.
`--no-official` does not read the chat if it is an official account (nor if its kind
cannot be told, and says so). `aletsch kinds` counts the chats of each kind (`--titles`
lists them). All of this goes by what LINE's window tells of itself, so it works with
`--source tree` only, not from pictures alone.

### Mac: from pictures of LINE's window alone (`--source picture`, experimental, not yet run on a LINE)

The same way of reading is wired up on a Mac:

```
aletsch --source picture --ocr http://host:port
```

**It has not been run on a real LINE for Mac yet.** What was checked: the window is found
and pictured (tried on another app's window), the program builds and its tests pass, and the
layout was verified on rows of messages kept earlier from LINE for Mac, put together into
pictures — not on whole windows. On the 36 such pictures that were read: 93 of 95 text
messages can be followed (the other two are an answer and a message of one character), all
20 days are told as days, all 21 photos and cards as a message, and 73 of the 75 times shown
are right; 12 more pictures were refused as not plain (a replay has three or four pictures
to judge by and is judged strictly; whether a real run does the same is not known). Take it
as experimental; for a backup to rely on, use the
default `--source tree` on a Mac.

* The window is asked of the system's window server and pictured alone with `screencapture`.
  The accessibility interface is not asked what the window shows. The program that runs
  aletsch (a terminal, say) needs **Screen & System Audio Recording** (for the pictures) and
  **Accessibility** (for sending wheel events), both under System Settings → Privacy &
  Security.
* Moving the list: wheel events that tell where they happen, in the middle of the message
  list, so the pointer stays where it is; every turn is measured on the pictures, as on
  Windows. LINE is brought to the front for the reading and the app that was in front is
  brought back after it.
* The lengths of the layout are those measured on Windows (the two apps share their
  interface), scaled by how many points the picture has for a unit of the screen (two on a
  Retina display); dark theme. Whether the line under the window's title and the height of
  the chat's header are the same on a Mac was not yet laid against a picture of a whole
  window.
* Plain backgrounds only; `--plain-background`, `background`, `kinds` and `--kind` exist on
  Windows only so far.
* The other limits are those of Windows (above).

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
aletsch --source picture --ocr http://host:port             # Windows, Mac (experimental): pictures of LINE's window alone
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

## The Android app (experimental)

`android-app/` is a small app that runs on the phone itself: no computer and no `adb`. It
reads the one chat that is open in LINE into a text file by itself.

* **How it reads.** It is an Android accessibility service: it reads what Android tells of
  the screen (the same tree `--source android` reads), moves the list of messages upward with
  a gesture of its own, and goes on to the beginning of the chat. The reading is the phone
  reader of the command line, ported to Java.
* **What it does not do.** It types nothing, sends nothing and presses nothing in LINE; it
  only scrolls the chat you opened yourself. It has no permission to use the network.
* **Turning it on.** Install it, open Aletsch, press *Open Accessibility settings*, and switch
  Aletsch on there yourself (Android asks whether it may see the screen and perform
  gestures). Back in the app press *Start*, then switch to LINE and open the chat. Do not
  touch the screen while it reads; leaving LINE or pressing *Stop* ends the run and keeps
  what was read. Switch the service off again in the same settings when you are done.
* **Where it saves.** In the app's own folder (`Android/data/aletsch.app/files/`):
  `[LINE] <chat>.txt` and a `.json` of the same name, in the format of the command line with
  `source` `line-android-app`. The app can also save a copy where you choose, through
  Android's own file picker.
* **Rehearsal.** *Rehearse* opens a made-up chat whose parts are named like LINE's, lets the
  service read it from end to beginning and lays the result against what it showed. It needs
  no LINE.

Limits: tree mode only (no checking against pictures, no `seen`); one chat per run; photos,
stickers and files are noted as marks such as `[照片]` and not saved; Android 8 or later.
**So far it has only been tried on an emulator, with the rehearsal and with saved screens; it
has not been run against LINE itself.** Take it as an experiment. For an app that was not
installed from a store Android may ask for one more step before the service can be switched
on (*Allow restricted settings*, on the app's info page).

It builds without Android's SDK and without Gradle: a JDK (17 or later), Python 3 with
`cryptography`, and Android's D8 (`lib/r8.jar` of the command line tools).

```
cd android-app
./test.sh                             # the tests that need no device
R8_JAR=/path/to/r8.jar ./build.sh     # writes aletsch.apk, signed with a key made on the first build
```

## Licence

MIT.

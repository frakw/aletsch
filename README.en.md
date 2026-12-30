# <img src="assets/logo.svg" width="34" height="34" align="top" alt=""> aletsch

Exports the **text** of one LINE chat, the one LINE is showing, to files of your own. In Chinese: 阿萊奇備份器. [aletsch.frakw.work](https://aletsch.frakw.work) · [中文](README.md)

<p align="center"><img src="assets/demo.svg" alt="aletsch reads a chat: it moves the chat back, takes the rows from the UI tree, reads the picture of the screen, lays the two on each other, and writes the transcript" width="100%"></p>

<p align="center"><sub>The chat in the demo is made up. One look at the screen, five things:
move back → read the UI tree → read the picture → lay them together → write.</sub></p>

Open the chat in LINE, run `aletsch`, and leave LINE alone until it is done. aletsch moves
the chat back to its beginning a part of a screen at a time, reads each screen, and joins what
it saw into one transcript. Nothing is typed or sent in LINE.

## What it is and what it is not

aletsch **exports**: it writes the text of a chat, as far as the screen shows it, into files
that are yours. It is **not** LINE's backup and restore: what it writes cannot be put back
into LINE. To move your chats to a new phone, use LINE's own backup.

**If the text of one chat is all you want, use LINE's own export on the phone first** (it sends
the chat history as a text file): it is quick and needs nothing else. aletsch is for where that
does not do: a JSON, the screens kept beside the text, only the days since a date, or only LINE
on a computer at hand.

| | |
|---|---|
| The text of one chat as TXT (the format of LINE's "export chat") and JSON | yes |
| Sender, day and time | yes |
| Reading the app's description of its screen (the UI tree), each message checked against a picture | yes (the default) |
| Reading pictures of the screen alone (`--source picture`) | yes, for chats on a plain background; see the table below for each platform |
| Only messages from a day on (`--since`) | yes |
| Photos, videos, stickers and files themselves | **no**: only the words LINE writes in their place ("Photo", a file's name) |
| All chats in one go | **no**: one run reads one chat, the one LINE has open |
| Restoring a transcript into LINE | **no** |
| Unsent or deleted messages, old messages LINE has not loaded | **no**: what is not on the screen cannot be read |
| The whole of a note or an album | **no**: only the beginning its card shows in the chat |

## Where it runs

| LINE is on | aletsch runs on | needs | reading the UI tree (default) | pictures alone (`--source picture`) |
|---|---|---|---|---|
| LINE for Windows | the same Windows 10/11 computer | nothing to install; a recognition service for pictures alone | usable | **experimental**. Measured on a real LINE, four chats on plain backgrounds (57 to 268 messages): 98 to 99 % of messages can be followed, 0 or 1 missed in each (details below) |
| LINE for Mac | the same Mac (Apple silicon) | Accessibility and Screen Recording allowed | usable | **experimental**. On one Mac, four chats on plain backgrounds: 96 to 99 % of messages can be followed, 0.5 to 1.4 % missed (details below) |
| LINE on an Android phone | a computer the phone is plugged into | `adb`, USB debugging on the phone; **no root**; a recognition service for pictures alone | usable | **experimental**. On one phone, six of ten chats on plain backgrounds reached 95 % of messages that can be followed; on an emulator four of the five with 20 messages or more |
| LINE on an Android phone | the phone itself (the Android app) | Android 8 or later; you build and install the APK and switch on its accessibility service | **experimental**. Run against a real LINE on an emulator and on one real phone | none |

"Can be followed" is counted by a program, not judged by people: a message counts when at
least 85 % of the characters read are those the UI tree told (small differences such as
spaces set aside first). How each number was measured is told in the sections on each
platform below; where the table has no number, none was measured. The reading of the UI tree
was compared with the text LINE itself exports on the phone: see the tables in the sections
on Windows and the Mac.

LINE on an iPhone, an iPad or in a browser is not supported.

## Quick start

Built programs are under [Releases](https://github.com/frakw/aletsch/releases). They are
not signed; you can check a downloaded file first (see "Privacy and security").

### Windows

1. Download `aletsch-windows-x64.zip` and unpack it.
2. Open the chat in LINE for Windows. LINE's window must be open (it may be behind other
   windows, but not closed to the notification area).
3. Double-click `aletsch.exe` and press Start, or run `aletsch` in a terminal. Windows may
   warn the first time: "More info → Run anyway".
4. Leave LINE alone until it is done. Opened with its window, the files go to
   Documents/aletsch; from a terminal, to the current folder.

### macOS (Apple silicon)

1. Download `aletsch-macos-arm64.tar.gz`: it holds `Aletsch.app` (the window) and `aletsch`
   (the command line).
2. It has no Apple developer signature: run
   `xattr -dr com.apple.quarantine Aletsch.app aletsch` before opening it the first time, or
   macOS refuses it.
3. Under System Settings → Privacy & Security, allow `Aletsch.app` (or your terminal, for the
   command line) **Accessibility** and **Screen & System Audio Recording**.
4. Open the chat in LINE, then open `Aletsch.app` and press Start, or run `./aletsch`. The
   screen must not be locked.

### An Android phone, through a computer

The phone needs no root, and no app is installed on it.

1. Install `adb` (Android's platform-tools) on the computer; `adb version` must answer in a
   terminal.
2. On the phone: Settings → About phone, tap *Build number* seven times to get the
   developer options, then switch on **USB debugging** there.
3. Plug the phone into the computer. The phone asks "Allow USB debugging?": allow it.
4. On the computer run `adb devices`. A line ending in `device` must show (`unauthorized`
   means the question of step 3 was not answered).
5. Open the chat in LINE on the phone; keep the screen on and unlocked.
6. On the computer (with the Windows or Mac program from above):

```
aletsch --android                           # the UI tree, each message checked by the recognition built into this computer
aletsch --android --ocr off                 # the UI tree alone: fastest
aletsch --android --ocr http://host:port    # checked by a recognition service instead
```

Switch USB debugging off again when you are done.

### The Android app (experimental)

No computer needed. No built APK is published yet: you build it yourself, see "The Android
app" at the end.

**A very long chat is read in parts.** LINE keeps in memory every message that was scrolled past,
and with too many it crashes, so the app stops after a number of lines (set by the memory the
phone gives an app; 3,600 lines where that is 512 MB, the only size it was measured on), and the
files say which day it read back to. To read on: close LINE completely and open it again, and
press *I restarted LINE* in the app; in the same chat press the search at the top right, then the
calendar, and choose the day the file names; press *Read on from here* in the app and go back to
LINE. The parts of a chat are joined into one by themselves; where they do not meet, the new part
is saved as a file of its own with its days in the name.

**Checked against LINE's own export.** On a real phone a chat whose export has 15,890 lines was
read in five parts to its very beginning (some 400 to 700 lines a minute) and compared message by
message:

* The last time, with everything mended: no gap, and no message too many, with the wrong sender,
  the wrong time or in the wrong order. Of 15 messages made only of LINE's own small pictures the
  names could not be read, and one text differs. The numbers of lines differ by how things are
  written: the export has a line for each of several photos sent at once, where this has one for
  the message; and LINE shows no time on the notices of the first day.
* But LINE on that phone had loaded those messages before. **When they were loaded for the first
  time** an earlier version read them: among 15,363 lines a few places were wrong (one long text
  with the wrong time, one video missing, a text and a photo doubled, two messages in the wrong
  order), 10 gaps were told, and one of the wrong places was not. The causes found are mended and
  were tried on the looks kept from that reading, but not yet proven on another long chat loaded
  for the first time.

This is one phone and one chat, not a promise: of what matters, keep LINE's own export of the chat
history as well.

### Options used most

```
aletsch                      # the chat LINE shows on this computer, into the current folder
aletsch -o ~/backups         # into another folder
aletsch --since 2026-01-01   # only from that day on
aletsch --minutes 10         # stop after ten minutes, keeping what was read
aletsch --me Ann             # the name your own messages stand under in the text file (default 我)
aletsch --ocr off            # the UI tree only, no pictures
aletsch --ocr http://host:port   # pictures read by a recognition service
aletsch --source picture --ocr http://host:port   # pictures alone (experimental; with --android for a phone)
aletsch --keep-screens       # also keep the screens that were read, to look back at (see below)
aletsch gui                  # a small window: Start, Stop, how far, what it came to
```

Ctrl-C ends the run and keeps what was read. `aletsch --help` lists every option.

## What the output looks like

Two files named after the chat:

* `[LINE] <title>.txt`: the format LINE's own "export chat" writes, which other tools read.
* `[LINE] <title>.json`: the same with, for each message, how far the picture agreed, and for
  the whole chat whether its beginning was reached and how often two screens could not be
  joined.

[`examples/`](examples/) holds a complete pair (the chat is made up): [TXT](examples/example.txt),
[JSON](examples/example.json), and every field explained in
[examples/README.md](examples/README.md). In short:

* **`seen`** (0 to 100): of the characters the UI tree told for this message, how many the
  picture showed too, in the same order. **What is written is always the UI tree's text**;
  `seen` only says which messages to look at again.
  * `100`: every character was also seen in the picture.
  * `70`: three in ten were not seen in the picture. Mostly the recognition read it badly
    (emoji, very short messages); it does not mean three tenths of the text are missing from
    the file. Worth a look of your own.
  * no `seen`: the message was not checked (it never stood whole in a picture, `--ocr off`
    was given, or pictures alone were read). Not checked is not the same as wrong.
* **`reached_start`**: `false` means the beginning of the chat was not reached (the run was
  interrupted, `--minutes` ran out, or LINE gave no older messages). The file is then only
  the later part of the chat.
  * **Read from LINE on a computer it is always `false`**, at the very top of the list too
    (`ended` is `this_computer`). LINE on a computer holds only a part of a chat: older
    messages, and whole days in between, may be on the phone alone. Nothing on the
    computer's screen tells of them, and `gaps` is 0 all the same. Of one chat measured, the
    phone's export has 451 messages; LINE for Windows, moved to the top of the same chat, has
    328, and 12 whole days are absent (from the screen tree and from pictures alike; time and
    sender of all 328 are right). The TXT then says `Maybe incomplete: …` under its title.
    **For a whole record, read from the phone.**
* **`gaps`**: how often two screens could not be joined; messages may be missing there.
  **If `gaps` is not 0 or `reached_start` is `false`, do not take the file as a complete
  record.** The TXT then
  has a line under its title that says so (`不完整：… Incomplete: …`): back to which day it was
  read and why it stopped. In the JSON these are `ended` and `read_back_to`.
* **Very long chats**: LINE keeps in its own memory every message that was scrolled past, and
  with too many it crashes (this happened on an Android phone, after some 7,000 lines). While
  reading Android, LINE's memory is looked at now and then, and at seven tenths of its limit
  reading stops and is saved. The command line cannot go on from there later; the Android app
  reads such a chat in parts, see above.
* **`cut`**: where pictures alone are read and LINE itself showed only the beginning of a
  message (on a phone, a very long text with "show all" under it, or a note card ending in
  "…"), the message has `"cut": true` in the JSON, a line `[LINE 只顯示了開頭，後面還有]`
  ("LINE showed only the beginning, there is more") under it in the text file, and the report
  at the end counts such messages; the page of `--keep-screens` says it too. The UI tree
  usually holds the whole text; LINE for Mac cuts one of about a thousand characters or more off
  with "...", and that has the mark too.
* **`[未能讀出的內容]`** ("content that could not be read"): reading pictures alone, a
  message that was seen but could not be read is written as this line, with its sender and
  time, rather than left out silently.

### Keeping the screens to look back at (`--keep-screens`)

Off by default. With this option (in the window: tick "Also keep the screens") there are, beside
the text file and the JSON:

* `[LINE] <title> screens/`: the screens that were read, `0001.png`, `0002.png`…, oldest first.
  Only the list of messages is in them, not the rest of the window or the desktop. A screen
  that shows nothing its neighbours do not show is left out.
* `[LINE] <title>.html`: open it in a browser. The text is on the left; the numbers beside a
  message show, on the right, the screen it was seen in. The page uses no network and holds no
  script.
* In the JSON, `screens` (the name of the folder) and, for each message, `screens` (the pictures
  it is seen in). The TXT is unchanged.

What to know:

* **It is slower**: on Windows the same chat of 329 lines took about a minute without the screens
  and about two and a half with them.
* **These pictures are readable chat content**: names, faces and photos are in them, and they
  are not encrypted.
* **How large they get**: measured on kept screens, about 0.16–0.20 MB a picture on a phone and
  about 0.02 MB in a window on Windows; that is 6–7 MB for a hundred messages of an ordinary chat
  on a phone (one that was nearly all photos came to 28 MB) and under 1 MB on Windows. On a Mac with a Retina display it is
  about 0.08–0.09 MB a picture and 3.3 MB for a hundred messages.
* **How to delete them**: delete the folder `[LINE] <title> screens` and the page
  `[LINE] <title>.html` together. The text file and the JSON do not need them. Reading the same
  chat again with the option on replaces the old pictures.
* **When a run ends early**: Stop or Ctrl-C finishes everything as usual. After a crash or an
  error the pictures saved so far stay in `[LINE] <title> screens (unfinished)`, their names in
  the order of the chat. The program does not touch that folder again; delete it yourself.
* **Speed**: `--source picture` keeps the pictures it takes anyway. Reading by the UI tree takes
  one more picture only where new messages come into view (on Android the one taken for
  checking, if there is one). **On Windows, reading by the UI tree becomes clearly slower**: it
  usually skips four screens at a time, and to keep the screens it has to scroll through each.
  How much slower has not been measured on LINE yet.
* The Android app (the one that needs no computer) does not have this option.
* The option has not been run from end to end on a real LINE yet; it was tested on kept screens
  and on a made-up chat.

## Privacy and security

* **Where the data goes**: into the two files in the folder you name (with `--keep-screens`,
  also the folder of screens and the page beside them), and nowhere else.
  aletsch does not read LINE's database or any file LINE keeps on disk; it only looks at the
  screen.
* **No telemetry**: the program reports nothing and does not look for updates. The only
  network address it ever connects to is a recognition service you name yourself with
  `--ocr http://…`; without that it uses no network at all.
* **With `--ocr http://…`, the screen leaves the program**: pictures of the chat (or the
  lines of text cut out of them) are sent to that address over **plain, unencrypted HTTP**.
  Keep the service on the same computer or on a network you trust; on somebody else's
  machine it hands them your chat. The default on a Mac and on Windows (`--ocr system`) is
  the recognition built into the system and sends nothing.
* **Whether pictures stay on disk**: not unless you give `--keep-screens`. Then the screens of
  the chat are saved beside the text as pictures that are not encrypted, readable to anybody
  who can open that folder; for their size and how to delete them see "Keeping the screens"
  above. Without it: on a Mac a picture passes through a
  temporary file in the system's temporary folder and is deleted once read; on Windows and
  Android pictures are held in memory only. The other exception is the debugging switch
  `ALETSCH_SIGHT_KEEP=<folder>`, which you would have to set yourself: then every look is
  saved into that folder.
* **What it does in LINE**: it scrolls the chat you opened. It types nothing, sends nothing
  and presses no message. The one thing that changes a setting of LINE is
  `--plain-background` or `aletsch background`, if you ask for it: it sets that chat's
  background to a plain colour and does not put the old one back (see below).
* **System permissions, and taking them back**:
  * macOS: Accessibility (to read LINE and scroll) and Screen & System Audio Recording (for
    the pictures). Switch them off again under System Settings → Privacy & Security.
  * Windows: none to grant; it uses UI Automation, as a screen reader does.
  * Android through a computer: USB debugging. aletsch puts a small program on the phone at
    `/data/local/tmp/aletsch-helper.dex` to read faster (its source is in `android-helper/`);
    `adb shell rm /data/local/tmp/aletsch-helper.dex` removes it, and `ALETSCH_NO_HELPER=1`
    keeps it from being put there. Afterwards switch USB debugging off and, in the developer
    options, revoke the USB debugging authorisations.
  * The Android app: its accessibility service. Switch it off in the same settings, or
    uninstall the app. The app has no permission to use the network.
* **Checking a downloaded file**: the Releases page of GitHub shows the SHA-256 of each
  file beside it. Work it out yourself after downloading; the two must be the same:

```
shasum -a 256 aletsch-macos-arm64.tar.gz                 # macOS
Get-FileHash aletsch-windows-x64.zip -Algorithm SHA256   # Windows PowerShell
```

## Risks to know before you use it

* aletsch drives LINE's screen by program. Automated use of this kind **may be against
  LINE's terms of service**; LINE may limit what an account can do, sign it out of its other
  devices, or in the worst case suspend it. aletsch only scrolls and never sends, but that
  does not make it free of risk, and the author cannot promise an account stays untouched.
  **Whether to use it is yours to decide**; make sure LINE's own backup is in order first.
* Signing your main account in on an emulator, or on a device you do not normally use,
  raises that risk.
* While it reads, LINE's window or the phone cannot be used for anything else, and a long
  chat takes long (see "Speed").
* When the list jumps or new messages arrive while a chat is read, what follows may not be
  joined to what was read before (it is counted in `gaps`). A stretch written a second time
  was seen once on Windows; that is fixed, but not yet confirmed by another run on LINE.
  Read a chat that matters when it is quiet, and look at `gaps` in the JSON.
* This is not a product of LINE and has nothing to do with LINE or its company.

## How it reads

Two ways at once, each making up for the other:

* **The app's own description of its screen** (the accessibility tree a screen reader uses):
  exact text, who wrote it, when.
* **A picture of the screen, read by text recognition**: what the app actually drew.

On all three the description is what is kept, and each message is laid against
the picture: the JSON says for each message that was checked how much of it the picture showed too (`seen`,
0–100), so a message the app described wrongly stands out. A low
mark does not say the text is wrong: mostly the recognizer read it badly (emoji, very short
messages).

| | reads | recognition | shown while it runs |
|---|---|---|---|
| macOS | LINE for Mac, through Accessibility | Vision (built in) | a small panel beside the chat |
| Windows 10/11 | LINE for Windows, through UI Automation | Windows.Media.Ocr (built in) | a cover over LINE's window with a Stop button |
| Android | LINE on a device reached with `adb` | the recognition built into that computer, or a recognition service (`--ocr http://…`) | nothing on the phone; progress in the terminal |

### The recognition model

On a Mac and on Windows the text recognition the system brings along is used. For chat
screens there is a model tuned for exactly this: **[PPOCRv6_Line](https://github.com/frakw/PPOCRv6_Line)**, a PP-OCRv6 recognizer
fine-tuned on LINE's screens. Run it as a service and point aletsch at it with
`--ocr http://host:port`. Exporting a chat the default way does not need it; reading from
pictures alone (`--source picture`) always needs such a service.


## Reading pictures alone: each platform in detail, with what was measured

What follows is how `--source picture` works on each of the three platforms, what is known
not to work, and how each number was measured. Skip it if the default way is all you use.

### Android: from pictures alone (`--source picture`, experimental)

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

**This way of reading is experimental; the main one is the UI tree (the default).** Its text
comes from recognition alone, with no second source to check it against (no `seen` in the
JSON). From here on only faults that pass without a word are mended; the others are the known
limits below:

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
  each chat read from the tree and then from pictures, at most 6 minutes of pictures).
  Eleven chats with a plain background: of 74, 106, 23, 133 and 168 messages 97.3, 99.1,
  100, 97.0 and 91.1 % can be followed in the picture reading; of the 46 messages of six
  short ones (2 to 19 each), 43. The sender was right for every message found in both, date
  and time for all but one. The chat with 91.1 % lost messages where the distance the list
  had moved was misread, on a background with a faint texture; that, and a file card read
  as text in two of the short chats, were mended afterwards: the same kept screens read
  again give 98.2 % (1 of 168 missed) and all of the two short chats. It was not run live
  again. Two more chats measured live the same day with an earlier version gave 99.0 and
  98.5 %. Fifteen other chats, more than half of the 28 looked at, were refused within
  seconds for a pictured background. What still goes wrong: photos of text come out as
  text, very long texts are cut where LINE cuts them, and a message that is only an
  address may show the title of what lies behind it instead of the address.
* **Measured on one phone** (Android 17, LINE 26.20.0 in Traditional Chinese, dark theme;
  ten chats on plain backgrounds, each read from pictures and from the tree, and the two
  compared): the share of messages that can be followed was 99.4, 99.0, 98.6, 97.2, 96.6,
  96.4, 94.3, 92.0, 82.6 and 78.4 %, so six of ten reach the 95 % aimed at; nearly every
  time was right. What is known to lower the number: photos that are themselves
  screenshots of text (read as text), the title of a link preview joined to the text,
  and very long texts and note cards of which LINE shows only the beginning. What each
  chat fell short by was not worked out one by one.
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
* Where the divider of a day is not made out, the messages of that day are written under the
  day before. Where the times of a day run back and do not come back within the next three
  messages, a line `[未能讀出的內容]` is written there and the place is counted in `gaps`.
  **That does not find every case**: a missing divider after which the times happen to go on
  upwards is not seen, and a message that arrived late is now and then taken for one. The
  check has a unit test only.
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
* With a font size other than the default, how far lines are apart is measured on the
  picture, but times and names are still looked for where the default size has them. Above
  1.15 times the first digit of a time is cut off (`12:08 PM` becomes `2:08 PM`), so with the
  system's font size set larger than that aletsch stops at the start and says so. It does the
  same on a screen so wide that LINE shows the list of chats beside the chat (a tablet, a
  phone on its side). Only the system's font size can be asked for; one set in LINE itself
  cannot, so leave that at its default. What was tried: [With a phone set up
  differently](#with-a-phone-set-up-differently-tried-on-an-emulator-only).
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

* **Run mostly on an emulator with LINE in English** (Android 14, 1080x2400, OpenChats).
  The layouts of all the screens of the way were saved there, and the tests run on them
  (`tests/android_plain/`, every word that is not LINE's own masked). Since then it was
  run once on a phone (Android 17, LINE 26.20.0 in Traditional Chinese) on one chat, and
  the background was changed. Beyond that it was not run on a phone, and never with LINE
  in Japanese: the Japanese words in the tables at the top of `src/android_plain.rs` were
  never seen on a screen, and where they are wrong the step is not found and nothing is
  changed. The settings of a chat that is not an OpenChat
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

* An official account came out without any time and could not be compared at all. Reading
  from pictures therefore leaves official accounts out now unless told otherwise (see "The
  kind of a chat" below).
* In a busy chat the list went further than asked three times while it was read (by 92 to
  131 dots more), so that two looks shared too little to be joined. Once, six moves back
  did not find what was read already, and a stretch already read was written a second
  time, under the wrong day, with gaps told. **Since fixed** (shown by reading the looks
  kept from that run again, not yet by another run on LINE): what the last twelve looks
  showed is kept, and a look that the one before does not place is placed by an earlier
  one (not where the same thing stands several times and they lie over each other in
  several ways); on the same looks the lines too many went from 26 to 2. Messages that come in while a chat is
  read: where the look that shows them also shows messages read already, they stand at
  the newest end; where a look shows nothing known, a phone tells that the list is at its
  newest end (it will not go further that way and the button to the newest message is not
  in view) and they are put after everything with one `gaps`, while on Windows this cannot
  be told and they are taken for older ones, with one `gaps`, as before. These two cases
  have unit tests only.
* One chat on a plain colour was refused as not of one colour. The cause: the bar of a
  message being answered stood over that chat's input field and was taken for a part of the
  list. Fixed; the same chat was run again: judged plain and read, all 45 messages could be
  followed and every time was right.
* A run of a few minutes that does not reach the divider of the day before writes only the
  messages under a divider it saw. Where the time is over and no divider was seen at all,
  reading goes on to the first one, for as long again at most; if there is still none,
  nothing is written, and that is said. Seen on a community with over two hundred messages
  that day: one minute and one more (74 rows) did not reach the day's divider; it needs a
  longer `--minutes`.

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
* A notice (somebody joined) shows no time on the screen: see [Limits](#limits).
* A light theme and other scalings were not measured.

Run again on 2026-12-31 with LINE 26.6.0, each chat first from pictures alone and then from
the tree, 5 to 10 minutes each:

| Chat on a plain background | Messages compared | Can be followed | Missed | Time right |
|---|---|---|---|---|
| A | 268 | 98.1 % | 0 | 267 of 267 |
| B | 137 | 99.3 % | 1 | 136 of 136 |
| C | 123 | 99.2 % | 1 | 120 of 121 |
| D | 57 | 98.2 % | 1 | 56 of 56 |

A fifth chat has over two hundred messages a day; five minutes did not reach the divider of
the day before, so only 7 could be compared (all right). Emoji and unusual signs in a name
are often misread or lost. In the same five minutes the tree gave 870 to 1,140 lines,
pictures alone some 10 to 140.

**Reading the tree (the default) was laid beside LINE's own export of the same chats**, taken
on the phone of the same account:

| Chat | What was compared | Messages in the export | Found | Wrong sender | Wrong time | Out of order |
|---|---|---|---|---|---|---|
| a friend | all the computer has (about 2 minutes) | 451 | 328 | 0 | 0 | 0 |
| a community | the latest month (about 10 minutes) | 1311 | 1222 | 0 | 0 | 0 |

* The 123 absent in the chat with a friend were not missed: LINE for Windows does not have
  them (moved to the top by the wheel and left there for a minute, its list holds the same
  345 rows). See `reached_start` above.
* Of the 89 absent in the community 85 are photos sent several at once: one row in LINE, a
  line each in the export. The rest are notices worded differently and one text with LINE's
  own emoji.
* What differs in the texts: line breaks become spaces; LINE's own emoji are written another
  way; of a text of about a thousand characters or more LINE for Windows tells the
  beginning only, which is marked.

#### Letting aletsch give a chat a plain background on Windows (`--plain-background`, off by default; experimental)

The same option and the same command as on Android (above), without `--android`.

**Experimental.** Run on a real LINE for Windows (Chinese, dark theme) on four chats only: by what LINE's windows tell, a chat with one friend was given a colour; by pictures,
an OpenChat was given one through its settings; and in a run with `--plain-background` a
chat that was refused was given a colour and judged again. On 2026-12-31 the whole of it ran
once on a chat with a picture behind it: found not to be of one colour, given the eighth
colour, judged again, and read back until the time was up.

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
kinds (for a friend and an OpenChat it was checked against what the chat is). An official account met while
reading from pictures (left out without being told to), `--no-official` and
`--with-official` were all run there on the same official account: the first two said why
and read nothing, the third read it (what it read could not be paired with the tree's
reading, so there is no score).

Over LINE's chat list are tabs: all, friends, groups, communities (OpenChat), official
accounts. With `--chat-kind`, each tab is chosen in turn before the chat is read, to see under
which the open chat is listed; the kind is written into the report and the JSON (`kind`:
`friend`, `group`, `community`, `official`), and the tab with all chats is chosen again.
`--no-official` does not read the chat if it is an official account (nor if its kind
cannot be told, and says so). `aletsch kinds` counts the chats of each kind (`--titles`
lists them). All of this goes by what LINE's window tells of itself (the tabs over the list), so it is
not offered for an Android device or for pictures kept in files.

On Windows, reading from pictures (`--source picture`) **leaves official accounts out
unless told otherwise**: the kind is told by the tabs before reading, and an official
account is not read, with the reason said (their cards and announcements are not read well
from pictures yet and came out without times); where the kind cannot be told the chat is
read, and that is said. To try one all the same, add `--with-official`.

### Mac: from pictures of LINE's window alone (`--source picture`, experimental)

The same way of reading on a Mac:

```
aletsch --source picture --ocr http://host:port
```

**Experimental.** Run on one Mac only: LINE for Mac 26.7.0, macOS 27.2, Traditional Chinese,
dark theme, a Retina display (two points for a unit). Each chat was read from pictures and
then by its tree, and the two were laid beside each other message by message (spaces, signs
and emoji do not count; a message is followed where 85 % of its text is there). For a backup to
rely on, use the default, which reads the tree:

| Chat (about 4 minutes each, the group 3) | Messages compared | Followed | Missed | Time right |
|---|---|---|---|---|
| a friend | 184 | 98.4 % | 0.5 % | 98.9 % |
| another friend | 131 | 98.5 % | 0.8 % | 96.9 % |
| a community | 92 | 95.7 % | 1.1 % | 100 % |
| a group | 70 | 98.6 % | 1.4 % | 100 % |

The group was read twice; the other time 98.6 % of the times were right and the rest was the
same. Who sent a message was the same in all of them but the calls told of below. A second group had only 16 messages, too few for a share: one was missed (two photos side
by side, written as content that could not be read) and two that were a single "." were taken
for photos. Getting ready (judging the background, going to the newest message) takes 1 to 2.5
minutes.

**What still goes wrong**:

* Where a very dark screenshot runs into the dark background its edge is not seen: the photo may
  be given the time of the next message, and nothing in the output says so.
* Photos and stickers are sometimes taken for each other, and a message of a single sign or emoji
  may be taken for a photo.
* The card of an album is written as a photo only.
* The messages missed were mostly photos, videos or stickers; most are written as content that could
  not be read.

**Reading the tree (the default) was laid beside LINE's own export of the same chats**, taken on
the phone of the same account. The readings are from before the corrections below, which were
not run on LINE again:

| Chat | What was compared | Messages | Found | Wrong sender | Wrong time | Out of order |
|---|---|---|---|---|---|---|
| a friend | all the Mac showed (about 3 minutes) | 448 | 448 | 0 | 0 | 0 |
| a community | the latest 33 days (about 10 minutes) | 1373 | 1278 | 1 | 0 | 0 |

* Of the 95 missing in the community 90 are photos sent several at once: one row in LINE, a line
  each in the export. The rest are notices worded differently, and the kinds below.
* Found by this and corrected: a message written twice because the list was read while it still
  moved (three); somebody else's reply written as one's own where LINE no longer names whom it
  answers (one); replies that are only a sticker written as empty (six); a text of about a
  thousand characters cut off by LINE without a word about it (one).
* Of LINE's own emoji in a text the tree says only that a small picture is there: it is written
  as `(emoji)`. The export has its name.
* In the chat with a friend the phone has three older messages (of 2024). What was read here
  begins in 2025, and aletsch said it had reached the beginning; whether the Mac does not have
  them or they were missed was not checked.

**When the tree is read (the default), LINE for Mac does not say whose a call was** ("取消",
"未接來電", the length of a call): the sender of such a message is written as `[LINE 沒有說是誰]`
("LINE does not say who"), and `null` in the JSON, rather than guessed. From pictures the side is
seen.

* A chat with a picture behind it is refused: seen on three communities, after half a minute
  to two minutes.
* **`--plain-background`, `aletsch background`, `aletsch kinds` and `--chat-kind` work on a
  Mac too**, as the two sections on Windows above tell. The whole of it was run on one
  community with a picture behind it: found not to be of one colour, set to the eighth
  colour through LINE's window, judged again, and read to the end of its time. What differs:
  * The buttons are found by what LINE's windows tell and are asked to act; the pointer is
    not moved. The menu of a community has "背景設定" itself. With `--source picture` the
    background is set this way too (there is no way by pictures alone on a Mac).
  * The tabs over the chat list do not take that: to tell the kind of a chat they are
    clicked with the pointer, which is put back. Before reading from pictures the kind is
    asked for by default (official accounts are left out). Nothing is clicked unless LINE's
    window is what lies there.
* The window is asked of the system's window server and pictured alone with `screencapture`.
  The program that runs aletsch (a terminal, say) needs **Screen & System Audio Recording**
  (for the pictures) and **Accessibility** (for wheel events, the kinds and the
  background), both under System Settings → Privacy & Security.
* Moving the list: wheel events that tell where they happen, at the left edge of the
  message list, so the pointer stays where it is; every turn is measured on the pictures.
  Where another window lies there LINE is brought to the front, and if that does not help
  the reading stops and says so. LINE is brought to the front for the reading and the app
  that was in front is brought back after it.
* A list that stands still is turned a little the other way, to see that it follows the
  wheel, before it is taken to be at its beginning.
* What never stops moving in a chat (an animated sticker, a video) is waited for up to 9
  seconds once, then about 2.5 seconds a look.
* The lengths of the layout are those measured on Windows, scaled by how many points the
  picture has for a unit of the screen. A light theme and a display with one point for a
  unit were not measured.
* The other limits are those of Windows (above).

## Speed

Only these were measured. The two on Android are from an emulator and the same chat, the one
on Windows from five chats:

| Way of reading | lines a minute |
|---|---|
| through a computer and `adb`, the UI tree alone (`--android --ocr off`) | about 134 |
| the Android app | about 332 |
| LINE for Windows, the UI tree (default) | about 170 to 460 |

On one real phone the Android app read another, very long chat at some 400 to 700 lines a minute.

On Windows a reading gets slower the longer it goes on, for LINE keeps every message that was
scrolled past in its list. The Mac was not timed. Checking against pictures is slower (one
more picture and one more recognition per screen); by how much was not measured. Expect a
long chat to take long; `--since` and `--minutes` cut it into parts.

## Limits

* LINE only holds what it has fetched; a chat is read as far back as LINE gives it. LINE on a
  computer may lack days the phone has (see `reached_start` above).
* A message of several photos is one row on the screen; it is written as LINE describes it.
* LINE for Windows tells the line breaks inside a message as spaces, so messages read from its
  screen tree are not broken into lines (the words are all there).
* Text messages read the same on all three systems. What is not text (photos, stickers,
  files) is written as LINE names it there: `[照片]`, `[貼圖]` on Android, LINE's own
  description on a computer.
* Times are written as LINE shows them on the device, so in the device's time zone.
* A notice (somebody joined, left, unsent a message) shows no time, so its line in the JSON
  has no `time`. The TXT follows LINE's own export, where every line has one: there it stands
  at the time of the message before it on that day (`00:00` if there is none), which is
  **not the notice's real time**. A message you unsent yourself is left out of the TXT, as
  LINE's export does. Checked against two chats exported by LINE for Android in Chinese,
  which hold only notices of joining and unsending; leaving, a new name and other languages
  were not checked.
* What the text recognition misreads lowers `seen` for a message that is in fact right; the
  number says where to look, not what is wrong.
* Not every message gets a `seen`: only those that stood whole on the screen when a picture was
  taken. On Windows the list is moved several screens at a time, so far fewer messages have
  one than on a Mac. A run stopped in its first ten seconds or so may have read nothing yet.
* A new version of LINE can change what its screen tells; aletsch may then read nothing or
  read wrongly.

## Project status

* A personal project, offered as it is. There is no promise that it follows new versions of
  LINE. Reading the UI tree is the main way; reading pictures alone, setting a background,
  the kinds of chats and the Android app are marked experimental.
* What it was last run on:

| | Environment | What was run |
|---|---|---|
| Windows | Windows 10 (19044), LINE 26.6.0, Traditional Chinese, dark theme, display at 100 % | UI tree; pictures alone; setting a background; kinds of chats |
| Android phone | Android 17, LINE 26.20.0, Traditional Chinese, dark theme | UI tree; pictures alone; setting a background (one chat); the Android app |
| Android emulator | Android 14, 1080x2400, LINE in English, light theme (LINE's version was not written down) | UI tree; pictures alone; setting a background; the Android app |
| macOS | Apple silicon, LINE for Mac 26.7.0, macOS 27.2, Traditional Chinese, dark theme | UI tree; pictures alone; setting a background (one chat); kinds of chats |

* Not measured: Windows in the light theme or at other display scales, real tablets,
  phones of other makers.

### With a phone set up differently (tried on an emulator only)

One Android emulator (Android 14, LINE 26.20.0); one setting changed at a time, the same chats
read again and compared, message by message, with what the UI tree gave as it was set up
before. From the UI tree four or five chats each (12 to 133 messages), from pictures one (74):

| Setting | UI tree (the default) | Pictures alone (experimental) |
|---|---|---|
| As it was: 1080x2400, 420 dpi, font size 1.0, light, English | what the others are compared with | 73 of 74 understood, every time and sender right |
| Font size 0.85 | the same to the letter | 73 of 74, every time and sender right; one photo was taken apart into several lines |
| Font size 1.15 | the same to the letter | 73 of 74, every time and sender right |
| Font size 1.3, 2.0 | the same to the letter | **refused with the reason** (the first digit of a time would be cut off) |
| Font size 1.5 | the same to the letter | not tried; refused as well |
| Display size 540 dpi | the same to the letter | 73 of 74, every time and sender right |
| Display size 340 dpi | the same to the letter | not tried |
| Screen 720x1600 | the same to the letter | 73 of 74, every time and sender right |
| Screen 1080x1920, 1440x3200 | the same to the letter | not tried |
| The size of a tablet, 1600x2560 (the list of chats beside the chat) | the same to the letter | **refused with the reason** |
| Dark theme | the same to the letter | 73 of 74, every time and sender right |
| Traditional Chinese, Japanese | only LINE's own words differ (calls, unsent messages, notices) | 73 of 74, every sender and every time that was read right |
| Thai | only LINE's own words differ | not tried |

This is one emulator with its settings changed, **not other phones**: no phone of another
maker (with its own fonts and its own system) was tried. And it is only these few chats.

## Build

```
cargo build --release                  # the command line
cargo build --release --features gui   # with the window (GPUI)
```

`assets/make_demo.py` draws the animated demo above; `site/` is the web page; `examples/`
holds a made-up example of the output.

`android-helper/` holds the small program that is put on an Android device to read its screen
quickly, with its source and how to build it.

## The Android app (experimental)

`android-app/` is a small app that runs on the phone itself: no computer and no `adb`. It
reads the one chat that is open in LINE into a text file by itself.

* **How it reads.** It is an Android accessibility service: it reads what Android tells of
  the screen (the same tree `--android` reads), moves the list of messages upward with
  a gesture of its own, and goes on to the beginning of the chat. The reading is the phone
  reader of the command line, ported to Java.
* **What it does not do.** It types nothing, sends nothing and presses nothing in LINE; it
  only scrolls the chat you opened yourself. It has no permission to use the network.
* **Turning it on.** Install it, open Aletsch, press *Open Accessibility settings*, and switch
  Aletsch on there yourself (Android asks whether it may see the screen and perform
  gestures). Back in the app press *Start*, then switch to LINE and open the chat. Do not
  touch the screen while it reads; leaving LINE or pressing *Stop* ends the run and keeps
  what was read. Switch the service off again in the same settings when you are done.
* **Android 13 and later.** For an app that was not installed from a store Android first
  refuses to switch the service on. Open the app's info page, choose *Allow restricted
  settings* in its menu, and try again (where exactly differs between makers).
* **Where it saves.** In the app's own folder (`Android/data/aletsch.app/files/`):
  `[LINE] <chat>.txt` and a `.json` of the same name, in the format of the command line with
  `source` `line-android-app`. The app can also save a copy where you choose, through
  Android's own file picker.
* **Rehearsal.** *Rehearse* opens a made-up chat whose parts are named like LINE's, lets the
  service read it from end to beginning and lays the result against what it showed. It needs
  no LINE.

**How far it was really run.**

* **A real phone** (Android 17, LINE 26.20.0, Traditional Chinese, dark theme): a very long chat
  was read in parts to its beginning and laid against LINE's export; what came of it stands
  above, under "The Android app". Another chat of 889 lines was read three times, LINE closed
  and opened before each: alike in every field, no gap.
* **An emulator** (Android 14): of the 676 lines it read of one chat, 671 are the same, line for
  line, as what the way through `adb` read. Another chat of about 2460 lines was read five times
  in a row without a crash, the app using at most 33 MB; but the five gave different numbers of
  lines (2452 to 2468), four of them with `gaps` at 0. That was the version of the morning of
  2026-12-30; what was mended since has not been run again this way on the emulator.
* **Not confirmed yet:** phones of other makers; phones that give an app another limit of memory
  than 512 MB (the number of lines is worked out for those, not measured); the Stop button and
  saving a copy, which were not pressed in a real run (ending by leaving the chat was, and it
  saves). `gaps` at 0 does not promise that no line is missing.

Other limits: tree mode only (no checking against pictures, no `seen`); one chat per run;
photos, stickers and files are noted as marks such as `[照片]` and not saved; several photos sent
at once are one message in LINE and one line `[照片（多張）]` here (LINE's export has a line for
each); of some messages made only of LINE's own small pictures the names cannot be read, and they
are noted as `[照片、貼圖或檔案]`; Android 8 or
later. No built APK is published yet.

It builds without Android's SDK and without Gradle: a JDK (17 or later), Python 3 with
`cryptography`, and Android's D8 (`lib/r8.jar` of the command line tools).

```
cd android-app
./test.sh                             # the tests that need no device
R8_JAR=/path/to/r8.jar ./build.sh     # writes aletsch.apk, signed with a key made on the first build
```

## Licence

MIT.

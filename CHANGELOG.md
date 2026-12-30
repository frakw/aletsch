# Changes

## 0.2.0 (not released yet)

aletsch exports the text of the one chat LINE is showing to TXT and JSON. It is an export, not
LINE's backup and restore. **For the text of one chat use LINE's own export on the phone
first**: it is quick and needs nothing else. aletsch is for where that does not do: a JSON, the
screens kept beside the text, days since a date, LINE on a computer.

### New

- **The end of a reading is told.** `ended` in the JSON and a line under the title of the TXT
  say why nothing older was read, and back to which day (`read_back_to`).
- **A chat read on a computer is never said to be whole** (`ended` is `this_computer`). LINE on
  a computer may hold only a part of a chat: in one measured, 123 of 451 messages were on the
  phone alone. For a whole record, read from the phone.
- **LINE for Windows is read about twice as fast**, with the same content: the tree is asked for
  in bulk and, at each step, for the message list only.
- **Keeping the screens** (`--keep-screens`): the pictures the chat was read from, and a page to
  look at them beside the text.
- **Reading pictures of the screen alone** (`--source picture`, experimental), on Windows, on a
  Mac and on Android through `adb`: without asking LINE for its UI tree, by a recognition service
  (`--ocr http://host:port`). For chats on a plain background.
- **Giving a chat a plain background through LINE itself** (`--plain-background`,
  `aletsch background`, experimental). LINE keeps the colour; the old one is not put back.
- **Kinds of chats** (`--chat-kind`, `--no-official`, `aletsch kinds`, experimental; LINE on a
  computer).
- **An Android app** (`android-app/`, experimental, source only: no APK in this release): reads
  the open chat on the phone itself, without a computer; a very long one in parts, which it joins
  into one file. On one real phone a chat of 15,890 lines in LINE's own export was read to its
  beginning without a gap, a wrong sender or a wrong time (LINE had loaded those messages
  before; on messages loaded for the first time an earlier build made mistakes, and the repairs
  have only been checked on what was kept from that run).

### Mended

- Laid beside LINE's own export of the same chats, messages were found missing or written twice
  without a word (Android and Mac); a list is now looked at again where a look does not fit.
- LINE's memory is watched while a chat is read on Android: with too much scrolled past LINE
  ends. The reading stops before that and says so.
- Who made a call, or sent a message whose row does not tell it, is written as not known
  (`null`, `[LINE 沒有說是誰]`), not guessed.
- A text LINE shows only the beginning of is marked (`cut`).
- A message that was seen but could not be read is written as `[未能讀出的內容]`, not left out.
- A recognition service that does not answer once no longer ends a reading.
- Days and times as LINE words them in Thai and English.

### The format is now `aletsch-transcript/2`

New: `ended`, `read_back_to`, `cut`, `screens`, `kind`. A notice has no `time` (LINE shows none).
`sender` is absent for a notice, empty for your own messages and `null` where it is not known.
Every field: [examples/README.md](examples/README.md).

### Known limits

- How much was measured, on which versions, stands in the README under "Project status" and in
  the section of each platform.
- `gaps` at 0 does not promise that no line is missing.
- Several photos sent at once are one message in LINE, and one line here (`[照片（多張）]`).
- With `--keep-screens` a reading is slower: on Windows one chat of 329 lines took two and a half
  minutes instead of one.
- LINE for Windows tells line breaks inside a message as spaces.
- Pictures alone: only plain backgrounds; photos of text are read as text, names with emoji are
  often misread, official accounts are left out unless `--with-official` is given.
- When a whole screen of new messages arrives while a chat is read from pictures on Windows, they
  may be put among older ones (counted in `gaps`).
- Not tried: a light theme or other display scales on Windows, phones of other makers.
- Driving LINE by program may be against LINE's terms of service; an account may be signed out or
  limited. See "Risks to know before you use it" in the README.

## 0.1.0

The first release: reading the UI tree on Windows, on a Mac and on Android through `adb`.

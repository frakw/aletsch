# iPad runner (a first look)

LINE on an iPad cannot be read by another app on it. What can read it is a UI test started from
a Mac with Xcode: XCUITest hands out the element tree of any installed app, takes pictures and
scrolls. This folder holds the smallest such test. It has run on one
iPad (iPad Pro 11, iPadOS 27.2, LINE 26.20.0).

`testLook` brings LINE to the front, writes the tree down with every text replaced by its length
and kind, takes one picture, drags the open chat some ways up and down, and tells how far the
rows really went. `testWhole` goes to the newest message and then reads back, a look and a drag at
a time; what it writes holds the words of the chat. Neither taps, types or opens a chat, and
`check.sh` fails when the source calls anything that would. Open a chat by hand first.

What was found: text, sender and time of a message are told apart; own messages have no sender. A
look takes 0.8 s, a drag 2.5 s, the chat goes the same way for the same drag, and 220 looks in a row
joined without a gap (some 115 rows a minute). Against the same chat read on a Mac, 1,246 of 1,258
texts were there (50 of them told in other words), each at the same minute; most of the others
stand there as another kind of row. A reply begins with a fixed word that has to be taken off. A scroll event is of no use: a small one moves
nothing, a larger one more than a screen.

```sh
./build.sh /tmp/ipad-build                       # compiles, unsigned
IPAD=<device id> TEAM=<team id> ./run.sh <empty folder outside the repository>
```

`xcrun devicectl list devices` tells the device id. The picture shows the chat as it is and stays
in the folder given; the shape does not hold any words.

This needs a Mac, Xcode, Developer Mode on the iPad and a signing team (with a free Apple account
what is installed runs out after 7 days). It is a tool for developers, not something the released
program can carry.

## What reading a whole chat would take

* **The tree way** (`Screen` in `src/ui.rs`): `read` and `rows_in_view` from the snapshot, `scroll` by a
  drag. That LINE tells what is needed is known now.
* **The picture way** (`Glass` in `src/sight.rs`): `picture` (the column of the open chat cut out,
  as `src/sight/desk.rs` does for a window), `measures` (a set of lengths of its own; the points of
  an iPad times its scale of 2, not those of a phone), `scroll`, `shows_chat` and `tap` (needed only
  to go to the newest message; can be refused).
* **The way between the two**: a test runs once and ends, so the runner has to stay alive and
  answer one look at a time over the cable or the local network. Not written.
* **To be collected first**, on chats that may be looked at: upright and sideways, light and dark,
  with and without the list of chats at the left, a plain and a pictured background, a group and a
  chat of two; each as picture and tree of the same moment.

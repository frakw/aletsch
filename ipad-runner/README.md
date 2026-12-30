# iPad runner (a first look)

LINE on an iPad cannot be read by another app on it. What can read it is a UI test started from
a Mac with Xcode: XCUITest hands out the element tree of any installed app, takes pictures and
scrolls. This folder holds the smallest such test. **It has been compiled, not yet run on an iPad.**

It brings LINE to the front, writes the tree down with every text replaced by its length and
kind, takes one picture, moves the open chat a quarter of its height one way and back, and tells
how far the rows really went. It taps nothing, types nothing and opens no chat; `check.sh` fails
when the source calls anything that would. Open a chat by hand first.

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

* **The tree way** (`Screen` in `src/ui.rs`): `read` and `rows_in_view` from the snapshot, `scroll`
  from `scroll(byDeltaX:deltaY:)`. Whether LINE tells its messages, times and senders in that tree
  is not known; the first look answers it.
* **The picture way** (`Glass` in `src/sight.rs`): `picture` (the column of the open chat cut out,
  as `src/sight/desk.rs` does for a window), `measures` (a set of lengths of its own; the points of
  an iPad times its scale of 2, not those of a phone), `scroll`, `shows_chat` and `tap` (needed only
  to go to the newest message; can be refused).
* **The way between the two**: a test runs once and ends, so the runner has to stay alive and
  answer one look at a time over the cable or the local network. Not written.
* **To be collected first**, on chats that may be looked at: upright and sideways, light and dark,
  with and without the list of chats at the left, a plain and a pictured background, a group and a
  chat of two; each as picture and tree of the same moment.

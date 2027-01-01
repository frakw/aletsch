# iPad runner

LINE on an iPad cannot be read by another app on it. What can read it is a UI test started from a
Mac with Xcode: XCUITest hands out the element tree of any installed app and scrolls. This folder
is that test. `aletsch --ipad` carries these files inside itself, has Xcode build and sign them,
starts them on the iPad and talks to them over the cable (`src/ipad.rs`); what a look means is
worked out in `src/line/pad.rs`.

`testServe` stays alive and answers one line at a time on a port of the iPad's own address, which
only the cable reaches, and only to whoever knows the key made for that run:

| Asked | Answer |
|---|---|
| `look` | the rows of the open chat: place, kind and words |
| `drag <by> thrown` or `held` | the chat dragged up or down |
| `picture x y w h` | a strip of the screen |

It never taps, types or opens a chat, and `check.sh` fails when the source calls anything that
would.

**The days are not in the tree.** LINE leaves only a room between two rows where it draws one, so
that strip of the screen is read by the Mac's text recognition and thrown away.

`testLook` is for studying a new LINE: it writes the tree down with every text replaced by its
length and kind, and takes one picture, which shows the chat as it is.

```sh
./build.sh /tmp/ipad-build                       # compiles, unsigned
IPAD=<device id> TEAM=<team id> ./run.sh <empty folder outside the repository>
```

`xcrun devicectl list devices` tells the device id. Run on one iPad so far (iPad Pro 11,
iPadOS 27.2, LINE 26.20.0), held upright. An iPhone is untested.

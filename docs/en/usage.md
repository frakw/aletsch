# User guide

[← Home](../../README.en.md) · [中文](../usage.md)

## Windows

1. Download `aletsch-windows-x64.zip` and unzip it.
2. Open the chat in LINE for Windows. Keep the LINE window open; other windows may cover it.
3. Double-click `aletsch.exe` and press **Start**.
4. The backup is saved to the `aletsch` folder in Documents.

If Windows says it protected your PC, click **More info**, then **Run anyway**.

## Mac

1. Download `aletsch-macos-arm64.tar.gz` and unpack it.
2. In Terminal, go to the unpacked folder and run this command. The app is not signed by an Apple developer account, so it will not open without this step.

   ```
   xattr -dr com.apple.quarantine Aletsch.app aletsch
   ```

3. In System Settings → Privacy & Security, allow Aletsch to use **Accessibility** and **Screen & System Audio Recording**.
4. Open the chat in LINE, then open `Aletsch.app` and press **Start**.
5. The backup is saved to the `aletsch` folder in Documents.

Keep the screen unlocked during the backup.

## Android phone (with a computer)

The phone needs no root and no extra app.

1. Install [Android platform-tools](https://developer.android.com/tools/releases/platform-tools) on your computer. It includes `adb`.
2. On the phone, go to Settings → About phone and tap **Build number** seven times. Then turn on **USB debugging** in Developer options.
3. Connect the phone by USB and tap **Allow** when it asks.
4. Open the chat in LINE on the phone and keep the screen on.
5. On the computer, run:

   ```
   aletsch --android
   ```

If the phone is not found, run `adb devices`. `unauthorized` means you have not tapped **Allow** yet.

You can turn USB debugging off afterwards.

## Common options

When run in a terminal, aletsch saves the backup to the current folder.

| Command | What it does |
|---|---|
| `aletsch` | Back up the chat open in LINE on this computer |
| `aletsch --android` | Back up the chat open on the phone |
| `aletsch -o FOLDER` | Save to another folder |
| `aletsch --since 2026-01-01` | Only back up messages from this date on |
| `aletsch --minutes 10` | Read for ten minutes at most |
| `aletsch --me Ann` | Set your own name in the backup (default: 我) |
| `aletsch --ocr off` | Skip the screenshot check, which is faster |
| `aletsch --keep-screens` | Also save the chat screens |
| `aletsch --watch` | Keep LINE visible during the backup |
| `aletsch --no-panel` | Do not cover LINE, and show no progress over it |
| `aletsch gui` | Open the window |

Press Ctrl-C to stop early. Everything read so far is saved. `aletsch --help` lists all options.

## The cover during a backup

When you back up from LINE on a computer, aletsch covers the LINE window so you cannot click it by accident. The cover shows how many messages have been read, how far back it is, and the time.

- **Stop** ends the backup. Everything read so far is saved.
- **Hide cover** shrinks it to a small bar in the top right corner, so you can watch. The backup keeps running, so please do not use LINE.
- **Show cover** covers LINE again.

To see LINE from the start, tick **Show LINE while reading** in the window, or add `--watch`.

## Very long chats

LINE keeps every message you scroll past in memory and crashes when there are too many. On Android, aletsch stops and saves before that happens, and notes in the backup how far back it got.

- **With a computer**: it cannot yet continue from where it stopped.
- **Android app**: it can [back up in parts](android-app.md#very-long-chats) and join them automatically.

## Keeping the chat screens

Add `--keep-screens`, or tick **Also keep the screens** in the window, to save the screens as images. You also get a web page where you can click a message to see the original screen.

- The images are not encrypted and show the chat in full. Keep them safe.
- On a phone, expect about 6 to 7 MB per hundred messages, and more if there are many photos.
- The backup takes longer.
- To remove them, delete the folder ending in `screens` and the `.html` file of the same name. The text backup is not affected.

## Is the backup complete?

Look at the line below the title in the TXT file:

- **Incomplete**: the start of the chat was not reached, or some parts could not be joined. The reason follows.
- **May be incomplete**: always shown for LINE on a computer. Some messages may exist only on the phone, and aletsch has no way to tell.

The JSON file has more detail. See [Backup file format](../../examples/README.en.md).

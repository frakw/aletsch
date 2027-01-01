# User guide

[← Home](../../README.en.md) · [中文](../usage.md)

## Windows

1. Download `aletsch-windows-x64.zip` and unzip it.
2. Open the chat in LINE for Windows. Keep the LINE window open; other windows may cover it. If you minimize it, it comes back by itself.
3. Double-click `aletsch.exe` and press **Start backup**.
4. The backup is saved to the `aletsch` folder in Documents.

If Windows says it protected your PC, click **More info**, then **Run anyway**.

## Mac

1. Download `aletsch-macos-arm64.tar.gz` and unpack it.
2. Open `Aletsch.app`. It is not signed by an Apple developer account, so macOS blocks it the first time. Go to System Settings → Privacy & Security, scroll down and click **Open Anyway**.
3. In System Settings → Privacy & Security, allow Aletsch to use **Accessibility** and **Screen & System Audio Recording**.
4. Open the chat in LINE, then go back to aletsch and press **Start backup**.
5. The backup is saved to the `aletsch` folder in Documents.

**Background (the default)**: other windows can cover LINE, or it can stay on another desktop, and you can use the computer meanwhile. Please do not close LINE's window. If you minimize or hide it, it comes back by itself. Opening another chat in LINE ends the backup, and what was read is saved.

Background backup does not check the text against screenshots and cannot keep the screens. It has been tested on one Mac.

**Foreground**: LINE comes to the front. Please do not use it during the backup. Choose this to keep the screens.

Either way, keep the screen unlocked during the backup.

If a chat is open but cannot be read, quit LINE and open it again. This can happen after LINE has been running for a long time.

If the app still does not open, run this in [Terminal](#using-the-terminal) and try again. Make sure you got the files from the [official download page](https://github.com/frakw/aletsch/releases/latest).

```
xattr -dr com.apple.quarantine Aletsch.app aletsch
```

## Android phone (with a computer)

The phone needs no root and no extra app.

**Prepare the computer**

1. Download the Windows or Mac version of aletsch and unzip it.
2. Download [Android platform-tools](https://developer.android.com/tools/releases/platform-tools) and unzip it.
3. Move `aletsch.exe` (`Aletsch.app` on a Mac) into the `platform-tools` folder.

**Prepare the phone**

1. Turn on Developer options. On most phones, go to Settings → About phone and tap **Build number** seven times. The place differs between brands.
2. In Developer options, turn on **USB debugging**.
3. Connect the phone by USB and tap **Allow** when it asks.

**Start the backup**

1. Open the chat in LINE on the phone and keep the screen on.
2. Open aletsch on the computer and choose **Android phone**.
3. Choose **Foreground** or **Background** and press **Start backup**.

The backup is saved to the `aletsch` folder in Documents.

### Foreground and background

| | Foreground | Background (experimental) |
|---|---|---|
| Phone screen | Shows LINE scrolling | LINE runs on an invisible screen |
| Using the phone | Please do not | You can use other apps |
| Needs | Any version | Android 11 or later |

If you open LINE on the phone during a background backup, it returns to the phone's screen and the backup ends. What was read is saved, and the backup says how far back it goes.

Background backup has been tested on one phone with Android 17. Older versions may interfere with your typing. If your phone does not support it, use the foreground.

If the phone is not found, run `adb devices` (`./adb devices` on a Mac). `unauthorized` means you have not tapped **Allow** yet.

You can turn USB debugging off afterwards.

## iPad (with a Mac)

This is experimental. It needs a Mac, [Xcode](https://apps.apple.com/app/xcode/id497799835) and an Apple account; a free one is enough.

An app on an iPad cannot read another app, so aletsch uses Xcode to install a small test program there. It only reads the screen and drags up and down. It never taps or types.

**Once**

1. Install Xcode on the Mac. Open Settings → Accounts and add your Apple account.
2. Connect the iPad by cable and tap **Trust** on it.
3. On the iPad, turn on Settings → Privacy & Security → **Developer Mode** and restart as asked. If it is not there, open Xcode once with the iPad connected.
4. Open the chat in LINE on the iPad.
5. Open aletsch on the Mac, choose **iPad**, turn on **First time, or the signature ran out**, and press **Start backup**. This creates a certificate with your Apple account and registers the iPad there.
6. If the iPad says the developer is not trusted, go to Settings → General → VPN & Device Management, tap your account and trust it. Then start again.

**Every time**

1. Open the chat in LINE on the iPad and go to its newest message.
2. Hold the iPad upright, unlocked and connected.
3. In aletsch, choose **iPad** and press **Start backup**. If the iPad asks to allow automation, enter its passcode.

Please do not use the iPad during the backup. It is slower than other devices; for a long chat, use `--since` to read only recent messages.

With a free account the signature runs out after 7 days. Turn on **First time, or the signature ran out** once more then.

When you no longer need it, delete the app named Look from the iPad and turn Developer Mode off.

## What else the window offers

- **Try it out** reads the open chat for about half a minute to see whether it can be read. Nothing is saved.
- **Backups** lists every backup in the backup folder. You can view one as a chat, export it as TXT or JSON, look at the screens that were kept, or delete it to free space. Deleting cannot be undone.
- **Help** has the steps in short.
- **The icons at the top right** switch between the light and the dark look, and open this project on GitHub.

## Using the terminal

You can skip this section if you only use the window.

- **Windows**: open the folder with aletsch, type `cmd` in the address bar, and press Enter.
- **Mac**: open Terminal, type `cd` and a space, drag the folder into the window, and press Enter. Put `./` before the command, as in `./aletsch`.

When run this way, aletsch saves the backup to the current folder, not to the `aletsch` folder in Documents.

| Command | What it does |
|---|---|
| `aletsch` | Back up the chat open in LINE on this computer |
| `aletsch --android` | Back up the chat open on the phone |
| `aletsch --ipad` | Back up the chat open on an iPad connected to the Mac |
| `aletsch --ipad --ipad-setup` | The first time with an iPad, or when the signature has run out |
| `aletsch --in-foreground` | Mac: bring LINE to the front and check the text against screenshots |
| `aletsch --android --in-background` | Back up in the background while you use other apps on the phone |
| `aletsch -o FOLDER` | Save to another folder |
| `aletsch --since 2026-01-01` | Only back up messages from this date on |
| `aletsch --minutes 10` | Read for ten minutes at most |
| `aletsch --me Ann` | Set your own name in the backup (default: 我) |
| `aletsch --ocr off` | Skip the screenshot check, which is faster |
| `aletsch --keep-screens` | Also save the chat screens |
| `aletsch --watch` | Keep LINE visible during the backup |
| `aletsch --no-panel` | Do not cover LINE, and show no progress over it |
| `aletsch gui` | Open the window |

Press Ctrl-C to stop early. Everything read so far is saved, except the oldest day if it was only partly read, because its date is not known yet. To get whole days, use `--since` with a date. `aletsch --help` lists all options.

## The cover during a backup

When you back up from LINE on a computer, aletsch covers the LINE window so you cannot click it by accident. The cover shows how many messages have been read, how far back it is, and the time.

- **Stop** ends the backup. Everything read so far is saved.
- **Hide cover** shrinks it to a small bar in the top right corner, so you can watch. The backup keeps running, so please do not use LINE.
- **Show cover** covers LINE again.

To see LINE from the start, turn off **Cover LINE while reading** in the window, or add `--watch`.

## Very long chats

LINE keeps every message you scroll past in memory and crashes when there are too many. On Android, aletsch stops and saves before that happens, and notes in the backup how far back it got.

- **With a computer**: it cannot yet continue from where it stopped.
- **Android app**: it can [back up in parts](android-app.md#very-long-chats) and join them automatically.

## Keeping the chat screens

Add `--keep-screens`, or turn on **Also keep the screens** in the window, to save the screens as images. You also get a web page where you can click a message to see the original screen.

Expired photos usually cannot be recovered, and LINE's own text export only says that there was a photo. Keeping the screens saves at least the thumbnails.

- You get what was on the screen, not the original files: a thumbnail of a photo, the cover of a video, the name of a file.
- Only what LINE still shows can be saved. Back up important chats while the thumbnails are still there.
- On a Mac, choose **Foreground**. Screens cannot be kept from an iPad or by the Android app.
- The images are not encrypted and show the chat in full. Keep them safe.
- On a phone, expect about 6 to 7 MB per hundred messages, and more if there are many photos.
- The backup takes longer.
- To remove them, delete the folder ending in `screens` and the `.html` file of the same name. The text backup is not affected.

## Backing up the same chat again

Each backup is saved as a new file, and earlier ones are never overwritten. The second gets `(2)` in its name, and so on. Delete old files yourself when you no longer need them.

The Android app joins new messages to the earlier backup instead.

## Is the backup complete?

Look at the line below the title in the TXT file:

- **Incomplete**: the start of the chat was not reached, or some parts could not be joined. The reason follows.
- **May be incomplete**: always shown for LINE on a computer or an iPad. Some messages may exist only on the phone, and aletsch has no way to tell.

The JSON file has more detail. See [Backup file format](../../examples/README.en.md).

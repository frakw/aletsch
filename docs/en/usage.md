# User guide

[← Home](../../README.en.md) · [中文](../usage.md)

## Windows

1. Download `aletsch-windows-x64.zip` and unzip it.
2. Open the chat in LINE for Windows. Keep the LINE window open; other windows may cover it. If it is minimized, aletsch restores it.
3. Double-click `aletsch.exe` and press **Start backup**.
4. The backup is saved to the `aletsch` folder in Documents.

The program has no paid digital signature, so Windows may say it protected your PC. First make sure the file came from the [official download page](https://github.com/frakw/aletsch/releases/latest); you can also [check the file](privacy.md#checking-your-download). Then click **More info → Run anyway**. If Windows clearly says the file contains malware, do not run it.

## Mac

1. Download `aletsch-macos-arm64.tar.gz` and unpack it.
2. Open `Aletsch.app`. It is not signed by an Apple developer account, so macOS blocks it the first time. Make sure it came from the [official download page](https://github.com/frakw/aletsch/releases/latest), then go to System Settings → Privacy & Security, scroll down and click **Open Anyway**.
3. In System Settings → Privacy & Security, allow Aletsch to use **Accessibility** and **Screen & System Audio Recording**.
4. Open the chat in LINE, then go back to aletsch and press **Start backup**.
5. The backup is saved to the `aletsch` folder in Documents.

**Background (the default)**: other windows can cover LINE, or it can stay on another desktop, and you can use the computer meanwhile. Please do not close LINE's window. If it is minimized or hidden, aletsch restores it. Opening another chat in LINE ends the backup and [saves what was read](#stopping-early).

Background backup does not check the text against screenshots and cannot keep the screens. It has been tested on one Mac.

**Foreground**: LINE comes to the front. Please do not use it during the backup. Choose this to keep the screens.

Either way, keep the screen unlocked during the backup.

If a chat is open but aletsch says it cannot read it, quit LINE and open it again. This can happen after LINE has been running for a long time.

### If aletsch still does not open after Open Anyway

macOS marks downloaded files and blocks unsigned programs. The line below removes the mark from these two files, so macOS no longer checks them. Use it only if you are sure where the files came from. In [Terminal](#using-the-terminal), go to the unpacked folder and run:

```
xattr -dr com.apple.quarantine Aletsch.app aletsch
```

## Android phone (with a computer)

The phone needs no root and no extra app. You will use `adb`, a tool from Google that lets a computer talk to a phone. It is part of platform-tools, which you download below.

**Prepare the computer**

1. Download the Windows or Mac version of aletsch and unzip it.
2. Download [Android platform-tools](https://developer.android.com/tools/releases/platform-tools) and unzip it.
3. Move `aletsch.exe` (`Aletsch.app` on a Mac) into the `platform-tools` folder.

**Prepare the phone**

1. Turn on Developer options. On most phones, go to Settings → About phone and tap **Build number** seven times. The place differs between brands.
2. In Developer options, turn on **USB debugging**.
3. Connect the phone by USB and tap **Allow** when it asks. Only allow computers you trust.

**Start the backup**

1. Open the chat in LINE on the phone and keep the screen on.
2. Open aletsch on the computer and choose **Android phone**.
3. Choose **Foreground** or **Background** and press **Start backup**.

The backup is saved to the `aletsch` folder in Documents.

### Foreground and background

| | Foreground | Background (experimental) |
|---|---|---|
| Phone screen | Shows LINE scrolling | LINE runs in the background, out of sight |
| Using the phone | Please do not | You can use other apps |
| Needs | Oldest version not confirmed | Android 11 or later; some phones may not support it |

If you open LINE on the phone during a background backup, it returns to the phone's screen, and the backup ends and [saves what was read](#stopping-early).

Background backup has been tested on one phone with Android 17. Older versions may interfere with your typing. If your phone does not support it, use the foreground.

### If the phone is not found

Unlock the phone, and make sure the USB cable can carry data and not only charge. If that does not help, check the connection:

- **Windows**: open the `platform-tools` folder, type `cmd` in the address bar, press Enter, then type `adb devices`.
- **Mac**: open Terminal, type `cd` and a space, drag the `platform-tools` folder into the window, press Enter, then type `./adb devices`.

`device` means it is connected. `unauthorized` means you have not tapped **Allow** on the phone yet.

Afterwards you can [remove the file left on the phone and turn off USB debugging](privacy.md#removing-permissions-afterwards).

## iPad (with a Mac)

This is experimental. It needs a Mac, [Xcode](https://apps.apple.com/app/xcode/id497799835) and an Apple account; a free one is enough.

An app on an iPad cannot read another app, so aletsch uses Xcode to install a small test program there. It only reads the screen and drags up and down. It never taps or types.

**Once**

1. Download and unpack aletsch on the Mac, and follow [step 2 for Mac](#mac) so that it opens.
2. Install and open Xcode on the Mac. In Xcode, go to Settings → Accounts and add your Apple account.
3. Connect the iPad you want to back up by cable and tap **Trust** on it. Disconnect any other iPad or iPhone.
4. On the iPad, turn on Settings → Privacy & Security → **Developer Mode** and restart as asked. If it is not there, open Xcode once with the iPad connected.
5. Hold the iPad upright, open the chat in LINE and go to its newest message.
6. Open aletsch on the Mac, choose **iPad**, turn on **First-time setup, or the signature expired**, and press **Start backup**. This creates a certificate with your Apple account and registers the iPad there. The first time takes a few minutes.
7. If the iPad asks to allow automation, enter its passcode.
8. If the iPad says the developer is not trusted, go to Settings → General → VPN & Device Management, tap your account and trust it. Then start again.

**Every time**

1. Open the chat in LINE on the iPad and go to its newest message.
2. Hold the iPad upright, unlocked and connected.
3. In aletsch, choose **iPad** and press **Start backup**. If the iPad asks to allow automation, enter its passcode.

The backup is saved to the `aletsch` folder in Documents on the Mac.

Please do not use or unplug the iPad during the backup. It is slower than other devices. To read only the recent messages of a long chat, [use the terminal](#using-the-terminal), for example `./aletsch --ipad --since 2026-01-01`.

With a free Apple account, the signature expires after 7 days. When it does, turn on **First-time setup, or the signature expired** once more.

When you no longer need it, delete the app named Look from the iPad and turn Developer Mode off.

## What else the window offers

- **Try it out** reads the open chat for up to 15 seconds, not counting preparation, to see whether it can be read. Nothing is saved.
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
| `aletsch --ipad --ipad-setup` | The first time with an iPad, or when the signature has expired |
| `aletsch --in-foreground` | Mac: bring LINE to the front and check the text against screenshots |
| `aletsch --android --in-background` | Back up in the background while you use other apps on the phone |
| `aletsch -o FOLDER` | Save to another folder |
| `aletsch --since 2026-01-01` | Only back up messages from this date on, including that day |
| `aletsch --minutes 10` | Read for ten minutes at most |
| `aletsch --me Ann` | Set your own name in the backup (default: 我) |
| `aletsch --ocr off` | Skip the screenshot check, which may be faster. Mac background backups and iPad have no check anyway |
| `aletsch --keep-screens` | Also save the chat screens |
| `aletsch --watch` | Show only a small progress bar, so LINE stays visible. On a Mac, this uses the foreground |
| `aletsch --no-panel` | Show no cover or progress bar over LINE |
| `aletsch gui` | Open the window |

Press Ctrl-C to [stop early](#stopping-early). `aletsch --help` lists all options.

## Stopping early

However you stop, aletsch saves the messages whose date is known, and the backup says how far back it goes.

LINE shows the date above each day, and aletsch reads from the bottom up. If the oldest day was only partly read, its messages have no date yet and are not saved. If you stop right after starting, no date may have been read at all, and no backup is made.

To get whole days, choose the day to start from. In the Android app this is in the settings. On a computer, add `--since` in the [terminal](#using-the-terminal); the window does not have this option.

## The cover during a backup

On Windows, and on a Mac in the foreground, aletsch covers the LINE window so you cannot click it by accident. The cover shows how many messages have been read, how far back it is, and the time.

- **Stop** ends the backup and [saves what was read](#stopping-early).
- **Hide cover** shrinks it to a small bar in the top right corner, so you can watch. The backup keeps running, so please do not use LINE.
- **Show cover** covers LINE again.

To see LINE from the start, turn off **Cover LINE while reading** in the window, or add `--watch`.

A Mac backs up in the background by default, with no cover and no such setting. To watch it read, choose **Foreground**.

## Very long chats

LINE keeps the messages you scroll past in memory and may crash when there are too many. To lower that risk on Android, aletsch stops and saves after a certain amount, or when it sees that memory is running low. The backup says how far back it got.

- **With a computer**: it cannot yet continue from where it stopped.
- **Android app**: it can [back up in parts](android-app.md#very-long-chats) and join them automatically.

## Keeping the chat screens

Add `--keep-screens`, or turn on **Also keep the screens** in the window, to save the screens as images. You also get a web page where you can click a message to see the original screen.

Expired photos usually cannot be recovered, and LINE's own text export only says that there was a photo. If LINE still shows the thumbnail, keeping the screens saves it.

- You get what was on the screen, not the original files: a thumbnail of a photo, the cover of a video, the name of a file.
- Only what LINE still shows can be saved. Back up important chats while the thumbnails are still there.
- On a Mac, choose **Foreground**. An Android phone has to be connected to a computer. Screens cannot be kept from an iPad or by the Android app.
- The images are not encrypted and show the chat in full. Keep them safe.
- On a phone, expect about 6 to 7 MB per hundred messages, and more if there are many photos.
- The backup takes longer.
- If a backup fails partway, images already saved may stay in the folder.
- To remove them, delete the folder ending in `screens` and the `.html` file of the same name. The text backup is not affected.

## Backing up the same chat again

**On a computer**: each backup is saved as a new file, and earlier ones are never overwritten. The second gets `(2)` in its name, and so on. Delete old files yourself when you no longer need them.

**Android app**: new messages are joined to the earlier backup, so the same file is updated. A new backup takes the place of the old one only if it also holds what was saved before, apart from a few differences such as unsent messages. If the two do not meet or do not match, or it is another chat with the same name, a separate file is made. To keep the old version, export it first.

## Is the backup complete?

Look at the line below the title in the TXT file:

- **Incomplete**: the start of the chat was not reached, or some parts could not be joined. The reason follows. It also appears when you chose a start date, because older messages are not included.
- **May be incomplete**: always shown for LINE on a computer or an iPad. Some messages may exist only on the phone, and aletsch has no way to tell.

The JSON file has more detail. See [Backup file format](../../examples/README.en.md).

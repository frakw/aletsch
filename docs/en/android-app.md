# Android app (experimental)

[← Home](../../README.en.md) · [中文](../android-app.md)

Back up LINE chats on the phone itself, without a computer. Requires Android 8 or later.

## Before you install

- **The app needs the accessibility permission**, which can read the screen and operate other apps. Aletsch reads LINE only after you tap **Start backup**. Install it only if you trust this project.
- **Account risk**: controlling LINE with a program may violate its terms of service, and your account could be restricted. Please weigh the risk yourself.
- **Uninstalling deletes the backups in the app.** Export them first.

## Installing

1. On the phone, download [aletsch-android.apk](https://github.com/frakw/aletsch/releases/latest/download/aletsch-android.apk).
2. Open the downloaded file. If the phone does not allow apps from unknown sources, follow its prompt to allow only the browser you used, then return to install. Turn that permission off again afterwards.
3. Google Play Protect may ask to scan the app because it is not from the store. Let it scan. If it clearly says the app is harmful, stop, and do not turn Play Protect off.

A new version from the link above can be installed over the old one and keeps your backups. If the phone refuses the update, do not uninstall yet; export your backups first. If you built the app yourself, export your backups and uninstall it before installing this version.

## How to use it

1. Open Aletsch, tap **Open Accessibility settings**, and turn Aletsch on. If Android shows "Restricted setting", return to the app, tap **App info**, choose **Allow restricted settings** from the top-right menu, then try again. The names differ between phones.
2. Return to the app and tap **Start backup**. It takes you to LINE.
3. Open the chat you want to back up within three minutes, and it starts by itself. **If a chat is already open in LINE, that one is backed up**; if it is the wrong one, tap **Stop**.
4. Avoid using LINE until the backup finishes.

During the backup, a cover over LINE shows the progress and prevents accidental taps. To watch it work, tap **Hide cover**; a small progress bar stays at the top, and accidental taps are still blocked.

To stop early, tap **Stop** or leave LINE. Messages whose date is known are saved; [the oldest day is left out if it was only partly read](usage.md#stopping-early).

## Settings

| Setting | What it does |
| --- | --- |
| Start from | Backs up messages from this day on. The default is all messages. Reaching this day counts as "Backup complete", but the file still says "Incomplete" because older messages are not included. |
| Time limit | Stops when the time is up and keeps what was read. The default is none. |
| My name in the backup | Your own messages appear under this name in the text file. The default is "Me", or 我 when the app is in Chinese. |
| Cover LINE while reading | When off, only the small progress bar is shown from the start. |
| Keep the screen on while reading | The backup stops when the screen turns off, so this is best left on. |

## Where the backup is

Files are saved in the app's own folder, `Android/data/aletsch.app/files/`. **Backups** in the app lists every one of them. You can view one as a chat, export it as TXT or JSON, or delete it to free space. Deleting cannot be undone.

**When you uninstall the app, Android deletes this folder too.** Export the backups you need before you uninstall the app, clear its data or change phones. The app opts out of Android's automatic cloud backup, so backups may not move to a new phone by themselves.

Backing up the same chat again updates the same file; see [Backing up the same chat again](usage.md#backing-up-the-same-chat-again).

The app has no network permission and does not send backups anywhere. The backup files are not encrypted, so keep them safe.

## Very long chats

LINE may crash when too many old messages are loaded, so the app stops after a certain amount: about 3,600 lines on the phone we tested. The amount depends on the phone's memory. The app then shows the steps to continue:

1. Tap **LINE's app info**, tap **Force stop** in the system settings, and open LINE again. Return to Aletsch and tap **I restarted LINE**.
2. Open the same chat in LINE, tap search at the top right, then the calendar, and pick the date the app shows.
3. Tap the arrow at the top left to leave the search, and check that the chat is still at that day.
4. Return to Aletsch and tap **Continue from there**.

The parts are joined automatically. If they cannot be joined, the new part is saved as a separate file with its dates in the name.

## Trying it out

Once the accessibility service is on, **Try it out** in the app runs on a made-up chat, without opening LINE. No backup is kept.

## Limits

- One chat at a time, text only.
- No screenshot check, and no option to keep the chat screens.
- For messages made up only of LINE emoji, some emoji names cannot be read.

For test results, see [Accuracy and known limits](accuracy.md#android-app).

## Building

You need JDK 17 or later, Python 3 with the `cryptography` package, and `r8.jar` from the Android command-line tools. Android Studio is not required.

```
cd android-app
./test.sh                             # run the tests, no phone needed
R8_JAR=/path/to/r8.jar ./build.sh     # creates aletsch.apk
```

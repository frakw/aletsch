# Android app (experimental)

[← Home](../../README.en.md) · [中文](../android-app.md)

Back up LINE chats on the phone itself, without a computer. Requires Android 8 or later.

## Installing

1. On the phone, download [aletsch-android.apk](https://github.com/frakw/aletsch/releases/latest/download/aletsch-android.apk).
2. Open the downloaded file. If the phone does not allow apps from unknown sources, follow its prompt to allow your browser, then return to install.
3. Google Play Protect may warn that the app is not from the store. Make sure the file came from the link above before you install it.

Afterwards you can turn off the permission to install unknown apps. A new version can be installed over the old one and keeps your backups. A version you built yourself has to be uninstalled first; export your backups before you do.

## How to use it

1. Open Aletsch, tap **Open Accessibility settings**, and turn Aletsch on.
2. Return to the app and tap **Start backup**. It takes you to LINE.
3. Open the chat you want to back up, and it starts by itself.
4. Do not use LINE until it finishes.

While it reads, a cover lies over LINE to prevent accidental taps and shows the progress. To watch it work, tap **Hide cover**; a small progress bar stays at the top, and accidental taps are still blocked.

To stop early, tap **Stop** or leave LINE. Everything read so far is saved.

If Android shows "Restricted setting", open the app info page for Aletsch, choose **Allow restricted settings** from the top-right menu, then try again.

## Settings

| Setting | What it does |
| --- | --- |
| Start from | Backs up messages from this day on. The default is all messages. |
| Time limit | Stops when the time is up and keeps what was read. The default is none. |
| My name in the backup | Your own messages appear under this name in the text file. The default is "Me". |
| Cover LINE while reading | When off, only the small progress bar is shown from the start. |
| Keep the screen on while reading | The backup stops when the screen turns off, so this is best left on. |

## Where the backup is

Files are saved in the app's own folder, `Android/data/aletsch.app/files/`. **Backups** in the app lists every one of them. You can view one as a chat, export it as TXT or JSON, or delete it to free space. Deleting cannot be undone.

The app has no network permission and does not send backups anywhere. The backup files are not encrypted, so keep them safe.

## Very long chats

LINE crashes when too many old messages are loaded, so the app stops after a certain amount: about 3,600 lines on the phone we tested. The app then shows the steps to continue:

1. Force stop LINE and open it again, then tap **I restarted LINE** in Aletsch.
2. In the same chat, tap search at the top right, then the calendar, pick the date the app shows, and go back.
3. In Aletsch, tap **Continue from there**.

The parts are joined automatically. If they cannot be joined, the new part is saved as a separate file with its dates in the name.

## Trying it out

**Try it out** in the app runs on a made-up chat, without opening LINE. No backup is kept.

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

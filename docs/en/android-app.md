# Android app (experimental)

[← Home](../../README.en.md) · [中文](../android-app.md)

Back up LINE chats on the phone itself, without a computer. Requires Android 8 or later.

There is no ready-made installer yet; you need to [build it yourself](#building).

## How to use it

1. Open Aletsch, tap **Open Accessibility settings**, and turn Aletsch on.
2. Return to the app and tap **Start**.
3. Switch to LINE and open the chat you want to back up.
4. Do not touch the screen until it finishes.

To stop early, leave LINE or tap **Stop**. Everything read so far is saved.

Android 13 and later may block step 1. Open the app info page for Aletsch, choose **Allow restricted settings** from the menu, and try again.

## Where the backup is

Files are saved in the app's own folder, `Android/data/aletsch.app/files/`. You can also save a copy elsewhere from within the app.

The app has no network permission, so backups never leave the phone.

## Very long chats

LINE crashes when too many old messages are loaded, so the app stops after a certain amount: about 3,600 lines on the phone we tested. To continue:

1. Close LINE completely and open it again.
2. In Aletsch, tap **I restarted LINE**.
3. In the same chat, tap search at the top right, then the calendar, and pick the date noted in the backup.
4. In Aletsch, tap **Read on from here**, then switch back to LINE.

The parts are joined automatically. If they cannot be joined, the new part is saved as a separate file with its dates in the name.

## Trying it out

**Rehearse** in the app runs on a made-up chat, without opening LINE.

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

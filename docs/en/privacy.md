# Privacy and security

[← Home](../../README.en.md) · [中文](../privacy.md)

## Your data

- Backups are saved only on your computer or phone, and aletsch does not upload them. If you keep them in a folder that syncs to the cloud, the sync software still will.
- aletsch does not collect usage data or check for updates. By default, aletsch does not use the network. The Android app has no network permission and opts out of Android's automatic cloud backup.
- It only looks at LINE's screen. It does not read LINE's database or files.
- Backups are not encrypted. Anyone who has the files can read them.

**aletsch sends chat content in one case only**: when you choose a recognition service yourself with `--ocr http://…`. Chat screens are then sent to that address, unencrypted if it starts with `http://`, so only use a service on your own computer or a network you trust.

## Screenshots

aletsch takes screenshots to check the text and then discards them. On a Mac, a temporary file is created and deleted right after it is read. Files are kept in these cases:

- You turn on **Also keep the screens** or use `--keep-screens`. The images go to the backup folder. If the backup fails partway, images already saved may stay there.
- You use a debugging feature, such as the variables `ALETSCH_SIGHT_KEEP` and `ALETSCH_IPAD_KEEP` or the diagnostic commands. These save screenshots or chat text, so do not share those files publicly.

## What it does in LINE

It scrolls the chat you opened and, where needed, presses LINE's button to the newest message. It does not type or send anything, and does not open messages, photos or links.

The only thing that changes a LINE setting is the [chat background](picture-mode.md#switching-to-a-plain-background) feature, and only if you use it.

## Account risk

Controlling LINE with a program may violate its terms of service. LINE could limit features, sign you out or suspend your account. We cannot guarantee that your account will not be affected.

## Removing permissions afterwards

| Platform | What to do |
|---|---|
| Mac | Turn off Accessibility and Screen & System Audio Recording in System Settings → Privacy & Security |
| Windows | Nothing; no extra permission is used |
| Android (with a computer) | Delete the helper on the phone first (see below). Then choose **Revoke USB debugging authorizations** in Developer options and turn off USB debugging |
| iPad | Delete the app named Look and turn Developer Mode off |
| Android app | Turning off the Aletsch accessibility service is enough. **Uninstalling also deletes the backups in the app**, so export what you need first |

When used with a computer, aletsch places a small helper on the phone to read faster. It runs only during a backup, but the file stays on the phone. To delete it, run this in the `platform-tools` folder while the phone is still connected and USB debugging is still on (use `./adb` on a Mac):

```
adb shell rm /data/local/tmp/aletsch-helper.dex
```

To run without the helper, set the environment variable `ALETSCH_NO_HELPER=1`.

## Checking your download

The Windows and Mac versions have no paid digital signature, so the system cannot confirm who made them. The [download page](https://github.com/frakw/aletsch/releases/latest) lists the SHA-256 of each file. Compute it yourself and compare:

```
shasum -a 256 aletsch-macos-arm64.tar.gz                  # Mac
Get-FileHash aletsch-windows-x64.zip -Algorithm SHA256    # Windows PowerShell
```

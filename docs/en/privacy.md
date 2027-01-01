# Privacy and security

[← Home](../../README.en.md) · [中文](../privacy.md)

## Your data

- Backups are saved only to the folder you choose.
- aletsch does not collect usage data or check for updates. By default, aletsch does not use the network.
- It only looks at LINE's screen. It does not read LINE's database or files.
- Backups are not encrypted. Anyone who has the files can read them.

**aletsch sends chat content in one case only**: when you choose a recognition service yourself with `--ocr http://…`. Chat screens are then sent to that address over an unencrypted connection, so only use a service on your own computer or a network you trust.

## Screenshots

aletsch takes screenshots to check the text and then discards them. On a Mac, a temporary file is created and deleted right after it is read. Images are kept only if:

- you use `--keep-screens`, or
- you set the debugging variable `ALETSCH_SIGHT_KEEP`.

## What it does in LINE

It only scrolls the chat you opened. It does not type, send or tap messages.

The only thing that changes a LINE setting is the [chat background](picture-mode.md#switching-to-a-plain-background) feature, and only if you use it.

## Account risk

Controlling LINE with a program may violate its terms of service. LINE could limit features, sign you out or suspend your account. aletsch only scrolls, but we cannot guarantee that your account will not be affected.

## Removing permissions afterwards

| Platform | What to do |
|---|---|
| Mac | Turn off Accessibility and Screen & System Audio Recording in System Settings → Privacy & Security |
| Windows | Nothing; no extra permission is used |
| Android (with a computer) | Turn off USB debugging and choose **Revoke USB debugging authorizations** in Developer options |
| iPad | Delete the app named Look and turn Developer Mode off |
| Android app | Turn off the Aletsch accessibility service, or uninstall the app |

When used with a computer, aletsch places a small helper on the phone to read faster. It runs only during a backup, but the file stays on the phone. To delete it:

```
adb shell rm /data/local/tmp/aletsch-helper.dex
```

To run without the helper, set the environment variable `ALETSCH_NO_HELPER=1`.

## Checking your download

The programs are not signed. The [download page](https://github.com/frakw/aletsch/releases/latest) lists the SHA-256 of each file. Compute it yourself and compare:

```
shasum -a 256 aletsch-macos-arm64.tar.gz                  # Mac
Get-FileHash aletsch-windows-x64.zip -Algorithm SHA256    # Windows PowerShell
```

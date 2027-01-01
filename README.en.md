# <img src="assets/logo.svg" width="34" height="34" align="top" alt=""> aletsch

Back up the text of your LINE chats to your own computer.

[Website](https://aletsch.frakw.work) · [Download](https://github.com/frakw/aletsch/releases/latest) · [中文](README.md)

<p align="center"><img src="assets/demo.svg" alt="Demo of aletsch backing up a chat" width="100%"></p>

For anyone who wants to keep their LINE conversations and look them up later. Open a chat in LINE and press Start. aletsch scrolls up and saves the messages it reads as text files. It never types or sends anything.

## Supported platforms

| Where you use LINE | What you need |
|---|---|
| Windows 10/11 | Just aletsch |
| Mac (Apple silicon) | aletsch and two system permissions |
| Android phone | A USB cable and a Windows or Mac computer; no root |
| iPad (experimental) | A cable, a Mac with Xcode and an Apple account; [more steps](docs/en/usage.md#ipad-with-a-mac) |

There is also an experimental [Android app](docs/en/android-app.md) that works without a computer, but it has no ready-made installer yet. LINE on iPhone and the web is not supported.

## Quick start

1. [Download](https://github.com/frakw/aletsch/releases/latest) the Windows or Mac version and unzip it.
2. Open the chat you want to back up in LINE.
3. Open aletsch and press **Start backup**.
4. Leave LINE alone until it finishes.

Your system may block the app the first time. The [user guide](docs/en/usage.md) shows how to get past that, and how to set up an Android phone.

## What gets backed up

- **Included**: message text, senders, dates and times, saved as a TXT and a JSON file.
- **Not included**: photos, videos, stickers and files. The backup only marks where they were, for example `[照片]` (photo).
- **Optional: keep the chat screens.** When the original photos have expired, you can at least keep the thumbnails LINE still shows. [How to turn it on](docs/en/usage.md#keeping-the-chat-screens)
- One chat at a time.
- The backup is for you to keep and read. **It cannot be restored into LINE.** To move to a new phone, use LINE's built-in backup.

See a [sample backup](examples/README.en.md).

## Before you use it

- Controlling LINE with a program may violate LINE's terms of service, and your account could be restricted. Please weigh the risk yourself.
- A backup is not always complete. LINE on a computer may have fewer messages than your phone, and very old messages may be out of reach. The backup says how far back it goes.
- Backups stay on your computer and are never uploaded. They are not encrypted, so anyone who gets the files can read them. See [Privacy and security](docs/en/privacy.md).

## Documentation

- [User guide](docs/en/usage.md): setup for each platform, common options, very long chats
- [Android app](docs/en/android-app.md)
- [Privacy and security](docs/en/privacy.md)
- [Accuracy and known limits](docs/en/accuracy.md)
- [Picture mode](docs/en/picture-mode.md) (experimental): back up from screenshots alone
- [Changelog](CHANGELOG.en.md)

## License

[MIT](LICENSE). This is a personal project, not affiliated with LINE.

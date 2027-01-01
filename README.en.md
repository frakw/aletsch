# <img src="assets/logo.svg" width="34" height="34" align="top" alt=""> aletsch

Save your LINE chats as text files on your computer or Android phone.

[Website](https://aletsch.frakw.work) · [Download](https://github.com/frakw/aletsch/releases/latest) · [中文](README.md)

<p align="center"><img src="assets/demo.svg" alt="Demo of aletsch backing up a chat" width="100%"></p>

For anyone who wants to keep their LINE conversations and look them up later. Open a chat in LINE and press **Start backup**. aletsch scrolls up and saves the messages it reads as text files. It never types or sends anything.

## Before you back up

- **Account risk**: aletsch operates LINE's chat screen for you. This may violate LINE's terms of service, and your account could be restricted. Please weigh the risk yourself.
- **LINE on a computer or iPad may lack messages**: aletsch can only back up what LINE shows on that device. LINE on a computer or iPad may be missing entire sections of a chat, even if you scroll all the way up. For important chats, back up from your phone.
- **It cannot be restored into LINE**: the backup is for you to keep and read. To move to a new phone, use LINE's built-in backup.

## Supported platforms

| Where you use LINE | What you need |
|---|---|
| Windows 10/11 | Just aletsch |
| Mac (Apple silicon) | aletsch and two system permissions |
| Android phone, with the app (experimental) | Android 8 or later, no computer; see [Android app](docs/en/android-app.md) |
| Android phone, with a computer | A USB cable and a Windows or Mac computer; no root |
| iPad (experimental) | A cable, a Mac with Xcode and an Apple account; [more steps](docs/en/usage.md#ipad-with-a-mac) |

LINE on iPhone and the web is not supported.

## Quick start (Windows and Mac)

1. [Download](https://github.com/frakw/aletsch/releases/latest) the Windows or Mac version and unzip it.
2. Open the chat you want to back up in LINE.
3. Open aletsch and press **Start backup**.
4. Avoid using LINE until the backup finishes.
5. Press **Backups** to view it, or open the TXT file in the `aletsch` folder in Documents.

Your system may block the app the first time. The [user guide](docs/en/usage.md) explains how to check the download and open it. For Android and iPad, see their own steps first: [Android app](docs/en/android-app.md), [Android with a computer](docs/en/usage.md#android-phone-with-a-computer), [iPad](docs/en/usage.md#ipad-with-a-mac).

## What gets backed up

- **Included**: message text, senders, dates and times, saved as a TXT and a JSON file.
- **Not included**: photos, videos, stickers and files. The backup only marks where they were, for example `[照片]` (photo).
- **Optional: screenshots of the chat.** If LINE still shows a thumbnail, you can save it even after the original photo has expired. This cannot recover the original photo. Not available in the Android app or for iPad. [How to turn it on](docs/en/usage.md#keeping-the-chat-screens)
- One chat at a time.

See a [sample backup](examples/README.en.md).

- The backup says how far back it goes and where messages may be missing.

## Privacy

Backups are saved on your computer or phone, and by default aletsch does not upload your chats. The files are not encrypted, so anyone who gets them can read them. If you keep them in a folder that syncs to the cloud, they will be uploaded with it. See [Privacy and security](docs/en/privacy.md).

## Documentation

- [User guide](docs/en/usage.md): setup for each platform, common options, very long chats
- [Android app](docs/en/android-app.md)
- [Privacy and security](docs/en/privacy.md)
- [Accuracy and known limits](docs/en/accuracy.md)
- [Picture mode](docs/en/picture-mode.md) (experimental): back up from screenshots alone
- [Changelog](CHANGELOG.en.md)

## License

[MIT](LICENSE). This is a personal project, not affiliated with LINE.

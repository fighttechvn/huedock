# The Microsoft Store

`packaging/` and the workflow make the package; a person does the steps in Partner Center.

## What to know first

- The program is under the GPL 3.0. Whoever gets a build must be able to get its complete source: the address in `brand.toml` (`source`) is shown
  under *Settings → About* and **has to be public on the day the app is published**. The Store description names Smooth and the licence too.
- The Store does not take near copies of what is already there (policy 10.1). Our name, icon, skins, pictures and texts are our own; the reviewer decides.
- Two brands of this repository are also near copies of each other for a strict reader. Each needs its own home panel (`home` in `brand.toml`), icon,
  first skin, pictures and texts, and none of these may be copied from the other.
- It needs Windows 11 (`MinVersion` 10.0.22000.0), x64.

## Steps

1. Reserve the name, and copy *Product identity* into `brands/<Brand>/brand.toml` (`store_identity`, `store_publisher`, `store_publisher_name`, `store_name`).
2. Push. Take `<exe>-<version>.0.msix` from the draft release of the workflow. Without an identity the package says `NotReserved` and cannot be uploaded.
3. Texts: `brands/<Brand>/store/listing.<language>.json`. Pictures: `<Brand>/store/` in `shots.zip`, chosen in `brands/<Brand>/store/pictures.txt`. Logo: `brands/<Brand>/store/logo-300.png`.
4. Privacy address: a page with the text below. Category: Personalization.
5. Paste the reasons for the capabilities and the notes for the testers, fill in the age rating, submit.

## Updates

Once the first submission is published: make the environment `store-<Brand>` in the settings of the repository, with the variable `STORE_APP_ID` and
the secrets `MSSTORE_TENANT_ID`, `MSSTORE_CLIENT_ID` and `MSSTORE_CLIENT_SECRET` of the account it is in, change `releaseNotes` in the listings, and push to `uat`. Nothing else submits.

## Why the capabilities

| | |
|---|---|
| `runFullTrust` | It is a Win32 desktop program written in Rust. It shows a bar in the place of the taskbar, lists windows, and offers window previews, which the app container does not allow. It never asks for administrator rights. |
| `userNotificationListener` | Shows notifications of other apps in the bar, after the person agreed in the dialog of Windows. They are not stored outside the computer or sent anywhere. |
| `globalMediaControl` | Shows the song that plays and offers pause, next and previous. |
| `location` | Only when the person picks "where I am" for the weather. |
| `radios` | Tiles that turn Wi-Fi and Bluetooth on and off. |
| `internetClient` | Weather, calendar addresses and the other feeds that the person turns on. |

`<Name>` and `<exe>` below are those of the brand.

## Notes for the testers

> <Name> takes the place of the taskbar while it runs. To get the taskbar back at any time: right-click the bar > Quit, or run `<exe> --quit` or
> `<exe> --restore` in a terminal. It also returns when the process is ended in Task Manager. No account and no payment is needed.
> The Win key is handled by a keyboard hook that looks for the program's own shortcuts only; nothing typed is stored or sent.
> Skins: Settings > Appearance > Skin.
> <Name> is a modified version of Smooth (GPL 3.0); source code and licence: Settings > About.

## Privacy text

> <Name> has no account, no advertising and no usage statistics. Settings, the clipboard list, notes and the search index stay on your computer; the
> clipboard list is encrypted for your Windows account. The program uses the network only for what you turn on: the town you type and its coordinates go to
> Open-Meteo for the weather; the GitHub name you enter to GitHub; the title and artist of the song you play to LRCLIB, if you turn lyrics on; and the
> calendar and limit addresses you add are fetched from where they are. To answer its shortcuts it sees the keys you press, and it reads notifications, if you
> allow it, to show them; neither is stored or sent. Uninstalling removes the program; its settings are in a folder named after it in `%LOCALAPPDATA%`.

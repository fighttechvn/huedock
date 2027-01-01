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

## Pro

- The products `huedock` and `dayshelf` are in `config/desktop_products.json` of fighttech-api, with the plans and the live Polar products DeskMoor has. They have to be
  deployed before the first build is handed out: without them the Pro page says that card payment is not available.
- To try a purchase, start the program with `SHELL_PRO_API=https://fighttech.vn/dev/api/v1/`, which talks to the sandbox of Polar. Never test on the live organisation.
- The source in orders and statistics is `tracking` in `brand.toml`.
- In Partner Center answer that the product has purchases that do not go through the Store, in *Product declarations*, and name them in the age rating.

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
| `internetClient` | Weather, calendar addresses and the other feeds that the person turns on; prices, orders and the check of the licence of Pro; the daily count, which has a switch. |

`<Name>` and `<exe>` below are those of the brand.

## Notes for the testers

> <Name> takes the place of the taskbar while it runs. To get the taskbar back at any time: right-click the bar > Quit, or run `<exe> --quit` or
> `<exe> --restore` in a terminal. It also returns when the process is ended in Task Manager. No account is needed.
> Everything but the additional skins is free. Pro (Settings > Pro) opens those skins; it is digital content sold outside the Store through Polar, whose page opens in
> the browser. A licence key for testing: <make one before submitting, and never put it in this file>.
> The Win key is handled by a keyboard hook that looks for the program's own shortcuts only; nothing typed is stored or sent.
> Skins: Settings > Appearance > Skin.
> <Name> is a modified version of Smooth (GPL 3.0); source code and licence: Settings > About.

## Privacy text

> <Name> has no account and no advertising. Settings, the clipboard list, notes and the search index stay on your computer; the clipboard list is encrypted
> for your Windows account.
>
> Once a day, after you have finished the welcome pages, <Name> sends one message to fighttech.vn so that we know how many computers use it: a random number made for this
> installation, the version of the app and of Windows, maker, model, processor, memory and graphics of the PC, language, region and time zone, and whether it
> has Pro. The country is worked out from the address the message comes from. It never contains your name, files, or what you do. *Settings > Privacy > Count this PC* switches it off, and what was sent is deleted.
>
> If you buy Pro, the page of Polar (polar.sh), our merchant of record, opens in your browser. Polar takes the payment and your e-mail address; we get the
> order, the address for the licence key and the country, never the card. The app sends the licence key and a random number for this PC to fighttech.vn when it starts, to
> check it. Ask for a refund within 7 days.
>
> Apart from that the program uses the network only for what you turn on: the town you type and its coordinates go to Open-Meteo for the weather; the GitHub
> name you enter to GitHub; the title and artist of the song you play to LRCLIB, if you turn lyrics on; and the calendar and limit addresses you add are
> fetched from where they are. To answer its shortcuts it sees the keys you press, and it reads notifications, if you allow it, to show them; neither is
> stored or sent. Uninstalling removes the program; its settings are in a folder named after it in `%LOCALAPPDATA%`.

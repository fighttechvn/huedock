# Huedock

A dock, Start menu, Alt+Tab and quick settings for Windows 11, in 22 colour skins. One native program written in Rust: no browser engine,
no background service, no account.

Made from [Smooth](https://github.com/fursonek/smooth) 0.7.1 and under the same licence, the GPL 3.0. See [NOTICE.md](NOTICE.md).

## What it does

- **The bar**: an island per thing (apps, date and weather, memory, processor, disks, network …), at any edge, on every screen.
- **The pill** in its middle shows what matters now: music, a timer, the next event, a message, the volume. A click opens the home panel.
- **Start and search**: apps, games, files, settings, sums, the web. **Alt+Tab** with live windows and a filter.
- **Clipboard list** with pictures, **quick settings**, notifications, calendar, to-dos.
- **Skins**: Harbor, Sunny Ride, Ember, Amber, Peach Clay, Blush, Lilac, Royal, Frost, Volt, Mint, Civic, Forest, Market, Orchard, Garden, Herb,
  Fresh Plate, Sage, Soft Clay, Cab and Graphite, each light and dark. Without a skin the colours follow the wallpaper.
- 40 languages, also from right to left; names and values for screen readers; the contrast themes of Windows.

All keys: [docs/KEYS.md](docs/KEYS.md). AI plan limits from any file or address: [docs/LIMITS.md](docs/LIMITS.md).

## Your taskbar always comes back

The state of the taskbar is written down before it is hidden, and a second tiny process gives it back when the program ends in any way. No system
file is touched, nothing is injected into other programs, no administrator rights are needed. If all else fails: `huedock --restore`.

```
huedock --try        beside the Windows taskbar, no keys taken
huedock              the real thing
huedock --quit       ends it
```

## Building

[Rust](https://rustup.rs) and the Visual Studio C++ build tools.

```
cargo build --release --locked -p smooth-shell      target\release\dock.exe, in the usual brand
$env:BRAND = 'Dayshelf'                             another folder of brands/
./packaging/build-msix.ps1 -Version 1.0.1.0         publish/<Brand>/msix, for the Store
```

Brands and skins: [brands/README.md](brands/README.md). The Store: [docs/STORE.md](docs/STORE.md). How it works: [docs/DESIGN.md](docs/DESIGN.md).

## Privacy

No account and no advertising. These talk to fighttech.vn by themselves:

| | |
|---|---|
| Daily count | once a day after the welcome pages: a random number for the installation, versions of the program and of Windows, maker, model, processor, memory and graphics, language, region, time zone, and whether it has Pro. *Settings > Privacy > Count this PC* switches it off and deletes what was sent |
| Pro | prices when you open that page; with a licence key, a check of the key with a random number for the PC when the program starts |

Everything else waits until you switch it on:

| | |
|---|---|
| Weather and air | the town you type, then its coordinates (or yours, to about a kilometre, if you choose that), to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the `.ics` addresses you add |
| Lyrics | title and artist of the songs you play, to [LRCLIB](https://lrclib.net) |
| AI plan limits | the `https://` addresses you add |

Searching the web opens your browser with the search engine you chose. A program in the place of the taskbar sees more than most (keys for its
shortcuts, notifications, the clipboard for its list); none of that leaves the computer. The clipboard list is encrypted for your Windows account.

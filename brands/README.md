# Brands and skins

## A brand

A brand is a folder here. Nothing in the code names one: `brand.rs` reads the folder that the variable `BRAND` names while building
(`Huedock` without it), and the packaging scripts take it as `-Brand`.

| | |
|---|---|
| `brand.toml` | name, program file, prefix of windows and settings, company, where updates and the source are, first skin, layout of the home panel; the identity in the Store |
| `icon.txt` | the picture (`dock` or `shelf`) and six flat colours: ground, glass, three tiles, mark |
| `Assets/`, `Package/`, `store/logo-300.png` | made from `icon.txt` with `python3 brands/icons.py <Brand>` (needs Pillow) |
| `store/` | texts for the Store, and in `pictures.txt` what its pictures show |

To add one, copy `Dayshelf/`, change both text files, draw the icons, and push: the workflow builds and packages every folder that has a `brand.toml`.
Each brand keeps its settings in a folder of its own and can run only once; two brands can be installed side by side, but only one should hold the bar.

`packaging/check-packages.ps1` fails the build when a package still names another brand.

## A skin

One line in `crates/shapes/src/skin.rs`: an id that never changes, a name, and four colours (accent on light, accent on dark, light surface, dark
surface). The rest of the palette is worked out from these, and the test `every_skin_is_readable` checks the contrast of all of them.

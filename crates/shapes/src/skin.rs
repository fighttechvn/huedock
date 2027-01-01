//! Sets of colours to choose from. Each has an accent for light and for dark, and the two surfaces it lies on.
//! They come from the colour tokens of our own collection of interface kits.
use crate::color::{rgb, Color};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    /// In the settings file. Never changes.
    pub id: &'static str,
    /// A proper name, the same in every language.
    pub name: &'static str,
    accent: u32,
    bright: u32,
    light: u32,
    dark: u32,
}
impl Skin {
    pub fn accent(&self, dark: bool) -> Color {
        rgb(if dark { self.bright } else { self.accent })
    }
    pub fn surface(&self, dark: bool) -> Color {
        rgb(if dark { self.dark } else { self.light })
    }
    /// One somebody has mixed: the hue of the accent and that of the glass, in degrees.
    pub fn own(accent: f32, glass: f32) -> Skin {
        let of = |h: f32, s: f32, l: f32| {
            let c = Color::from_hsl(h, s, l);
            [c.r, c.g, c.b].iter().fold(0, |n, part| n << 8 | (part * 255.0).round() as u32)
        };
        Skin { id: OWN, name: "", accent: of(accent, 0.66, 0.38), bright: of(accent, 0.74, 0.66), light: of(glass, 0.46, 0.92), dark: of(glass, 0.46, 0.09) }
    }
}

/// What the settings call the one that somebody mixes.
pub const OWN: &str = "own";

/// None for an id nobody knows, and for the empty one, which stands for the colours of the wallpaper.
pub fn find(id: &str) -> Option<&'static Skin> {
    ALL.iter().find(|s| s.id == id)
}

const fn skin(id: &'static str, name: &'static str, [accent, bright, light, dark]: [u32; 4]) -> Skin {
    Skin { id, name, accent, bright, light, dark }
}

pub const ALL: [Skin; 22] = [
    skin("harbor", "Harbor", [0xe45c00, 0xfe7404, 0xe6ecfa, 0x06152c]),
    skin("sunny", "Sunny Ride", [0xb8860b, 0xfed20a, 0xfff5c7, 0x14131c]),
    skin("ember", "Ember", [0xff6505, 0xff7a2a, 0xffeee0, 0x1f0e07]),
    skin("amber", "Amber", [0xc94f08, 0xf2a03c, 0xfde8c8, 0x1e1207]),
    skin("peach", "Peach Clay", [0xd95a41, 0xf59164, 0xf8e2ca, 0x2a1710]),
    skin("blush", "Blush", [0x7f453f, 0xe3b5af, 0xf0dedb, 0x261a1a]),
    skin("lilac", "Lilac", [0x594599, 0xb192e0, 0xe6dbf4, 0x20122c]),
    skin("royal", "Royal", [0x1356e2, 0xf9ae2e, 0xe2e4f6, 0x0a1a52]),
    skin("frost", "Frost", [0x1a52db, 0x5c97fc, 0xd9e5f9, 0x07152f]),
    skin("volt", "Volt", [0x1f66d9, 0x2fb2f1, 0xe8eef4, 0x141e26]),
    skin("mint", "Mint", [0x0b6f6b, 0x13bbb8, 0xcfecea, 0x082322]),
    skin("civic", "Civic", [0x08875f, 0x2cda79, 0xdbf3ec, 0x0a1a3e]),
    skin("courier", "Forest", [0x02753b, 0x3fc07e, 0xd6f1e3, 0x012a14]),
    skin("market", "Market", [0x208732, 0xfbc121, 0xdcefdf, 0x04261a]),
    skin("orchard", "Orchard", [0x1b4b3d, 0x82cb16, 0xe6efeb, 0x0c271f]),
    skin("garden", "Garden", [0x1e6b25, 0xc4da3e, 0xe3ead4, 0x10260f]),
    skin("herb", "Herb", [0x3c7001, 0xb7d675, 0xf0eddc, 0x141c0c]),
    skin("plate", "Fresh Plate", [0x4f8c0c, 0xfc7977, 0xedefd6, 0x1a1f12]),
    skin("sage", "Sage", [0x335a47, 0x90b298, 0xe4ebe5, 0x17211b]),
    skin("clay", "Soft Clay", [0x23573d, 0xb1dcc6, 0xe6e1d9, 0x25211b]),
    skin("cab", "Cab", [0x8a6500, 0xfbba00, 0xefefec, 0x0c0b09]),
    skin("graphite", "Graphite", [0x55595f, 0xa9afb5, 0xe9e9eb, 0x17181a]),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_is_there_once() {
        for (i, a) in ALL.iter().enumerate() {
            assert_eq!(find(a.id), Some(a));
            for b in &ALL[i + 1..] {
                assert_ne!(a.name, b.name);
                assert_ne!((a.bright, a.dark), (b.bright, b.dark), "{} and {} look the same", a.id, b.id);
            }
        }
        assert_eq!(find(""), None);
    }
}

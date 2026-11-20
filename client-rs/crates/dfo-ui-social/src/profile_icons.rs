//! The profile icons a player wears in their portrait well (`src/ui/profileIcons.js`): each icon's words, its round
//! field (two colours, inner to outer) and the bezel it sits in, rasterised here into an image the caller uploads
//! once and draws where the JS mounts `profileIconNode` (the profile mark, the account card, another's Inspect card).
//!
//! Departure: the JS draws each icon's picture from SVG paths with gradient paints and animations; this port draws the
//! field and the bezel only (a lit rim in the bezel's metal over its dark outline), with no picture inside. The guild
//! crest is a field in the guild's own colours, without the shield. An SVG rasteriser over `ICON_ART` would close this.

use dfo_ui::image::UiImage;

/// The bezel an icon sits in: its dark outline and its rim's gradient stops (offset, colour), lit from the top left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bezel {
    Iron,
    Brass,
    Gold,
    Obsidian,
    Silver,
}

impl Bezel {
    fn outline(self) -> u32 {
        match self {
            Bezel::Iron => 0x050508,
            Bezel::Brass => 0x140a02,
            Bezel::Gold => 0x1a0f02,
            Bezel::Obsidian => 0x000000,
            Bezel::Silver => 0x0a0c14,
        }
    }

    fn rim(self) -> &'static [(f64, u32)] {
        match self {
            Bezel::Iron => &[(0.0, 0xc8ccd8), (0.3, 0x7a7e8c), (0.6, 0x3a3c46), (1.0, 0x141418)],
            Bezel::Brass => &[(0.0, 0xfff0c0), (0.2, 0xf3d78a), (0.48, 0xc9963a), (0.8, 0x7a5420), (1.0, 0x3a2408)],
            Bezel::Gold => &[(0.0, 0xfff6d0), (0.22, 0xf2cf6a), (0.5, 0xa8771e), (0.74, 0xf0c860), (1.0, 0x5a3a0c)],
            Bezel::Obsidian => &[(0.0, 0x6a5664), (0.25, 0x2a1c24), (0.55, 0x0c0709), (0.8, 0x3a2228), (1.0, 0x050304)],
            Bezel::Silver => &[(0.0, 0xffffff), (0.3, 0xcfd6e2), (0.55, 0x6e7888), (0.8, 0xe2e8f2), (1.0, 0x4a5262)],
        }
    }

    /// The outline's and the rim's stroke widths in the 64-unit square.
    fn widths(self) -> (f64, f64) {
        match self {
            Bezel::Iron | Bezel::Brass => (3.6, 2.4),
            _ => (3.8, 2.6),
        }
    }
}

/// One icon of the vocabulary (`ICON_TEXT`, `ICON_ART`'s field and bezel).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconDef {
    pub key: &'static str,
    pub text: &'static str,
    /// Inner and outer field colours, `0xRRGGBB`.
    pub field: [u32; 2],
    pub bezel: Bezel,
}

/// The drawn icons, in the vocabulary's order (`src/net/identityToken.js` ICONS without the guild crest).
pub const ICONS: &[IconDef] = &[
    IconDef { key: "tallowskull", text: "Tallow Skull", field: [0x3e2656, 0x100818], bezel: Bezel::Iron },
    IconDef { key: "twinmoons", text: "Twin Moons", field: [0x1e2c58, 0x05081a], bezel: Bezel::Iron },
    IconDef { key: "wyrdcauldron", text: "Wyrd Cauldron", field: [0x24422c, 0x08120a], bezel: Bezel::Iron },
    IconDef { key: "soulcake", text: "Soul Cake", field: [0x5c3618, 0x1c0e05], bezel: Bezel::Iron },
    IconDef { key: "aetherium", text: "Aetherium Shard", field: [0x0f3a5e, 0x020912], bezel: Bezel::Brass },
    IconDef { key: "lexicon", text: "Dwemer Lexicon", field: [0x16243a, 0x03060c], bezel: Bezel::Brass },
    IconDef { key: "gearheart", text: "Gearheart", field: [0x173040, 0x04080c], bezel: Bezel::Brass },
    IconDef { key: "gatefire", text: "Gate of Flame", field: [0x3a0a06, 0x060102], bezel: Bezel::Obsidian },
    IconDef { key: "aurbis", text: "The Aurbis", field: [0x1c1a48, 0x020109], bezel: Bezel::Gold },
    IconDef { key: "elderscroll", text: "Elder Scroll", field: [0x241a50, 0x05030e], bezel: Bezel::Gold },
    IconDef { key: "azurastar", text: "Azura's Star", field: [0x2a1a5a, 0x06040e], bezel: Bezel::Silver },
    IconDef { key: "redmountain", text: "Red Mountain", field: [0x3a0e08, 0x050101], bezel: Bezel::Obsidian },
    IconDef { key: "hourglass", text: "Turning Hourglass", field: [0x12304a, 0x02070c], bezel: Bezel::Gold },
    IconDef { key: "sanguinerose", text: "Sanguine Rose", field: [0x40061a, 0x070106], bezel: Bezel::Obsidian },
    IconDef { key: "whitegold", text: "White-Gold Tower", field: [0x24305a, 0x04060e], bezel: Bezel::Silver },
];

/// The guild crest's key and words.
pub const GUILD_CREST: &str = "guildcrest";
pub const GUILD_CREST_TEXT: &str = "Guild Crest";

/// An icon's words, the crest's included.
pub fn icon_text(key: &str) -> Option<&'static str> {
    if key == GUILD_CREST {
        return Some(GUILD_CREST_TEXT);
    }
    ICONS.iter().find(|i| i.key == key).map(|i| i.text)
}

fn rgb(c: u32) -> [f64; 3] {
    [((c >> 16) & 255) as f64, ((c >> 8) & 255) as f64, (c & 255) as f64]
}

fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn ramp(stops: &[(f64, u32)], t: f64) -> [f64; 3] {
    let t = t.clamp(0.0, 1.0);
    for w in stops.windows(2) {
        if t <= w[1].0 {
            return mix(rgb(w[0].1), rgb(w[1].1), (t - w[0].0) / (w[1].0 - w[0].0).max(1e-9));
        }
    }
    rgb(stops[stops.len() - 1].1)
}

/// The icon `def` as a `size` x `size` image: the field disc (radius 30 of 64) shaded inner to outer, the bezel's
/// outline and its lit rim round it, clear outside.
pub fn icon_image(def: &IconDef, size: u32) -> UiImage {
    disc(size, def.field, def.bezel)
}

/// The guild crest: a field in the guild's `field` colour shading to its `border`, in a gold bezel.
pub fn crest_image(field: u32, border: u32, size: u32) -> UiImage {
    disc(size, [field, border], Bezel::Gold)
}

fn disc(size: u32, field: [u32; 2], bezel: Bezel) -> UiImage {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let k = 64.0 / size as f64;
    let (outline, rim) = bezel.widths();
    for py in 0..size {
        for px in 0..size {
            let (x, y) = ((px as f64 + 0.5) * k, (py as f64 + 0.5) * k);
            let d = ((x - 32.0).powi(2) + (y - 32.0).powi(2)).sqrt();
            let ring = (d - 30.0).abs();
            let c = if ring <= rim / 2.0 {
                ramp(bezel.rim(), (x + y) / 128.0)
            } else if ring <= outline / 2.0 {
                rgb(bezel.outline())
            } else if d < 30.0 {
                mix(rgb(field[0]), rgb(field[1]), d / 30.0)
            } else {
                continue;
            };
            let i = ((py * size + px) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8, 255]);
        }
    }
    UiImage { width: size, height: size, rgba }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_disc() {
        assert_eq!(icon_text("soulcake"), Some("Soul Cake"));
        assert_eq!(icon_text("guildcrest"), Some("Guild Crest"));
        assert_eq!(icon_text("nothing"), None);
        let img = icon_image(&ICONS[0], 64);
        let at = |x: u32, y: u32| &img.rgba[((y * 64 + x) * 4) as usize..((y * 64 + x) * 4 + 4) as usize];
        assert_eq!(at(0, 0)[3], 0, "outside the bezel is clear");
        let heart = at(32, 32);
        assert!(heart[0].abs_diff(0x3e) <= 2 && heart[2].abs_diff(0x56) <= 2, "the field's heart is its inner colour");
        assert_eq!(at(32, 2)[3], 255, "the rim stands at radius 30");
    }
}

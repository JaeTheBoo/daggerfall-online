//! The guild furniture's pictures (src/world/guildFurnitureArt.js): the port's own, made in code under a
//! pseudo-archive with the yards' tools (dfo-scene `merchant::art`, merchantYardArt.js's kit). Eight materials every
//! hall shares, and two pictures of the hall's own arms - its banner and its shield - painted again whenever the hall
//! stood is another guild's or its arms change ([`GuildArtWorn::wear`], asked each frame a guild piece stands).

use crate::heraldry::crest::{canvas, draw_arms, draw_banner_arms};
use crate::heraldry::heraldry_key;
use dfo_js::jsmath::hypot;
use dfo_scene::makers::paint::{rng, Picture};
use dfo_scene::merchant::art::{image, mix, noise_field, put, Rgb};
use dfo_scene::naval::flag::Arms;
use dfo_ui::image::UiImage;

/// The pseudo-archive the guild furniture's pictures stand under.
pub const GUILD_ART_ARCHIVE: u32 = 38341;
/// Its records: the shared materials, then the hall's arms.
pub mod rec {
    pub const OAK: u32 = 0;
    pub const DARKWOOD: u32 = 1;
    pub const GILT: u32 = 2;
    pub const IRON: u32 = 3;
    pub const VELVET: u32 = 4;
    pub const MAP: u32 = 5;
    pub const COALS: u32 = 6;
    pub const LEATHER: u32 = 7;
    pub const BANNER: u32 = 8;
    pub const SHIELD: u32 = 9;
}
/// A material's side, and the arms' pictures' sizes (texels).
pub const GUILD_ART_SIZE: u32 = 64;
pub const GUILD_BANNER_W: u32 = 64;
pub const GUILD_SHIELD_PX: u32 = 128;

/// A material filled texel by texel, top row first, as the JS loops.
fn fill(s: u32, mut f: impl FnMut(f64, f64) -> Rgb) -> Picture {
    let mut img = image(s, s);
    for y in 0..s as i64 {
        for x in 0..s as i64 {
            let c = f(x as f64, y as f64);
            put(&mut img, x, y, c);
        }
    }
    img
}
fn noise(seed: u32, n: i64, s: u32) -> impl Fn(f64, f64) -> f64 {
    noise_field(seed, n, s as f64, s as f64, n)
}

/// Planks: grain along u, a seam every quarter, its tone between `dark` and `light`.
fn planks(seed: u32, dark: Rgb, light: Rgb) -> Picture {
    let s = GUILD_ART_SIZE as f64;
    let n = noise_field(seed, 4, s, s, 16);
    let mut r = rng(seed + 1);
    fill(GUILD_ART_SIZE, |x, y| {
        let mut c = mix(dark, light, 0.25 + 0.6 * n(x, y));
        if y as i64 % 16 == 0 {
            c = mix(c, [20.0, 12.0, 6.0], 0.6);
        }
        if r() < 0.004 {
            c = mix(c, [30.0, 18.0, 8.0], 0.8); // a knot's fleck
        }
        c
    })
}
/// A two-tone noise material: `lo` to `hi` by `a + b * noise`.
fn toned(seed: u32, n: i64, lo: Rgb, hi: Rgb, a: f64, b: f64) -> Picture {
    let n = noise(seed, n, GUILD_ART_SIZE);
    fill(GUILD_ART_SIZE, |x, y| mix(lo, hi, a + b * n(x, y)))
}
/// The war table's map: parchment, a continent's shape out of its noise, its provinces' lines, a compass rose.
fn war_map(seed: u32) -> Picture {
    let s = 128u32;
    let sf = s as f64;
    let land = noise(seed, 5, s);
    let grain = noise(seed + 9, 16, s);
    let mut r = rng(seed + 2);
    let mut img = fill(s, |x, y| {
        let (dx, dy) = ((x - sf / 2.0) / (sf / 2.0), (y - sf / 2.0) / (sf / 2.0));
        let fall = 1.0 - hypot(&[dx * 0.9, dy * 1.1]);
        let h = land(x, y) * 0.6 + fall * 0.7;
        let mut c = mix([214.0, 190.0, 140.0], [236.0, 214.0, 168.0], grain(x, y));
        if h > 0.62 {
            c = mix([168.0, 150.0, 104.0], [190.0, 168.0, 116.0], grain(x, y)); // land, inked darker
        }
        if (h - 0.62).abs() < 0.012 {
            c = [92.0, 60.0, 32.0]; // the coast
        }
        // the provinces' lines; `r` is drawn only where the JS's && reaches it
        if h > 0.66 && (x as i64 % 32 == 0 || y as i64 % 40 == 0) && r() < 0.7 {
            c = mix(c, [120.0, 40.0, 30.0], 0.5);
        }
        if x < 3.0 || y < 3.0 || x > sf - 4.0 || y > sf - 4.0 {
            c = [96.0, 64.0, 34.0];
        }
        c
    });
    for k in 0..10 {
        put(&mut img, 112 + k - 5, 112, [60.0, 36.0, 20.0]);
        put(&mut img, 112, 112 + k - 5, [60.0, 36.0, 20.0]);
    } // the compass
    img
}
fn coals(seed: u32) -> Picture {
    let n = noise(seed, 7, GUILD_ART_SIZE);
    fill(GUILD_ART_SIZE, |x, y| {
        let v = n(x, y);
        if v > 0.55 {
            mix([255.0, 140.0, 30.0], [255.0, 230.0, 140.0], (v - 0.55) * 2.2)
        } else {
            mix([30.0, 12.0, 8.0], [140.0, 40.0, 10.0], v * 1.8)
        }
    })
}

/// guildMaterialArt: every shared material, by record - uploaded once a renderer.
pub fn guild_material_art() -> Vec<(u32, Picture)> {
    vec![
        (rec::OAK, planks(0x0a4, [96.0, 62.0, 34.0], [168.0, 118.0, 70.0])),
        (rec::DARKWOOD, planks(0xd4c, [34.0, 20.0, 12.0], [86.0, 54.0, 30.0])),
        (rec::GILT, toned(0x6117, 6, [150.0, 104.0, 26.0], [255.0, 222.0, 120.0], 0.3, 0.7)),
        (rec::IRON, toned(0x1a07, 5, [34.0, 33.0, 34.0], [88.0, 86.0, 84.0], 0.25, 0.55)),
        (rec::VELVET, toned(0x7e17, 8, [70.0, 10.0, 18.0], [150.0, 28.0, 40.0], 0.3, 0.6)),
        (rec::MAP, war_map(0x7a31)),
        (rec::COALS, coals(0xc0a1)),
        (rec::LEATHER, toned(0x1ea7, 10, [60.0, 30.0, 16.0], [118.0, 66.0, 34.0], 0.3, 0.6)),
    ]
}

/// A canvas `w` by `h` filled with `hex` (the JS's fillRect under the arms).
fn ground(w: u32, h: u32, rgb: [u8; 3]) -> UiImage {
    let mut cv = canvas(w, h);
    for px in cv.rgba.chunks_exact_mut(4) {
        px.copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    }
    cv
}
/// Source-over of `top` on `cv` at the origin (the banner is drawn onto the ground the JS fills first).
fn over(cv: &mut UiImage, top: &UiImage) {
    for y in 0..top.height.min(cv.height) {
        for x in 0..top.width.min(cv.width) {
            let s = ((y * top.width + x) * 4) as usize;
            let d = ((y * cv.width + x) * 4) as usize;
            let a = top.rgba[s + 3] as f64 / 255.0;
            for c in 0..3 {
                let v = top.rgba[s + c] as f64 * a + cv.rgba[d + c] as f64 * (1.0 - a);
                cv.rgba[d + c] = v.round() as u8;
            }
        }
    }
}
fn picture(i: UiImage) -> Picture {
    Picture { width: i.width, height: i.height, rgba: i.rgba }
}

/// guildArmsArt: the hall's arms as its two pictures - its banner (`GUILD_BANNER_W` by three of it) and its shield
/// (drawBannerArms and drawArms, its logo where it has one approved).
pub fn guild_arms_art(heraldry: Option<&Arms>, logo: Option<&UiImage>) -> [(u32, Picture); 2] {
    let mut banner = ground(GUILD_BANNER_W, GUILD_BANNER_W * 3, [0x5a, 0x3e, 0x22]);
    if let Some(b) = draw_banner_arms(heraldry, GUILD_BANNER_W, logo) {
        over(&mut banner, &b);
    }
    let mut shield = ground(GUILD_SHIELD_PX, GUILD_SHIELD_PX, [0x2a, 0x1a, 0x0c]);
    draw_arms(&mut shield, heraldry, 6.0, 2.0, (GUILD_SHIELD_PX - 12) as f64, logo);
    [(rec::BANNER, picture(banner)), (rec::SHIELD, picture(shield))]
}

/// One upload the renderer is asked for: `release` first where the record already holds a picture (the renderer
/// keeps the first picture a key is given). Every one is opaque.
pub struct GuildUpload {
    pub archive: u32,
    pub record: u32,
    pub picture: Picture,
    pub release: bool,
}

/// What one renderer wears (wearGuildArt's per-renderer record).
#[derive(Debug, Default)]
pub struct GuildArtWorn {
    materials: bool,
    arms: Option<String>,
    asked: Option<(Option<Arms>, String, u32)>,
}

impl GuildArtWorn {
    /// wearGuildArt: the materials once, and the hall's arms (`heraldry`, `logo_id` with its picture `logo` where it
    /// has landed) whenever they are other than the ones worn. `logo_version` is the logo cache's
    /// ([`crate::guild::LogoCache::version`]). Answers the uploads; none when nothing changed.
    pub fn wear(
        &mut self,
        heraldry: Option<&Arms>,
        logo_id: Option<&str>,
        logo: Option<&UiImage>,
        logo_version: u32,
    ) -> Vec<GuildUpload> {
        let mut out = Vec::new();
        if !self.materials {
            out.extend(guild_material_art().into_iter().map(|(record, picture)| GuildUpload {
                archive: GUILD_ART_ARCHIVE,
                record,
                picture,
                release: false,
            }));
            self.materials = true;
        }
        let asked = (heraldry.cloned(), logo_id.unwrap_or("").to_string(), logo_version);
        if self.asked.as_ref() == Some(&asked) {
            return out;
        }
        self.asked = Some(asked);
        // armsKey (heraldryKey#logo) and whether the logo's picture is in hand
        let key = format!(
            "{}#{}|{}",
            heraldry.map(heraldry_key).unwrap_or_default(),
            logo_id.unwrap_or(""),
            u8::from(logo_id.is_some_and(|l| !l.is_empty()) && logo.is_some())
        );
        if self.arms.as_ref() != Some(&key) {
            out.extend(guild_arms_art(heraldry, logo).into_iter().map(|(record, picture)| GuildUpload {
                archive: GUILD_ART_ARCHIVE,
                record,
                picture,
                release: true,
            }));
            self.arms = Some(key);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arms() -> Arms {
        Arms { field: "azure".into(), border: "gold".into(), device: "lion".into(), ..Arms::default() }
    }

    #[test]
    fn arms_paint_their_ground_and_field() {
        let [(b, banner), (s, shield)] = guild_arms_art(Some(&arms()), None);
        assert_eq!((b, banner.width, banner.height), (rec::BANNER, 64, 192));
        assert_eq!((s, shield.width, shield.height), (rec::SHIELD, 128, 128));
        // the shield's corner is the ground, its middle is not
        assert_eq!(&shield.rgba[0..4], [0x2a, 0x1a, 0x0c, 255]);
        let mid = ((64 * 128 + 64) * 4) as usize;
        assert_ne!(&shield.rgba[mid..mid + 3], [0x2a, 0x1a, 0x0c]);
        assert!(banner.rgba.chunks_exact(4).all(|p| p[3] == 255));
    }

    #[test]
    fn wear_paints_once_and_again_on_new_arms() {
        let mut w = GuildArtWorn::default();
        let first = w.wear(Some(&arms()), None, None, 0);
        assert_eq!(first.len(), 10);
        assert!(w.wear(Some(&arms()), None, None, 0).is_empty());
        let other = Arms { device: "dragon".into(), ..arms() };
        let again = w.wear(Some(&other), None, None, 0);
        assert_eq!(again.iter().map(|u| (u.record, u.release)).collect::<Vec<_>>(), [(8, true), (9, true)]);
        // a logo version change re-asks but the same key paints nothing
        assert!(w.wear(Some(&other), None, None, 1).is_empty());
    }
}

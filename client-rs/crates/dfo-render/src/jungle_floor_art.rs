//! The jungle floor's plants (`src/render/jungleFloorArt.js`): archive 500's ferns, sedge, bush, palmlets and blooms
//! and the owner's tall tuft, laid in the meadow's atlas cells and worn by the meadow's program on its crossed cards
//! (a second grass pass, `crate::lab_grass::LabGrassPass::with_art`). The pictures are read at run time from the
//! player's own ARENA2 (or a pack); nothing decoded lives here.

use crate::grass_art::{
    build_meadow_atlas, js_round, meadow_green, meadow_sprite_box, smoothstep, GrassArt, MeadowVariant, SheetLevel,
    SpriteBox, MEADOW_BLADES_PER_TUFT, MEADOW_CELL, MEADOW_LUSH, MEADOW_PATCH_SCALE, MEADOW_SLOTS,
};
use crate::lab_grass::{height_floor, height_span, LAB_GRASS};
use crate::meadow_art::MEADOW_SPRITES;

/// The rainforest's archive: its low cover.
pub const JUNGLE_FLOOR_ARCHIVE: u32 = 500;

/// A plant as the owner judged it: `record` archive 500's (None the owner's tall tuft); `height` its card's mean drawn
/// height (m); `stiff` and `sway` its shares of its own lean and of the wind's; `grass` whether it is the floor's
/// grass; `judged` its share of the width byte at the poor patch's end and the lush's in the judged floor.
struct Judged {
    record: Option<u32>,
    height: f64,
    stiff: f64,
    sway: f64,
    grass: bool,
    judged: [f64; 2],
}

const JUDGED_PLANTS: [Judged; 8] = [
    Judged { record: None, height: 0.5, stiff: 1.0, sway: 1.0, grass: true, judged: [0.42, 0.3] },
    Judged { record: Some(7), height: 0.5, stiff: 1.0, sway: 1.0, grass: true, judged: [0.16, 0.1] },
    Judged { record: Some(9), height: 1.2, stiff: 0.6, sway: 0.8, grass: false, judged: [0.12, 0.2] },
    Judged { record: Some(10), height: 0.95, stiff: 0.6, sway: 0.8, grass: false, judged: [0.1, 0.16] },
    Judged { record: Some(1), height: 0.9, stiff: 0.3, sway: 0.6, grass: false, judged: [0.05, 0.08] },
    Judged { record: Some(27), height: 1.0, stiff: 0.5, sway: 0.7, grass: false, judged: [0.06, 0.07] },
    Judged { record: Some(21), height: 0.9, stiff: 0.5, sway: 0.7, grass: false, judged: [0.04, 0.05] },
    Judged { record: Some(6), height: 1.1, stiff: 0.4, sway: 0.7, grass: false, judged: [0.05, 0.04] },
];

/// The floor the owner judged, plants a square metre.
pub const JUNGLE_FLOOR_JUDGED: f64 = 1.8;

/// The archive 500 records the floor reads, in atlas order (the tuft is the meadow's own).
pub fn jungle_floor_records() -> Vec<u32> {
    JUDGED_PLANTS.iter().filter_map(|p| p.record).collect()
}

/// JUNGLE_FLOOR_GRASS: the meadow's own grass a square metre.
pub fn jungle_floor_grass() -> f64 {
    LAB_GRASS.density / MEADOW_BLADES_PER_TUFT as f64 / (2.0 * LAB_GRASS.density_span).powi(2)
}

fn flora_share(end: usize) -> f64 {
    JUDGED_PLANTS.iter().map(|p| if p.grass { 0.0 } else { p.judged[end] }).sum()
}

/// JUNGLE_FLOOR_PLANTS_M2: the meadow's grass and the owner's flora at the rate they judged it.
pub fn jungle_floor_plants_m2() -> f64 {
    jungle_floor_grass() + JUNGLE_FLOOR_JUDGED * (flora_share(0) + flora_share(1)) / 2.0
}

/// JUNGLE_FLOOR_PLANTS' shares: each plant's share of the width byte at the poor end and the lush, in atlas order.
pub fn jungle_floor_shares() -> Vec<[f64; 2]> {
    let m2 = jungle_floor_plants_m2();
    JUDGED_PLANTS
        .iter()
        .map(|p| {
            [0, 1].map(|end| {
                if p.grass {
                    p.judged[end] / (1.0 - flora_share(end)) * (1.0 - flora_share(end) * JUNGLE_FLOOR_JUDGED / m2)
                } else {
                    p.judged[end] * JUNGLE_FLOOR_JUDGED / m2
                }
            })
        })
        .collect()
}

/// FLOOR_MEAN_BLADE: the lab's mean blade height (m).
pub fn floor_mean_blade() -> f64 {
    height_floor(LAB_GRASS.height) + height_span(LAB_GRASS.height) / 2.0
}

/// src/render/grassMeadow.js fitSprite: a picture (RGBA, top row first) laid in a MEADOW_CELL cell, whole texels a
/// pixel where it fits (else shrunk), centred, its foot on the cell's floor, its soft edge cut at a half. Answers the
/// cell's RGBA, top row first.
pub fn fit_sprite(pic: &SheetLevel) -> Vec<u8> {
    let (w, h, cell) = (pic.width, pic.height, MEADOW_CELL);
    let fit = (cell as f64 / w as f64).min(cell as f64 / h as f64);
    let k = if fit >= 1.0 { fit.floor() } else { fit };
    let fw = (js_round(w as f64 * k) as usize).max(1);
    let fh = (js_round(h as f64 * k) as usize).max(1);
    let (x0, y0) = ((cell - fw.min(cell)) / 2, cell - fh.min(cell));
    let mut rgba = vec![0u8; cell * cell * 4];
    for y in 0..fh.min(cell) {
        let sy = (h - 1).min(((y as f64 + 0.5) / k).floor() as usize);
        for x in 0..fw.min(cell) {
            let sx = (w - 1).min(((x as f64 + 0.5) / k).floor() as usize);
            let i = (sy * w + sx) * 4;
            if pic.data[i + 3] < 128 {
                continue;
            }
            let o = ((y0 + y) * cell + x0 + x) * 4;
            rgba[o..o + 3].copy_from_slice(&pic.data[i..i + 3]);
            rgba[o + 3] = 255;
        }
    }
    rgba
}

/// meadowSpriteBox of a fitted cell (RGBA, top row first).
fn cell_box(rgba: &[u8]) -> SpriteBox {
    let cell = MEADOW_CELL;
    let (mut x0, mut x1, mut y0, mut y1) = (usize::MAX, 0, usize::MAX, 0);
    let mut any = false;
    for y in 0..cell {
        for x in 0..cell {
            if rgba[(y * cell + x) * 4 + 3] == 0 {
                continue;
            }
            any = true;
            (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
        }
    }
    if !any {
        return SpriteBox { u0: 0.5, u1: 0.5, v0: 0.0, v1: 0.0 };
    }
    let c = cell as f64;
    SpriteBox { u0: x0 as f64 / c, u1: (x1 + 1) as f64 / c, v0: (c - 1.0 - y1 as f64) / c, v1: (c - y0 as f64) / c }
}

/// jungleFloorArt: the floor's set for the meadow's program from the pictures `picture_of(record)` answers (RGBA, top
/// row first), or None when any plant has none (no ARENA2: no floor, never a plant in another's picture).
pub fn jungle_floor_art(mut picture_of: impl FnMut(u32) -> Option<SheetLevel>) -> Option<GrassArt> {
    let (width, cell) = (MEADOW_SLOTS * MEADOW_CELL, MEADOW_CELL);
    let mut atlas = SheetLevel { width, height: cell, data: vec![0u8; width * cell * 4] };
    let meadow = build_meadow_atlas();
    let mut boxes = Vec::with_capacity(JUDGED_PLANTS.len());
    for (v, p) in JUDGED_PLANTS.iter().enumerate() {
        let Some(record) = p.record else {
            // the owner's tall tuft: the meadow atlas's first cell, as laid there
            for y in 0..cell {
                let (from, to) = ((y * meadow.width) * 4, (y * width + v * cell) * 4);
                atlas.data[to..to + cell * 4].copy_from_slice(&meadow.data[from..from + cell * 4]);
            }
            boxes.push(meadow_sprite_box(&MEADOW_SPRITES[0]));
            continue;
        };
        let pic = picture_of(record).filter(|p| p.width > 0 && p.height > 0)?;
        let rgba = fit_sprite(&pic);
        for y in 0..cell {
            let from = (cell - 1 - y) * cell * 4; // row 0 of the cell is the picture's bottom row
            let to = (y * width + v * cell) * 4;
            atlas.data[to..to + cell * 4].copy_from_slice(&rgba[from..from + cell * 4]);
        }
        boxes.push(cell_box(&rgba));
    }
    let mean = floor_mean_blade();
    let variants = JUDGED_PLANTS
        .iter()
        .zip(&boxes)
        .map(|(p, b)| MeadowVariant { scale: p.height / (mean * b.v1.max(1e-3)), stiff: p.stiff, sway: p.sway })
        .collect();
    let ladder = jungle_floor_shares().into_iter().enumerate().map(|(i, s)| (i, s[0], s[1])).collect();
    Some(GrassArt { variants, boxes, ladder: Some(ladder), green: meadow_green(), hue: 0.0, atlas })
}

/// floorPick: which plant a tuft wears off its width byte `r` and its patch's tint, its card's side over the lab's
/// blade height, and the patch's lushness (the vertex stage's ladder on the CPU).
pub fn floor_pick(art: &GrassArt, r: f64, tint: f64) -> (usize, f64, f64) {
    let lush = smoothstep(MEADOW_LUSH[0], MEADOW_LUSH[1], tint);
    let ladder = art.ladder.as_deref().unwrap_or(&[]);
    let mut at = 0.0;
    let mut variant = ladder.len().saturating_sub(1);
    for &(v, poor, rich) in ladder.iter().take(ladder.len().saturating_sub(1)) {
        at += poor * (1.0 - lush) + rich * lush;
        if r < at {
            variant = v;
            break;
        }
    }
    let patch = MEADOW_PATCH_SCALE[0] * (1.0 - lush) + MEADOW_PATCH_SCALE[1] * lush;
    (variant, art.variants[variant].scale * patch, lush)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grass_art::{build_meadow_mips, card_measures};

    fn fnv(b: &[u8]) -> u32 {
        b.iter().fold(0x811c9dc5u32, |h, &v| (h ^ v as u32).wrapping_mul(0x01000193))
    }

    /// A made picture for record `r` (no game bytes): the same pattern the Node run fed jungleFloorArt.
    fn made(r: u32) -> SheetLevel {
        let (w, h) = (16 + r as usize * 3, 24 + (r as usize * 5) % 40);
        let mut data = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 4;
                let r = r as usize;
                data[i] = ((x * 7 + r) & 255) as u8;
                data[i + 1] = ((y * 11 + r * 3) & 255) as u8;
                data[i + 2] = ((x * y + r) & 255) as u8;
                data[i + 3] = if (x + y + r).is_multiple_of(5) || x < 2 { 0 } else { ((x * 13 + y * 7) % 256) as u8 };
            }
        }
        SheetLevel { width: w, height: h, data }
    }

    // Pins from src/render/jungleFloorArt.js under Node.
    #[test]
    fn the_numbers_are_the_js() {
        assert!((jungle_floor_plants_m2() - 3.185573696145125).abs() < 1e-12);
        assert!((jungle_floor_grass() - 2.2675736961451247).abs() < 1e-12);
        assert!((floor_mean_blade() - 0.48058823529411765).abs() < 1e-12);
        let js = [
            [0.5522855967047077, 0.49572868900186357],
            [0.21039451303036485, 0.16524289633395453],
            [0.06780568293283638, 0.11300947155472732],
            [0.05650473577736366, 0.09040757724378184],
            [0.02825236788868183, 0.04520378862189092],
            [0.03390284146641819, 0.03955331504415457],
            [0.02260189431094546, 0.02825236788868183],
            [0.02825236788868183, 0.02260189431094546],
        ];
        for (got, want) in jungle_floor_shares().iter().zip(js) {
            assert!((got[0] - want[0]).abs() < 1e-12 && (got[1] - want[1]).abs() < 1e-12, "{got:?} {want:?}");
        }
        assert_eq!(jungle_floor_records(), [7, 9, 10, 1, 27, 21, 6]);
    }

    #[test]
    fn the_art_is_the_js_on_made_pictures() {
        assert!(jungle_floor_art(|r| (r != 21).then(|| made(r))).is_none());
        let art = jungle_floor_art(|r| Some(made(r))).expect("art");
        let scales = [
            1.38718890248878,
            1.1285604630417194,
            5.510488329886464,
            3.7209302325581395,
            2.0664331237074243,
            5.121928255343188,
            2.996328029375765,
            2.712724964866948,
        ];
        for (v, s) in art.variants.iter().zip(scales) {
            assert!((v.scale - s).abs() < 1e-9, "{} {s}", v.scale);
        }
        let v1 = [0.75, 0.921875, 0.453125, 0.53125, 0.90625, 0.40625, 0.625, 0.84375];
        let u0 = [0.09375, 0.234375, 0.1875, 0.171875, 0.265625, 0.015625, 0.03125, 0.265625];
        for (b, (v1, u0)) in art.boxes.iter().zip(v1.into_iter().zip(u0)) {
            assert_eq!((b.v1, b.u0), (v1, u0));
        }
        let (top, reach, wind) = card_measures(&art.variants, &art.boxes);
        assert!((top - 3.121175030599755).abs() < 1e-9);
        assert!((reach - 3.387995865203385).abs() < 1e-9);
        assert!((wind - 0.05677807527539779).abs() < 1e-9);
        let mips = build_meadow_mips(art.atlas.clone());
        assert_eq!(mips.len(), 10);
        let got: Vec<_> = mips[..4].iter().map(|l| (l.width, l.height, fnv(&l.data))).collect();
        assert_eq!(got, [(512, 64, 1377834251), (256, 32, 128143687), (128, 16, 2451574839), (64, 8, 3300166635)]);
        let picks = [
            ((0.05, 0.2), (0, 1.109751121991024)),
            ((0.5, 0.5), (0, 1.4218686250509993)),
            ((0.9, 0.8), (4, 2.5830414046342804)),
            ((0.99, 0.1), (7, 2.170179971893558)),
            ((0.3, 0.65), (0, 1.7071635301917585)),
        ];
        for ((r, t), (v, s)) in picks {
            let (gv, gs, _) = floor_pick(&art, r, t);
            assert_eq!(gv, v);
            assert!((gs - s).abs() < 1e-9);
        }
    }
}

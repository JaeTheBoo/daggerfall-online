//! Port of src/world/eliteGates/egPlatformArt.js: the span pieces' own pictures in their band's dress, under the
//! band's tell archive. A Crumble's four stages (the Hour's crumble laid over the band's floor, the void's furnace in
//! the cracks flaring stage by stage, the gold line under the rim going ember at the last), and a Beat's stone
//! dissolving with its dial (the band's moulding and foundation cut by the ordered dither, four stages out and three
//! back; stone carries no light). The same pixels every call.

use super::band_art::{band_ramps, dress, eg_band_art_of};
use crate::makers::js::{round, sin};
use crate::sd::look::{SD_LIGHT, SD_RAMP};
use crate::sd::pixel_kit::{image, noise_field, palette_of, put, quantize, ramp, scale, step, Art, Img, Rgb, BAYER4};
use crate::sd::steps_art::{
    crack_distance, crumble_cracks, Cell, SD_CRACK_STAGES, SD_STEPS_ATLAS, SD_STEPS_GLOW, SD_STEP_BEVEL,
};
use crate::sd::steps_law::SD_CRUMBLE_SIZE;
use std::cell::RefCell;
use std::collections::HashMap;

/// The tell archive's first record past the Beat's warning and return (egBandArt.js EG_BEAT_TELL_RECORDS).
const BASE: u32 = 19;
/// A Crumble's pictures in the band's tell archive: at rest, then its three stages under a foot.
pub const EG_CRUMBLE_TELL_RECORDS: [u32; 4] = [BASE, BASE + 1, BASE + 2, BASE + 3];
/// SD_BEAT_DISSOLVE.keep: the share of 16 cells each stage keeps.
const DISSOLVE_KEEP: [u8; 4] = [12, 8, 4, 2];
/// EG_DISSOLVE_TEXELS: a Beat's dissolve cell in its picture's own texels.
pub const EG_DISSOLVE_TEXELS: usize = 3;
/// EG_KIT_RECORD.moulding and .found: the stone records a Beat wears besides its dial.
const MOULDING: u32 = 61;
const FOUND: u32 = 68;

/// One stone record of a Beat: its record, its four stages out and its three back, in the band's tell archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BeatStone {
    pub rec: u32,
    pub warn: [u32; 4],
    pub back: [u32; 3],
}

/// EG_BEAT_STONE_RECORDS.
pub const EG_BEAT_STONE_RECORDS: [BeatStone; 2] = [
    BeatStone { rec: MOULDING, warn: [BASE + 4, BASE + 5, BASE + 6, BASE + 7], back: [BASE + 8, BASE + 9, BASE + 10] },
    BeatStone {
        rec: FOUND,
        warn: [BASE + 11, BASE + 12, BASE + 13, BASE + 14],
        back: [BASE + 15, BASE + 16, BASE + 17],
    },
];

/// EG_PIECE_TELL_RECORDS: every record the spans' pieces put up under a band's tell archive besides the Beat's dial.
pub fn eg_piece_tell_records() -> Vec<u32> {
    let mut out = EG_CRUMBLE_TELL_RECORDS.to_vec();
    for q in &EG_BEAT_STONE_RECORDS {
        out.extend(q.warn);
        out.extend(q.back);
    }
    out
}

/// The edge line's gold, every band's (the Galleries' metal).
const GOLD: [Rgb; 5] = [[140, 98, 40], [172, 124, 52], [196, 146, 64], [228, 184, 100], [246, 206, 120]];
const BLACK: Rgb = [0, 0, 0];

fn rgb255(c: [f64; 3]) -> Rgb {
    c.map(|v| round(v * 255.0) as u8)
}

/// egBandPalette: every colour band `band`'s pictures may wear (its ramps, the gold, the void).
pub fn eg_band_palette(band: i32) -> Vec<Rgb> {
    let r = band_ramps(band.clamp(0, 3));
    let all = [
        &r.stone,
        &r.vein,
        &r.metal,
        &r.accent,
        &r.liquid,
        &r.cloth,
        &r.deep,
        &r.fix,
        &r.flame,
        &r.tile,
        &r.haze,
        &GOLD,
        &SD_RAMP.void,
    ];
    palette_of(&all.iter().map(|r| &r[..]).collect::<Vec<_>>())
}

/// egDissolveArt: `art`'s cells of EG_DISSOLVE_TEXELS kept `keep` of every 16 by the ordered dither, the rest clear in
/// its albedo (a hole) and dark in its light.
pub fn eg_dissolve_art(art: &Art, keep: u8) -> Art {
    let (w, h, c) = (art.albedo.width, art.albedo.height, EG_DISSOLVE_TEXELS);
    let mut a = art.albedo.clone();
    let mut e = art.emission.clone();
    for y in 0..h {
        for x in 0..w {
            if BAYER4[(((y / c) & 3) << 2) | ((x / c) & 3)] < keep {
                continue;
            }
            let i = (y * w + x) * 4;
            a.colors[i + 3] = 0;
            e.colors[i..i + 3].fill(0);
        }
    }
    Art { albedo: a, emission: e }
}

/// fill: `f(s, t, x, y)` the colour of each texel of a cell (s and t 0..1 across it, x and y the image's), None to
/// leave it.
fn fill(img: &mut Img, cell: Cell, mut f: impl FnMut(f64, f64, f64, f64) -> Option<Rgb>) {
    let [x0, y0, w, h] = cell;
    for y in 0..h {
        for x in 0..w {
            let c = f((x as f64 + 0.5) / w as f64, (y as f64 + 0.5) / h as f64, (x0 + x) as f64, (y0 + y) as f64);
            if let Some(c) = c {
                put(img, (x0 + x) as f64, (y0 + y) as f64, c);
            }
        }
    }
}

/// A crumble top's texel in metres of its own face, from its centre.
fn top_metres(s: f64, t: f64) -> (f64, f64) {
    ((s - 0.5) * (SD_CRUMBLE_SIZE.w - 2.0 * SD_STEP_BEVEL), (t - 0.5) * (SD_CRUMBLE_SIZE.d - 2.0 * SD_STEP_BEVEL))
}

fn fract(v: f64) -> f64 {
    v - v.floor()
}

/// A texel of a tiling picture at its own (u, v) in repeats.
fn texel(img: &Img, u: f64, v: f64) -> Rgb {
    let x = (fract(u) * img.width as f64).floor() as usize;
    let y = (fract(v) * img.height as f64).floor() as usize;
    let i = (y * img.width + x) * 4;
    [img.colors[i], img.colors[i + 1], img.colors[i + 2]]
}

thread_local! {
    static CRUMBLE: RefCell<HashMap<(i32, usize), Art>> = RefCell::new(HashMap::new());
    static STONE: RefCell<HashMap<i32, Vec<(u32, Art)>>> = RefCell::new(HashMap::new());
}

/// egCrumbleArt: a Crumble at stage `n` (0 at rest, 1-3 under a foot) in band `band`'s dress, in the Steps' atlas.
pub fn eg_crumble_art(band: i32, n: usize) -> Art {
    let b = band.clamp(0, 3);
    if let Some(a) = CRUMBLE.with(|c| c.borrow().get(&(b, n)).cloned()) {
        return a;
    }
    let r = band_ramps(b);
    let a = &SD_STEPS_ATLAS;
    let (core, lip, branch) = SD_CRACK_STAGES[n];
    let k = SD_STEPS_GLOW.crack[n];
    let hot = SD_RAMP.void[4];
    let (ember, gold_light) = (rgb255(SD_LIGHT.ember), rgb255(SD_LIGHT.gold));
    let mut albedo = image(a.w as usize, a.h as usize);
    let mut emission = image(a.w as usize, a.h as usize);
    let g = noise_field(0xe6c0 + b as u32 * 31 + 7, 6, a.w as f64, a.h as f64, None);
    let floor = eg_band_art_of(b, dress::FLOOR).map(|x| x.albedo).unwrap_or_else(|| image(1, 1));
    let found = eg_band_art_of(b, FOUND).map(|x| x.albedo).unwrap_or_else(|| image(1, 1));
    let cracks = crumble_cracks();
    let crack = |mx: f64, mz: f64| {
        let (m, br) = crack_distance(&cracks, mx, mz);
        if branch {
            m.min(br * 1.4)
        } else {
            m.min(br * 2.2)
        }
    };
    fill(&mut albedo, a.top, |s, t, _, _| {
        let (mx, mz) = top_metres(s, t);
        let d = crack(mx, mz);
        Some(if d < core {
            hot
        } else if d < lip {
            step(&r.vein, 0.0)
        } else {
            // the band's own floor, a tile two metres
            texel(&floor, mx / 2.0 + 0.5, mz / 2.0 + 0.5)
        })
    });
    fill(&mut emission, a.top, |s, t, _, _| {
        let (mx, mz) = top_metres(s, t);
        let d = crack(mx, mz);
        Some(if d < core {
            scale(ember, k)
        } else if d < lip {
            scale(ember, k * 0.18)
        } else {
            BLACK
        })
    });
    // the sides: the band's stone in courses, the main cracks running down where they meet the edges
    let [x0, y0, w, h] = a.side;
    fill(&mut albedo, a.side, |_, t, x, _| {
        Some(texel(&found, (x - x0 as f64) / found.width as f64, (6.0 + t * 40.0) / found.height as f64))
    });
    for pts in [&cracks.across, &cracks.along] {
        for p in [pts[0], pts[pts.len() - 1]] {
            let u = if (p[0].abs() - SD_CRUMBLE_SIZE.w / 2.0).abs() < 1e-6 {
                p[1] / SD_CRUMBLE_SIZE.d + 0.5
            } else {
                p[0] / SD_CRUMBLE_SIZE.w + 0.5
            };
            let cx = x0 as f64 + round(u * (w - 1) as f64);
            for yy in 0..h {
                let wob = round(sin(yy as f64 * 1.7 + cx) * 0.8);
                put(&mut albedo, cx + wob, (y0 + yy) as f64, hot);
                put(&mut emission, cx + wob, (y0 + yy) as f64, scale(ember, k * (1.0 - yy as f64 / h as f64)));
            }
        }
    }
    // the gold line under the rim, ember at the last stage; its chamfer the stone's lit arris, its underside dark
    let line_col = if n >= 3 { ember } else { gold_light };
    fill(&mut albedo, a.line, |_, t, _, _| Some(if t < 0.5 { step(&GOLD, 4.0) } else { step(&GOLD, 3.0) }));
    fill(&mut emission, a.line, |_, t, _, _| {
        Some(scale(line_col, if t < 0.5 { SD_STEPS_GLOW.line } else { SD_STEPS_GLOW.line * 0.7 }))
    });
    fill(&mut albedo, a.bevel, |_, t, x, y| Some(ramp(&r.stone, 0.62 + 0.25 * (1.0 - t), x, y)));
    fill(&mut albedo, a.under, |_, _, x, y| Some(ramp(&r.vein, 0.2 + 0.5 * g(x, y), x, y)));
    quantize(&mut albedo, &eg_band_palette(b));
    let out = Art { albedo, emission };
    CRUMBLE.with(|c| c.borrow_mut().insert((b, n), out.clone()));
    out
}

/// egCrumbleTellArt: every picture of a band's Crumble, by record: its rest and its three stages.
pub fn eg_crumble_tell_art(band: i32) -> Vec<(u32, Art)> {
    EG_CRUMBLE_TELL_RECORDS.iter().enumerate().map(|(n, &rec)| (rec, eg_crumble_art(band, n))).collect()
}

/// egBeatStoneArt: a Beat's stone dissolving in band `band`'s dress, by record: each stone record's picture kept by
/// the ordered dither, its four stages out and its three back, its light black.
pub fn eg_beat_stone_art(band: i32) -> Vec<(u32, Art)> {
    let b = band.clamp(0, 3);
    if let Some(v) = STONE.with(|s| s.borrow().get(&b).cloned()) {
        return v;
    }
    let mut list = Vec::new();
    for q in &EG_BEAT_STONE_RECORDS {
        let Some(art) = eg_band_art_of(b, q.rec) else { continue };
        let dark = Art { emission: image(art.emission.width, art.emission.height), albedo: art.albedo };
        for (k, &rec) in q.warn.iter().enumerate() {
            list.push((rec, eg_dissolve_art(&dark, DISSOLVE_KEEP[k])));
        }
        for (k, &rec) in q.back.iter().enumerate() {
            list.push((rec, eg_dissolve_art(&dark, DISSOLVE_KEEP[k])));
        }
    }
    STONE.with(|s| s.borrow_mut().insert(b, list.clone()));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv(xs: &[u8]) -> u32 {
        xs.iter().fold(0x811c9dc5u32, |h, &x| (h ^ u32::from(x)).wrapping_mul(0x01000193))
    }

    #[test]
    fn records_match_js() {
        // node: EG_PIECE_TELL_RECORDS
        assert_eq!(eg_piece_tell_records(), (19..=36).collect::<Vec<_>>());
    }

    #[test]
    fn crumbles_match_js() {
        // node: [[0,0],[1,2],[3,3]].map(([b, n]) => egCrumbleArt(b, n)), fnv over albedo and emission
        for (b, n, wa, we) in
            [(0, 0, 3314187918, 1902300751), (1, 2, 4092016776, 1460280307), (3, 3, 22285432, 617568148)]
        {
            let a = eg_crumble_art(b, n);
            assert_eq!((a.albedo.width, a.albedo.height), (128, 64));
            assert_eq!((fnv(&a.albedo.colors), fnv(&a.emission.colors)), (wa, we), "band {b} stage {n}");
        }
    }

    #[test]
    fn beat_stone_matches_js() {
        // node: egBeatStoneArt(2).map(([r, a]) => [r, w, h, fnv(albedo), fnv(emission)])
        let want = [
            (23, 64, 64, 4130492939u32, 946445765u32),
            (24, 64, 64, 3311853490, 946445765),
            (25, 64, 64, 3072686991, 946445765),
            (26, 64, 64, 3640570903, 946445765),
            (27, 64, 64, 4130492939, 946445765),
            (28, 64, 64, 3311853490, 946445765),
            (29, 64, 64, 3072686991, 946445765),
            (30, 64, 128, 2136569508, 4021722565),
            (31, 64, 128, 662772357, 4021722565),
            (32, 64, 128, 1156429080, 4021722565),
            (33, 64, 128, 757724345, 4021722565),
            (34, 64, 128, 2136569508, 4021722565),
            (35, 64, 128, 662772357, 4021722565),
            (36, 64, 128, 1156429080, 4021722565),
        ];
        let got: Vec<_> = eg_beat_stone_art(2)
            .iter()
            .map(|(r, a)| (*r, a.albedo.width, a.albedo.height, fnv(&a.albedo.colors), fnv(&a.emission.colors)))
            .collect();
        assert_eq!(got, want);
    }
}

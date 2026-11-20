//! Port of src/world/ships/shipLiveryArt.js: the port's ships repainted in a livery. Each port hull's painted pictures
//! (her sides, castles, galleries, houses, rails, lids, trim and gilt) have her STRAKE and her ACCENT families laid over
//! in the livery's paints (systems/naval/shipLivery.js paintFamilies), every other colour kept; her canvas is shaded
//! whole in the sail's paint (`shade_cloth`) or laid in her sailcloth's pattern and arms
//! ([`crate::naval::sail_cloth::cloth_picture`]). Pictures are RGBA top-down, before Daggerfall's look.

use std::sync::OnceLock;

use super::carrack::CARRACK_ARCHIVE;
use super::carrack_art::{carrack_art, carrack_glow, k as ck};
use super::galleon::GALLEON_ARCHIVE;
use super::galleon_art::{c, galleon_art, galleon_glow, tex as gtex, Col, NIGHT_RECORD_OFFSET};
use super::large_boat_art::{k as lk, large_boat_art, LARGE_BOAT_ARCHIVE};
use crate::makers::js::round;
use crate::naval::sail_cloth::{cloth_picture, Rgba, SailCloth};
use crate::sd::pixel_kit::Img;

/// systems/naval/shipLivery.js SHIP_PAINTS: each paint's colour by its index (0 is none, as she was built).
pub const SHIP_PAINTS: [Option<[u8; 3]>; 15] = [
    None,
    Some([118, 34, 27]),
    Some([152, 32, 30]),
    Some([28, 26, 24]),
    Some([32, 44, 80]),
    Some([46, 66, 94]),
    Some([38, 92, 96]),
    Some([58, 92, 70]),
    Some([40, 64, 36]),
    Some([176, 128, 48]),
    Some([196, 152, 62]),
    Some([206, 200, 182]),
    Some([112, 110, 104]),
    Some([86, 40, 80]),
    Some([150, 112, 72]),
];

/// The fleet's one sailcloth (CANVAS): its cloth, its seams, its dirt.
pub const CANVAS: [Col; 3] = [c::CANVAS, c::CANVAS_SEAM, c::CANVAS_DIRT];
const GILT: [Col; 3] = [c::GILT, c::GILT_DARK, c::GILT_LIT];
const OXBLOOD: [Col; 6] =
    [c::OXBLOOD, c::OXBLOOD_LIT, [70.0, 20.0, 16.0], [80.0, 24.0, 18.0], [44.0, 13.0, 10.0], [62.0, 19.0, 15.0]];
/// Object.values(C): every colour the galleon's painter paints from.
const C_ALL: [Col; 36] = [
    c::TAR,
    c::WEED,
    c::TALLOW,
    c::WALE,
    c::WALE_LIT,
    c::OXBLOOD,
    c::OXBLOOD_LIT,
    c::GILT,
    c::GILT_DARK,
    c::GILT_LIT,
    c::OAK,
    c::OAK_DARK,
    c::OAK_LIT,
    c::SEAM,
    c::PINE,
    c::PINE_GREY,
    c::PINE_DARK,
    c::INNER,
    c::INNER_DARK,
    c::BEAM,
    c::SPAR,
    c::SPAR_DARK,
    c::HOOP,
    c::HOOP_LIT,
    c::IRON,
    c::IRON_LIT,
    c::RUST,
    c::CANVAS,
    c::CANVAS_SEAM,
    c::CANVAS_DIRT,
    c::ROPE,
    c::ROPE_DARK,
    c::GLASS,
    c::GLASS_LIT,
    c::LEAD,
    c::BLACK,
];
const LARGE_BOAT_K: [Col; 8] =
    [lk::GREEN, lk::GREEN_LIT, lk::GREEN_DARK, lk::WHITE, lk::OCHRE, lk::OCHRE_DARK, lk::BLACK, lk::BLACK_LIT];

/// One port ship's livery art (LIVERY_ART's entry): her painted records, her canvas, her palette, her families and
/// their bases, and her see-through records' night twins.
pub struct LiveryArt {
    pub records: Vec<u32>,
    pub canvas: u32,
    pub palette: Vec<Col>,
    pub strake: Vec<Col>,
    pub strake_base: Col,
    pub accent: Vec<Col>,
    pub accent_base: Col,
    pub night: Vec<(u32, u32)>,
    pub art: fn() -> Vec<(u32, Img)>,
    pub glow: fn(u32) -> Option<Img>,
}

/// LIVERY_ART: a port ship's archive's entry, or None for an archive no port ship's.
pub fn livery_art(archive: u32) -> Option<&'static LiveryArt> {
    static G: OnceLock<LiveryArt> = OnceLock::new();
    static CK: OnceLock<LiveryArt> = OnceLock::new();
    static L: OnceLock<LiveryArt> = OnceLock::new();
    match archive {
        GALLEON_ARCHIVE => Some(G.get_or_init(|| LiveryArt {
            // hullSide0..3, castle0..1, sternWindows0..1, trim, gilt, lid, dark, door
            records: vec![0, 17, 18, 19, 5, 20, 6, 21, gtex::TRIM, gtex::GILT, gtex::LID, gtex::DARK, gtex::DOOR],
            canvas: gtex::CANVAS,
            palette: C_ALL.to_vec(),
            strake: OXBLOOD.to_vec(),
            strake_base: c::OXBLOOD,
            accent: GILT.to_vec(),
            accent_base: c::GILT,
            night: gtex::STERN_WINDOWS.iter().map(|&r| (r, r + NIGHT_RECORD_OFFSET)).collect(),
            art: galleon_art,
            glow: galleon_glow,
        })),
        CARRACK_ARCHIVE => Some(CK.get_or_init(|| LiveryArt {
            records: vec![
                0,
                17,
                18,
                19,
                23,
                6,
                21,
                5,
                20,
                24,
                gtex::TRIM,
                gtex::GILT,
                gtex::LID,
                gtex::DARK,
                gtex::DOOR,
            ],
            canvas: gtex::CANVAS,
            palette: [&C_ALL[..], &ck::ALL[..]].concat(),
            strake: vec![ck::BLUE, ck::BLUE_LIT, ck::BLUE_DARK, [18.0, 26.0, 38.0], [26.0, 36.0, 52.0]],
            strake_base: ck::BLUE,
            accent: [&[ck::OCHRE, ck::OCHRE_LIT, ck::OCHRE_DARK][..], &GILT[..]].concat(),
            accent_base: ck::OCHRE,
            night: super::carrack_art::carrack_night().to_vec(),
            art: carrack_art,
            glow: carrack_glow,
        })),
        LARGE_BOAT_ARCHIVE => Some(L.get_or_init(|| LiveryArt {
            records: vec![0, 6, gtex::TRIM, gtex::GILT, gtex::LID, gtex::DARK, gtex::DOOR],
            canvas: gtex::CANVAS,
            palette: [&C_ALL[..], &LARGE_BOAT_K[..]].concat(),
            strake: [&[lk::GREEN, lk::GREEN_LIT, lk::GREEN_DARK][..], &OXBLOOD[..]].concat(),
            strake_base: lk::GREEN,
            accent: [&[lk::OCHRE, lk::OCHRE_DARK][..], &GILT[..]].concat(),
            accent_base: lk::OCHRE,
            night: Vec::new(),
            art: large_boat_art,
            glow: |_| None,
        })),
        _ => None,
    }
}

/// Each port ship's base pictures, painted once.
fn art_of(archive: u32) -> &'static [(u32, Img)] {
    static G: OnceLock<Vec<(u32, Img)>> = OnceLock::new();
    static CK: OnceLock<Vec<(u32, Img)>> = OnceLock::new();
    static L: OnceLock<Vec<(u32, Img)>> = OnceLock::new();
    let (cell, a) = match archive {
        GALLEON_ARCHIVE => (&G, GALLEON_ARCHIVE),
        CARRACK_ARCHIVE => (&CK, CARRACK_ARCHIVE),
        _ => (&L, LARGE_BOAT_ARCHIVE),
    };
    cell.get_or_init(|| livery_art(a).map_or_else(Vec::new, |l| (l.art)()))
}

/// warmLiveryArt: every port ship's base pictures painted now (while the world loads), not inside the first draw.
pub fn warm_livery_art() {
    for a in [GALLEON_ARCHIVE, CARRACK_ARCHIVE, LARGE_BOAT_ARCHIVE] {
        art_of(a);
    }
}

/// shipLivery.js lumOf: a colour's lightness (Rec. 601).
pub fn lum_of(c: [f64; 3]) -> f64 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}
fn clamp8(v: f64) -> u8 {
    if v < 0.0 {
        0
    } else if v > 255.0 {
        255
    } else {
        round(v) as u8
    }
}

/// A livery family: its members, its base, and the paint it takes (None: left as built).
pub struct Family<'a> {
    pub members: &'a [Col],
    pub base: Col,
    pub paint: Option<[u8; 3]>,
}

/// shipLivery.js paintFamilies: each texel read as the nearest `palette` colour or family member, a family's member
/// painted that family's paint at its lightness against the family's base. The picture, and whether a texel changed.
pub fn paint_families(pic: &Img, palette: &[Col], families: &[Family]) -> (Img, bool) {
    let mut out = pic.clone();
    let live: Vec<&Family> = families.iter().filter(|f| f.paint.is_some()).collect();
    if live.is_empty() {
        return (out, false);
    }
    let mut anchors: Vec<(Col, i32)> = palette.iter().map(|&c| (c, -1)).collect();
    for (i, f) in live.iter().enumerate() {
        anchors.extend(f.members.iter().map(|&c| (c, i as i32)));
    }
    let mut memo = std::collections::HashMap::new();
    let mut changed = false;
    for px in out.colors.chunks_exact_mut(4) {
        if px[3] == 0 {
            continue;
        }
        let (r, g, b) = (px[0] as f64, px[1] as f64, px[2] as f64);
        let key = (px[0] as u32) << 16 | (px[1] as u32) << 8 | px[2] as u32;
        let f = *memo.entry(key).or_insert_with(|| {
            let (mut best, mut f) = (f64::INFINITY, -1);
            for &(a, af) in &anchors {
                let d = (a[0] - r).powi(2) + (a[1] - g).powi(2) + (a[2] - b).powi(2);
                if d < best || (d == best && af >= 0) {
                    best = d;
                    f = af;
                }
            }
            f
        });
        if f < 0 {
            continue;
        }
        let fam = live[f as usize];
        let paint = fam.paint.unwrap_or([0; 3]);
        let k = lum_of([r, g, b]) / lum_of(fam.base).max(1.0);
        for i in 0..3 {
            px[i] = clamp8(paint[i] as f64 * k);
        }
        changed = true;
    }
    (out, changed)
}

/// shadeCloth: a sail of the fleet's canvas in `paint`, every texel the paint at its lightness against the cloth's own.
pub fn shade_cloth(pic: &Img, paint: [u8; 3]) -> Img {
    let mut out = pic.clone();
    let base = lum_of(c::CANVAS);
    for px in out.colors.chunks_exact_mut(4) {
        if px[3] == 0 {
            continue;
        }
        let k = lum_of([px[0] as f64, px[1] as f64, px[2] as f64]) / base;
        for i in 0..3 {
            px[i] = round(paint[i] as f64 * k).clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// A livery: her strake's, her accent's and her sail's paints (SHIP_PAINTS indices), and her sailcloth.
#[derive(Clone, Debug, PartialEq)]
pub struct Livery {
    pub strake: i64,
    pub accent: i64,
    pub sail: i64,
    pub cloth: Option<SailCloth>,
}

/// One record a livery changes: its picture, and for a see-through record its glass's glow and its night twin.
#[derive(Clone, Debug, PartialEq)]
pub struct LiveryPicture {
    pub record: u32,
    pub picture: Img,
    pub glow: Option<Img>,
    pub night: Option<u32>,
}

fn paint(i: i64) -> Option<[u8; 3]> {
    usize::try_from(i).ok().and_then(|i| SHIP_PAINTS.get(i).copied().flatten())
}
fn col8(c: Col) -> [u8; 3] {
    c.map(|v| v as u8)
}

/// liveryArtOf: each record `livery` changes on the port ship of `archive` (empty for none's, or a livery that paints
/// none of hers). `emblem` the arms her sailcloth flies; `canvas_only` her canvas alone.
pub fn livery_art_of(
    archive: u32,
    livery: Option<&Livery>,
    emblem: Option<&Rgba>,
    canvas_only: bool,
) -> Vec<LiveryPicture> {
    let (Some(a), Some(l)) = (livery_art(archive), livery) else { return Vec::new() };
    let families = [
        Family { members: &a.strake, base: a.strake_base, paint: paint(l.strake) },
        Family { members: &a.accent, base: a.accent_base, paint: paint(l.accent) },
    ];
    let sail = paint(l.sail);
    let mut out = Vec::new();
    for (record, pic) in art_of(archive) {
        let record = *record;
        if record == a.canvas {
            if let Some(cloth) = &l.cloth {
                let rgba = Rgba { width: pic.width, height: pic.height, data: pic.colors.clone() };
                let canvas = col8(c::CANVAS);
                let p = cloth_picture(
                    &rgba,
                    sail.unwrap_or(canvas),
                    paint(cloth.second).unwrap_or(canvas),
                    cloth,
                    canvas,
                    emblem,
                );
                let picture = Img { width: p.width, height: p.height, colors: p.data };
                out.push(LiveryPicture { record, picture, glow: None, night: None });
            } else if let Some(s) = sail {
                out.push(LiveryPicture { record, picture: shade_cloth(pic, s), glow: None, night: None });
            }
            continue;
        }
        if canvas_only || !a.records.contains(&record) || !families.iter().any(|f| f.paint.is_some()) {
            continue;
        }
        let (picture, changed) = paint_families(pic, &a.palette, &families);
        if !changed {
            continue;
        }
        let night = a.night.iter().find(|n| n.0 == record).map(|n| n.1);
        out.push(LiveryPicture { record, picture, glow: night.and_then(|_| (a.glow)(record)), night });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_family_takes_its_paint_and_the_rest_stays() {
        let mut pic = Img { width: 2, height: 1, colors: vec![118, 34, 27, 255, 104, 72, 44, 255] };
        let fam = [Family { members: &OXBLOOD, base: c::OXBLOOD, paint: Some([46, 66, 94]) }];
        let (out, changed) = paint_families(&pic, &C_ALL, &fam);
        assert!(changed);
        assert_eq!(&out.colors[..4], [46, 66, 94, 255]);
        assert_eq!(&out.colors[4..], [104, 72, 44, 255], "her oak kept");
        pic.colors[3] = 0;
        assert!(!paint_families(&pic, &C_ALL, &[Family { paint: None, ..fam[0] }]).1);
    }

    #[test]
    fn none_for_no_ship_or_no_livery() {
        let l = Livery { strake: 0, accent: 0, sail: 0, cloth: None };
        assert!(livery_art_of(1, Some(&l), None, false).is_empty());
        assert!(livery_art_of(GALLEON_ARCHIVE, None, None, false).is_empty());
        assert!(livery_art_of(GALLEON_ARCHIVE, Some(&l), None, false).is_empty());
    }
}

//! `src/world/ships/carrackArt.js`: the carrack's own pictures, painted from numbers on fixed seeds, every one 64 x 64.
//! The pictures the fleet shares are the galleon's ([`super::galleon_art`]) under its record numbers; her livery is a
//! Bay carrack's - the tarred bottom, a white-lead boot-top, black wales, the gunport strake in Bay blue between ochre
//! pin-stripes, oiled oak topsides - cut into 64-row slices by height ([`bands`]). Her transom gallery's glass has night
//! twins [`NIGHT_RECORD_OFFSET`] past it.

use super::carrack::CARRACK_ARCHIVE;
use super::galleon_art::{
    beams_art, c, canvas_art, dark_art, deck_art, door_art, get, gilt_art, grate_art, hull_bottom_art, hull_inner_art,
    iron_art, lid_art, livery_slice, mix, paint_band as band, paint_noise, picture, planks, put, rope_art,
    ship_stand_ins, spar_art, tex as gtex, trim_art, under_deck_art, Col, Planks, GALLEON_TEX_SIZE,
    NIGHT_RECORD_OFFSET,
};
use crate::df_look::DfLook;
use crate::makers::js::round;
use crate::sd::pixel_kit::Img;

/// Her own records (TEX): her side's livery top down, her transom's, a house's, her quarter rail's and her roofs'.
pub mod tex {
    pub const HULL_SIDE: [u32; 5] = [0, 17, 18, 19, 23];
    pub const TRANSOM: [u32; 2] = [6, 21];
    pub const HOUSE0: u32 = 5;
    pub const QUARTER_RAIL0: u32 = 20;
    pub const ROOF: u32 = 24;
}

/// Object.values(TEX), in the JS's key order: the galleon's shared records, then hers.
pub const RECORDS: [u32; 25] = [
    gtex::HULL_BOTTOM,
    gtex::HULL_INNER,
    gtex::DECK,
    gtex::TRIM,
    gtex::SPAR,
    gtex::IRON,
    gtex::CANVAS,
    gtex::ROPE,
    gtex::GILT,
    gtex::GRATE,
    gtex::LID,
    gtex::DOOR,
    gtex::BEAMS,
    gtex::DARK,
    gtex::UNDER_DECK,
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
];

/// A livery's span (her frame, metres) and its slices' records, top down.
pub struct Band {
    pub y0: f64,
    pub y1: f64,
    pub recs: &'static [u32],
}
/// BANDS: her side's (keel to her bow's rail), her transom's, a house's and her quarter rail's.
pub mod bands {
    use super::{tex, Band};
    pub const HULL_SIDE: Band = Band { y0: -4.7, y1: 9.8, recs: &tex::HULL_SIDE };
    pub const TRANSOM: Band = Band { y0: 3.4, y1: 9.2, recs: &tex::TRANSOM };
    pub const HOUSE: Band = Band { y0: 7.6, y1: 11.0, recs: &[tex::HOUSE0] };
    pub const QUARTER_RAIL: Band = Band { y0: 7.9, y1: 9.6, recs: &[tex::QUARTER_RAIL0] };
}

/// Her palette (CARRACK_PALETTE), in the JS's key order: Bay blue, ochre, white lead, black.
pub mod k {
    use super::Col;
    pub const BLUE: Col = [46.0, 66.0, 94.0];
    pub const BLUE_LIT: Col = [66.0, 90.0, 124.0];
    pub const BLUE_DARK: Col = [30.0, 44.0, 64.0];
    pub const OCHRE: Col = [176.0, 128.0, 48.0];
    pub const OCHRE_LIT: Col = [214.0, 166.0, 78.0];
    pub const OCHRE_DARK: Col = [118.0, 82.0, 30.0];
    pub const WHITE_LEAD: Col = [198.0, 192.0, 172.0];
    pub const BLACK: Col = [24.0, 22.0, 21.0];
    pub const BLACK_LIT: Col = [58.0, 54.0, 50.0];
    pub const ALL: [Col; 9] = [BLUE, BLUE_LIT, BLUE_DARK, OCHRE, OCHRE_LIT, OCHRE_DARK, WHITE_LEAD, BLACK, BLACK_LIT];
}

fn row_at(y: f64, y0: f64, y1: f64, h: usize) -> i64 {
    round(((y1 - y) / (y1 - y0)) * h as f64) as i64
}
fn line(img: &mut Img, y: i64, col: Col) {
    for x in 0..img.width as i64 {
        put(img, x, y, col);
    }
}
fn noise1(seed: u32, w: usize, h: usize) -> impl Fn(f64, f64) -> f64 {
    paint_noise(seed, w as f64, h as f64, 8, 8.max(h as i64 / 8))
}

/// Her side's livery: 64 x 320, keel to her bow's rail - worn as its five slices.
pub fn hull_side_livery() -> Img {
    let b = bands::HULL_SIDE;
    let (w, h) = (64usize, 64 * b.recs.len());
    let mut img = picture(w, h);
    let row = |y: f64| row_at(y, b.y0, b.y1, h);
    let weed = noise1(0xc51, w, h);
    let wl = row(0.0) as f64;
    let bottom = |x: f64, y: f64| mix(c::TAR, c::WEED, (1.0 - (y - wl) / 44.0).max(0.0) * 0.8 * weed(x, y));
    let mut o = Planks::new(&img, 0xc52, &bottom);
    (o.y0, o.ph, o.tone, o.seam_col) = (row(-0.05), 7.0, 0.08, [18.0, 16.0, 14.0]);
    planks(&mut img, o);
    band(&mut img, row(0.3), row(-0.05), k::WHITE_LEAD, 0xc53, 0.04);
    let lower = |_: f64, _: f64| mix(c::OAK_DARK, c::TAR, 0.4);
    let mut o = Planks::new(&img, 0xc54, &lower);
    (o.y0, o.y1, o.ph, o.tone, o.trenail) = (row(2.25), row(0.3), 7.0, 0.1, Some(c::SEAM));
    planks(&mut img, o);
    let (mw0, mw1) = (row(2.75), row(2.25));
    band(&mut img, mw0, mw1, k::BLACK, 0xc55, 0.05);
    line(&mut img, mw0, k::BLACK_LIT);
    line(&mut img, mw1 - 1, [14.0, 13.0, 12.0]);
    let (s0, s1) = (row(4.55), mw0);
    let sb = noise1(0xc56, w, h);
    let strake = |x: f64, y: f64| mix(k::BLUE, k::BLUE_LIT, 0.35 * sb(x, y));
    let mut o = Planks::new(&img, 0xc57, &strake);
    (o.y0, o.y1, o.ph, o.tone, o.seam_col, o.trenail) = (s0 + 2, s1 - 2, 7.0, 0.07, k::BLUE_DARK, Some(k::BLUE_DARK));
    planks(&mut img, o);
    line(&mut img, s0, k::OCHRE_DARK);
    line(&mut img, s0 + 1, k::OCHRE);
    line(&mut img, s1 - 2, k::OCHRE);
    line(&mut img, s1 - 1, k::OCHRE_DARK);
    let uw0 = row(5.0);
    band(&mut img, uw0, s0, k::BLACK, 0xc58, 0.05);
    line(&mut img, uw0, k::BLACK_LIT);
    let t0 = row(8.45);
    let ob = noise1(0xc59, w, h);
    let top = |x: f64, y: f64| mix(c::OAK, c::OAK_LIT, 0.4 * ob(x, y));
    let mut o = Planks::new(&img, 0xc5a, &top);
    (o.y0, o.y1, o.ph, o.tone, o.trenail) = (t0, uw0, 7.0, 0.12, Some(c::OAK_DARK));
    planks(&mut img, o);
    let bl = row(6.9);
    line(&mut img, bl - 1, k::OCHRE);
    line(&mut img, bl, k::BLUE);
    line(&mut img, bl + 1, k::BLUE);
    line(&mut img, bl + 2, k::BLUE_DARK);
    band(&mut img, 0, t0, k::BLACK, 0xc5b, 0.05);
    line(&mut img, t0 - 1, k::OCHRE);
    line(&mut img, t0, k::OCHRE_DARK);
    for y in [8.95, 9.45] {
        line(&mut img, row(y), k::OCHRE_DARK);
    }
    line(&mut img, 0, k::BLACK_LIT);
    img
}

/// transomLivery: 64 x 128 - the strake's blue up her stern, a gallery of leaded windows, an ochre name board, a black
/// cap.
pub fn transom_livery() -> Img {
    let b = bands::TRANSOM;
    let (w, h) = (64usize, 64 * b.recs.len());
    let mut img = picture(w, h);
    let row = |y: f64| row_at(y, b.y0, b.y1, h);
    let sb = noise1(0xc61, w, h);
    let base = |x: f64, y: f64| mix(k::BLUE, k::BLUE_LIT, 0.3 * sb(x, y));
    let mut o = Planks::new(&img, 0xc62, &base);
    (o.ph, o.tone, o.seam_col) = (7.0, 0.06, k::BLUE_DARK);
    planks(&mut img, o);
    band(&mut img, row(5.0), row(4.55), k::BLACK, 0xc63, 0.05);
    band(&mut img, 0, row(8.45), k::BLACK, 0xc64, 0.05);
    line(&mut img, row(8.45) - 1, k::OCHRE);
    let (top, bot) = (row(6.05), row(5.1));
    for px in [0i64, 32] {
        let (xa, xb) = (px + 7, px + 24);
        for y in top..=bot {
            for x in xa..=xb {
                let frame = x == xa || x == xb || y == top || y == bot;
                let lead = !frame && ((x - xa) % 4 == 0 || (y - top) % 5 == 0);
                let glint = !frame && !lead && (x - xa) % 4 == 1 && (y - top) % 5 == 1;
                let col = if frame {
                    k::OCHRE_LIT
                } else if lead {
                    c::LEAD
                } else if glint {
                    c::GLASS_LIT
                } else {
                    c::GLASS
                };
                put(&mut img, x, y, col);
            }
        }
        for x in xa..=xb {
            let t = ((x - xa) as f64 / (xb - xa) as f64) * 2.0 - 1.0;
            put(&mut img, x, top - 1 - round(2.0 * (1.0 - t * t).max(0.0).sqrt()) as i64, k::OCHRE);
        }
    }
    let (nb0, nb1) = (row(7.5), row(6.85));
    for y in nb0..=nb1 {
        for x in 0..w as i64 {
            let edge = y == nb0 || y == nb1;
            let col =
                if edge { k::OCHRE_DARK } else { mix(k::OCHRE, k::OCHRE_LIT, ((x * 7 + y * 3) % 11) as f64 / 22.0) };
            put(&mut img, x, y, col);
        }
    }
    let ly = (nb0 + nb1) >> 1;
    for x in 4..w as i64 - 4 {
        if x % 6 != 5 && (x * 13) % 7 > 1 {
            put(&mut img, x, ly, k::BLUE_DARK);
            if x % 3 == 0 {
                put(&mut img, x, ly - 1, k::BLUE_DARK);
            }
        }
    }
    img
}

/// transomGlowLivery: the gallery's panes alone, warm, on black.
pub fn transom_glow_livery() -> Img {
    let img = transom_livery();
    let mut out = picture(img.width, img.height);
    for y in 0..img.height as i64 {
        for x in 0..img.width as i64 {
            let p = get(&img, x, y);
            let is = |g: Col| p[0] as f64 == g[0] && p[1] as f64 == g[1];
            put(&mut out, x, y, if is(c::GLASS) || is(c::GLASS_LIT) { [255.0, 186.0, 96.0] } else { [0.0; 3] });
        }
    }
    out
}

/// houseArt: a deckhouse's side - a tarred sill, oiled oak clapboard, a blue fascia with an ochre bead.
pub fn house_art() -> Img {
    let b = bands::HOUSE;
    let s = GALLEON_TEX_SIZE;
    let mut img = picture(s, s);
    let row = |y: f64| row_at(y, b.y0, b.y1, s);
    let n = noise1(0xc71, s, s);
    let (sill, fascia) = (row(7.95), row(10.4));
    for y in fascia..sill {
        let kk = (sill - 1 - y) % 5;
        for x in 0..s as i64 {
            let mut col = mix(c::OAK, c::OAK_LIT, 0.45 * n(x as f64, y as f64));
            if kk == 0 {
                col = mix(col, [255.0; 3], 0.1);
            }
            if kk == 4 {
                col = mix(col, c::SEAM, 0.55);
            }
            put(&mut img, x, y, col);
        }
    }
    band(&mut img, sill, s as i64, c::TAR, 0xc72, 0.05);
    line(&mut img, sill, c::OAK_DARK);
    band(&mut img, 0, fascia, k::BLUE, 0xc73, 0.05);
    line(&mut img, fascia - 1, k::OCHRE);
    line(&mut img, fascia - 2, k::OCHRE_DARK);
    line(&mut img, 0, k::BLUE_DARK);
    for y in fascia..sill {
        put(&mut img, 0, y, c::OAK_DARK);
        put(&mut img, s as i64 - 1, y, c::OAK_DARK);
    }
    img
}

/// quarterRailArt: blue panels framed in ochre, two to a tile, under a black cap and over a black foot.
pub fn quarter_rail_art() -> Img {
    let b = bands::QUARTER_RAIL;
    let s = GALLEON_TEX_SIZE;
    let mut img = picture(s, s);
    let row = |y: f64| row_at(y, b.y0, b.y1, s);
    let sb = noise1(0xc81, s, s);
    let (cap, foot) = (row(9.45), row(8.12));
    let base = |x: f64, y: f64| mix(k::BLUE, k::BLUE_LIT, 0.3 * sb(x, y));
    let mut o = Planks::new(&img, 0xc82, &base);
    (o.y0, o.y1, o.ph, o.tone, o.seam_col) = (cap, foot, 8.0, 0.05, k::BLUE_DARK);
    planks(&mut img, o);
    band(&mut img, 0, cap, k::BLACK, 0xc83, 0.04);
    band(&mut img, foot, s as i64, k::BLACK, 0xc84, 0.04);
    line(&mut img, 0, k::BLACK_LIT);
    for px in [0i64, 32] {
        let (xa, xb, ya, yb) = (px + 3, px + 28, cap + 5, foot - 5);
        for x in xa..=xb {
            put(&mut img, x, ya, k::OCHRE_LIT);
            put(&mut img, x, yb, k::OCHRE_DARK);
        }
        for y in ya..=yb {
            put(&mut img, xa, y, k::OCHRE_LIT);
            put(&mut img, xb, y, k::OCHRE_DARK);
        }
        for x in xa + 2..=xb - 2 {
            put(&mut img, x, ya + 2, k::OCHRE_DARK);
            put(&mut img, x, yb - 2, k::OCHRE);
        }
        for y in ya + 2..=yb - 2 {
            put(&mut img, xa + 2, y, k::OCHRE_DARK);
            put(&mut img, xb - 2, y, k::OCHRE);
        }
    }
    img
}

/// roofArt: tarred plank laid down the slope.
pub fn roof_art() -> Img {
    let s = GALLEON_TEX_SIZE;
    let mut img = picture(s, s);
    let n = noise1(0xc91, s, s);
    let base = |x: f64, y: f64| mix(c::TAR, c::WALE, 0.5 + 0.5 * n(x, y));
    let mut o = Planks::new(&img, 0xc92, &base);
    (o.ph, o.len_min, o.len_max, o.tone, o.grain, o.seam_col, o.vertical) =
        (8.0, 30, 60, 0.1, 0.12, [14.0, 12.0, 11.0], true);
    planks(&mut img, o);
    img
}

/// carrackArt: every picture she wears, in record order.
pub fn carrack_art() -> Vec<(u32, Img)> {
    let mut out: Vec<(u32, Img)> = vec![
        (gtex::HULL_BOTTOM, hull_bottom_art()),
        (gtex::HULL_INNER, hull_inner_art()),
        (gtex::DECK, deck_art()),
        (gtex::TRIM, trim_art()),
        (gtex::SPAR, spar_art()),
        (gtex::IRON, iron_art()),
        (gtex::CANVAS, canvas_art()),
        (gtex::ROPE, rope_art()),
        (gtex::GILT, gilt_art()),
        (gtex::GRATE, grate_art()),
        (gtex::DOOR, door_art()),
        (gtex::BEAMS, beams_art()),
        (gtex::UNDER_DECK, under_deck_art()),
        (gtex::LID, lid_art(k::BLUE, k::BLUE_DARK)),
        (gtex::DARK, dark_art(k::BLUE, k::BLUE_LIT, [18.0, 26.0, 38.0], [26.0, 36.0, 52.0])),
    ];
    for (b, livery) in [(bands::HULL_SIDE, hull_side_livery()), (bands::TRANSOM, transom_livery())] {
        out.extend(b.recs.iter().enumerate().map(|(i, &r)| (r, livery_slice(&livery, i))));
    }
    out.extend([(tex::HOUSE0, house_art()), (tex::QUARTER_RAIL0, quarter_rail_art()), (tex::ROOF, roof_art())]);
    out.sort_by_key(|p| p.0);
    out
}

/// CARRACK_NIGHT: her transom gallery's night twins.
pub fn carrack_night() -> [(u32, u32); 2] {
    tex::TRANSOM.map(|r| (r, r + NIGHT_RECORD_OFFSET))
}

/// carrackGlow: a record's night glow (her transom gallery's glass alone, each slice its own cut), or None.
pub fn carrack_glow(record: u32) -> Option<Img> {
    let day = if record >= NIGHT_RECORD_OFFSET { record - NIGHT_RECORD_OFFSET } else { record };
    let k = tex::TRANSOM.iter().position(|&r| r == day)?;
    Some(livery_slice(&transom_glow_livery(), k))
}

/// Her stand-ins (registerCarrackArt's): every record of TEX and her gallery's night twins.
pub fn carrack_stand_ins(look: Option<&mut DfLook>) -> Vec<(u32, Img)> {
    ship_stand_ins(CARRACK_ARCHIVE, &RECORDS, &carrack_art(), &carrack_night(), carrack_glow, look)
}

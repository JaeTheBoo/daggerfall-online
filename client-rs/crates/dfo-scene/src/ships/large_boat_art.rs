//! `src/world/ships/largeBoatArt.js`: the large boat's own pictures, painted from numbers on fixed seeds under her own
//! pseudo-archive, every one 64 x 64. The pictures the fleet shares are the galleon's ([`super::galleon_art`]) under its
//! record numbers; her livery is her own - a working boat's, clinker-built: the tarred bottom, a white boot line, oiled
//! pine strakes each lapped over the one under it, a sea-green sheer strake with a white line under it and the black
//! gunwale; her transom carries the strakes round her stern with a carved ochre name board. The livery is one slice
//! over her height (keel to gunwale cap, the boat's frame).

use super::galleon_art::{
    beams_art, c, canvas_art, deck_art, door_art, galleon_dark_art, galleon_lid_art, gilt_art, grate_art,
    hull_bottom_art, hull_inner_art, iron_art, mix, paint_band, paint_noise, picture, planks, put, rope_art,
    ship_stand_ins, spar_art, tex as gtex, trim_art, under_deck_art, Col, Planks, GALLEON_TEX_SIZE,
};
use crate::df_look::DfLook;
use crate::makers::js::round;
use crate::sd::pixel_kit::Img;

/// Her pseudo-archive: past the carrack's 38141.
pub const LARGE_BOAT_ARCHIVE: u32 = 38171;
/// Her own records: her side's livery and her transom's.
pub const HULL_SIDE0: u32 = 0;
pub const TRANSOM0: u32 = 6;
/// Object.values(TEX), in the JS's key order: the galleon's shared records, then hers.
pub const RECORDS: [u32; 17] = [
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
    HULL_SIDE0,
    TRANSOM0,
];

/// Her side's livery spans these heights (her frame): her keel to her gunwale's cap, one slice.
pub const HULL_SIDE_Y0: f64 = -0.66;
pub const HULL_SIDE_Y1: f64 = 2.26;
/// A livery's metres a tile along her (its u alone): her side's and her transom's.
pub const LIVERY_TILE: [f64; 2] = [2.4, 0.0];

/// Her palette's own: the sheer strake's sea green, the boot line's white, her name board's ochre.
pub mod k {
    use super::Col;
    pub const GREEN: Col = [58.0, 92.0, 70.0];
    pub const GREEN_LIT: Col = [80.0, 120.0, 92.0];
    pub const GREEN_DARK: Col = [34.0, 58.0, 44.0];
    pub const WHITE: Col = [206.0, 200.0, 182.0];
    pub const OCHRE: Col = [176.0, 128.0, 48.0];
    pub const OCHRE_DARK: Col = [118.0, 82.0, 30.0];
    pub const BLACK: Col = [24.0, 22.0, 21.0];
    pub const BLACK_LIT: Col = [60.0, 56.0, 50.0];
}

fn row_of(y: f64) -> i64 {
    round(((HULL_SIDE_Y1 - y) / (HULL_SIDE_Y1 - HULL_SIDE_Y0)) * GALLEON_TEX_SIZE as f64) as i64
}

fn line(img: &mut Img, y: i64, col: Col) {
    for x in 0..img.width as i64 {
        put(img, x, y, col);
    }
}

/// Clinker strakes over rows y0..y1: each strake `h` rows, its butts staggered along it, its lower edge proud (lit) and
/// its shadow on the strake under it.
fn clinker(img: &mut Img, y0: i64, y1: i64, h: i64, seed: u32, base: Col) {
    let w = img.width as i64;
    let n = paint_noise(seed, w as f64, 64.0, 8, 8);
    for y in y0..y1 {
        let (kk, strake) = ((y1 - 1 - y) % h, (y1 - 1 - y).div_euclid(h));
        let butt = (strake * 23 + 11) % w;
        for x in 0..w {
            let mut col = mix(base, c::OAK_LIT, 0.25 * n(x as f64, y as f64));
            if kk == 0 {
                col = mix(col, [255.0; 3], 0.12); // the strake's lapped lower edge, catching the light
            }
            if kk == h - 1 {
                col = mix(col, c::SEAM, 0.6); // the shadow of the strake over it
            }
            if x == butt && kk > 0 && kk < h - 1 {
                col = c::SEAM; // its butt
            }
            put(img, x, y, col);
        }
    }
}

/// Her side: the tarred bottom, the white boot line, oiled pine clinker strakes, the green sheer strake with its white
/// line, the black gunwale.
pub fn hull_side_art() -> Img {
    let s = GALLEON_TEX_SIZE;
    let mut img = picture(s, s);
    let weed = paint_noise(0xb51, s as f64, s as f64, 8, 8);
    let wl = row_of(0.0) as f64;
    let bottom = |x: f64, y: f64| mix(c::TAR, c::WEED, (1.0 - (y - wl) / 16.0).max(0.0) * 0.8 * weed(x, y));
    let mut o = Planks::new(&img, 0xb52, &bottom);
    (o.y0, o.ph, o.tone, o.seam_col) = (row_of(-0.03), 6.0, 0.08, [18.0, 16.0, 14.0]);
    planks(&mut img, o);
    paint_band(&mut img, row_of(0.1), row_of(-0.03), k::WHITE, 0xb53, 0.04);
    let (sheer, cap) = (row_of(1.72), row_of(2.12));
    clinker(&mut img, sheer, row_of(0.1), 5, 0xb54, mix(c::PINE, c::OAK, 0.45));
    paint_band(&mut img, cap, sheer, k::GREEN, 0xb55, 0.06);
    line(&mut img, sheer, k::WHITE);
    line(&mut img, sheer - 1, k::GREEN_DARK);
    line(&mut img, cap, k::GREEN_LIT);
    paint_band(&mut img, 0, cap, k::BLACK, 0xb56, 0.04);
    line(&mut img, 0, k::BLACK_LIT);
    img
}

/// Her transom: her side's strakes round her stern, and a carved ochre name board on them.
pub fn transom_art() -> Img {
    let mut img = hull_side_art();
    let (y0, y1) = (row_of(1.55), row_of(1.2));
    for y in y0..=y1 {
        for x in 8..56 {
            let edge = y == y0 || y == y1 || x == 8 || x == 55;
            let col = if edge {
                k::OCHRE_DARK
            } else {
                mix(k::OCHRE, [230.0, 190.0, 110.0], ((x * 5 + y * 3) % 9) as f64 / 18.0)
            };
            put(&mut img, x, y, col);
        }
    }
    let ly = (y0 + y1) >> 1;
    for x in 12..52 {
        if x % 5 != 4 && (x * 11) % 7 > 1 {
            put(&mut img, x, ly, k::GREEN_DARK);
        }
    }
    img
}

/// Every picture she wears: (record, picture), in record order.
pub fn large_boat_art() -> Vec<(u32, Img)> {
    let mut out = vec![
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
        (gtex::LID, galleon_lid_art()),
        (gtex::DOOR, door_art()),
        (gtex::BEAMS, beams_art()),
        (gtex::DARK, galleon_dark_art()),
        (gtex::UNDER_DECK, under_deck_art()),
        (HULL_SIDE0, hull_side_art()),
        (TRANSOM0, transom_art()),
    ];
    out.sort_by_key(|p| p.0);
    out
}

/// Her stand-ins: every record of hers (she has no see-through glass).
pub fn large_boat_stand_ins(look: Option<&mut DfLook>) -> Vec<(u32, Img)> {
    ship_stand_ins(LARGE_BOAT_ARCHIVE, &RECORDS, &large_boat_art(), &[], |_| None, look)
}

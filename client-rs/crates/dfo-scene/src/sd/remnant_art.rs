//! src/world/superDungeon/sdRemnantArt.js: what the Remnant and its Echoes wear: the Echoes' gilt and silver plate, each Ending's light, and
//! the Remnant's own archive (its tells' atlas at each heat, the white heart, the husk, the back-dial's chapter ring,
//! its hand, the rib lamps, the rim lines and the Volley's gears forming).

use super::look::{SD_LIGHT, SD_RAMP};
use super::pixel_kit::{bayer, blend_rgb, image, palette_of, put, quantize, ramp, scale, step, texel_at, Rgb};
use super::realm_art::{realm_brass_art, Art};
use super::sky_art::{numeral_cell, numeral_width, SD_HOUR_NUMERALS};
use crate::makers::js::round;

/// src/net/superDungeon/sdMarks.js SD_ENDINGS (the rule thread's): each Ending's id and light, in their order.
pub const SD_ENDINGS: [(&str, [f64; 3]); 6] = [
    ("daggerfall", [0.75, 0.82, 1.0]),
    ("sentinel", [1.0, 0.62, 0.22]),
    ("wayrest", [0.55, 0.9, 1.0]),
    ("orsinium", [0.62, 1.0, 0.3]),
    ("underking", [0.78, 0.5, 1.0]),
    ("blades", [1.0, 0.36, 0.26]),
];

pub const SD_REMNANT_GOLD_RECORD: u32 = 23;
pub const SD_REMNANT_SILVER_RECORD: u32 = 24;

/// SD_REMNANT_ENDING_RECORD: an Ending's light's record, by its id (25 onward).
pub fn ending_record(id: &str) -> Option<u32> {
    SD_ENDINGS.iter().position(|e| e.0 == id).map(|k| 25 + k as u32)
}

pub const SD_REMNANT_ART_SIZE: usize = 64;
pub const SD_ENDING_ART_SIZE: usize = 16;

/// A metal of the body: the Hour's brass, or an Echo's gilt or silver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metal {
    Brass,
    Gold,
    Silver,
}

/// SD_ECHO_METALS: (plate, seam, glow).
fn echo_metal(m: Metal) -> (Rgb, Rgb, Rgb) {
    match m {
        Metal::Silver => ([200, 206, 214], [96, 102, 112], [90, 96, 110]),
        _ => ([226, 176, 64], [120, 84, 24], [120, 90, 30]),
    }
}

/// echoMetalArt: a metal's plate in four panels a side, seams, rivets, a grain (gold or silver).
pub fn echo_metal_art(metal: Metal) -> Art {
    let (plate, seam, glow) = echo_metal(metal);
    let s = SD_REMNANT_ART_SIZE;
    let p = s / 4;
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    for y in 0..s {
        for x in 0..s {
            let (px, py) = (x % p, y % p);
            let is_seam = px == 0 || py == 0;
            let rivet = (px == 3 || px == p - 3) && (py == 3 || py == p - 3);
            let grain = 0.92 + 0.08 * crate::makers::js::sin((x as f64 * 0.7 + y as f64 * 0.13) * 1.7);
            let c = if is_seam {
                seam
            } else if rivet {
                scale(plate, 1.15)
            } else {
                scale(plate, grain)
            };
            put(&mut albedo, x as f64, y as f64, c);
            put(&mut emission, x as f64, y as f64, if is_seam { [0, 0, 0] } else { glow });
        }
    }
    Art { albedo, emission }
}

/// rgb8: a linear colour clamped to 0..1 and taken to bytes.
pub fn rgb8(c: [f64; 3]) -> Rgb {
    c.map(|v| round(v.clamp(0.0, 1.0) * 255.0) as u8)
}

/// endingLightArt: a flat picture of a light, as much again its own light.
pub fn ending_light_art(light: [f64; 3]) -> Art {
    let s = SD_ENDING_ART_SIZE;
    let rgb = rgb8(light);
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    for y in 0..s {
        for x in 0..s {
            put(&mut albedo, x as f64, y as f64, rgb);
            put(&mut emission, x as f64, y as f64, rgb);
        }
    }
    Art { albedo, emission }
}

/// remnantArt: the Echoes' metals and every Ending's light, by record.
pub fn remnant_art() -> Vec<(u32, Art)> {
    let mut out = vec![
        (SD_REMNANT_GOLD_RECORD, echo_metal_art(Metal::Gold)),
        (SD_REMNANT_SILVER_RECORD, echo_metal_art(Metal::Silver)),
    ];
    for (k, e) in SD_ENDINGS.iter().enumerate() {
        out.push((25 + k as u32, ending_light_art(e.1)));
    }
    out
}

pub const SD_REMNANT_ARCHIVE: u32 = 38155;

/// SD_REMNANT_TELL_RECORD: a metal's tells' atlas off, mid and hot.
pub fn tell_record(m: Metal) -> [u32; 3] {
    match m {
        Metal::Brass => [100, 101, 102],
        Metal::Gold => [103, 104, 105],
        Metal::Silver => [106, 107, 108],
    }
}
pub const SD_REMNANT_WHITE_RECORD: [u32; 2] = [109, 110];
pub const SD_REMNANT_HUSK_RECORD: u32 = 111;

/// SD_REMNANT_DIAL_RECORD.
pub fn dial_record(m: Metal) -> u32 {
    match m {
        Metal::Brass => 112,
        Metal::Gold => 113,
        Metal::Silver => 114,
    }
}

/// The dial hand's looks, in SD_REMNANT_HAND_RECORD's order (records 115..119).
pub const HAND_LOOKS: [&str; 5] = ["cold", "ember", "gold", "silver", "white"];
pub const SD_REMNANT_HAND_COLD_RECORD: u32 = 115;
/// SD_REMNANT_LAMP_RECORD: the lamps' strip with n lit, records 120..128.
pub const SD_REMNANT_LAMP_RECORD: [u32; 9] = [120, 121, 122, 123, 124, 125, 126, 127, 128];

/// SD_REMNANT_RIM_RECORD.
pub fn rim_record(m: Metal) -> u32 {
    match m {
        Metal::Brass => 129,
        Metal::Gold => 130,
        Metal::Silver => 131,
    }
}
pub const SD_DIAL_RIM_GLOW: f64 = 0.3;
pub const SD_REMNANT_GATHER_RECORD: u32 = 132;
pub const SD_GATHER_GLOW: f64 = 0.8;
pub const SD_TELL_ART_SIZE: usize = 64;

/// A region of the tell atlas: its key and [x0, y0, w, h] (row 0 is v 0).
pub type Region = (&'static str, [f64; 4]);
/// SD_TELL_REGION, in its order.
pub const SD_TELL_REGION: [Region; 4] = [
    ("sole", [0.0, 0.0, 32.0, 32.0]),
    ("fist", [32.0, 0.0, 32.0, 32.0]),
    ("blade", [0.0, 32.0, 64.0, 16.0]),
    ("rib", [0.0, 48.0, 64.0, 16.0]),
];

/// A region's cell by its key.
pub fn tell_region(key: &str) -> [f64; 4] {
    SD_TELL_REGION.iter().find(|r| r.0 == key).expect("a tell region").1
}

pub const SD_BLADE_MID: f64 = 0.5;
pub const SD_BLADE_FRONT: f64 = 0.125;
pub const SD_TELL_GLOW: [f64; 3] = [0.0, 0.55, 1.0];
/// SD_DIAL_ART (w, h) and SD_LAMP_ART (w, h).
pub const SD_DIAL_ART: (usize, usize) = (256, 16);
pub const SD_LAMP_ART: (usize, usize) = (32, 4);

/// The blows' colours (src/scenes/superDungeon/sdRemnantBlows.js SD_BLOW_COLOR's shape, linear).
#[derive(Clone, Copy, Debug)]
pub struct BlowColors {
    pub stomp: [f64; 3],
    pub hand: [f64; 3],
    pub volley: [f64; 3],
    pub pulse: [f64; 3],
    pub reset: [f64; 3],
    pub end: [f64; 3],
}

impl BlowColors {
    /// SD_TELL_BLOW: the blow each region tells.
    fn of_region(&self, key: &str) -> [f64; 3] {
        match key {
            "sole" => self.stomp,
            "fist" => self.volley,
            "blade" => self.hand,
            _ => self.pulse,
        }
    }
}

fn metal_base(metal: Metal) -> Art {
    if metal == Metal::Brass {
        realm_brass_art(0x5d51)
    } else {
        echo_metal_art(metal)
    }
}

fn tell_feature(key: &str, lx: f64, ly: f64, w: f64, h: f64) -> bool {
    match key {
        "sole" => lx % 8.0 < 2.0 || ly % 8.0 < 2.0,
        "fist" => ly % 8.0 < 2.0 || lx < 2.0 || lx >= w - 2.0,
        "blade" => (ly >= h / 2.0 - 2.0 && ly < h / 2.0 + 2.0) || ly < 2.0 || ly >= h - 2.0,
        _ => ly >= h / 2.0 - 2.0 && ly < h / 2.0 + 2.0,
    }
}

/// tellLit: how much of region `key` a heat lights at (lx, ly): 0 none, 1 its glow, 2 its core.
pub fn tell_lit(key: &str, heat: u32, lx: f64, ly: f64, w: f64, h: f64) -> u32 {
    if heat == 0 {
        return 0;
    }
    let feature = tell_feature(key, lx, ly, w, h);
    if heat >= 2 {
        return if feature { 2 } else { 1 };
    }
    if key == "blade" {
        let a = (lx + 0.5) / w;
        let from = 1.0 - SD_BLADE_MID;
        if a < from - SD_BLADE_FRONT || (a < from && (from - a) / SD_BLADE_FRONT > bayer(lx, ly)) {
            return 0;
        }
        return 1;
    }
    u32::from(feature)
}

/// remnantTellArt: the tell atlas of `metal` at `heat` (0 off, 1 mid, 2 hot) over `base` (the metal's own picture).
pub fn remnant_tell_art(metal: Metal, heat: u32, colors: &BlowColors, base: &Art) -> Art {
    let s = SD_TELL_ART_SIZE;
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    let mut palette =
        if metal == Metal::Brass { palette_of(&[&SD_RAMP.brass, &SD_RAMP.verdigris]) } else { Vec::new() };
    let mut seen = std::collections::HashSet::new();
    for y in 0..s {
        for x in 0..s {
            let (xf, yf) = (x as f64, y as f64);
            let c = texel_at(&base.albedo, xf, yf);
            put(&mut albedo, xf, yf, c);
            put(&mut emission, xf, yf, texel_at(&base.emission, xf, yf));
            if metal != Metal::Brass && seen.insert(c) {
                palette.push(c);
            }
        }
    }
    let bright = if metal == Metal::Silver { SD_RAMP.silver[4] } else { SD_RAMP.brass[5] };
    for (key, [x0, y0, w, h]) in SD_TELL_REGION {
        let hue = rgb8(colors.of_region(key));
        let steps = [blend_rgb(bright, hue, 0.45), blend_rgb(bright, hue, 0.8), hue];
        palette.extend_from_slice(&steps);
        for i in 0..5 {
            let m = if metal == Metal::Silver { SD_RAMP.silver[i] } else { SD_RAMP.brass[i] };
            palette.push(blend_rgb(m, [0, 0, 0], 0.35));
        }
        for ly in 0..h as i64 {
            for lx in 0..w as i64 {
                let (lx, ly) = (lx as f64, ly as f64);
                let (x, y) = (x0 + lx, y0 + ly);
                if tell_feature(key, lx, ly, w, h) {
                    let c = blend_rgb(texel_at(&albedo, x, y), [0, 0, 0], 0.35);
                    put(&mut albedo, x, y, c);
                }
                let lit = tell_lit(key, heat, lx, ly, w, h);
                if lit == 0 {
                    continue;
                }
                put(
                    &mut albedo,
                    x,
                    y,
                    steps[if lit == 2 {
                        2
                    } else if heat >= 2 {
                        1
                    } else {
                        0
                    }],
                );
                let k = SD_TELL_GLOW[heat as usize] * if lit == 2 { 1.0 } else { 0.7 };
                put(&mut emission, x, y, scale(hue, k));
            }
        }
    }
    quantize(&mut albedo, &palette);
    Art { albedo, emission }
}

/// remnantHuskArt: the cage's husk once its heart is torn out: dark glass, a dull verdigris glint.
pub fn remnant_husk_art() -> Art {
    let s = SD_ENDING_ART_SIZE;
    let (mut albedo, emission) = (image(s, s), image(s, s));
    for y in 0..s {
        for x in 0..s {
            let (xf, yf) = (x as f64, y as f64);
            let c = if (x + y) % 7 == 0 {
                step(&SD_RAMP.verdigris, 1.0)
            } else {
                ramp(&SD_RAMP.void, 0.15 + (0.35 * ((x * 5 + y * 3) % 8) as f64) / 8.0, xf, yf)
            };
            put(&mut albedo, xf, yf, c);
        }
    }
    Art { albedo, emission }
}

fn metal_ramp(metal: Metal) -> &'static [Rgb] {
    if metal == Metal::Silver {
        &SD_RAMP.silver
    } else {
        &SD_RAMP.brass
    }
}

/// remnantDialArt: the back-dial's chapter ring in `metal`, the twelve hours in the sky's glyphs.
pub fn remnant_dial_art(metal: Metal) -> Art {
    let (w, h) = SD_DIAL_ART;
    let (mut albedo, emission) = (image(w, h), image(w, h));
    let (m, b) = (metal_ramp(metal), &SD_RAMP.basalt[..]);
    for y in 0..h {
        for x in 0..w {
            let (xf, yf) = (x as f64, y as f64);
            let rim = y < 2 || y >= h - 2;
            let c = if rim {
                step(m, if y == 0 || y == h - 1 { 1.0 } else { 4.0 })
            } else {
                ramp(b, 0.3 + (0.25 * ((x * 7) % 5) as f64) / 5.0, xf, yf)
            };
            put(&mut albedo, xf, yf, c);
        }
    }
    for mi in 0..60 {
        let x = round((mi as f64 / 60.0) * w as f64);
        for y in h - 4..h - 2 {
            put(&mut albedo, x, y as f64, step(m, if mi % 5 != 0 { 2.0 } else { 4.0 }));
        }
    }
    for (k, s) in SD_HOUR_NUMERALS.iter().enumerate() {
        let cx = round((k as f64 / 12.0) * w as f64) as i64;
        let wd = numeral_width(s);
        let left = cx - wd.div_euclid(2);
        for cy in 0..7 {
            for c in 0..wd {
                if numeral_cell(s, c, cy) {
                    put(&mut albedo, (left + c) as f64, (h as i64 - 6 - cy) as f64, step(m, 4.0));
                }
            }
        }
    }
    quantize(&mut albedo, &palette_of(&[m, b]));
    Art { albedo, emission }
}

/// remnantRimArt: the dial's rim line in `metal`, its light SD_DIAL_RIM_GLOW of it.
pub fn remnant_rim_art(metal: Metal) -> Art {
    let s = SD_ENDING_ART_SIZE;
    let m = metal_ramp(metal);
    let top = (m.len() - 1) as f64;
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    for y in 0..s {
        for x in 0..s {
            let i = if y % 4 == 3 { top - 2.0 } else { top - ((x + y) % 2) as f64 };
            let c = step(m, i);
            put(&mut albedo, x as f64, y as f64, c);
            put(&mut emission, x as f64, y as f64, scale(c, SD_DIAL_RIM_GLOW));
        }
    }
    Art { albedo, emission }
}

/// remnantGatherArt: the Volley's gears forming, bright brass heated toward `color`.
pub fn remnant_gather_art(color: [f64; 3]) -> Art {
    let s = SD_ENDING_ART_SIZE;
    let hue = rgb8(color);
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    for y in 0..s {
        for x in 0..s {
            let edge = y % 4 == 0;
            let c = blend_rgb(step(&SD_RAMP.brass, if edge { 5.0 } else { 4.0 }), hue, if edge { 0.5 } else { 0.7 });
            put(&mut albedo, x as f64, y as f64, c);
            put(&mut emission, x as f64, y as f64, scale(hue, SD_GATHER_GLOW * if edge { 1.0 } else { 0.8 }));
        }
    }
    Art { albedo, emission }
}

/// remnantHandArt: the dial's hand by its look (HAND_LOOKS): cold, or lit in the light it means.
pub fn remnant_hand_art(look: &str) -> Art {
    let s = SD_ENDING_ART_SIZE;
    let (mut albedo, mut emission) = (image(s, s), image(s, s));
    let lit = match look {
        "ember" => Some(SD_LIGHT.ember),
        "gold" => Some(SD_LIGHT.gold),
        "silver" => Some(SD_LIGHT.moon),
        "white" => Some(SD_LIGHT.moment),
        _ => None,
    };
    for y in 0..s {
        for x in 0..s {
            let (xf, yf) = (x as f64, y as f64);
            let edge = x == 0 || x == s - 1;
            let Some(l) = lit else {
                put(&mut albedo, xf, yf, step(&SD_RAMP.brass, if edge { 3.0 } else { 1.0 }));
                continue;
            };
            let c = rgb8(l);
            put(&mut albedo, xf, yf, if edge { blend_rgb(c, [255, 255, 255], 0.4) } else { c });
            put(&mut emission, xf, yf, scale(c, if edge { 1.0 } else { 0.85 }));
        }
    }
    Art { albedo, emission }
}

/// remnantLampArt: the rib lamps' strip with `n` lit.
pub fn remnant_lamp_art(n: usize) -> Art {
    let (w, h) = SD_LAMP_ART;
    let (mut albedo, mut emission) = (image(w, h), image(w, h));
    let c = rgb8(SD_LIGHT.mantella);
    let cw = w / 8;
    for y in 0..h {
        for x in 0..w {
            let (xf, yf) = (x as f64, y as f64);
            let glint = x % cw == 1 && y == 1;
            if x / cw < n {
                put(&mut albedo, xf, yf, if glint { [230, 255, 240] } else { c });
                put(&mut emission, xf, yf, if glint { c } else { scale(c, 0.9) });
            } else {
                put(&mut albedo, xf, yf, if glint { step(&SD_RAMP.verdigris, 3.0) } else { step(&SD_RAMP.void, 2.0) });
            }
        }
    }
    Art { albedo, emission }
}

/// remnantLookArt: every picture of the Remnant's own archive, by record.
pub fn remnant_look_art(colors: &BlowColors) -> Vec<(u32, Art)> {
    let mut out = Vec::new();
    for metal in [Metal::Brass, Metal::Gold, Metal::Silver] {
        let base = metal_base(metal);
        for (heat, rec) in tell_record(metal).into_iter().enumerate() {
            out.push((rec, remnant_tell_art(metal, heat as u32, colors, &base)));
        }
    }
    out.push((SD_REMNANT_WHITE_RECORD[0], ending_light_art(colors.reset)));
    out.push((SD_REMNANT_WHITE_RECORD[1], ending_light_art(SD_LIGHT.moment)));
    out.push((SD_REMNANT_HUSK_RECORD, remnant_husk_art()));
    for metal in [Metal::Brass, Metal::Gold, Metal::Silver] {
        out.push((dial_record(metal), remnant_dial_art(metal)));
    }
    for (k, look) in HAND_LOOKS.iter().enumerate() {
        out.push((SD_REMNANT_HAND_COLD_RECORD + k as u32, remnant_hand_art(look)));
    }
    for (n, rec) in SD_REMNANT_LAMP_RECORD.iter().enumerate() {
        out.push((*rec, remnant_lamp_art(n)));
    }
    for metal in [Metal::Brass, Metal::Gold, Metal::Silver] {
        out.push((rim_record(metal), remnant_rim_art(metal)));
    }
    out.push((SD_REMNANT_GATHER_RECORD, remnant_gather_art(colors.volley)));
    out
}

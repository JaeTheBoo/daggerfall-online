//! The sprite on screen (src/player/eyeOfTheBeholder/eotbSprite.js): the frame's key, its world size and offset, the
//! rider's spare mask and the row mirror. Loading and decoding the PNGs are the host's.

use super::billboard::{sprite_key, state_for, table_archive, table_base};
use super::rider_masks::{base64_decode, rider_masks};
use serde_json::Value;
use std::sync::OnceLock;

/// Metres per texture pixel on foot, and riding or in beast form.
pub const SIZE_ON_FOOT: f64 = 0.019;
pub const SIZE_RIDING_OR_TRANSFORMED: f64 = 0.029;

pub fn size_mod(riding: bool, transformed: bool, scale: f64) -> f64 {
    (if riding || transformed { SIZE_RIDING_OR_TRANSFORMED } else { SIZE_ON_FOOT }) * scale
}

fn sprite_info() -> &'static Value {
    static INFO: OnceLock<Value> = OnceLock::new();
    INFO.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../../vendor/eye-of-the-beholder/spriteInfo.json"))
            .expect("spriteInfo.json parses")
    })
}

/// The mod's XML rect for a record: scale, and the offset in metres (x along the view's right, y up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteOffset {
    pub scale: f64,
    pub x: f64,
    pub y: f64,
}

/// `class_scale` is src/player/classSkins.js `classRecordScale(archive, record)` (1 for the mod's own sets).
pub fn sprite_offset(archive: i32, record: i32, class_scale: f64) -> SpriteOffset {
    let info = sprite_info();
    let o = &info["offsets"][format!("{archive}_{record}-0")];
    let src = if o.is_object() { o } else { &info["default"] };
    let num = |k: &str, d: f64| src[k].as_f64().unwrap_or(d);
    let xml = SpriteOffset { scale: num("scale", 1.0), x: num("x", 0.0), y: num("y", 0.0) };
    let s = sprite_art_scale(archive, record, class_scale);
    if s == 1.0 {
        xml
    } else {
        SpriteOffset { scale: xml.scale * s, ..xml }
    }
}

pub fn sprite_art_scale(archive: i32, record: i32, class_scale: f64) -> f64 {
    class_scale * eotb_record_scale(archive, record)
}

/// Set 10's spell sheets are drawn small (80 pixels against the idle's 110), so they get that scale back.
pub fn eotb_record_scale(archive: i32, record: i32) -> f64 {
    if archive == 112374 && (45..=59).contains(&record) {
        80.0 / 110.0
    } else {
        1.0
    }
}

/// The billboard's world size in metres: the pixels over the XML scale, times `size_mod`.
pub fn sprite_size(w: f64, h: f64, size_mod: f64, xml_scale: f64) -> (f64, f64) {
    ((w / xml_scale) * size_mod, (h / xml_scale) * size_mod)
}

/// The look a table is drawn in: the on-foot and mount sets, the beast type and the horse's look code.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    pub on_foot: i32,
    pub on_horse: i32,
    pub lycanthropy: i32,
    /// src/systems/horse/horseCoats.js `horseLookCode`, already canonical; 0 the bay as drawn.
    pub horse: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sprite {
    pub archive: i32,
    pub record: i32,
    pub frame: i32,
    pub mirror: bool,
    pub key: String,
    /// The renderer's cache name: a mirrored or dyed copy is its own pixels.
    pub rec: String,
    pub horse: u64,
    /// Which of the five views (0 the front, 2 the side, 4 the back).
    pub view: i32,
}

/// The sprite one state wants this frame. `flip` is a second mirror laid over the wheel's; two cancel.
// shortcut: class skins and worn armour (src/player/classSkins.js, src/player/eyeOfTheBeholder/layeredArmor.js) are not ported; the host picks those sprites
// before it falls back here. Port them when the Rust host draws class skins or worn armour.
pub fn sprite_for(table: &str, orientation: i32, frame: i32, look: &Look, flip: bool) -> Option<Sprite> {
    let st = state_for(table, orientation)?;
    let mirror = st.mirror != flip;
    let archive = table_archive(table, look.on_foot, look.on_horse, look.lycanthropy);
    let horse = if table.ends_with("Horse") { look.horse } else { 0 };
    let suffix = if horse != 0 { format!("~{horse}") } else { String::new() };
    Some(Sprite {
        archive,
        record: st.record,
        frame,
        mirror,
        key: sprite_key(archive, st.record, frame),
        rec: format!("{}-{frame}{}{suffix}", st.record, if mirror { "m" } else { "" }),
        horse,
        view: st.record - table_base(table).unwrap_or(0),
    })
}

/// A picture's rider as the dye's spare, bottom row first: 1 a pixel of the rider. `None` for a picture the masks do
/// not hold, or hold at another size.
pub fn rider_spare_of(key: &str, width: usize, height: usize) -> Option<Vec<u8>> {
    rider_spare_from(rider_masks().get(key)?, width, height)
}

pub fn rider_spare_from(m: &str, width: usize, height: usize) -> Option<Vec<u8>> {
    let (size, runs) = m.split_once(':')?;
    let (w, h) = size.split_once('x')?;
    let (w, h): (usize, usize) = (w.parse().ok()?, h.parse().ok()?);
    if w != width || h != height {
        return None;
    }
    let bin = base64_decode(runs)?;
    let mut out = vec![0u8; w * h];
    let (mut i, mut his, mut b) = (0usize, false, 0usize);
    while b < bin.len() {
        let (mut run, mut shift) = (0usize, 0u32);
        loop {
            let c = bin[b];
            b += 1;
            run += ((c & 127) as usize) << shift;
            shift += 7;
            if c & 128 == 0 || b >= bin.len() {
                break;
            }
        }
        if his {
            for k in i..(i + run).min(w * h) {
                let x = k % w;
                out[(h - 1 - (k - x) / w) * w + x] = 1;
            }
        }
        i += run;
        his = !his;
    }
    Some(out)
}

/// Every sprite key one table needs at a frame, first-seen order, no repeats.
pub fn table_keys(table: &str, frame: i32, look: &Look) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for o in 0..super::billboard::ORIENTATIONS {
        if let Some(s) = sprite_for(table, o, frame, look, false) {
            if !out.contains(&s.key) {
                out.push(s.key);
            }
        }
    }
    out
}

/// Mirror a picture row by row.
pub fn flip_rows(colors: &[u32], w: usize, h: usize) -> Vec<u32> {
    let mut out = vec![0u32; colors.len()];
    for y in 0..h {
        for x in 0..w {
            out[y * w + (w - 1 - x)] = colors[y * w + x];
        }
    }
    out
}

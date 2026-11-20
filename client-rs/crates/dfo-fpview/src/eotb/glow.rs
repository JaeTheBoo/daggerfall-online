//! A weapon's glow on an Eye Of The Beholder sprite (src/player/eyeOfTheBeholder/eotbGlow.js): on the weapon on its
//! back while sheathed, and while drawn round the weapon in a worn-armour body's hand (its own px, LAYERED-GLOW), else
//! round the whole sprite. The look is the weapon glow's own law (dfo-powers `staff::glow`); the outline is the
//! renderer's billboard glow. Uploading and drawing are the host's.

/// The renderer record suffix of a worn-armour sprite's weapon picture, and a pair's second weapon's.
pub const HELD_SUFFIX: &str = "#w";
pub const OFF_SUFFIX: &str = "#o";
/// How long a frame drawn before its weapon's picture came stands before it is decoded again.
pub const PICTURE_RETRY_MS: f64 = 5000.0;

/// One glow drawn on a sprite this frame: its picture's renderer key and look, its quad as the billboard stands.
#[derive(Clone, Debug, PartialEq)]
pub struct SpriteGlow<G> {
    pub owner: Option<String>,
    pub key: String,
    pub archive: String,
    pub record: String,
    pub glow: Option<G>,
    pub origin: [f64; 3],
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub w: f64,
    pub h: f64,
    pub art: [f64; 2],
}

impl<G> SpriteGlow<G> {
    /// createSpriteGlow: an empty glow for `owner`.
    pub fn new(owner: Option<&str>) -> Self {
        SpriteGlow {
            owner: owner.map(str::to_string),
            key: String::new(),
            archive: String::new(),
            record: String::new(),
            glow: None,
            origin: [0.0; 3],
            right: [1.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            w: 0.0,
            h: 0.0,
            art: [0.0, 0.0],
        }
    }

    /// setSpriteGlow: the texture (its key rewritten only when it changes), the spec, the quad and its cells.
    #[allow(clippy::too_many_arguments)]
    pub fn set(
        &mut self,
        archive: &str,
        record: &str,
        glow: G,
        origin: [f64; 3],
        right: [f64; 3],
        up: [f64; 3],
        w: f64,
        h: f64,
        cells: [f64; 2],
    ) -> &mut Self {
        if self.archive != archive || self.record != record {
            self.archive = archive.to_string();
            self.record = record.to_string();
            self.key = format!("{archive}_{record}");
        }
        self.glow = Some(glow);
        (self.origin, self.right, self.up, self.w, self.h, self.art) = (origin, right, up, w, h, cells);
        self
    }
}

/// A worn-armour picture's weapon px as uploaded: `held` the compose's mask (top row first; `part` 1 the line's
/// weapon, 2 a pair's second), `colors` the upload (row 0 the bottom, mirrored as `mirror` says). (indices, colours),
/// or None for a picture with no weapon of its own.
pub fn held_glow_px(
    colors: &[u32],
    held: Option<&[u8]>,
    w: usize,
    h: usize,
    mirror: bool,
    part: u8,
) -> Option<(Vec<u32>, Vec<u32>)> {
    let held = held.filter(|m| m.len() == w * h)?;
    let mut idx = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if held[y * w + x] == part {
                idx.push(((h - 1 - y) * w + if mirror { w - 1 - x } else { x }) as u32);
            }
        }
    }
    let col = idx.iter().map(|&i| colors[i as usize]).collect();
    Some((idx, col))
}

/// The weapon's own picture to upload (only its px, the rest clear), from held_glow_px's answer.
pub fn held_glow_picture(idx: &[u32], col: &[u32], w: usize, h: usize) -> Vec<u32> {
    let mut colors = vec![0u32; w * h];
    for (i, c) in idx.iter().zip(col) {
        colors[*i as usize] = *c;
    }
    colors
}

/// The record a hand glow outlines: the sprite's record and HELD_SUFFIX; "" where the frame shows none of its weapon;
/// None where the picture has no weapon of its own (the whole sprite glows).
pub fn held_glow_record(rec: &str, held: Option<&[u32]>, suffix: &str) -> Option<String> {
    let idx = held?;
    Some(if idx.is_empty() { String::new() } else { format!("{rec}{suffix}") })
}

/// The renderer keys a sprite's weapon pictures go under, to let go with the sprite's.
pub fn held_keys(key: &str) -> [String; 2] {
    [format!("{key}{HELD_SUFFIX}"), format!("{key}{OFF_SUFFIX}")]
}

//! What lies or hangs in the world beside the mobiles: a foe's corpse (scenes/corpseMarker.js), a hit's blood splash
//! (hitEffects.js), the Light effect's candle (magicCandle.js), the beams over good finds (lootLines.js) and a dropped
//! torch's look (droppedTorches.js). Each answer is a flat to batch or a light to add; whether a body has loot, what a
//! find holds or whether a torch burns a foe is the rule crates' (dfo-items, dfo-combat).

use dfo_render::{BillboardBatch, PointLight, TexKey};

/// One flat to draw: its picture and where its base stands (the renderer bottom-anchors a flat on its base).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flat {
    pub tex: TexKey,
    pub base: [f32; 3],
}

/// Gathers flats into the renderer's batches, one a picture, keeping the first-seen order. `size` answers a
/// picture's world size [w, h] (dfo-scene's billboard_size off the record); a picture with no size is left out.
pub fn batch_flats(flats: &[Flat], mut size: impl FnMut(TexKey) -> Option<[f32; 2]>) -> Vec<BillboardBatch> {
    let mut out: Vec<BillboardBatch> = Vec::new();
    for f in flats {
        if let Some(b) = out.iter_mut().find(|b| b.texture == f.tex) {
            b.bases.push(f.base);
        } else if let Some(s) = size(f.tex) {
            out.push(BillboardBatch { texture: f.tex, size: s, bases: vec![f.base] });
        }
    }
    out
}

// ---- corpses ----

/// corpseTextureOf: the body a dead mobile leaves, from its MobileTypes row (no row in the table carries a female
/// corpse of its own, so both genders lie the same). `None` for a mobile with no corpse.
pub fn corpse_texture(mobile_type: u16) -> Option<TexKey> {
    let c = dfo_mobiles::basics(mobile_type)?.corpse_texture?;
    Some(TexKey::new(c.archive, c.record, 0))
}

/// mintCorpseMarker's flat: the corpse at the ground under the feet (the caller lands `ground` on its collider, as
/// FindGroundPosition does). An animated corpse record's later frames are the caller's clock.
pub fn corpse_flat(mobile_type: u16, ground: [f32; 3]) -> Option<Flat> {
    Some(Flat { tex: corpse_texture(mobile_type)?, base: ground })
}

// ---- dropped loot piles ----

/// DaggerfallLootDataTables.randomTreasureArchive and randomTreasureIconIndices: a dropped pile's picture.
pub const RANDOM_TREASURE_ARCHIVE: u16 = 216;
pub const RANDOM_TREASURE_ICONS: [u16; 20] =
    [0, 20, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 37, 43, 44, 45, 46, 47];

/// The line over my remains in the open zone (droppedLoot.js WILD_MINE_MARK): red, tall, pulsing, twice a find's
/// reach.
pub const WILD_MINE_MARK: FindMark =
    FindMark { colour: [0.95, 0.24, 0.16], height: Some(9.0), pulse: true, reach: Some(80.0) };

/// A dropped pile's flat: `icon` the index into RANDOM_TREASURE_ICONS that the pile's record names (the server's
/// pick, as the pile's record carries it), at the ground under the feet (containerDropPos).
pub fn pile_flat(icon: usize, ground: [f32; 3]) -> Option<Flat> {
    Some(Flat { tex: TexKey::new(RANDOM_TREASURE_ARCHIVE, *RANDOM_TREASURE_ICONS.get(icon)?, 0), base: ground })
}

// ---- blood and impacts ----

pub const BLOOD_ARCHIVE: u16 = 380;
pub const BLOOD_FPS: f64 = 10.0;
pub const IMPACT_RECORD: u16 = 1;
pub const SPARKLES_RECORD: u16 = 3;
pub const FORWARD_NUDGE: f64 = 0.02;

/// bloodCentre: where a splash plays on a body, a little above its middle.
pub fn blood_centre(feet: [f64; 3], height: f64) -> [f64; 3] {
    [feet[0], feet[1] + height / 2.0 + height / 8.0, feet[2]]
}

/// A splash's flat: `record` the foe's blood index (or SPARKLES_RECORD), at `pos` nudged along `facing`, stood by
/// its centre (rmbFlats centredBase: half the flat's height under it). Frame 0; the splash's later frames run at
/// BLOOD_FPS on the caller's clock.
pub fn splash_flat(record: u16, pos: [f64; 3], facing: Option<[f64; 3]>, height: f64) -> Flat {
    let mut at = pos;
    if let Some(f) = facing {
        for i in 0..3 {
            at[i] += f[i] * FORWARD_NUDGE;
        }
    }
    Flat {
        tex: TexKey::new(BLOOD_ARCHIVE, record, 0),
        base: [at[0] as f32, (at[1] - height / 2.0) as f32, at[2] as f32],
    }
}

// ---- the magic candle ----

/// LIGHTS_ARCHIVE (world/city/cityLights.js).
pub const CANDLE_ARCHIVE: u16 = 210;
pub const CANDLE_RECORD: u16 = 3;
pub const CANDLE_DISTANCE: f64 = 1.4;
pub const CANDLE_HEIGHT_FRACTION: f64 = 0.25;
pub const CANDLE_RANGE: f64 = 15.0;
pub const CANDLE_JITTER_RADIUS: f64 = 0.125;
pub const CANDLE_MOVE_SPEED: f64 = 8.0;

/// candleBase: 1.4 ahead of the player's centre (feet + half the height), a quarter of the height up.
pub fn candle_base(feet: [f64; 3], height: f64, forward: Option<[f64; 3]>) -> [f64; 3] {
    let f = forward.unwrap_or([0.0, 0.0, 1.0]);
    [
        feet[0] + f[0] * CANDLE_DISTANCE,
        feet[1] + f[1] * CANDLE_DISTANCE + height / 2.0 + height * CANDLE_HEIGHT_FRACTION,
        feet[2] + f[2] * CANDLE_DISTANCE,
    ]
}

/// Random.insideUnitSphere by rejection, on the caller's rolls (each in [0, 1)).
pub fn inside_unit_sphere(rolls: &mut impl FnMut() -> f64) -> [f64; 3] {
    for _ in 0..32 {
        let (x, y, z) = (rolls() * 2.0 - 1.0, rolls() * 2.0 - 1.0, rolls() * 2.0 - 1.0);
        if x * x + y * y + z * z <= 1.0 {
            return [x, y, z];
        }
    }
    [0.0; 3]
}

/// MagicCandleBehaviour's wobble: a lerp toward a jittered point, a new point once reached. Cosmetic: its rolls are
/// the caller's own and nothing else reads them.
#[derive(Clone, Debug, Default)]
pub struct CandleWobble {
    last: [f64; 3],
    next: Option<[f64; 3]>,
    move_amount: f64,
    cur: [f64; 3],
}

impl CandleWobble {
    pub fn tick(&mut self, dt: f64, rolls: &mut impl FnMut() -> f64) {
        let next = *self.next.get_or_insert_with(|| {
            self.move_amount = 0.0;
            inside_unit_sphere(rolls).map(|v| v * CANDLE_JITTER_RADIUS)
        });
        let t = self.move_amount.clamp(0.0, 1.0);
        self.cur = std::array::from_fn(|i| self.last[i] + (next[i] - self.last[i]) * t);
        self.move_amount += CANDLE_MOVE_SPEED * dt;
        if self.move_amount >= 1.0 {
            self.last = next;
            self.next = None;
        }
    }

    pub fn offset(&self) -> [f64; 3] {
        self.cur
    }
}

/// The lit candle this frame: its flat (none in first person, `sprite` false) and its white light, carried by the
/// player and so placed first among the frame's lights.
pub fn candle(
    feet: [f64; 3],
    height: f64,
    forward: [f64; 3],
    wobble: &CandleWobble,
    sprite: bool,
) -> (Option<Flat>, PointLight) {
    let b = candle_base(feet, height, Some(forward));
    let o = wobble.offset();
    let pos = [(b[0] + o[0]) as f32, (b[1] + o[1]) as f32, (b[2] + o[2]) as f32];
    let flat = sprite.then_some(Flat { tex: TexKey::new(CANDLE_ARCHIVE, CANDLE_RECORD, 0), base: pos });
    (flat, PointLight { pos, range: CANDLE_RANGE as f32, color: [1.0; 3] })
}

// ---- the loot lines ----

pub const LOOT_LINES_MAX: usize = 8;
pub const LOOT_LINES_REACH: f64 = 40.0;
pub const LOOT_LINE_CROWN: f64 = 0.6;

/// systems/loot/lootRarity.js RARITIES, by rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Magic,
    Rare,
    Legendary,
    Aetheric,
    Artifact,
    Gilded,
}

impl Rarity {
    pub fn word(self) -> &'static str {
        ["common", "magic", "rare", "legendary", "aetheric", "artifact", "gilded"][self as usize]
    }

    /// The tier's line colour (RARITIES `colour`), 0..1.
    pub fn colour(self) -> [f32; 3] {
        let hex: u32 = [0xe9e4d9, 0x6f9ee8, 0xe4c34f, 0xe07a2e, 0xbfe8ff, 0xb57bee, 0xff3b4a][self as usize];
        [(hex >> 16) as f32 / 255.0, ((hex >> 8) & 0xff) as f32 / 255.0, (hex & 0xff) as f32 / 255.0]
    }
}

/// A find's own line where it marks my things rather than their worth (my remains in the open zone).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FindMark {
    pub colour: [f32; 3],
    pub height: Option<f32>,
    pub pulse: bool,
    pub reach: Option<f64>,
}

/// A find as the line pick reads it. `holds`: it holds anything at all. `best`: the best tier among what it shows
/// (bestRarity over the items not standing as themselves, dfo-items' to answer), `None` when it shows none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Find {
    pub root: [f64; 3],
    pub holds: bool,
    pub best: Option<Rarity>,
    pub mark: Option<FindMark>,
}

/// One beam to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LootLine {
    pub root: [f64; 3],
    pub tier: Rarity,
    pub mark: Option<FindMark>,
}

/// lootCrown: a find's crown, its feet plus its sprite's height (or LOOT_LINE_CROWN while unknown).
pub fn loot_crown(pos: [f64; 3], height: Option<f64>) -> [f64; 3] {
    [pos[0], pos[1] + height.filter(|h| h.is_finite()).unwrap_or(LOOT_LINE_CROWN), pos[2]]
}

/// V8's Math.hypot (builtins/math.tq): scaled by the largest, a compensated sum. Its last bit decides which of two
/// finds at the same distance is nearer, so the pick keeps it.
pub fn js_hypot(v: [f64; 3]) -> f64 {
    let max = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if max == 0.0 || !max.is_finite() {
        return max;
    }
    let (mut sum, mut comp) = (0.0f64, 0.0f64);
    for x in v {
        let r = x.abs() / max;
        let summand = r * r - comp;
        let pre = sum + summand;
        comp = (pre - sum) - summand;
        sum = pre;
    }
    sum.sqrt() * max
}

/// pickLootLines: the marked finds within their reach, and (with the rarity row on) the finds whose best is Rare or
/// better within `reach`, the nearest `max`, nearest first.
pub fn pick_loot_lines(finds: &[Find], eye: [f64; 3], rarity_on: bool, max: usize, reach: f64) -> Vec<LootLine> {
    let mut out: Vec<(f64, LootLine)> = Vec::new();
    for f in finds {
        if !f.root.iter().all(|v| v.is_finite()) || !f.holds {
            continue;
        }
        let d = js_hypot([f.root[0] - eye[0], f.root[1] - eye[1], f.root[2] - eye[2]]);
        if let Some(m) = f.mark {
            if d <= m.reach.unwrap_or(reach) {
                out.push((d, LootLine { root: f.root, tier: Rarity::Common, mark: Some(m) }));
            }
            continue;
        }
        match f.best {
            Some(tier) if rarity_on && tier >= Rarity::Rare && d <= reach => {
                out.push((d, LootLine { root: f.root, tier, mark: None }))
            }
            _ => {}
        }
    }
    // A stable sort, as Array.prototype.sort: equal distances keep their order.
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().take(max).map(|(_, l)| l).collect()
}

// ---- dropped torches ----

/// systems/handheldTorches.js DROPPED_RECORD: the dropped light's record in its own art, doused ten on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DroppedLight {
    Torch = 0,
    Candle = 1,
    HolyCandle = 2,
}

pub const DOUSED_OFFSET: u16 = 10;
/// The burning light stands this far over the flat's base.
pub const LIGHT_ABOVE_BILLBOARD: f64 = 0.5;
pub const PICKUP_REACH: f64 = 3.2;
/// The douse's puff (archive 375 record 0 at 15 frames a second).
pub const PUFF: (u16, u16, f64) = (375, 0, 15.0);

impl DroppedLight {
    /// RECORD_FOR: the item template a dropped light is (systems/useItem.js TEMPLATES).
    pub fn of_template(template: u32) -> Option<DroppedLight> {
        match template {
            247 => Some(DroppedLight::Torch),
            253 => Some(DroppedLight::Candle),
            269 => Some(DroppedLight::HolyCandle),
            _ => None,
        }
    }

    /// Its record in the Handheld Torches art, lit or doused.
    pub fn record(self, doused: bool) -> u16 {
        self as u16 + if doused { DOUSED_OFFSET } else { 0 }
    }

    /// Where its light burns, over the flat's base.
    pub fn light_pos(base: [f64; 3]) -> [f64; 3] {
        [base[0], base[1] + LIGHT_ABOVE_BILLBOARD, base[2]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flats_batch_by_picture_and_skip_the_unsized() {
        let body = corpse_flat(0, [1.0, 0.0, 2.0]).unwrap();
        assert_eq!(body.tex, TexKey::new(401, 1, 0));
        let splash = splash_flat(2, [0.0, 2.0, 0.0], Some([0.0, 0.0, 1.0]), 1.0);
        assert_eq!(splash.base, [0.0, 1.5, 0.02]);
        let other = Flat { tex: TexKey::new(9, 9, 0), base: [0.0; 3] };
        let b = batch_flats(&[body, splash, body, other], |t| (t.archive != 9).then_some([1.0, 2.0]));
        assert_eq!(b.len(), 2);
        assert_eq!(b[0].bases.len(), 2);
        assert_eq!(b[1].texture, splash.tex);
    }

    #[test]
    fn a_candle_hangs_ahead_and_a_torch_dims_when_doused() {
        let (flat, light) = candle([0.0; 3], 1.8, [0.0, 0.0, 1.0], &CandleWobble::default(), true);
        assert_eq!(light.pos, [0.0, 1.35, 1.4]);
        assert_eq!(flat.unwrap().base, light.pos);
        assert!(candle([0.0; 3], 1.8, [0.0, 0.0, 1.0], &CandleWobble::default(), false).0.is_none());
        assert_eq!(DroppedLight::Candle.record(true), 11);
        assert_eq!(DroppedLight::of_template(1), None);
    }
}

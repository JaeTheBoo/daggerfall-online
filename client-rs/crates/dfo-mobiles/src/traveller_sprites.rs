//! The living world's travellers on the roads as they are drawn (src/world/travellerSprites.js
//! `createTravellerSprites`): a body a key, armed in its class's sprite where it has one, else its own outfit, or a
//! still picture (the fallen, a camp's fire); under the Overworld each fades in and out by its distance
//! (src/world/bandSprites.js `bandSpriteReach`, `stepBandAlpha`). Each sync hands back the frame's drawn quads and talk seats.
//!
//! **Departures:** the archives' record sizes come in through `sizes_landed` (the JS awaits its texture loads); the
//! body's talk seed and its fall's pose come with the row (dfo-society's seeds, which this crate does not reach). The
//! Morrowind bodies' lane (MWNPC10c) is dfo-app's population lane over the same drawn rows.

use std::collections::{HashMap, HashSet};

use crate::basics::basics;
use crate::person::PersonSprite;
use crate::size::RecordSizes;
use crate::unit::{Intent, MobileUnit, Pick};

/// src/world/bandSprites.js BAND_SPRITE_FAR_M: past this (m) under the Overworld nothing is drawn.
pub const BAND_SPRITE_FAR_M: f64 = 420.0;
/// BAND_SPRITE_NEAR_M: inside this a sprite stands whole.
pub const BAND_SPRITE_NEAR_M: f64 = 240.0;
/// BAND_SPRITE_FADE_RATE: how fast the opacity follows the distance's (a second).
pub const BAND_SPRITE_FADE_RATE: f64 = 1.4;
/// TRAVELLER_FAR_M: the bands' own far edge.
pub const TRAVELLER_FAR_M: f64 = BAND_SPRITE_FAR_M;
/// Below this opacity nothing is drawn.
pub const ALPHA_MIN: f64 = 0.02;

/// bandSpriteReach: the distance's share of the sprite, 0..1, smoothstepped between the far and the near.
pub fn band_sprite_reach(dist_m: f64) -> f64 {
    if !dist_m.is_finite() {
        return 0.0;
    }
    let c = ((BAND_SPRITE_FAR_M - dist_m) / (BAND_SPRITE_FAR_M - BAND_SPRITE_NEAR_M)).clamp(0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}

/// stepBandAlpha: one step of the eased opacity toward `target`.
pub fn step_band_alpha(alpha: f64, target: f64, dt: f64) -> f64 {
    let k = 1.0 - (-BAND_SPRITE_FADE_RATE * dt.max(0.0) * 2.0).exp();
    let a = alpha + (target - alpha) * k;
    if (a - target).abs() < 0.004 {
        target
    } else {
        a
    }
}

/// src/render/flatAnimation.js flatFps: the animals' and the lights' own rates, else the general five.
pub fn flat_fps(archive: u16) -> f64 {
    match archive {
        201 => 5.0,
        210 => 12.0,
        _ => 5.0,
    }
}

/// src/render/flatAnimation.js FlatAnim (looping): a still picture's frame clock, its coroutine's first pass already run.
#[derive(Clone, Debug)]
pub struct FlatAnim {
    frames: i64,
    fps: f64,
    current: i64,
    pub frame: i64,
    acc: f64,
}

impl FlatAnim {
    pub fn new(archive: u16, frames: i64) -> FlatAnim {
        let mut a = FlatAnim { frames: frames.max(1), fps: flat_fps(archive), current: 0, frame: 0, acc: 0.0 };
        a.step();
        a
    }
    fn step(&mut self) {
        if self.current >= self.frames {
            self.current = 0;
        }
        self.frame = self.current;
        self.current += 1;
    }
    pub fn tick(&mut self, dt: f64) -> i64 {
        if dt.is_nan() || dt <= 0.0 {
            return self.frame;
        }
        self.acc += dt;
        let period = 1.0 / self.fps;
        let steps = (self.acc / period).floor() as i64;
        if steps < 1 {
            return self.frame;
        }
        self.acc = (self.acc - steps as f64 * period).max(0.0);
        for _ in 0..((steps - 1) % self.frames) + 1 {
            self.step();
        }
        self.frame
    }
}

/// What a body is of a resident: their id, their class (a mobile type) and sex, their outfit's archive (`civvies`
/// a watchman off duty in his own clothes), their name and face, the town's talk seed for them and their fall's pose
/// (1..3).
#[derive(Clone, Debug, PartialEq)]
pub struct TravellerRes {
    pub id: String,
    pub cls: Option<u16>,
    pub female: bool,
    pub archive: u16,
    pub civvies: Option<u16>,
    pub name: String,
    pub face: f64,
    pub talk_seed: u32,
    pub roll: u32,
}

/// classLookOf: a resident's class sprite archive by their sex, or None (no class, no art).
pub fn class_look_of(res: &TravellerRes) -> Option<u16> {
    let b = basics(res.cls?)?;
    let a = if res.female && b.female_texture != 0 { b.female_texture } else { b.male_texture };
    (a != 0).then_some(a)
}

/// One row of a sync: a body at its feet (scene), facing, walking or striking; `talk` false for no talk target (a
/// foe, the fallen, a fire); `flat` a still picture's archive and record; `body` false for a flame that is nobody.
#[derive(Clone, Debug, PartialEq)]
pub struct TravellerRow {
    pub key: String,
    pub res: TravellerRes,
    pub feet: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    pub dist_m: f64,
    pub striking: bool,
    pub talk: bool,
    pub flat: Option<(u16, u16)>,
    pub body: bool,
}

/// The sync's view: `grow` the Overworld's (1 on the ground), `fade` the view's blend, `ground` false under the
/// Overworld.
#[derive(Clone, Copy, Debug)]
pub struct SyncView {
    pub dt: f64,
    pub eye: Option<[f64; 3]>,
    pub grow: f64,
    pub fade: f64,
    pub ground: bool,
}

impl Default for SyncView {
    fn default() -> Self {
        SyncView { dt: 0.0, eye: None, grow: 1.0, fade: 1.0, ground: true }
    }
}

enum Look {
    Flat(u16, FlatAnim),
    Unit(Box<MobileUnit>),
    Walker(PersonSprite),
}

/// A drawn body: its quad (archive, record, frame, signed size, feet), its opacity (1 whole; else the blended pass,
/// plain), and what the Morrowind body lane reads (its lane id, its swings, whether it is struck down).
#[derive(Clone, Debug, PartialEq)]
pub struct TravellerDraw {
    pub key: String,
    pub id: String,
    pub archive: u16,
    pub record: u16,
    pub frame: i64,
    pub size: [f64; 2],
    pub feet: [f64; 3],
    pub alpha: f64,
    pub yaw: f64,
    pub moving: bool,
    pub swings: u32,
    /// A class's sprite (its blade out).
    pub drawn: bool,
    /// The fall's pose for a still picture no one talks to (the fallen), else 0.
    pub dead: u32,
    pub body: bool,
}

struct Body {
    res_id: String,
    archive: u16,
    flat: Option<u16>,
    look: Look,
    id: String,
    swings: u32,
    striking: bool,
    talk: bool,
    alpha: f64,
}

/// createTravellerSprites.
pub struct TravellerSprites {
    lane: String,
    ids: u64,
    sizes: HashMap<u16, Option<RecordSizes>>,
    wanted: HashSet<u16>,
    bodies: HashMap<String, Body>,
    drawn: Vec<TravellerDraw>,
    seats: Vec<(String, [f64; 3])>,
}

impl TravellerSprites {
    /// `lane` names the bodies' ids (`roads:1`, ...).
    pub fn new(lane: &str) -> TravellerSprites {
        TravellerSprites {
            lane: lane.to_string(),
            ids: 0,
            sizes: HashMap::new(),
            wanted: HashSet::new(),
            bodies: HashMap::new(),
            drawn: Vec::new(),
            seats: Vec::new(),
        }
    }

    /// The archives a sync met without their sizes: the host reads each and calls `sizes_landed`.
    pub fn take_wanted(&mut self) -> Vec<u16> {
        let mut v: Vec<u16> = self.wanted.drain().collect();
        v.sort_unstable();
        v
    }

    /// An archive's record sizes (None: no art; its bodies are never drawn).
    pub fn sizes_landed(&mut self, archive: u16, sizes: Option<RecordSizes>) {
        self.sizes.insert(archive, sizes);
    }

    fn make(&mut self, row: &TravellerRow, archive: u16, sizes: &RecordSizes, look: Option<u16>) -> Body {
        let res = &row.res;
        let look = match (row.flat, look) {
            (Some((a, rec)), _) => Look::Flat(rec, FlatAnim::new(a, i64::from(sizes.frame_count(rec).max(1)))),
            (None, Some(_)) => match res.cls.and_then(|c| Some((c, basics(c)?.clone()))) {
                Some((c, b)) => Look::Unit(Box::new(MobileUnit::new(c, b, sizes.clone(), res.female))),
                None => Look::Walker(PersonSprite::new(archive, sizes.clone())),
            },
            (None, None) => Look::Walker(PersonSprite::new(archive, sizes.clone())),
        };
        self.ids += 1;
        Body {
            res_id: res.id.clone(),
            archive,
            flat: row.flat.map(|f| f.1),
            look,
            id: format!("{}:{}", self.lane, self.ids),
            swings: 0,
            striking: false,
            talk: row.talk,
            alpha: 0.0,
        }
    }

    /// One frame: every row's body made or kept, its picture stepped, its quad laid; a body no row names is dropped.
    pub fn sync(&mut self, list: &[TravellerRow], v: SyncView) {
        self.drawn.clear();
        self.seats.clear();
        let mut seen = HashSet::new();
        for m in list {
            let look = if m.flat.is_some() { None } else { class_look_of(&m.res) };
            let archive = match (m.flat, look) {
                (Some((a, _)), _) => a,
                (None, Some(a)) => a,
                (None, None) => m.res.civvies.unwrap_or(m.res.archive),
            };
            let sizes = match self.sizes.get(&archive) {
                Some(Some(s)) => s.clone(),
                Some(None) => continue,
                None => {
                    self.wanted.insert(archive);
                    continue;
                }
            };
            seen.insert(m.key.clone());
            let stale = self
                .bodies
                .get(&m.key)
                .is_none_or(|b| b.res_id != m.res.id || b.archive != archive || b.flat != m.flat.map(|f| f.1));
            if stale {
                let b = self.make(m, archive, &sizes, look);
                self.bodies.insert(m.key.clone(), b);
            }
            let b = self.bodies.get_mut(&m.key).expect("made");
            if m.striking && !b.striking {
                b.swings += 1;
            }
            b.striking = m.striking;
            let target = if v.ground { 1.0 } else { band_sprite_reach(m.dist_m) * v.fade.clamp(0.0, 1.0) };
            b.alpha = if v.ground { 1.0 } else { step_band_alpha(b.alpha, target, v.dt) };
            if b.alpha < ALPHA_MIN {
                continue;
            }
            let f = m.feet;
            let eye = v.eye.unwrap_or(f);
            let out = match &mut b.look {
                Look::Flat(rec, anim) => Pick { record: *rec, frame: anim.tick(v.dt) as i32, flip: false },
                Look::Unit(u) => u.update(
                    v.dt,
                    Intent { moving: m.moving, striking: m.striking, ..Intent::default() },
                    m.yaw,
                    f,
                    eye,
                ),
                Look::Walker(w) => w.update(v.dt, !m.moving, m.yaw, f, eye),
            };
            let (w, h) = sizes.size(out.record);
            let g = v.grow.max(1.0);
            self.drawn.push(TravellerDraw {
                key: m.key.clone(),
                id: b.id.clone(),
                archive: b.archive,
                record: out.record,
                frame: i64::from(out.frame),
                size: [if out.flip { -w } else { w } * g, h * g],
                feet: f,
                alpha: if b.alpha >= 0.99 { 1.0 } else { b.alpha },
                yaw: m.yaw,
                moving: m.moving,
                swings: b.swings,
                drawn: matches!(b.look, Look::Unit(_)),
                dead: if b.flat.is_some() && !b.talk { m.res.roll } else { 0 },
                body: m.body,
            });
            if v.ground && m.talk {
                self.seats.push((m.res.id.clone(), f));
            }
        }
        self.bodies.retain(|k, _| seen.contains(k));
    }

    /// This frame's drawn bodies (the exterior's billboard pass).
    pub fn batches(&self) -> &[TravellerDraw] {
        &self.drawn
    }

    /// This frame's talk targets on the ground: the resident's id and where they stand.
    pub fn persons(&self) -> &[(String, [f64; 3])] {
        &self.seats
    }

    /// Where the body of a key stands this frame, if drawn.
    pub fn body_of(&self, key: &str) -> Option<&TravellerDraw> {
        self.drawn.iter().find(|d| d.key == key)
    }

    /// Every body freed.
    pub fn clear(&mut self) {
        self.bodies.clear();
        self.drawn.clear();
        self.seats.clear();
    }

    pub fn len(&self) -> usize {
        self.bodies.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bodies.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::size::RecordSize;

    fn sizes(n: usize) -> RecordSizes {
        RecordSizes((0..n).map(|_| RecordSize { frames: 4, w: 1.0, h: 2.0 }).collect())
    }

    fn row(key: &str, cls: Option<u16>, flat: Option<(u16, u16)>) -> TravellerRow {
        TravellerRow {
            key: key.into(),
            res: TravellerRes {
                id: key.into(),
                cls,
                female: false,
                archive: 357,
                civvies: None,
                name: "Ana".into(),
                face: 0.0,
                talk_seed: 0,
                roll: 2,
            },
            feet: [1.0, 0.0, 2.0],
            yaw: 0.0,
            moving: true,
            dist_m: 10.0,
            striking: false,
            talk: flat.is_none(),
            flat,
            body: true,
        }
    }

    #[test]
    fn the_band_fades_between_its_near_and_far_edges() {
        assert_eq!(band_sprite_reach(100.0), 1.0);
        assert_eq!(band_sprite_reach(500.0), 0.0);
        assert_eq!(band_sprite_reach(330.0), 0.5);
        assert_eq!(band_sprite_reach(f64::NAN), 0.0);
        assert_eq!(step_band_alpha(0.999, 1.0, 0.1), 1.0);
        let a = step_band_alpha(0.0, 1.0, 0.5);
        assert!((a - (1.0 - (-1.4f64).exp())).abs() < 1e-12);
    }

    #[test]
    fn a_still_picture_loops_its_frames_at_its_rate() {
        let mut a = FlatAnim::new(210, 3);
        assert_eq!(a.frame, 0);
        assert_eq!(a.tick(1.0 / 12.0 + 1e-9), 1);
        assert_eq!(a.tick(2.0 / 12.0 + 1e-9), 0);
    }

    #[test]
    fn a_body_waits_on_its_art_and_is_dropped_when_no_row_names_it() {
        let mut s = TravellerSprites::new("roads");
        let rows = [row("a", None, None), row("b", None, Some((210, 1)))];
        s.sync(&rows, SyncView::default());
        assert!(s.batches().is_empty());
        assert_eq!(s.take_wanted(), vec![210, 357]);
        s.sizes_landed(357, Some(sizes(6)));
        s.sizes_landed(210, Some(sizes(2)));
        s.sync(&rows, SyncView { dt: 0.1, ..SyncView::default() });
        assert_eq!(s.batches().len(), 2);
        assert_eq!(s.persons().len(), 1, "the fallen is no talk target");
        let b = s.body_of("b").unwrap();
        assert_eq!((b.archive, b.record, b.dead, b.size), (210, 1, 2, [1.0, 2.0]));
        assert_eq!(s.body_of("a").unwrap().id, "roads:1");
        s.sync(&rows[..1], SyncView::default());
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn under_the_overworld_a_far_body_fades_in() {
        let mut s = TravellerSprites::new("roads");
        s.sizes_landed(357, Some(sizes(6)));
        let mut r = row("a", None, None);
        r.dist_m = 300.0;
        let v = SyncView { dt: 0.5, grow: 3.0, ground: false, ..SyncView::default() };
        s.sync(std::slice::from_ref(&r), v);
        let d = s.body_of("a").unwrap();
        assert!(d.alpha > 0.0 && d.alpha < 1.0 && d.size[1] == 6.0);
        assert!(s.persons().is_empty());
    }
}

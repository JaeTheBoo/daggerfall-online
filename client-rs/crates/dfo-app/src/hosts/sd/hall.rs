//! The Orrery's hall on this screen (src/scenes/superDungeon/sdHall.js createSdHall's hear, frame, lights and halos):
//! the realm's latest word on the hall heard once - each stone's hand set going toward its hour the short way round
//! (the first word puts them there), a turn's clunk at its stone and its partners', the snap's toll and line, the
//! Concord's chime and line - and each frame the hands and their crown gears turned on toward their hours, the bezels
//! settling gold (an ember on a refused press), the dial's lit plates with their flash and dim, the fray's tabs with
//! their warning pulse and the snap's blaze, the Concord's banner wind, band, bridge plates and bridge, and the gem's
//! light and halos.
//!
//! The word is the realm's (`{ s, st, i, a, x, ok, lit, f, by, ls, w }`), handed in by the online driver; offline none
//! comes and the hands stand at XII. The hall's standing parts are the place's (hosts/dungeon/hour.rs); the rings and
//! the hub are the Hour's host's (hosts/dungeon/hour_hosts.rs).

use dfo_audio::cues::Cue;
use dfo_events::super_dungeon::brain::{orrery_of, SdOrrery, SD_FRAY_MAX, SD_STONE_SETTLE_MS};
use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::{Gpu, MeshDraw, PointLight, Renderer, TexKey};
use dfo_scene::sd::hall::{
    band_matrix, banner, banner_pose, build_band_model, build_banner_model, build_bezel_model, build_bridge_model,
    build_bridge_plate_model, build_crown_gear_model, build_fray_model, build_hand_model, build_lit_model,
    crown_gear_matrix, dial_centre, hand_matrix, plate_matrix, stone_point, SD_BANNER_VERTS, SD_BEZEL_O1,
    SD_BRIDGE_PLATES_N, SD_DIAL_Y, SD_LIT_RECORD, SD_STONE_D,
};
use dfo_scene::sd::hall_art::{
    gem_glow, SD_FLASH_COLOR, SD_HALL_EMBER_DIM_RECORD, SD_HALL_FLASH_RECORD, SD_HALL_GEM_RECORD, SD_HALL_GLOW_RECORD,
    SD_HALL_GOLD_DIM_RECORD,
};
use dfo_scene::sd::look::SD_LIGHT;
use dfo_scene::sd::orrery::gem_centre;
use dfo_scene::sd::{realm_to_dungeon, SD_ORRERY, SD_REALM_ARCHIVE, SD_REALM_BRASS_RECORD, SD_STONE_COUNT};
use dfo_scenerules::scenes::super_dungeon::{sd_hall_named, sd_snap_line};
use serde_json::Value;

use super::{play3d, Keys};

/// SD_HAND_RATE and SD_SNAP_RATE: hours a second a hand turns, and as the Hour snaps back.
pub const SD_HAND_RATE: f64 = 3.0;
pub const SD_SNAP_RATE: f64 = 9.0;
/// SD_HALL_SOUNDS.
const CLUNK: u32 = 433;
const TOLL: u32 = 107;
const CHIME: u32 = 364;
/// The hall's sounds carry this far (m).
const REACH: f64 = 40.0;
/// SD_HALL_TEXT.concord.
pub const CONCORD_TEXT: &str = "The Concord! A bridge of light opens.";
/// SD_FRAY_FULL_MS: the snap's every tab up this long (ms); SD_FRAY_PULSE_HZ the last eight's warning.
pub const SD_FRAY_FULL_MS: f64 = 1500.0;
pub const SD_FRAY_PULSE_HZ: f64 = 2.0;
/// SD_BEZEL_MS: a turned bezel's gold share of the settle, a refusal's ember (ms), how soon after my press it is mine.
pub const SD_BEZEL_GOLD: f64 = 0.65;
pub const SD_BEZEL_EMBER_MS: f64 = 1000.0;
pub const SD_BEZEL_MINE_MS: f64 = 3000.0;
/// SD_DIAL_FLASH_MS and SD_DIAL_DIM_MS: the dial's flash nearer, its dim further.
pub const SD_DIAL_FLASH_MS: f64 = 250.0;
pub const SD_DIAL_DIM_MS: f64 = 600.0;
/// SD_CONCORD_MS: the rings' lock, the band's start and run, the gem's flare, the bridge's start (ms after the word);
/// SD_BRIDGE_LAY_MS the plates' laying.
pub const CONCORD_RINGS: f64 = 1200.0;
pub const CONCORD_BAND_FROM: f64 = 200.0;
pub const CONCORD_BAND: f64 = 1000.0;
pub const CONCORD_FLARE: f64 = 1200.0;
pub const CONCORD_BRIDGE_FROM: f64 = 1200.0;
pub const SD_BRIDGE_LAY_MS: f64 = 900.0;
/// SD_GEM_LIGHT: the gem's light's reach (m) and gain.
pub const SD_GEM_RANGE: f64 = 14.0;
pub const SD_GEM_GAIN: f64 = 1.0;

/// The short way from hour `from` to `to` (-6..6).
pub fn way(from: f64, to: f64) -> f64 {
    (((to - from) % 12.0) + 18.0) % 12.0 - 6.0
}
fn sd_hour(h: f64) -> f64 {
    ((h % 12.0) + 12.0) % 12.0
}
fn num(w: &Value, k: &str) -> Option<f64> {
    w.get(k).and_then(Value::as_f64)
}
fn yes(w: &Value, k: &str) -> bool {
    w.get(k).is_some_and(|v| v.as_bool().unwrap_or(v.as_f64().is_some_and(|n| n != 0.0)))
}
fn rk(rec: u32) -> TexKey {
    TexKey::new(SD_REALM_ARCHIVE as u16, rec as u16, 0)
}
/// A draw's runs with `from` swapped for `to` (sdHall.js REMAP's one pair).
fn remap(draws: &[MeshDraw], pair: Option<(u32, u32)>) -> Option<Vec<MeshDraw>> {
    let (from, to) = pair?;
    Some(
        draws
            .iter()
            .map(|d| MeshDraw { texture: if d.texture == rk(from) { rk(to) } else { d.texture }, ..*d })
            .collect(),
    )
}

/// A bezel's state (REMAP gold, dim, ember).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bezel {
    Gold,
    Dim,
    Ember,
}

/// A glow the frame adds (render/superDungeon/sdHalo.js): where, its size (m), its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Halo {
    pub at: [f64; 3],
    pub size: f64,
    pub color: [f64; 3],
}

/// What the hall asks of a frame: its sounds and its lines.
#[derive(Debug, Default, PartialEq)]
pub struct HallOut {
    pub cues: Vec<Cue>,
    pub lines: Vec<String>,
}

/// A keyed mesh and its runs.
type Put = (u64, Vec<MeshDraw>);

/// The meshes stood: hand, gear, bezels, band, plates, bridge, banner, flash, and the lit plates and fray as last built.
struct Stood {
    hand: u64,
    gear: u64,
    bezels: Vec<Put>,
    band: u64,
    plates: Vec<u64>,
    bridge: u64,
    banner: u64,
    flash: Option<Put>,
    lit: Option<(f64, Option<Put>)>,
    fray: Option<((f64, bool), Option<Put>)>,
}

/// The hall: the word last heard, each hand's hour shown and wanted, its turning rate, the Concord held, and the
/// moments its parts show.
pub struct HallHost {
    slot: f64,
    orrery: Option<SdOrrery>,
    word: Option<Value>,
    shown: [f64; SD_STONE_COUNT],
    want: [f64; SD_STONE_COUNT],
    rate: f64,
    ok: bool,
    now: f64,
    last_turn: [f64; SD_STONE_COUNT],
    ember_until: [f64; SD_STONE_COUNT],
    /// The stone I last pressed and when (the press is not stood here: see [`HallHost::pressed`]).
    pressed: Option<(usize, f64)>,
    lit: f64,
    fray: f64,
    blazing: bool,
    fray_want: f64,
    fray_full_until: f64,
    flash_until: f64,
    dim_until: f64,
    concord_at: f64,
    concord_done: bool,
    tocked: bool,
    laid: bool,
    /// The banners' wind: its age (s) while it blows, the last pose put.
    wind: Option<f64>,
    posed: f64,
    stood: Option<Stood>,
}

impl HallHost {
    /// The hall of slot `slot`.
    pub fn new(slot: f64) -> Self {
        let orrery = orrery_of(slot, None);
        let start: [f64; SD_STONE_COUNT] =
            std::array::from_fn(|i| orrery.as_ref().and_then(|o| o.start.get(i).copied()).unwrap_or(0.0));
        HallHost {
            slot,
            orrery,
            word: None,
            shown: start,
            want: start,
            rate: SD_HAND_RATE,
            ok: false,
            now: 0.0,
            last_turn: [f64::NEG_INFINITY; SD_STONE_COUNT],
            ember_until: [f64::NEG_INFINITY; SD_STONE_COUNT],
            pressed: None,
            lit: 0.0,
            fray: 0.0,
            blazing: false,
            fray_want: 0.0,
            fray_full_until: f64::NEG_INFINITY,
            flash_until: f64::NEG_INFINITY,
            dim_until: f64::NEG_INFINITY,
            concord_at: f64::NEG_INFINITY,
            concord_done: true,
            tocked: true,
            laid: false,
            wind: None,
            posed: f64::NAN,
            stood: None,
        }
    }

    /// The fray's tabs: its Hollow's own snap (the Fraying's thirty-six).
    fn tabs(&self) -> f64 {
        self.orrery.as_ref().map_or(SD_FRAY_MAX, |o| o.fray)
    }
    fn fray_arc(&self, f: f64) -> f64 {
        f.round().clamp(0.0, self.tabs())
    }

    /// My press on stone `i` at `now` (ms): a refusal heard within SD_BEZEL_MINE_MS lights its ember.
    // shortcut: the handles' press (sdHall.js press, onTurn) is not stood in this client; call this when it is.
    #[allow(dead_code)]
    pub fn pressed(&mut self, i: usize, now: f64) {
        self.pressed = Some((i, now));
    }

    /// One frame of `dt` s at `now` (ms), `w` the realm's latest word on the hall.
    pub fn frame(&mut self, dt: f64, now: f64, w: Option<&Value>) -> HallOut {
        self.now = now;
        let mut out = HallOut::default();
        if let Some(w) = w.filter(|w| self.word.as_ref() != Some(*w) && num(w, "s") == Some(self.slot)) {
            if let Some(st) = w.get("st").and_then(Value::as_array) {
                self.hear(w, st, &mut out);
                self.word = Some(w.clone());
            }
        }
        if self.fray_full_until.is_finite() && now >= self.fray_full_until {
            self.fray_full_until = f64::NEG_INFINITY;
            (self.fray, self.blazing) = (self.fray_arc(self.fray_want), false);
        }
        if !self.concord_done {
            self.concord_step(now - self.concord_at, &mut out);
        }
        let step = dt.max(0.0) * self.rate;
        for (s, &w) in self.shown.iter_mut().zip(&self.want) {
            let d = way(*s, w);
            if d != 0.0 {
                *s = if d.abs() <= step { w } else { sd_hour(*s + d.signum() * step) };
            }
        }
        out
    }

    fn hear(&mut self, w: &Value, st: &[Value], out: &mut HallOut) {
        let (first, now) = (self.word.is_none(), self.now);
        for (k, v) in self.want.iter_mut().zip(st) {
            *k = v.as_f64().unwrap_or(0.0);
        }
        if first {
            self.shown = self.want;
        }
        let snap = yes(w, "x");
        self.rate = if snap { SD_SNAP_RATE } else { SD_HAND_RATE };
        let play = |i: usize, vol: f64, pitch: f64| play3d(CLUNK, dial_centre(i), vol, REACH, pitch);
        if !first {
            if let Some(i) = num(w, "i").map(|i| i as usize).filter(|&i| i < SD_STONE_COUNT) {
                self.last_turn[i] = now;
                out.cues.push(play(i, 1.0, if num(w, "a").unwrap_or(0.0) > 0.0 { 1.0 } else { 0.85 }));
                let partners = self.orrery.as_ref().and_then(|o| o.gear.get(i));
                for j in (0..SD_STONE_COUNT).filter(|&j| j != i && partners.is_some_and(|g| g.get(j) != Some(&0.0))) {
                    out.cues.push(play(j, 0.4, 1.25));
                }
            }
            if snap {
                out.cues.push(play3d(TOLL, dial_centre(0), 1.0, REACH, 0.5));
                out.lines.push(sd_snap_line(&sd_hall_named(w, |_| None, None)));
            }
            if num(w, "w") == Some(1.0) {
                if let Some((i, _)) = self.pressed.filter(|p| now - p.1 < SD_BEZEL_MINE_MS && p.0 < SD_STONE_COUNT) {
                    self.ember_until[i] = now + SD_BEZEL_EMBER_MS;
                }
            }
        }
        let lit = num(w, "lit").unwrap_or(0.0);
        if !first && !snap && lit > self.lit {
            self.flash_until = now + SD_DIAL_FLASH_MS;
        }
        if !first && !snap && lit < self.lit {
            self.dim_until = now + SD_DIAL_DIM_MS;
            let at = realm_to_dungeon(SD_ORRERY.x, 0.3, SD_ORRERY.z);
            out.cues.push(play3d(CLUNK, at, 0.7, REACH, 0.6));
        }
        self.lit = lit;
        self.fray_want = num(w, "f").unwrap_or(0.0);
        if !first && snap {
            self.fray_full_until = now + SD_FRAY_FULL_MS;
            (self.fray, self.blazing) = (self.tabs(), true);
        } else if now >= self.fray_full_until {
            (self.fray, self.blazing) = (self.fray_arc(self.fray_want), false);
        }
        if yes(w, "ok") && !self.ok {
            self.ok = true;
            if first {
                (self.concord_done, self.tocked, self.laid, self.wind) = (true, true, true, None);
                self.posed = f64::NAN;
            } else {
                self.concord_at = now;
                (self.concord_done, self.tocked, self.laid, self.wind) = (false, false, false, Some(0.0));
                out.cues.push(play3d(CHIME, dial_centre(0), 1.0, REACH, 1.0));
                out.lines.push(CONCORD_TEXT.into());
            }
        }
    }

    /// The Concord's steps at `ms` after its word: the wind, the rings' tock, the bridge laid.
    fn concord_step(&mut self, ms: f64, out: &mut HallOut) {
        if self.wind.is_some() {
            self.wind = (ms < banner::WIND * 1000.0).then_some(ms / 1000.0);
        }
        if !self.tocked && ms >= CONCORD_RINGS {
            self.tocked = true;
            out.cues.push(play3d(CLUNK, gem_centre(), 1.0, REACH, 0.45));
        }
        if (ms - CONCORD_BRIDGE_FROM) / SD_BRIDGE_LAY_MS >= 1.0 {
            self.laid = true;
            if self.wind.is_none() && ms >= CONCORD_BAND_FROM + CONCORD_BAND {
                self.concord_done = true;
            }
        }
    }

    /// The Concord's age (ms): -1 none, infinite one that held before I came.
    fn concord_ms(&self) -> f64 {
        if !self.ok {
            -1.0
        } else if self.concord_at.is_finite() {
            self.now - self.concord_at
        } else {
            f64::INFINITY
        }
    }

    /// Stone `i`'s bezel now: an ember after a refusal, gold then dim as its turn settles, else plain.
    pub fn bezel(&self, i: usize) -> Option<Bezel> {
        let since = self.now - self.last_turn[i];
        if self.now < self.ember_until[i] {
            Some(Bezel::Ember)
        } else if since < SD_STONE_SETTLE_MS * SD_BEZEL_GOLD {
            Some(Bezel::Gold)
        } else if since < SD_STONE_SETTLE_MS {
            Some(Bezel::Dim)
        } else {
            None
        }
    }

    /// Whether the Concord holds and its bridge is drawn whole (the outer host's edge opens onto it then).
    // shortcut: read by the realm's edge (world.js sdConcordHere) once the motor's collider stands the hall's floors.
    #[allow(dead_code)]
    pub fn bridge_laid(&self) -> bool {
        self.ok && self.laid
    }

    /// The gem's light: the Mantella's, as bright as the count (None before the hall is drawn).
    pub fn light(&self) -> Option<PointLight> {
        self.stood.as_ref()?;
        let k = gem_glow(self.lit) * SD_GEM_GAIN;
        let [x, y, z] = gem_centre();
        Some(PointLight {
            pos: [x as f32, y as f32, z as f32],
            range: SD_GEM_RANGE as f32,
            color: SD_LIGHT.mantella.map(|c| (c * k) as f32),
        })
    }

    /// The halos the frame adds: the gem's core (white-green in the Concord's flare), and a settling bezel's gold or ember.
    pub fn halos(&self) -> Vec<Halo> {
        if self.stood.is_none() {
            return Vec::new();
        }
        let cms = self.concord_ms();
        let flare = (CONCORD_BAND_FROM..CONCORD_BAND_FROM + CONCORD_FLARE).contains(&cms);
        let k = if flare { 1.0 } else { gem_glow(self.lit) * 0.6 };
        let gem = std::array::from_fn(|c| {
            k * if flare { f64::from(SD_FLASH_COLOR[c]) / 255.0 } else { SD_LIGHT.mantella[c] }
        });
        let mut out = vec![Halo { at: gem_centre(), size: 0.9, color: gem }];
        for i in 0..SD_STONE_COUNT {
            let c = match self.bezel(i) {
                Some(Bezel::Ember) => SD_LIGHT.ember,
                Some(Bezel::Gold) => SD_LIGHT.gold,
                _ => continue,
            };
            let [x, y, z] = stone_point(i, 0.0, SD_DIAL_Y, SD_BEZEL_O1 - SD_STONE_D / 2.0);
            out.push(Halo { at: realm_to_dungeon(x, y, z), size: 0.7, color: c.map(|v| v * 0.4) });
        }
        out
    }

    fn stand(&mut self, gpu: &Gpu, r: &mut Renderer, keys: &mut Keys) -> Result<(), String> {
        if self.stood.is_some() {
            return Ok(());
        }
        let bezels = (0..SD_STONE_COUNT).map(|i| keys.put(gpu, r, build_bezel_model(i))).collect::<Result<_, _>>()?;
        let plates = (0..SD_BRIDGE_PLATES_N)
            .map(|j| keys.put(gpu, r, build_bridge_plate_model(j)).map(|p| p.0))
            .collect::<Result<_, _>>()?;
        let flash =
            build_lit_model(SD_STONE_COUNT as f64, SD_HALL_FLASH_RECORD).map(|m| keys.put(gpu, r, m)).transpose()?;
        self.stood = Some(Stood {
            hand: keys.put(gpu, r, build_hand_model())?.0,
            gear: keys.put(gpu, r, build_crown_gear_model())?.0,
            bezels,
            band: keys.put(gpu, r, build_band_model())?.0,
            plates,
            bridge: keys.put(gpu, r, build_bridge_model())?.0,
            banner: keys.put(gpu, r, build_banner_model())?.0,
            flash,
            lit: None,
            fray: None,
        });
        self.posed = f64::NAN;
        Ok(())
    }

    /// The hall's moving and changing parts where they stand this frame.
    pub fn views(&mut self, gpu: &Gpu, r: &mut Renderer, keys: &mut Keys) -> Result<Vec<MeshView>, String> {
        self.stand(gpu, r, keys)?;
        // the lit plates and the fray rebuilt as their counts change
        let (lit, fray, tabs, blazing) = (self.lit, self.fray, self.tabs(), self.blazing);
        let st = self.stood.as_mut().expect("stood above");
        if st.lit.as_ref().map(|l| l.0) != Some(lit) {
            if let Some((_, Some((k, _)))) = st.lit.take() {
                r.drop_mesh(k);
            }
            st.lit = Some((lit, build_lit_model(lit, SD_LIT_RECORD).map(|m| keys.put(gpu, r, m)).transpose()?));
        }
        if st.fray.as_ref().map(|f| f.0) != Some((fray, blazing)) {
            if let Some((_, Some((k, _)))) = st.fray.take() {
                r.drop_mesh(k);
            }
            let m = build_fray_model(fray, tabs as usize, blazing);
            st.fray = Some(((fray, blazing), m.map(|m| keys.put(gpu, r, m)).transpose()?));
        }
        // the banners blown by the Concord's wind, then at rest in its last pose
        let age = if self.wind.is_some() {
            self.wind.unwrap_or(0.0)
        } else if self.ok {
            banner::WIND
        } else {
            -1.0
        };
        if age != self.posed {
            let (mut pos, mut nrm) = (vec![0f32; SD_BANNER_VERTS * 3], vec![0f32; SD_BANNER_VERTS * 3]);
            banner_pose(age, &mut pos, &mut nrm);
            r.move_vertices(gpu, st.banner, &pos, &nrm)?;
            self.posed = age;
        }
        let st = self.stood.as_ref().expect("stood above");
        let eye: [f32; 16] = dfo_render::IDENTITY;
        let v = |k: u64, m: [f32; 16], ranges| MeshView { mesh: ViewOf::Keyed(k), model: Some(m), ranges, keep: 1.0 };
        let mut out: Vec<MeshView> = Vec::new();
        out.extend(self.shown.iter().enumerate().map(|(i, &h)| v(st.hand, hand_matrix(i, h), None)));
        out.extend(self.shown.iter().enumerate().map(|(i, &h)| v(st.gear, crown_gear_matrix(i, h), None)));
        for (i, (k, draws)) in st.bezels.iter().enumerate() {
            let to = match self.bezel(i) {
                Some(Bezel::Gold) => Some(SD_HALL_GLOW_RECORD.brass),
                Some(Bezel::Dim) => Some(SD_HALL_GOLD_DIM_RECORD),
                Some(Bezel::Ember) => Some(SD_HALL_GLOW_RECORD.fray),
                None => None,
            };
            out.push(v(*k, eye, remap(draws, to.map(|t| (SD_REALM_BRASS_RECORD, t)))));
        }
        out.push(v(st.banner, eye, None));
        let now = self.now;
        let flashing = now < self.flash_until && st.flash.is_some();
        if let (true, Some((k, _))) = (flashing, &st.flash) {
            out.push(v(*k, eye, None));
        }
        if let (false, Some((_, Some((k, draws))))) = (flashing, &st.lit) {
            let dim = (now < self.dim_until).then_some((SD_LIT_RECORD, SD_HALL_GEM_RECORD + 2));
            out.push(v(*k, eye, remap(draws, dim)));
        }
        if let Some((_, Some((k, draws)))) = &st.fray {
            let warn = !blazing && fray >= tabs - 8.0;
            let pulse = warn && ((now / 1000.0) * SD_FRAY_PULSE_HZ * 2.0).floor() as i64 % 2 == 1;
            out.push(v(*k, eye, remap(draws, pulse.then_some((SD_HALL_EMBER_DIM_RECORD, SD_REALM_BRASS_RECORD)))));
        }
        // the Concord: its band run out, its plates laid one by one, then the bridge whole
        let cms = self.concord_ms();
        if cms >= 0.0 {
            let kband = if cms.is_finite() { (cms - CONCORD_BAND_FROM) / CONCORD_BAND } else { 1.0 };
            if kband > 0.0 {
                out.push(v(st.band, if kband >= 1.0 { eye } else { band_matrix(kband) }, None));
            }
            if self.laid {
                out.push(v(st.bridge, eye, None));
            } else {
                let kb = (cms - CONCORD_BRIDGE_FROM) / SD_BRIDGE_LAY_MS;
                let n = SD_BRIDGE_PLATES_N as f64;
                for (j, &k) in st.plates.iter().enumerate() {
                    let kj = (kb - (j as f64 * 0.6) / (n - 1.0)) / 0.4;
                    if kj > 0.0 {
                        out.push(v(k, plate_matrix(j, kj), None));
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn leave(&mut self, r: &mut Renderer) {
        if let Some(st) = self.stood.take() {
            let mut keys = vec![st.hand, st.gear, st.band, st.bridge, st.banner];
            keys.extend(st.bezels.iter().map(|b| b.0).chain(st.plates.iter().copied()));
            keys.extend(st.flash.map(|f| f.0));
            keys.extend(st.lit.and_then(|l| l.1).map(|l| l.0));
            keys.extend(st.fray.and_then(|f| f.1).map(|f| f.0));
            for k in keys {
                r.drop_mesh(k);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_short_way_round() {
        assert_eq!(way(11.0, 1.0), 2.0);
        assert_eq!(way(1.0, 11.0), -2.0);
    }

    #[test]
    fn the_first_word_puts_the_hands_and_a_later_one_turns_them() {
        let mut h = HallHost::new(1.0);
        let out = h.frame(0.0, 0.0, Some(&json!({ "s": 1, "st": [3, 0, 0, 0, 0, 0] })));
        assert!(out.cues.is_empty() && h.shown[0] == 3.0, "put there, heard silent");
        let out = h.frame(0.1, 100.0, Some(&json!({ "s": 1, "st": [4, 0, 0, 0, 0, 0], "i": 0, "a": 1 })));
        assert!(!out.cues.is_empty(), "its clunk (and its partners')");
        assert!((h.shown[0] - 3.3).abs() < 1e-9, "turning at its rate");
        assert_eq!(h.bezel(0), Some(Bezel::Gold), "its bezel gold as it settles");
        h.frame(0.0, 100.0 + SD_STONE_SETTLE_MS, None);
        assert_eq!(h.bezel(0), None, "settled");
        let out = h.frame(0.1, 1000.0, Some(&json!({ "s": 1, "st": [4, 0, 0, 0, 0, 0], "ok": true })));
        assert_eq!(out.lines, vec![CONCORD_TEXT.to_string()]);
        assert!(
            h.frame(0.0, 1000.0, Some(&json!({ "s": 2, "st": [] }))).cues.is_empty(),
            "another slot's word is not mine"
        );
    }

    #[test]
    fn the_snap_blazes_the_fray_then_shows_its_count_and_the_concord_lays_its_bridge() {
        let mut h = HallHost::new(1.0);
        h.frame(0.0, 0.0, Some(&json!({ "s": 1, "st": [0, 0, 0, 0, 0, 0], "f": 5, "lit": 2 })));
        assert_eq!((h.fray, h.blazing, h.lit), (5.0, false, 2.0));
        h.frame(0.0, 10.0, Some(&json!({ "s": 1, "st": [0, 0, 0, 0, 0, 0], "f": 0, "x": 1, "lit": 0 })));
        assert_eq!((h.fray, h.blazing), (h.tabs(), true), "every tab up, blazing");
        h.frame(0.0, 10.0 + SD_FRAY_FULL_MS, None);
        assert_eq!((h.fray, h.blazing), (0.0, false), "then the word's own count");
        let out = h.frame(0.0, 2000.0, Some(&json!({ "s": 1, "st": [1, 0, 0, 0, 0, 0], "ok": 1, "lit": 6 })));
        assert!(!h.bridge_laid() && h.wind == Some(0.0), "the wind rises, the bridge not laid yet");
        assert_eq!(out.lines.len(), 1);
        let out = h.frame(0.0, 2000.0 + CONCORD_RINGS, None);
        assert_eq!(out.cues.len(), 1, "the rings' tock");
        h.frame(0.0, 2000.0 + CONCORD_BRIDGE_FROM + SD_BRIDGE_LAY_MS, None);
        assert!(h.bridge_laid());
        h.frame(0.0, 2000.0 + banner::WIND * 1000.0, None);
        assert!(h.wind.is_none() && h.concord_done, "the wind spent, the Concord whole");
    }

    #[test]
    fn a_refusal_after_my_press_lights_its_ember() {
        let mut h = HallHost::new(1.0);
        h.frame(0.0, 0.0, Some(&json!({ "s": 1, "st": [0, 0, 0, 0, 0, 0] })));
        h.pressed(2, 50.0);
        h.frame(0.0, 100.0, Some(&json!({ "s": 1, "st": [0, 0, 0, 0, 0, 0], "w": 1 })));
        assert_eq!(h.bezel(2), Some(Bezel::Ember));
        h.frame(0.0, 100.0 + SD_BEZEL_EMBER_MS, None);
        assert_eq!(h.bezel(2), None);
    }
}

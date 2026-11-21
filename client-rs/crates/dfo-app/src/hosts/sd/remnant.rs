//! The Brass Remnant on the page (src/scenes/superDungeon/sdRemnant.js createSdRemnant's stand, frame and lights): the
//! Remnant's body and the Gold and Silver Echoes' as their parts on their rigs, each turned toward its facing at
//! SD_TURN_RATE, the Reset's Hearts turning while it winds up, the Volley's gears in flight and forming in the hands,
//! each body's back-dial and its hand, the Remnant's rib lamps and its heart torn out at its fall; the tells on the
//! parts as texture swaps; the hearts' light beating on the metronome.
//!
//! The fight is the relay's word (dfo-events `SdFightState`); every pose and matrix is the rule thread's
//! (dfo-scenerules `sd_remnant`, dfo-hosts `remnant_rig`). My blows on the bodies (target, hit, echoHit, heartHit) and my
//! `in` are the combat driver's: see the report's flagged list.

use dfo_events::super_dungeon::fight::{sd_hearts_of, SdFightState};
use dfo_events::super_dungeon::remnant::{sd_blow, wrap_yaw, SD_HEARTS, SD_PULSE_EVERY_MS};
use dfo_hosts::halls::remnant_rig::apply4;
use dfo_hosts::halls::remnant_rig::{
    arena_base, dial_fall_matrix, dial_hand_matrix, gather_gear_matrix, gear_matrix, heart_fall_matrix, remnant_rig,
    rig_matrices, sd_gather_gears_at, sd_gears_at, M4, SD_REM_HAND,
};
use dfo_hosts::halls::sd_arena_read::sd_blow_color;
use dfo_hosts::sd::arena_watch::arena_at;
use dfo_render::movers::MeshView;
use dfo_render::{Gpu, MeshDraw, PointLight, Renderer, TexKey};
use dfo_scene::sd::remnant::{
    build_back_dial_model, build_dial_hand_model, build_gear_model, build_heart_model, build_remnant_parts,
    build_rib_lamps_model, build_torn_heart_model, heart_record_of, remnant_scale, HEART_Y,
};
use dfo_scene::sd::remnant_art::{
    remnant_look_art, tell_record, BlowColors, Metal, SD_ENDINGS, SD_REMNANT_ARCHIVE, SD_REMNANT_GATHER_RECORD,
    SD_REMNANT_HAND_COLD_RECORD, SD_REMNANT_HUSK_RECORD, SD_REMNANT_LAMP_RECORD, SD_REMNANT_WHITE_RECORD,
};
use dfo_scene::sd::{SD_REALM_ARCHIVE, SD_REALM_BRASS_RECORD};
use dfo_scenerules::scenes::super_dungeon::sd_remnant::{
    echo_pose, remnant_pose, sd_dial_hand_at, sd_rib_lamps_lit, sd_tells_at, SdPose,
};

use super::{view, Keys};

/// SD_TURN_RATE: how fast a body turns as it is drawn (radians a second).
pub const SD_TURN_RATE: f64 = 3.5;
/// SD_HEART_SPIN: how fast a Heart turns (radians a second).
pub const SD_HEART_SPIN: f64 = 0.9;
/// SD_HEART_LIGHT: the hearts' light (reach, rest, beat, flare, the metronome's rates, the Echoes' colours).
pub const HEART_RANGE: f64 = 9.0;
pub const HEART_REST: f64 = 0.7;
pub const HEART_BEAT: f64 = 0.45;
pub const HEART_FLARE: f64 = 2.5;
pub const HEART_HZ: [f64; 2] = [0.6, 2.5];
pub const HEART_ECHO: [[f64; 3]; 2] = [[1.0, 0.8, 0.42], [0.8, 0.86, 1.0]];
const MANTELLA_LIGHT: [f64; 3] = [0.45, 1.0, 0.6];
/// SD_GEAR_DRAWS: a Volley's marks from each of three bodies.
const SD_GEAR_DRAWS: usize = 15;
const METALS: [Metal; 3] = [Metal::Brass, Metal::Gold, Metal::Silver];
/// SD_TELLS' order: stomp, hand, volley, pulse, reset.
const T_STOMP: usize = 0;
const T_HAND: usize = 1;
const T_VOLLEY: usize = 2;
const T_PULSE: usize = 3;
const T_RESET: usize = 4;

/// sdTurnToward: a drawn facing `was` turned toward `to` by at most SD_TURN_RATE x `dt`, the shortest way round.
pub fn sd_turn_toward(was: Option<f64>, to: f64, dt: f64) -> f64 {
    let Some(was) = was.filter(|w| w.is_finite()) else { return to };
    let (d, step) = (wrap_yaw(to - was), SD_TURN_RATE * dt.max(0.0));
    if d.abs() <= step {
        to
    } else {
        wrap_yaw(was + d.signum() * step)
    }
}

/// sdHeartBeat: the heart's swell (0..1) at `t`, the metronome's phase run since the last Pulse `pulse_at` (else the
/// fight's start), quickening from HEART_HZ[0] to [1] over a Pulse's span; a quick rise and a slow fall.
pub fn sd_heart_beat(s: &SdFightState, t: f64, pulse_at: f64) -> f64 {
    let from = if pulse_at.is_finite() && pulse_at <= t { pulse_at } else { s.op };
    let tau = ((t - from) / 1000.0).max(0.0);
    let (h0, h1, big_t) = (HEART_HZ[0], HEART_HZ[1], SD_PULSE_EVERY_MS / 1000.0);
    let k = tau.min(big_t);
    let phase = h0 * k + ((h1 - h0) * k * k) / (2.0 * big_t) + h1 * (tau - k);
    let f = phase - phase.floor();
    if f < 0.15 {
        f / 0.15
    } else {
        (-(f - 0.15) * 5.0).exp()
    }
}

fn live(s: &SdFightState) -> bool {
    s.fi > 0.0 && (s.lost == 0.0 || s.lost.is_nan())
}

/// A body's pelvis matrix where its pose stands it (remnantMatrix over the arena's frame), sunk by its sink.
fn body_base(p: &SdPose, scale: f64) -> M4 {
    let mut m = arena_base(p.x, p.z, p.yw, scale);
    let c = arena_at();
    (m[12], m[13], m[14]) = (m[12] + c[0], m[13] + c[1] - p.sink, m[14] + c[2]);
    m
}

/// A draw's runs with `pairs` of (from, to) pictures swapped (remapOf).
fn remap(draws: &[MeshDraw], pairs: &[(TexKey, TexKey)]) -> Option<Vec<MeshDraw>> {
    if pairs.is_empty() {
        return None;
    }
    let swap = |k: TexKey| pairs.iter().find(|p| p.0 == k).map_or(k, |p| p.1);
    Some(draws.iter().map(|d| MeshDraw { texture: swap(d.texture), ..*d }).collect())
}
fn rk(rec: u32) -> TexKey {
    TexKey::new(SD_REMNANT_ARCHIVE as u16, rec as u16, 0)
}

/// The meshes stood: each body's seven parts, the heart, the gear, the dials, the hand, the lamps, the torn heart.
struct Stood {
    parts: [Vec<(u64, Vec<MeshDraw>)>; 3],
    heart: u64,
    gear: (u64, Vec<MeshDraw>),
    dials: [u64; 3],
    hand: (u64, Vec<MeshDraw>),
    lamps: (u64, Vec<MeshDraw>),
    torn: u64,
}

/// The Remnant's host: its facings, the last Pulse heard, the fall's fixed base, and its meshes.
#[derive(Default)]
pub struct RemnantHost {
    /// The Hollow's Ending (the heart's light and record); None: the Mantella's.
    pub ending: Option<String>,
    facing: [Option<f64>; 3],
    pulse_at: f64,
    fell: Option<(f64, M4, [f64; 2])>,
    stood: Option<Stood>,
    /// This frame's poses (the Remnant's, then the Echoes'), drawn facings applied.
    poses: [Option<SdPose>; 3],
    lights: Vec<PointLight>,
}

impl RemnantHost {
    /// One frame of the fight `s` at `t` (the relay's ms), `dt` the step (s): each body turned toward its pose.
    pub fn frame(&mut self, s: &SdFightState, t: f64, dt: f64) {
        let mut poses = [Some(remnant_pose(s, t)), Some(echo_pose(s, 0, t)), Some(echo_pose(s, 1, t))];
        for (k, p) in poses.iter_mut().enumerate() {
            let Some(q) = p.as_mut().filter(|q| q.shown) else {
                self.facing[k] = None;
                *p = None;
                continue;
            };
            q.yw = sd_turn_toward(self.facing[k], q.yw, dt);
            self.facing[k] = Some(q.yw);
        }
        self.poses = poses;
        if let Some(clk) = s.clk.as_ref() {
            if clk.a == sd_blow("pulse").id && clk.at <= t && clk.at > self.pulse_at {
                self.pulse_at = clk.at;
            }
        }
        match s.fell.as_ref() {
            Some(f) if self.fell.is_none_or(|(at, ..)| at != f.at) => {
                let b = &s.rem;
                let base = body_base(&SdPose { x: b.x, z: b.z, yw: b.yw, sink: 0.0, shown: true }, 1.0);
                self.fell = Some((f.at, base, sd_dial_hand_at(s, -1, t)));
            }
            Some(_) => {}
            None => self.fell = None,
        }
    }

    /// The hearts' lights of the last frame's views (the dungeon's frame).
    pub fn lights(&self) -> &[PointLight] {
        &self.lights
    }

    fn stand(&mut self, gpu: &Gpu, r: &mut Renderer, keys: &mut Keys) -> Result<(), String> {
        if self.stood.is_some() {
            return Ok(());
        }
        // ensureSdRemnantArt: the tells' atlases in the blows' colours, the white heart, the husk, dials, hands, lamps
        let colors = BlowColors {
            stomp: sd_blow_color("stomp"),
            hand: sd_blow_color("hand"),
            volley: sd_blow_color("volley"),
            pulse: sd_blow_color("pulse"),
            reset: sd_blow_color("reset"),
            end: sd_blow_color("end"),
        };
        for (rec, a) in remnant_look_art(&colors) {
            let (w, h) = (a.albedo.width as u32, a.albedo.height as u32);
            r.add_texture(gpu, rk(rec), w, h, &a.albedo.colors, Some(&a.emission.colors));
        }
        let ending = self.ending.as_deref();
        let mut parts: [Vec<(u64, Vec<MeshDraw>)>; 3] = Default::default();
        for (b, m) in METALS.into_iter().enumerate() {
            for part in build_remnant_parts(m, ending) {
                parts[b].push(keys.put(gpu, r, part)?);
            }
        }
        let heart = keys.put(gpu, r, build_heart_model(ending))?.0;
        let gear = keys.put(gpu, r, build_gear_model())?;
        let mut dials = [0; 3];
        for (b, m) in METALS.into_iter().enumerate() {
            dials[b] = keys.put(gpu, r, build_back_dial_model(m))?.0;
        }
        let hand = keys.put(gpu, r, build_dial_hand_model())?;
        let lamps = keys.put(gpu, r, build_rib_lamps_model())?;
        let torn = keys.put(gpu, r, build_torn_heart_model(ending))?.0;
        self.stood = Some(Stood { parts, heart, gear, dials, hand, lamps, torn });
        Ok(())
    }

    /// The bodies' views at `t` of the fight `s` (stood once), and their hearts' lights.
    pub fn views(
        &mut self,
        gpu: &Gpu,
        r: &mut Renderer,
        keys: &mut Keys,
        s: &SdFightState,
        t: f64,
    ) -> Result<Vec<MeshView>, String> {
        self.stand(gpu, r, keys)?;
        let st = self.stood.as_ref().expect("stood above");
        let mut out = Vec::new();
        let mut torsos: [Option<M4>; 3] = [None; 3];
        let mut arms: [[Option<M4>; 2]; 3] = [[None; 2]; 3];
        let heart_rec = heart_record_of(self.ending.as_deref());
        for (b, pose) in self.poses.iter().enumerate() {
            let Some(p) = pose else { continue };
            let who = b as i32 - 1;
            let base = body_base(p, remnant_scale(b > 0));
            let rig = rig_matrices(&base, &remnant_rig(s, who, t));
            let list = &st.parts[b];
            // the tells (sdRemnant.js decor): a part's atlas swapped for its heat's
            let tl = sd_tells_at(s, who, t);
            let fell_now = b == 0 && s.fell.as_ref().is_some_and(|f| t >= f.at);
            let tr = tell_record(METALS[b]);
            let tell = |h: u8| if h > 0 { vec![(rk(tr[0]), rk(tr[h as usize]))] } else { Vec::new() };
            let heat = if fell_now { 3 } else { tl[T_RESET] };
            let mut torso_pairs = tell(tl[T_PULSE]);
            if heat > 0 {
                let to = if heat == 3 { SD_REMNANT_HUSK_RECORD } else { SD_REMNANT_WHITE_RECORD[heat as usize - 1] };
                torso_pairs.push((TexKey::new(SD_REALM_ARCHIVE as u16, heart_rec as u16, 0), rk(to)));
            }
            out.push(view(list[0].0, &base, None));
            for (i, m) in rig.iter().enumerate() {
                let (key, draws) = &list[i + 1];
                // the rig's parts: legR, legL, torso, head, armR, armL
                let pairs = match i {
                    0 => tell(tl[T_STOMP]),
                    2 => torso_pairs.clone(),
                    4 => tell(tl[T_HAND]),
                    5 => tell(tl[T_VOLLEY]),
                    _ => Vec::new(),
                };
                out.push(view(*key, m, remap(draws, &pairs)));
            }
            torsos[b] = Some(rig[2]);
            arms[b] = [Some(rig[4]), Some(rig[5])];
        }
        // the decor: each body's back-dial and its hand; the Remnant's lamps; its dial and heart free at its fall
        for (b, torso) in torsos.iter().enumerate() {
            let Some(torso) = *torso else { continue };
            let fallen = b == 0 && s.fell.is_some();
            let (on, hand) = match (fallen, self.fell.as_ref()) {
                (true, Some((at, fb, hand))) => (dial_fall_matrix(fb, *at, t), *hand),
                (true, None) => (None, [0.0; 2]),
                _ => (Some(torso), sd_dial_hand_at(s, b as i32 - 1, t)),
            };
            if let Some(on) = on {
                out.push(view(st.dials[b], &on, None));
                let look = hand[1].clamp(0.0, 4.0) as u32;
                let pairs: Vec<_> = if look > 0 {
                    vec![(rk(SD_REMNANT_HAND_COLD_RECORD), rk(SD_REMNANT_HAND_COLD_RECORD + look))]
                } else {
                    Vec::new()
                };
                out.push(view(st.hand.0, &dial_hand_matrix(&on, hand[0]), remap(&st.hand.1, &pairs)));
            }
            if b == 0 {
                let lit = sd_rib_lamps_lit(s, t).min(SD_REMNANT_LAMP_RECORD.len() - 1);
                let pairs: Vec<_> = if lit > 0 {
                    vec![(rk(SD_REMNANT_LAMP_RECORD[0]), rk(SD_REMNANT_LAMP_RECORD[lit]))]
                } else {
                    Vec::new()
                };
                out.push(view(st.lamps.0, &torso, remap(&st.lamps.1, &pairs)));
            }
        }
        let torn = match (s.fell.as_ref(), self.fell.as_ref()) {
            (Some(_), Some((at, fb, _))) => heart_fall_matrix(fb, *at, t),
            _ => None,
        };
        if let Some(m) = torn {
            out.push(view(st.torn, &m, None));
        }
        // the Volley's gears in flight, then those forming at the drawn hands, hot in the Volley's colour
        let c = arena_at();
        let gears = if live(s) { sd_gears_at(s, t) } else { Vec::new() };
        for q in gears.iter().take(SD_GEAR_DRAWS) {
            let m = gear_matrix(q.x + c[0], q.y + c[1], q.z + c[2], q.spin, q.yaw);
            out.push(view(st.gear.0, &m, None));
        }
        let hot =
            [(TexKey::new(SD_REALM_ARCHIVE as u16, SD_REALM_BRASS_RECORD as u16, 0), rk(SD_REMNANT_GATHER_RECORD))];
        let forming = if live(s) { sd_gather_gears_at(s, t) } else { Vec::new() };
        for f in forming.iter().take(SD_GEAR_DRAWS.saturating_sub(gears.len())) {
            let Some(arm) = arms.get((f.who + 1) as usize).and_then(|a| a[f.h]) else { continue };
            let at = apply4(&arm, SD_REM_HAND[f.h]);
            out.push(view(st.gear.0, &gather_gear_matrix(f, at), remap(&st.gear.1, &hot)));
        }
        // the Reset's Hearts, standing while it winds up, turning
        let hearts = if live(s) && s.fell.is_none() { sd_hearts_of(s, t) } else { None };
        for (k, q) in hearts.iter().flat_map(|h| h.c.iter().enumerate()).take(SD_HEARTS[1] as usize) {
            if q[2] > 0.0 {
                let p =
                    SdPose { x: q[0], z: q[1], yw: (t / 1000.0) * SD_HEART_SPIN + k as f64, sink: 0.0, shown: true };
                out.push(view(st.heart, &body_base(&p, 1.0), None));
            }
        }
        self.lights = self.heart_lights(s, t, &torsos, torn);
        Ok(out)
    }

    /// The hearts' lights: each standing body's heart in its Ending's light (the Echoes' in their metal's), beating
    /// on the metronome, flaring on the Pulse and through the Reset's wind-up; past the fall with the torn heart.
    fn heart_lights(&self, s: &SdFightState, t: f64, torsos: &[Option<M4>; 3], torn: Option<M4>) -> Vec<PointLight> {
        let pulse = sd_blow("pulse");
        let clk_flare = s.clk.as_ref().is_some_and(|c| c.a == pulse.id && t >= c.at - pulse.windup && t < c.at + 600.0);
        let reset_flare = s.rem.atk.as_ref().is_some_and(|a| a.a == sd_blow("reset").id && t < a.at && s.su <= t);
        let flare = if clk_flare || reset_flare { HEART_FLARE } else { 1.0 };
        let k = (HEART_REST + HEART_BEAT * sd_heart_beat(s, t, self.pulse_at)) * flare;
        let mine = (self.ending.as_deref())
            .and_then(|e| SD_ENDINGS.iter().find(|(id, _)| *id == e))
            .map_or(MANTELLA_LIGHT, |e| e.1);
        let mut out = Vec::new();
        for (b, torso) in torsos.iter().enumerate() {
            let Some(torso) = torso else { continue };
            let (m, y) = match (b, s.fell.is_some(), torn) {
                (0, true, Some(m)) => (m, 0.0),
                (0, true, None) => continue,
                _ => (*torso, HEART_Y),
            };
            let c = if b == 0 { mine } else { HEART_ECHO[b - 1] };
            let scale = if b == 0 { 1.0 } else { remnant_scale(true) };
            out.push(PointLight {
                pos: [m[4] * y + m[12], m[5] * y + m[13], m[6] * y + m[14]].map(|v| v as f32),
                range: (HEART_RANGE * scale) as f32,
                color: c.map(|v| (v * k) as f32),
            });
        }
        out
    }

    /// Gone with the Hour: its meshes freed, its memory forgotten.
    pub fn leave(&mut self, r: &mut Renderer) {
        if let Some(st) = self.stood.take() {
            let parts = st.parts.iter().flatten().map(|p| p.0);
            let rest = [st.heart, st.gear.0, st.hand.0, st.lamps.0, st.torn].into_iter().chain(st.dials);
            for k in parts.chain(rest).collect::<Vec<_>>() {
                r.drop_mesh(k);
            }
        }
        let ending = self.ending.take();
        *self = RemnantHost { ending, ..Default::default() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::super_dungeon::fight::sd_fight_empty;

    #[test]
    fn a_body_turns_at_its_rate_never_in_a_frame() {
        assert_eq!(sd_turn_toward(None, 2.0, 0.1), 2.0, "shown afresh, it stands as it faces");
        let turned = sd_turn_toward(Some(0.0), 3.0, 0.1);
        assert!((turned - 0.35).abs() < 1e-9, "{turned}");
        assert_eq!(sd_turn_toward(Some(0.0), 0.2, 0.1), 0.2);
        assert!(sd_turn_toward(Some(3.0), -3.0, 0.01) > 3.0, "the short way round, past pi");
    }

    #[test]
    fn the_heart_beats_quick_up_and_slow_down() {
        let s = sd_fight_empty();
        assert_eq!(sd_heart_beat(&s, 0.0, f64::NEG_INFINITY), 0.0);
        let top = 0.15 / HEART_HZ[0] * 1000.0;
        assert!(sd_heart_beat(&s, top, f64::NEG_INFINITY) > 0.95, "its swell near the top");
        assert!(sd_heart_beat(&s, top * 3.0, f64::NEG_INFINITY) < 1.0);
    }

    #[test]
    fn the_still_remnant_stands_alone_before_its_fight() {
        let mut h = RemnantHost::default();
        h.frame(&sd_fight_empty(), 0.0, 0.016);
        assert!(h.poses[0].is_some_and(|p| p.shown), "it waits where a fight begins it");
        assert!(h.poses[1].is_none() && h.poses[2].is_none(), "no Echo outside the Dragon Break");
    }
}

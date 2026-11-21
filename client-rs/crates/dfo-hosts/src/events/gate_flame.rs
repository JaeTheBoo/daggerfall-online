//! His Flame on my screen (the display side of `src/scenes/gate/gateFlame.js`): the second body of a Sundering
//! night - its voice and its landings heard, the Sundering's moments said, its sprite, its glow, its mark and its
//! telegraph, and the body my blows meet (out as a hit request). Every piece reads the Flame's view of the court's
//! state (`flame_of`): the state with the Flame's body in his place, so the Warden's own look serves it unchanged.
//!
//! Left to the rules' port: the verdict of its blows on my feet (`judge`: src/net/gate/gateStrike.js strikeVerdict) and its
//! arsenal's (src/scenes/gate/gateArsenal.js), and the stand-in entity a blow is computed against (src/world/gate/gateBoss.js bossStandIn).
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's NaN reads: a NaN fails every test

use super::gate_boss::{
    boss_act, boss_cue, boss_frame, boss_glow, boss_hop, boss_place, flame_look_of, gate_hit_flash, half_name, Act,
    BossView, Cue, CueKind, Look, CUE_QUAKE, QUAKE_ON, RELEASE_LEAD_MS, WARD_COLOR,
};
use super::gate_court::{court_to_dungeon, ember_color};
use super::gate_telegraph::{mark_shape, telegraph_shape, TelegraphShape};
use super::gate_words::{sunder_kneels, sunder_rises, FLAME_I, SUNDER_LATE_MS, SUNDER_REJOIN};
use dfo_events::gate::brain::{
    attack_by_id, half, in_court, nearest_court, profile_of, AtkWord, Move, Profile, COURT_CENTRE, POSE_SLACK,
};
use dfo_events::gate::strike::{landing_pools, LandPool};
use dfo_render::PointLight;

/// The Flame's body as the relay's `sd.fl` says it.
#[derive(Clone, Debug, Default)]
pub struct FlameBody {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub mv: Option<Move>,
    pub atk: Option<AtkWord>,
    pub sh: f64,
    pub su: Option<f64>,
    pub sa: Option<f64>,
}
/// The Sundering's word (`sd`): the Flame's body, the halves' health and whole, when each half knelt (0 standing)
/// and when the halves rejoin (0 not yet).
#[derive(Clone, Debug, Default)]
pub struct Sunder {
    pub fl: FlameBody,
    pub h: [f64; 2],
    pub m: f64,
    pub kn: [f64; 2],
    pub rj: f64,
}
/// What the Flame reads of the court's state: his own view, the Sundering's word, the Wrath in flight, his marks.
#[derive(Clone, Debug, Default)]
pub struct CourtState {
    pub boss: BossView,
    pub sd: Option<Sunder>,
    pub wrath: Option<f64>,
    pub md: Option<Vec<String>>,
}

/// flameOf: the Flame's view of the court's state, or None while he stands whole.
pub fn flame_of(s: &CourtState) -> Option<BossView> {
    let sd = s.sd.as_ref()?;
    let f = &sd.fl;
    Some(BossView {
        x: f.x,
        z: f.z,
        yaw: f.yaw,
        mv: f.mv,
        atk: f.atk.clone(),
        shield_until: f.sh,
        stun_until: f.su,
        stun_at: f.sa,
        hp: sd.h[half::FLAME],
        max: sd.m,
        ..s.boss.clone()
    })
}

/// A moment the Flame makes this frame, for the court to play: a cue at it (the court places it), a landing's
/// bursts and its shake, its burning ground, or words to say.
#[derive(Clone, Debug, PartialEq)]
pub enum FlameEvent {
    Sound(Cue),
    Burst(AtkWord),
    Felt(AtkWord),
    Lay(Vec<LandPool>),
    Say(String),
}
/// The Flame's sprite art once the app has its archive loaded: a record's frame count and billboard size.
pub struct FlameArt<'a> {
    pub frame_count: &'a dyn Fn(u16) -> i64,
    pub size: &'a dyn Fn(u16) -> [f64; 2],
}
/// The Flame's sprite this frame: its archive, record, frame, mirroring, size, feet (the dungeon's frame) and flash.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlameSprite {
    pub archive: u16,
    pub record: u16,
    pub frame: i64,
    pub flip: bool,
    pub w: f64,
    pub h: f64,
    pub origin: [f64; 3],
    pub hit_flash: f64,
}
/// The body my blows meet: its number among the court's bodies, the halves' whole, its feet, height, radius, mobile
/// and whether its ward or its kneel turns a blow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlameTarget {
    pub i: i32,
    pub m: f64,
    pub feet: [f64; 3],
    pub height: f64,
    pub radius: f64,
    pub mobile: u16,
    pub warded: bool,
}
/// A blow of mine on the Flame, for the `hit` word (`b` the Flame's half; the caller adds its blow sequence).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlameBlow {
    pub d: f64,
    pub r: u8,
    pub b: usize,
}

/// An attack is its number and its moment.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    i: f64,
    at: f64,
}
const NO_MARK: Mark = Mark { i: -1.0, at: f64::NAN };
impl Mark {
    fn is(&self, atk: &AtkWord) -> bool {
        self.i == atk.i && self.at == atk.at
    }
    fn set(&mut self, atk: &AtkWord) {
        *self = Mark { i: atk.i, at: atk.at };
    }
}

/// JS `x | 0`.
fn int32(v: f64) -> i32 {
    if v.is_finite() {
        (v.trunc() as i64) as i32
    } else {
        0
    }
}

/// createGateFlame's display side.
pub struct GateFlame {
    cued: Mark,
    released: Mark,
    landed: Mark,
    quaked: Mark,
    pooled: Mark,
    hurt_at: f64,
    kn_heard: [i32; 2],
    rj_heard: f64,
    look: Option<Look>,
    shown: bool,
    sprite: Option<FlameSprite>,
    shape: Option<TelegraphShape>,
    mark: Option<TelegraphShape>,
    target: Option<FlameTarget>,
    profile: Option<(Option<Vec<String>>, Profile)>,
}
impl Default for GateFlame {
    fn default() -> Self {
        Self::new()
    }
}

impl GateFlame {
    pub fn new() -> Self {
        GateFlame {
            cued: NO_MARK,
            released: NO_MARK,
            landed: NO_MARK,
            quaked: NO_MARK,
            pooled: NO_MARK,
            hurt_at: f64::NEG_INFINITY,
            kn_heard: [0, 0],
            rj_heard: 0.0,
            look: None,
            shown: false,
            sprite: None,
            shape: None,
            mark: None,
            target: None,
            profile: None,
        }
    }
    /// A new night (or out of the court): every mark forgotten.
    pub fn reset(&mut self) {
        let look = self.look;
        *self = GateFlame { look, ..GateFlame::new() };
    }
    /// leave: out of the court, its sprite put away.
    pub fn leave(&mut self) {
        self.reset();
    }
    /// The Flame's profile for the court's marks (its half's), kept while the marks are.
    fn profile(&mut self, md: &Option<Vec<String>>) -> &Profile {
        if self.profile.as_ref().is_none_or(|(k, _)| k != md) {
            let words: Option<Vec<&str>> = md.as_ref().map(|v| v.iter().map(String::as_str).collect());
            self.profile = Some((md.clone(), profile_of(words.as_deref(), Some(half::FLAME as f64), true)));
        }
        &self.profile.as_ref().expect("set above").1
    }
    /// The archive the Flame's sprite is drawn from under aspect `aspect` (its Atronach's own), for the app to load.
    pub fn archive_of(aspect: Option<&str>) -> Option<u16> {
        dfo_mobiles::basics::basics(flame_look_of(aspect).mobile).map(|b| b.male_texture)
    }

    /// One frame: its voice, its words, its body, its ground's shape, its mark and the body my blows meet - none
    /// while he stands whole. `feet` mine and `cam` the eye, both in the dungeon's frame; `name` his; `mark_at(k)`
    /// where this screen sees marked fighter `k`; `art` the sprite's art once loaded.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        s: &CourtState,
        now: f64,
        feet: Option<[f64; 3]>,
        cam: Option<[f64; 3]>,
        name: &str,
        mark_at: &dyn Fn(usize) -> Option<[f64; 2]>,
        art: Option<&FlameArt>,
    ) -> Vec<FlameEvent> {
        let mut out = Vec::new();
        let f = flame_of(s);
        let Some(f) = f.filter(|_| s.boss.fell.is_none() && s.wrath.is_none()) else {
            self.shown = false;
            self.sprite = None;
            self.shape = None;
            self.mark = None;
            self.target = None;
            if s.sd.is_none() {
                self.kn_heard = [0, 0];
            }
            return out;
        };
        let sd = s.sd.as_ref().expect("a Flame's view has a Sundering");
        let p = self.profile(&s.md).clone();
        self.cue(&f, now, &p, &mut out);
        self.words(sd, now, &p, name, &mut out);
        self.draw_body(&f, now, &p, cam, art);
        self.shape = telegraph_shape(f.atk.as_ref(), f.phase, now, &p, mark_at);
        let [mx, mz] = boss_place(&f, now);
        let ember = ember_color(Some(p.aspect.id));
        let mut mark = mark_shape([mx, mz], f.yaw, if now < f.shield_until { WARD_COLOR } else { ember }, p.boss_r);
        mark.court = nearest_court(mx, mz) as i32;
        self.mark = Some(mark);
        self.target = None;
        if in_its_court(&f, now, feet) {
            let look = self.look.unwrap_or_else(|| flame_look_of(Some(p.aspect.id)));
            self.target = Some(FlameTarget {
                i: FLAME_I,
                m: sd.m,
                feet: court_to_dungeon(mx, 0.0, mz),
                height: p.boss_h,
                radius: p.boss_r,
                mobile: look.mobile,
                warded: now < f.shield_until || now < f.stun_until.unwrap_or(f64::NAN),
            });
        }
        out
    }

    /// Its voice and its landings: the wind-up's cue, the release, the landing's sound, bursts, shake and ground.
    fn cue(&mut self, f: &BossView, now: f64, p: &Profile, out: &mut Vec<FlameEvent>) {
        let Some(atk) = f.atk.as_ref() else { return };
        let Some(a) = attack_by_id(atk.a) else { return };
        let sound = |kind, out: &mut Vec<FlameEvent>| {
            if let Some(c) = boss_cue(kind, a, p) {
                out.push(FlameEvent::Sound(c));
            }
        };
        if !self.cued.is(atk) {
            self.cued.set(atk);
            if now < atk.at {
                sound(CueKind::Windup, out);
            }
        }
        if !self.released.is(atk) && now >= atk.at - RELEASE_LEAD_MS {
            self.released.set(atk);
            if now < atk.at {
                sound(CueKind::Release, out);
            }
        }
        let fresh = now < atk.at + a.active.max(1.0) + 400.0;
        if !self.landed.is(atk) && now >= atk.at {
            self.landed.set(atk);
            if fresh {
                sound(CueKind::Land, out);
                out.push(FlameEvent::Burst(atk.clone()));
                out.push(FlameEvent::Felt(atk.clone()));
            }
        }
        if !self.quaked.is(atk) && now >= atk.at && QUAKE_ON.contains(&a.key) {
            self.quaked.set(atk);
            if fresh {
                out.push(FlameEvent::Sound(CUE_QUAKE));
            }
        }
        if p.line(a).pool.is_some() && !self.pooled.is(atk) && now >= atk.at {
            self.pooled.set(atk);
            if fresh {
                out.push(FlameEvent::Lay(landing_pools(atk, p)));
            }
        }
    }

    /// The Sundering's moments, said while they are news: a half knelt, a half risen, the Rejoining.
    fn words(&mut self, sd: &Sunder, now: f64, p: &Profile, name: &str, out: &mut Vec<FlameEvent>) {
        for b in [half::BLADE, half::FLAME] {
            let kn = int32(sd.kn[b]);
            if kn != self.kn_heard[b] {
                let who = || half_name(b, Some(p.aspect.id), name);
                if kn > 0 && now - f64::from(kn) <= SUNDER_LATE_MS {
                    out.push(FlameEvent::Say(sunder_kneels(&who())));
                } else if kn == 0 && self.kn_heard[b] > 0 && sd.rj == 0.0 {
                    out.push(FlameEvent::Say(sunder_rises(&who())));
                }
                self.kn_heard[b] = kn;
            }
        }
        if sd.rj != 0.0 && sd.rj != self.rj_heard {
            self.rj_heard = sd.rj;
            if now - sd.rj <= SUNDER_LATE_MS {
                out.push(FlameEvent::Say(SUNDER_REJOIN.to_string()));
            }
        }
    }

    fn draw_body(&mut self, f: &BossView, now: f64, p: &Profile, cam: Option<[f64; 3]>, art: Option<&FlameArt>) {
        let look = flame_look_of(Some(p.aspect.id));
        self.look = Some(look);
        let archive = dfo_mobiles::basics::basics(look.mobile).map(|b| b.male_texture);
        let (Some(art), Some(archive)) = (art, archive) else {
            self.shown = false;
            self.sprite = None;
            return;
        };
        let act = boss_act(f, now, self.hurt_at);
        let [x, z] = boss_place(f, now);
        let at = court_to_dungeon(x, boss_hop(f, now), z);
        let fr = boss_frame(&act, f.yaw, at, Some(cam.unwrap_or(at)), art.frame_count);
        let [w, h] = (art.size)(fr.record);
        self.shown = true;
        self.sprite = Some(FlameSprite {
            archive,
            record: fr.record,
            frame: fr.frame,
            flip: fr.flip,
            w: w * look.scale * p.size,
            h: h * look.scale * p.size,
            origin: at,
            hit_flash: gate_hit_flash(self.hurt_at, f64::NEG_INFINITY, now),
        });
    }

    /// The body my blows meet beside his host's (read by the court's hostTargets).
    pub fn target(&self) -> Option<FlameTarget> {
        self.target
    }
    /// A blow of mine met the Flame: the hit request (whole points), and it flinches. Turned by its ward and its
    /// kneel, from outside its court, for a watcher, and for no whole point.
    pub fn hit(
        &mut self,
        s: &CourtState,
        d: f64,
        r: u8,
        now: f64,
        feet: Option<[f64; 3]>,
        watching: bool,
    ) -> Option<FlameBlow> {
        let f = flame_of(s)?;
        if s.boss.fell.is_some()
            || s.wrath.is_some()
            || r > dfo_events::gate::brain::hit_kinds::SPELL
            || now < f.shield_until
            || now < f.stun_until.unwrap_or(f64::NAN)
            || !in_its_court(&f, now, feet)
        {
            return None;
        }
        let dmg = dfo_events::js::round(d);
        if !(dmg >= 1.0) || watching {
            return None;
        }
        self.hurt_at = now;
        Some(FlameBlow { d: dmg, r, b: half::FLAME })
    }
    /// Its mark and its telegraph, for the court's telegraph pass.
    pub fn shapes(&self) -> Vec<&TelegraphShape> {
        self.mark.iter().chain(self.shape.iter()).collect()
    }
    /// Its glow, for the court's light channel.
    pub fn light(&self, s: &CourtState, now: f64) -> Option<PointLight> {
        let f = flame_of(s).filter(|_| self.shown)?;
        let p = self.profile.as_ref().map(|(_, p)| p)?;
        boss_glow(&f, now, p)
    }
    /// Its sprite, for the billboard pass.
    pub fn sprite(&self) -> Option<FlameSprite> {
        self.sprite.filter(|_| self.shown)
    }
    /// Whether it walks or runs this frame (its Morrowind body's gait).
    pub fn act(&self, s: &CourtState, now: f64) -> Option<Act> {
        flame_of(s).map(|f| boss_act(&f, now, self.hurt_at).act)
    }
}

/// Do my feet (the dungeon's frame) stand in the Flame's court? The relay takes a blow on it from nowhere else.
fn in_its_court(f: &BossView, now: f64, feet: Option<[f64; 3]>) -> bool {
    let Some(feet) = feet else { return false };
    let (mx, mz) = (feet[0] - COURT_CENTRE[0], feet[2] - COURT_CENTRE[2]);
    let [x, z] = boss_place(f, now);
    in_court(mx, mz, nearest_court(x, z), POSE_SLACK)
}

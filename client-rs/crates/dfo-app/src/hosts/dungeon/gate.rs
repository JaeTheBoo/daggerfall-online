//! His host on the Burning Court (src/scenes/gate/gateHost.js `createGateHost`), as far as this screen shows it from
//! the court's state (dfo-net gate_feed's fold, the relay's `lg`): a wave's rising said once, each one gone played out
//! in words (drunk, felled, the Tithe-Imp caught or fled, the bearers crumbled), where each one stands for the
//! target bar and the hit frames, the ward's and the tithe's glow, and each one heard (hostCue: rising, winding up,
//! landing, hurt, falling, drunk). The shapes on the floor are the gate feed's (`floor_of`); the sprites and the blows'
//! verdicts on my feet are not stood here (a verdict is the server's).

use std::collections::{HashMap, HashSet};

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_events::gate::brain::{
    attack_by_id, host, host_at, host_blow, profile_of, Move, COURT_CENTRE, HOST_KINDS, HOST_RISE_MS,
};
use dfo_events::gate::law::{gate_boss_of, GATE_BOSSES};
use dfo_events::gate::link::boss_at;
use dfo_hosts::events::gate_boss::{BODY_FALL, BURNING, WARD_COLOR};
use dfo_hosts::gate::host::{
    host_look_of, text, wave_line, HostLook, BOSS_MOBILE, HOST_HURT_GAP_MS, HOST_LATE_MS, HOST_LIGHT_RANGE,
    HOST_LIGHT_Y, TITHE_GOLD,
};
use dfo_intent::{Mobile, MobileAnim, MobileKind};
use serde_json::Value;

/// One of his host standing, as this screen sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct HostBody {
    pub i: i64,
    pub look: HostLook,
    /// Its feet in the dungeon's frame, and its health as the relay last said it.
    pub feet: [f64; 3],
    pub hp: f64,
    /// What its picture shows (gateBoss.js hostAct), its facing, and how far under the floor it still stands rising.
    pub anim: MobileAnim,
    pub yaw: f64,
    pub sink: f64,
    /// Its frame on the relay's clock (hostAct's), pinned over the mobiles' own clock.
    pub shown: HostFrame,
}

/// gateBoss.js HOST_FLINCH_MS: how long a blow on one flinches it.
const HOST_FLINCH_MS: f64 = 350.0;
/// The court's host bodies' ids among the drawn mobiles (clear of the server's and peers' numbers).
const HOST_MOBILE_ID: u64 = 0x6A7E_0000_0000;

/// gateBoss.js hostAct: what its picture shows (rising and idle stand, a wind-up and its strike attack, a hurt
/// flinches, a walk moves), its frame on the relay's clock `t` and whether that frame loops (bossFrame wraps a looping
/// one and holds the last of one that does not), and how far under the floor a rising one still stands.
fn act_of(a: &Value, k: i64, t: f64, hurt_at: f64, look: &HostLook) -> (MobileAnim, f64, HostFrame) {
    use dfo_mobiles::unit::{state_anims, State, FLY_ANIM_SPEED, HURT_ANIM_SPEED, PRIMARY_ATTACK_ANIM_SPEED};
    let ku = k.clamp(0, 7) as usize;
    // AUDIT WB11 C1/C7: a flyer moves and idles at FLY_ANIM_SPEED, every other table at its own pace
    let fps = |st: State| {
        dfo_mobiles::basics::basics(look.mobile)
            .and_then(|b| state_anims(st, look.mobile, b, false, look.winged))
            .map_or(0.0, |t| t[0].fps)
    };
    let flyer = look.winged || look.hover > 0.0;
    let (pace, idle_pace) = if flyer { (FLY_ANIM_SPEED, FLY_ANIM_SPEED) } else { (fps(State::Move), fps(State::Idle)) };
    let frame = |n: f64, looping: bool| HostFrame { frame: n.floor() as i64, looping };
    let since = t - f(a, "rose");
    if since < HOST_RISE_MS[ku] {
        let sink = HOST_KINDS[ku].h * (1.0 - since.max(0.0) / HOST_RISE_MS[ku]);
        return (MobileAnim::Idle, sink, frame(since.max(0.0) / 1000.0 * idle_pace, true));
    }
    // gateStrike.js hostTelegraphAt: its wind-up's share, and how long since it landed
    if let Some((at, windup)) = a
        .get("atk")
        .filter(|v| v.is_object())
        .map(|atk| f(atk, "at"))
        .filter(|at| at.is_finite())
        .zip(host_blow(k as f64).map(|b| b.windup))
    {
        if t < at {
            let share = ((t - (at - windup)) / windup).clamp(0.0, 1.0);
            let n = if look.winged || share < 0.5 { 0.0 } else { 1.0 };
            return (MobileAnim::Attack { roll: 1 }, 0.0, frame(n, false));
        }
        if t - at < 600.0 {
            let run = (t - at) / 1000.0 * PRIMARY_ATTACK_ANIM_SPEED;
            let n = if look.winged { run } else { 2.0 + run };
            return (MobileAnim::Attack { roll: 1 }, 0.0, frame(n, look.winged));
        }
    }
    if t - hurt_at >= 0.0 && t - hurt_at < HOST_FLINCH_MS {
        return (MobileAnim::Hurt, 0.0, frame((t - hurt_at) / 1000.0 * HURT_ANIM_SPEED, look.winged));
    }
    if let Some(m) = move_of(a.get("mv")).filter(|m| m.v > 0.0) {
        let [x, z] = host_at(f(a, "x"), f(a, "z"), Some(&m), t);
        if (m.tx - x).hypot(m.tz - z) > 0.05 {
            return (MobileAnim::Move, 0.0, frame(t / 1000.0 * pace, true));
        }
    }
    (MobileAnim::Idle, 0.0, frame(t / 1000.0 * idle_pace, true))
}

/// A host body's frame as hostAct counts it on the relay's clock: the frame and whether it loops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostFrame {
    pub frame: i64,
    pub looping: bool,
}

/// A glow one of them casts: where, how far, its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostLight {
    pub at: [f64; 3],
    pub range: f64,
    pub color: [f64; 3],
}

/// What a body has been heard doing: its health last seen, when its hurt was last heard, the blow (its landing's
/// clock) whose wind-up and whose landing were cued.
#[derive(Clone, Copy)]
struct Heard {
    hp: f64,
    hurt_at: f64,
    wound: f64,
    landed: f64,
}

/// The host's mobiles' bark and attack sounds (src/characters/enemy/enemyBasics.js barkSound, attackSound).
fn voice_of(mobile: u16) -> (u32, u32) {
    match mobile {
        25 => (190, 191),
        26 => (193, 194),
        27 => (196, 197),
        29 => (202, 203),
        31 => (208, 209),
        32 => (211, 212),
        35 => (220, 221),
        36 => (223, 224),
        37 => (226, 227),
        38 => (229, 230),
        _ => (119, 120),
    }
}

/// gateBoss.js hostCue(kind, mobile) heard at `p`: audio.play3d with a linear fall over its reach, pitched.
fn host_cue(kind: &str, mobile: u16, p: [f64; 3]) -> Option<Cue> {
    let (bark, attack) = voice_of(mobile);
    let (clip, pitch, volume, reach) = match kind {
        "rise" => (bark, 0.92, 1.15, 55.0),
        "windup" => (bark, 1.0, 1.0, 40.0),
        "land" => (attack, 1.0, 1.1, 40.0),
        "hurt" => (bark, 1.2, 0.8, 30.0),
        "fall" => (BODY_FALL, 1.1, 1.0, 40.0),
        "drunk" => (BURNING, 0.6, 1.6, 70.0),
        _ => return None,
    };
    Some(play3d(clip, p, volume, reach, pitch))
}

fn play3d(clip: u32, p: [f64; 3], volume: f64, reach: f64, pitch: f64) -> Cue {
    let opts =
        Opts3d { max_distance: Some(reach), pitch: Some(pitch), distance_model: Some("linear"), ..Default::default() };
    Cue::Play3d { clip: Clip::Index(clip), pos: p, volume, opts }
}

/// courtToDungeon: a point of the court's frame in the dungeon's.
fn court(x: f64, y: f64, z: f64) -> [f64; 3] {
    [COURT_CENTRE[0] + x, COURT_CENTRE[1] + y, COURT_CENTRE[2] + z]
}

/// The host's memory between frames: the fight's day, the waves said, the gone seen, the crumbles said.
#[derive(Default)]
pub struct GateHost {
    day: Option<f64>,
    seen: HashMap<i64, HostLook>,
    heard: HashMap<i64, Heard>,
    /// The sounds this frame, for the client's bus (drained each frame).
    pub cues: Vec<Cue>,
    waves_said: HashSet<String>,
    gone_seen: HashSet<String>,
    crumble_said: HashSet<String>,
    pub bodies: Vec<HostBody>,
    pub lights: Vec<HostLight>,
}

fn f(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn move_of(v: Option<&Value>) -> Option<Move> {
    let m = v.filter(|m| m.is_object())?;
    Some(Move { x: f(m, "x"), z: f(m, "z"), tx: f(m, "tx"), tz: f(m, "tz"), v: f(m, "v"), at: f(m, "at") })
}
fn rows<'a>(s: &'a Value, k: &str) -> &'a [Value] {
    s.pointer(&format!("/lg/{k}")).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The court's fight's aspect (profileOf) and his name (gateCourt.js bossOf).
fn fight_of(s: &Value) -> (&'static str, &'static str) {
    let md: Option<Vec<&str>> =
        s.get("md").and_then(Value::as_array).map(|v| v.iter().filter_map(Value::as_str).collect());
    let sd = s.get("sd").is_some_and(|v| !v.is_null() && v != &Value::Bool(false) && v.as_f64() != Some(0.0));
    let aspect = profile_of(md.as_deref(), None, sd).aspect.id;
    let id = s.get("boss").and_then(Value::as_str);
    let boss = GATE_BOSSES.iter().find(|b| Some(b.id) == id).unwrap_or_else(|| gate_boss_of(f(s, "day")));
    (aspect, boss.name)
}

impl GateHost {
    /// His host as the mobiles' billboards draw them (gateHost.js draw): each standing body's look at its feet.
    // shortcut: the Tithe-Imp's scale, a body's fall and its sinking crumble are not drawn (the mobiles' pass has no
    // scale or sink of its own); a gone body leaves at once.
    pub fn mobiles(&self) -> Vec<Mobile> {
        (self.bodies.iter())
            .map(|b| Mobile {
                id: HOST_MOBILE_ID + b.i as u64,
                kind: MobileKind::Monster { mobile_type: b.look.mobile, female: false },
                anim: b.anim,
                feet: b.feet.map(|v| v as f32),
                yaw: if b.yaw.is_finite() { b.yaw as f32 } else { 0.0 },
            })
            .collect()
    }

    /// Each drawn body's frame on the relay's clock, by its mobile's id (the sprites pin these over their own clock).
    pub fn frames(&self) -> impl Iterator<Item = (u64, HostFrame)> + '_ {
        self.bodies.iter().map(|b| (HOST_MOBILE_ID + b.i as u64, b.shown))
    }

    /// Out of the court: every body put away and the fight forgotten.
    pub fn leave(&mut self) {
        *self = GateHost::default();
    }

    /// One frame of the court's state `s` at the relay's clock `t` (ms): answers the lines his host says now.
    pub fn frame(&mut self, s: &Value, t: f64) -> Vec<String> {
        let day = s.get("day").and_then(Value::as_f64);
        if day.is_none() || s.get("lg").is_none_or(Value::is_null) {
            if self.day.is_some() || !self.bodies.is_empty() {
                self.leave();
            }
            return Vec::new();
        }
        if day != self.day {
            self.leave();
            self.day = day;
        }
        let (aspect, boss) = fight_of(s);
        let fell = s.get("fell").is_some_and(|v| !v.is_null() && v != &Value::Bool(false));
        let wrath = s.get("wrath").is_some_and(|v| !v.is_null());
        let shield_until = f(s, "shieldUntil");
        let (mut out, mut bodies, mut lights) = (Vec::new(), Vec::new(), Vec::new());
        for a in rows(s, "ads") {
            let (i, k) = (f(a, "i") as i64, f(a, "k") as i64);
            let new = !self.seen.contains_key(&i);
            let look = self.seen.entry(i).or_insert_with(|| host_look_of(k, aspect)).clone();
            let rose = f(a, "rose");
            let [x, z] = host_at(f(a, "x"), f(a, "z"), move_of(a.get("mv")).as_ref(), t);
            let hp = f(a, "h");
            let fresh = rose.is_finite() && t - rose <= HOST_LATE_MS && !fell && !wrath;
            let nan = f64::NAN;
            let heard =
                self.heard.entry(i).or_insert(Heard { hp, hurt_at: f64::NEG_INFINITY, wound: nan, landed: nan });
            if new && fresh {
                self.cues.extend(host_cue("rise", look.mobile, court(x, 1.0, z)));
            }
            if hp < heard.hp && t - heard.hurt_at >= HOST_HURT_GAP_MS {
                heard.hurt_at = t;
                self.cues.extend(host_cue("hurt", look.mobile, court(x, 1.2, z)));
            }
            heard.hp = hp;
            let heard_hurt = heard.hurt_at;
            // its blow: cued at its word, heard landing (its verdict on my feet is the server's)
            if let Some(atk) = a.get("atk").filter(|v| v.is_object()) {
                let (at, p) = (f(atk, "at"), court(f(atk, "x"), 1.0, f(atk, "z")));
                let windup = host_blow(k as f64).map_or(0.0, |b| b.windup);
                if heard.wound != at {
                    heard.wound = at;
                    if t < at && at - t <= windup + HOST_LATE_MS {
                        self.cues.extend(host_cue("windup", look.mobile, p));
                    }
                }
                if heard.landed != at && t >= at {
                    heard.landed = at;
                    if t - at <= HOST_LATE_MS {
                        self.cues.extend(host_cue("land", look.mobile, p));
                    }
                }
            }
            if fresh && new {
                let wave = format!("{k}@{rose}");
                if self.waves_said.insert(wave) {
                    // the Vanguard's waves are said by the court's own words
                    let vg = s.pointer("/vg/0").and_then(Value::as_f64);
                    out.extend(wave_line(vg, k, look.plural));
                }
            }
            let at = [COURT_CENTRE[0] + x, COURT_CENTRE[1] + look.hover, COURT_CENTRE[2] + z];
            let (bearer, tithe) = (k == host::BEARER as i64, k == host::TITHE as i64);
            if (bearer && t < shield_until) || tithe {
                let c = if tithe { TITHE_GOLD } else { WARD_COLOR };
                #[allow(clippy::approx_constant)] // the JS's own 6.283, not TAU
                let seed = (i as f64 * 0.618_033_9) % 1.0 * 6.283;
                let g = 0.8 + 0.25 * (t / 180.0 + seed).sin();
                let at = [at[0], COURT_CENTRE[1] + HOST_LIGHT_Y, at[2]];
                lights.push(HostLight { at, range: HOST_LIGHT_RANGE, color: c.map(|v| v * g) });
            }
            let (anim, sink, shown) = act_of(a, k, t, heard_hurt, &look);
            let feet = [at[0], at[1] - sink, at[2]];
            bodies.push(HostBody { i, look, feet, hp: f(a, "h"), anim, yaw: f(a, "yaw"), sink, shown });
        }
        let bearer = host::BEARER as f64;
        let gone = rows(s, "gone");
        let unseen = |g: &Value| format!("{}@{}", f(g, "i"), f(g, "at"));
        let mut left = rows(s, "ads").iter().filter(|a| f(a, "k") == bearer).count() as i64
            + (gone.iter())
                .filter(|g| f(g, "k") == bearer && f(g, "w") == 0.0 && !self.gone_seen.contains(&unseen(g)))
                .count() as i64;
        let wrath_gathers =
            s.pointer("/atk/a").and_then(Value::as_f64).and_then(attack_by_id).is_some_and(|a| a.key == "wrath");
        for g in gone {
            let key = unseen(g);
            if !self.gone_seen.insert(key) {
                continue;
            }
            let (k, w) = (f(g, "k"), f(g, "w"));
            if k == bearer && w == 0.0 {
                left -= 1;
            }
            let i = f(g, "i") as i64;
            let look = self.seen.remove(&i).unwrap_or_else(|| host_look_of(k as i64, aspect));
            if t - f(g, "at") > HOST_LATE_MS {
                continue;
            }
            let who = g.get("n").and_then(Value::as_str).unwrap_or("");
            let p = court(f(g, "x"), 1.0, f(g, "z"));
            if w == 1.0 {
                self.cues.extend(host_cue("drunk", look.mobile, p));
                // his growl over the fire (BOSS_CUES.growl: his bark low), where he walks
                let [bx, bz] = boss_at(f(s, "x"), f(s, "z"), move_of(s.get("mv")).as_ref(), t);
                self.cues.push(play3d(voice_of(BOSS_MOBILE).0, court(bx, 2.5, bz), 0.75, 60.0, 0.36));
            } else {
                self.cues.extend(host_cue("fall", look.mobile, p));
            }
            if w == 1.0 {
                out.push(text::drunk(boss, look.name));
            } else if k == bearer && w == 0.0 {
                out.push(text::felled(who, left));
            } else if k == host::TITHE as f64 && !fell && !wrath {
                out.push(if w == 0.0 { text::tithe_caught(who) } else { text::TITHE_ESCAPED.into() });
            } else if k == bearer
                && w == 2.0
                && !fell
                && !wrath
                && !wrath_gathers
                && self.crumble_said.insert(f(g, "at").to_string())
            {
                out.push(text::CRUMBLED.into());
            }
        }
        let live: HashSet<i64> = bodies.iter().map(|b| b.i).collect();
        self.seen.retain(|i, _| live.contains(i));
        self.heard.retain(|i, _| live.contains(i));
        (self.bodies, self.lights) = (bodies, lights);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn court(ads: Value, gone: Value) -> Value {
        json!({ "day": 3, "lg": { "ads": ads, "gone": gone }, "shieldUntil": 5000 })
    }

    #[test]
    fn a_wave_is_said_once_as_it_rises_and_a_bearer_glows_under_his_ward() {
        let mut h = GateHost::default();
        let s = court(json!([{ "i": 1, "k": 2, "h": 50, "x": 3, "z": 4, "mv": null, "rose": 900 }]), json!([]));
        assert_eq!(h.frame(&s, 1000.0), vec![text::BEARERS.to_string()]);
        assert!(h.frame(&s, 1100.0).is_empty(), "said once");
        assert_eq!(h.bodies.len(), 1);
        assert_eq!(h.bodies[0].feet[0], COURT_CENTRE[0] + 3.0);
        assert_eq!(h.lights.len(), 1, "a bearer glows while his ward holds");
        h.frame(&s, 6000.0);
        assert!(h.lights.is_empty(), "his ward gone, the glow too");
    }

    #[test]
    fn the_gone_are_played_out_in_words_once() {
        let mut h = GateHost::default();
        let ads = json!([{ "i": 2, "k": 2, "h": 50, "x": 0, "z": 0, "rose": -5000 }]);
        let gone = json!([{ "i": 1, "k": 2, "w": 0, "n": "Mara", "at": 1000, "x": 0, "z": 0 }]);
        assert_eq!(h.frame(&court(ads, gone.clone()), 1500.0), vec![text::felled("Mara", 1)]);
        assert!(h.frame(&court(json!([]), gone), 1600.0).is_empty(), "seen once");
        let drunk = json!([{ "i": 9, "k": 0, "w": 1, "at": 2000, "x": 0, "z": 0 }]);
        let said = h.frame(&court(json!([]), drunk), 2100.0);
        assert!(said[0].ends_with("reaches Valkynaz Ruhn and heals him."), "{said:?}");
        let stale = json!([{ "i": 8, "k": 6, "w": 0, "at": 0, "x": 0, "z": 0 }]);
        assert!(h.frame(&court(json!([]), stale), 9000.0).is_empty(), "a stale word is not said");
    }

    #[test]
    fn no_fight_no_host() {
        let mut h = GateHost::default();
        h.frame(&court(json!([{ "i": 1, "k": 0, "x": 0, "z": 0 }]), json!([])), 0.0);
        assert!(h.frame(&json!({ "day": null }), 0.0).is_empty());
        assert!(h.bodies.is_empty());
    }

    #[test]
    fn each_one_is_heard_rising_hurt_and_falling_and_drawn() {
        let mut h = GateHost::default();
        let ad = |hp: f64| json!([{ "i": 1, "k": 0, "h": hp, "x": 0, "z": 0, "rose": 900 }]);
        h.frame(&court(ad(50.0), json!([])), 1000.0);
        assert_eq!(h.cues.len(), 1, "its rising");
        h.cues.clear();
        h.frame(&court(ad(40.0), json!([])), 1100.0);
        assert_eq!(h.cues.len(), 1, "its hurt");
        h.cues.clear();
        h.frame(&court(ad(30.0), json!([])), 1200.0);
        assert!(h.cues.is_empty(), "a hurt is heard at most every HOST_HURT_GAP_MS");
        let m = h.mobiles();
        assert_eq!((m.len(), m[0].anim), (1, MobileAnim::Idle));
        assert!(m[0].feet[1] < (COURT_CENTRE[1] + h.bodies[0].look.hover) as f32, "still rising out of the floor");
        let gone = json!([{ "i": 1, "k": 0, "w": 0, "at": 1250, "x": 0, "z": 0 }]);
        h.frame(&court(json!([]), gone), 1300.0);
        assert_eq!(h.cues.len(), 1, "its fall");
        assert!(h.mobiles().is_empty());
    }

    #[test]
    fn a_body_s_frame_is_counted_on_the_relay_s_clock() {
        let mut h = GateHost::default();
        // a Harrier (kind 0) long risen, its blow landed 150 ms ago: its strike's third frame, held at its last
        let ad =
            json!([{ "i": 1, "k": 0, "h": 50, "x": 0, "z": 0, "rose": -60000, "atk": { "at": 9850, "x": 0, "z": 0 } }]);
        h.frame(&court(ad, json!([])), 10_000.0);
        let (_, f) = h.frames().next().unwrap();
        assert_eq!(h.bodies[0].anim, MobileAnim::Attack { roll: 1 });
        if !h.bodies[0].look.winged {
            assert_eq!(f, HostFrame { frame: 3, looping: false });
        }
        // standing idle: the frame is the clock's, the same on every screen at the same moment
        let idle = json!([{ "i": 1, "k": 0, "h": 50, "x": 0, "z": 0, "rose": -60000 }]);
        h.frame(&court(idle.clone(), json!([])), 20_000.0);
        let a = h.frames().next().unwrap().1;
        let mut other = GateHost::default();
        other.frame(&court(idle, json!([])), 20_000.0);
        assert_eq!(other.frames().next().unwrap().1, a);
        assert!(a.looping && a.frame > 0);
    }
}

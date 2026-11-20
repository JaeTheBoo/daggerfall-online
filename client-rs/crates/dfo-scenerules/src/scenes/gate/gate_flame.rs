//! The Sundering's Flame on my screen (`src/scenes/gate/gateFlame.js`), its rules as a plain struct: the strike
//! verdict on my feet once a blow, the Sundering's moments said while they are news (the knelt and risen halves and
//! the Rejoining), the halves' names and whether a blow of mine on the Flame goes out. Its body, voice and ground are
//! the drawing thread's.

use dfo_events::gate::brain::{half, profile_of, AtkWord, COURT_CENTRE};
use dfo_events::gate::strike::strike_verdict;
use serde_json::json;

use crate::js::{is_js_space, round, t, to_int32};

/// `SUNDER_LATE_MS`: a moment is said while it is this fresh.
pub const SUNDER_LATE_MS: f64 = 2000.0;

/// src/world/gate/gateBoss.js `halfName`: half `b`'s name for a boss named `name` (its last word, "Ruhn" for none) under aspect
/// `aspect` - the Blade's, or the aspect's fire made flesh.
pub fn half_name(b: usize, aspect: &str, name: &str) -> String {
    let boss = name.split(is_js_space).rfind(|w| !w.is_empty()).unwrap_or("Ruhn");
    let args = json!({ "boss": boss });
    if b != half::FLAME {
        return t("gate.sunder.blade", "{boss}'s Blade", &args);
    }
    match aspect {
        "rime" => t("gate.sunder.rime", "{boss}'s Rime", &args),
        "storm" => t("gate.sunder.storm", "{boss}'s Storm", &args),
        "venom" => t("gate.sunder.venom", "{boss}'s Venom", &args),
        _ => t("gate.sunder.flame", "{boss}'s Flame", &args),
    }
}

/// The Sundering as a frame hears it: the fight's marks, the Flame's blow in flight, each half's kneel (its moment,
/// 0 standing) and the Rejoining's moment (0 none).
#[derive(Clone, Debug, PartialEq)]
pub struct SunderWord {
    pub md: Option<Vec<String>>,
    pub atk: Option<AtkWord>,
    pub kn: [f64; 2],
    pub rj: f64,
}

/// What a frame came to: the lines said and whether the Flame's blow landed on me.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlameFrame {
    pub said: Vec<String>,
    pub landed: bool,
}

/// The Flame's state between frames: the blow last judged, the last frame's moment and what was heard of the
/// kneels and the Rejoining.
#[derive(Clone, Debug, PartialEq)]
pub struct GateFlame {
    judged: (f64, f64),
    prev_t: f64,
    kn_heard: [i32; 2],
    rj_heard: f64,
}

impl Default for GateFlame {
    fn default() -> Self {
        GateFlame { judged: (-1.0, f64::NAN), prev_t: f64::NEG_INFINITY, kn_heard: [0, 0], rj_heard: 0.0 }
    }
}

impl GateFlame {
    /// `reset`: a new fight.
    pub fn reset(&mut self) {
        *self = GateFlame::default();
    }
    /// `frame(s, now)`: `sd` the Sundering (None while he stands whole), `over` the fight fallen or in wrath, `feet` mine
    /// in the dungeon's frame, `standing` whether I stand alive, `boss` his name.
    pub fn frame(
        &mut self,
        sd: Option<&SunderWord>,
        over: bool,
        now: f64,
        feet: Option<[f64; 3]>,
        standing: bool,
        boss: &str,
    ) -> FlameFrame {
        let mut out = FlameFrame::default();
        let Some(s) = sd.filter(|_| !over) else {
            if sd.is_none() {
                self.kn_heard = [0, 0];
            }
            self.prev_t = now;
            return out;
        };
        let marks: Option<Vec<&str>> = s.md.as_ref().map(|m| m.iter().map(String::as_str).collect());
        let p = profile_of(marks.as_deref(), Some(half::FLAME as f64), true);
        if let (Some(atk), Some(f)) = (s.atk.as_ref(), feet.filter(|_| standing)) {
            if !(self.judged.0 == atk.i && self.judged.1 == atk.at) {
                let v = strike_verdict(atk, f[0] - COURT_CENTRE[0], f[2] - COURT_CENTRE[2], now, self.prev_t, &p);
                if v != "wait" {
                    self.judged = (atk.i, atk.at);
                    out.landed = v == "hit";
                }
            }
        }
        for b in [half::BLADE, half::FLAME] {
            let kn = to_int32(s.kn[b]);
            if kn != self.kn_heard[b] {
                let name = || half_name(b, p.aspect.id, boss);
                let args = |n: String| json!({ "name": n });
                if kn > 0 && now - f64::from(kn) <= SUNDER_LATE_MS {
                    out.said.push(t("gate.sunder.kneels", "{name} kneels! Bring the other half down!", &args(name())));
                } else if kn == 0 && self.kn_heard[b] > 0 && !(s.rj != 0.0 && !s.rj.is_nan()) {
                    out.said.push(t("gate.sunder.rises", "{name} rises.", &args(name())));
                }
                self.kn_heard[b] = kn;
            }
        }
        if s.rj != 0.0 && !s.rj.is_nan() && s.rj != self.rj_heard {
            self.rj_heard = s.rj;
            if now - s.rj <= SUNDER_LATE_MS {
                out.said.push(t("gate.sunder.rejoin", "The halves rejoin in the first court. Run back!", &json!({})));
            }
        }
        self.prev_t = now;
        out
    }
}

/// `hit`'s gate: the whole points a blow of mine (`d`, kind `r`) on the Flame sends, or None - turned by its ward
/// (`shield`) and its kneel (`stun`), from outside its court, under a point, or from a watcher. `kinds` the wire's
/// blow kinds.
#[allow(clippy::too_many_arguments)]
pub fn flame_blow(
    d: f64,
    r: f64,
    now: f64,
    shield: f64,
    stun: f64,
    in_court: bool,
    watching: bool,
    over: bool,
) -> Option<f64> {
    if over || !(0.0..=2.0).contains(&r) || r.fract() != 0.0 || now < shield || now < stun || !in_court {
        return None;
    }
    let dmg = round(d);
    (dmg >= 1.0 && !watching).then_some(dmg)
}

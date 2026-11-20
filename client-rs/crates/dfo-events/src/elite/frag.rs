//! The fragments' hazards, engines and kits the client draws and predicts, ported from
//! `src/net/eliteGates/egFragLaw.js`: each hazard's law, the parts it shows at a moment and whether one bites, the wisp's
//! and the mist's paths, the Eclipse's shafts, the engines and the fragment kits.

use dfo_motor::jsmath;
use serde_json::Value;

use crate::js::num_str;

use super::shape::{eg_in_shape, sh_disc, sh_lane, Shape};
use super::span::{EG_SLAG_CRUST_S, EG_SLAG_CYCLE_S, EG_SLAG_MOLTEN_S, EG_SLAG_TELL_S};

/// A slag crossing's crust step, in centimetres (w, d).
pub const EG_SLAG_STEP: (f64, f64) = (400.0, 300.0);
/// The Eclipse's ring, in metres.
pub const EG_ECLIPSE_RING_M: f64 = 9.0;
/// How near an engine a body stands to work it.
pub const EG_ENGINE_REACH_M: f64 = 2.0;

/// A hazard's law (`EG_HAZARDS`): its clock in ms and its bite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HazardLaw {
    /// Its key.
    pub key: &'static str,
    /// The tell before it goes live.
    pub tell: f64,
    /// How long it is live.
    pub live: f64,
    /// Its period.
    pub period: f64,
    /// The cascade's gap between lanes.
    pub every: f64,
    /// The cascade's rest.
    pub rest: f64,
    /// The slag's crust.
    pub crust: f64,
    /// The share of health it takes.
    pub pct: f64,
    /// Its element.
    pub el: Option<&'static str>,
    /// What it aims at.
    pub aim: &'static str,
    /// Its name.
    pub name: &'static str,
    /// Its radius (wisp, Eclipse).
    pub r: f64,
    /// The wisp's break.
    pub brk: f64,
    /// The Eclipse's shafts' pace.
    pub mps: f64,
}

const fn hz(
    key: &'static str,
    tell: f64,
    live: f64,
    period: f64,
    pct: f64,
    el: Option<&'static str>,
    aim: &'static str,
    name: &'static str,
) -> HazardLaw {
    HazardLaw {
        key,
        tell,
        live,
        period,
        every: 0.0,
        rest: 0.0,
        crust: 0.0,
        pct,
        el,
        aim,
        name,
        r: 0.0,
        brk: 0.0,
        mps: 0.0,
    }
}

/// `EG_HAZARDS`.
pub const EG_HAZARDS: [HazardLaw; 11] = [
    hz("fall", 1000.0, 2000.0, 5000.0, 0.15, Some("fire"), "trav", "Fire Fall"),
    hz("surge", 1000.0, 1000.0, 8000.0, 0.2, Some("fire"), "fight", "Magma Surge"),
    hz("basalt", 1200.0, 300.0, 7000.0, 0.2, None, "fight", "Falling Basalt"),
    HazardLaw { every: 1500.0, rest: 4000.0, ..hz("cascade", 1200.0, 400.0, 0.0, 0.2, None, "fight", "The Cascade") },
    HazardLaw { r: 3.0, brk: 6.0, ..hz("wisp", 0.0, 4000.0, 0.0, 0.03, None, "fight", "Soul-Wisp") },
    hz("mist", 1000.0, 3000.0, 12_000.0, 0.0, None, "sight", "Mist Surge"),
    hz("hammer", 1400.0, 300.0, 6000.0, 0.2, None, "fight", "Hammer Drop"),
    HazardLaw {
        crust: EG_SLAG_CRUST_S * 1e3,
        ..hz(
            "slag",
            EG_SLAG_TELL_S * 1e3,
            EG_SLAG_MOLTEN_S * 1e3,
            EG_SLAG_CYCLE_S * 1e3,
            0.2,
            Some("fire"),
            "fight",
            "Slag Spill",
        )
    },
    hz("tide", 5000.0, 15_000.0, 60_000.0, 0.1, Some("fire"), "fight", "Magma Tide"),
    HazardLaw {
        r: 3.0,
        mps: 1.5,
        ..hz("eclipse", 6000.0, 500.0, 40_000.0, 0.3, Some("shock"), "check", "The Eclipse")
    },
    hz("hammerline", 1400.0, 300.0, 5000.0, 0.2, None, "trav", "Forge Hammer"),
];

/// A hazard's law by key.
pub fn eg_hazard(kind: &str) -> Option<&'static HazardLaw> {
    EG_HAZARDS.iter().find(|h| h.key == kind)
}

/// An engine a company may work (`EG_ENGINES`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Engine {
    /// Its key.
    pub key: &'static str,
    /// Its name.
    pub name: &'static str,
    /// What it does.
    pub what: &'static str,
    /// Its shape: "lane" or "disc".
    pub sh: &'static str,
    /// The share of health it takes from lesser foes.
    pub pct: f64,
    /// How long it floods (ms).
    pub flood: Option<f64>,
    /// It works once.
    pub once: bool,
    /// How long it stuns (ms).
    pub stun: Option<f64>,
    /// How long it lights (ms).
    pub lit: Option<f64>,
    /// How long it stuns the lord (ms).
    pub lord_stun: Option<f64>,
}

const fn engine(key: &'static str, name: &'static str, what: &'static str, sh: &'static str, pct: f64) -> Engine {
    Engine { key, name, what, sh, pct, flood: None, once: false, stun: None, lit: None, lord_stun: None }
}

/// `EG_ENGINES`.
pub const EG_ENGINES: [Engine; 5] = [
    Engine {
        flood: Some(6000.0),
        ..engine(
            "sluice",
            "the Sluice",
            "floods a channel for 6 s, and lesser foes caught in it lose 40% of their health",
            "lane",
            0.4,
        )
    },
    Engine { once: true, ..engine("shelf", "the Shelf", "topples once onto the lesser foes", "lane", 0.5) },
    Engine {
        stun: Some(4000.0),
        ..engine("soulbell", "the Soul-Bell", "stuns Wraiths and Binders for 4 s", "disc", 0.0)
    },
    Engine {
        stun: Some(4000.0),
        lit: Some(6000.0),
        ..engine("mirror", "the Moon-Mirror", "lights a branch for 6 s and blinds the Divers for 4 s", "disc", 0.0)
    },
    Engine {
        lord_stun: Some(2000.0),
        ..engine(
            "hammer",
            "the Drop-Hammer",
            "crushes lesser foes within 3 m, and stuns the lord once each phase",
            "disc",
            0.5,
        )
    },
];

/// An engine by key.
pub fn eg_engine(key: &str) -> Option<&'static Engine> {
    EG_ENGINES.iter().find(|e| e.key == key)
}

/// A fragment kit (`EG_FRAGS`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FragKit {
    /// Its key.
    pub key: &'static str,
    /// The band it belongs to.
    pub band: usize,
    /// Its name.
    pub name: &'static str,
    /// The fragment classes it lays.
    pub classes: &'static [&'static str],
    /// Its reverb.
    pub reverb: &'static str,
    /// Its light.
    pub light: [f64; 3],
    /// Its engine.
    pub engine: Option<&'static str>,
    /// Its sign's words.
    pub sign: &'static str,
}

const PCS: &[&str] = &["passage", "chamber", "shaft"];
const PC: &[&str] = &["passage", "chamber"];

/// `EG_FRAGS`.
pub const EG_FRAGS: [FragKit; 10] = [
    FragKit {
        key: "caverns",
        band: 0,
        name: "the Oblivion Caverns",
        classes: PCS,
        reverb: "cave",
        light: [1.0, 0.45, 0.12],
        engine: Some("sluice"),
        sign: "Fire falls across the passage. Run between the burnings.",
    },
    FragKit {
        key: "stacks",
        band: 0,
        name: "the Fallen Stacks",
        classes: PC,
        reverb: "stoneroom",
        light: [1.0, 0.82, 0.5],
        engine: Some("shelf"),
        sign: "The shelves topple one after another. Run the gap between the falls.",
    },
    FragKit {
        key: "colonnade",
        band: 0,
        name: "the Broken Colonnade",
        classes: &["passage"],
        reverb: "quarry",
        light: [1.0, 0.85, 0.6],
        engine: None,
        sign: "The drums roll along the course. Ride them.",
    },
    FragKit {
        key: "ossuary",
        band: 1,
        name: "the Ossuary",
        classes: PC,
        reverb: "stoneroom",
        light: [0.6, 0.75, 1.0],
        engine: Some("soulbell"),
        sign: "The bone bridges crumble underfoot. Soul-wisps drain anyone who stands still.",
    },
    FragKit {
        key: "mist",
        band: 1,
        name: "the Mist Stair",
        classes: &["shaft", "passage"],
        reverb: "cave",
        light: [0.7, 0.8, 0.95],
        engine: None,
        sign: "The mist rises. Your footing never hides.",
    },
    FragKit {
        key: "gloam",
        band: 2,
        name: "the Gloam Thicket",
        classes: PCS,
        reverb: "quarry",
        light: [0.62, 0.7, 1.0],
        engine: Some("mirror"),
        sign: "The branches hold only under the moon. Follow the light.",
    },
    FragKit {
        key: "eclipse",
        band: 2,
        name: "the Eclipse Vault",
        classes: &["chamber"],
        reverb: "stoneroom",
        light: [0.55, 0.6, 1.0],
        engine: Some("mirror"),
        sign: "The Eclipse comes. Stand in the moonlight.",
    },
    FragKit {
        key: "forge",
        band: 3,
        name: "the Forge Gut",
        classes: PCS,
        reverb: "cave",
        light: [1.0, 0.5, 0.15],
        engine: Some("hammer"),
        sign: "The hammers fall where they are told. The belts carry you.",
    },
    FragKit {
        key: "clanpit",
        band: 3,
        name: "the Clan Pit",
        classes: &["chamber"],
        reverb: "quarry",
        light: [1.0, 0.55, 0.2],
        engine: None,
        sign: "The Honor Horn calls one of you. Answer alone.",
    },
    FragKit {
        key: "deep",
        band: 3,
        name: "the Oblivion Caverns, deep",
        classes: PCS,
        reverb: "cave",
        light: [1.0, 0.4, 0.1],
        engine: Some("sluice"),
        sign: "The magma tide rises. Take the high floors.",
    },
];

/// A fragment kit by key.
pub fn eg_frag(key: &str) -> Option<&'static FragKit> {
    EG_FRAGS.iter().find(|f| f.key == key)
}

/// A hazard laid in a hall, as its spec carries it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hazard {
    /// Its kind (a key of [`EG_HAZARDS`]).
    pub kind: String,
    /// Its id (`None` reads "undefined" in its parts' keys, as the JS writes it).
    pub i: Option<f64>,
    /// Its phase (s).
    pub phase: Option<f64>,
    /// Its own period (s), over its law's.
    pub period: Option<f64>,
    /// The cascade's lanes.
    pub lanes: Vec<[f64; 4]>,
    /// A lane's width.
    pub w: f64,
    /// The wisp's path: centre and reach.
    pub path: [f64; 4],
    /// Its centre.
    pub x: f64,
    /// Its centre.
    pub z: f64,
    /// Its radius.
    pub r: f64,
    /// Its lane.
    pub sh: Option<[f64; 4]>,
    /// The spots it falls on in turn.
    pub spots: Vec<[f64; 2]>,
    /// Its height.
    pub y: Option<f64>,
    /// The Eclipse's ring.
    pub ring: Option<f64>,
}

impl Hazard {
    /// Reads a hazard from its spec's JSON.
    pub fn from_json(v: &Value) -> Hazard {
        let n = |k: &str| v.get(k).and_then(Value::as_f64);
        let arr = |x: &Value| -> Vec<f64> {
            x.as_array().map(|a| a.iter().map(|q| q.as_f64().unwrap_or(f64::NAN)).collect()).unwrap_or_default()
        };
        let four = |x: &Value| {
            let a = arr(x);
            [0, 1, 2, 3].map(|i| a.get(i).copied().unwrap_or(f64::NAN))
        };
        Hazard {
            kind: v.get("kind").and_then(Value::as_str).unwrap_or("").to_string(),
            i: n("i"),
            phase: n("phase"),
            period: n("period"),
            lanes: v.get("lanes").and_then(Value::as_array).map(|a| a.iter().map(four).collect()).unwrap_or_default(),
            w: n("w").unwrap_or(f64::NAN),
            path: v.get("path").map_or([f64::NAN; 4], four),
            x: n("x").unwrap_or(f64::NAN),
            z: n("z").unwrap_or(f64::NAN),
            r: n("r").unwrap_or(f64::NAN),
            sh: v.get("sh").filter(|s| s.is_array()).map(four),
            spots: v
                .get("spots")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|q| {
                            let a = arr(q);
                            [a.first().copied().unwrap_or(f64::NAN), a.get(1).copied().unwrap_or(f64::NAN)]
                        })
                        .collect()
                })
                .unwrap_or_default(),
            y: n("y"),
            ring: n("ring"),
        }
    }

    fn id(&self) -> String {
        self.i.map_or_else(|| "undefined".into(), num_str)
    }
}

/// A hazard's part at a moment (`egHazardParts`): its shape, "tell" or "live", how far through, a key that names this
/// fall, and its bite.
#[derive(Clone, Debug, PartialEq)]
pub struct HazardPart {
    /// Its shape.
    pub sh: Shape,
    /// "tell" or "live".
    pub st: &'static str,
    /// How far through the tell (1 while live).
    pub k: f64,
    /// Names this one fall.
    pub key: String,
    /// The share of health it takes.
    pub pct: f64,
    /// Its element.
    pub el: Option<&'static str>,
    /// What it aims at.
    pub aim: &'static str,
}

fn wrap_t(t: f64, p: f64) -> f64 {
    (t % p + p) % p
}

fn lane_sh(q: &[f64; 4], w: f64) -> Shape {
    sh_lane(q[0], q[1], q[2], q[3], w)
}

/// `egHazardParts`: what a hazard shows at `t` seconds.
pub fn eg_hazard_parts(h: &Hazard, t: f64) -> Vec<HazardPart> {
    let Some(l) = eg_hazard(&h.kind) else { return vec![] };
    let mut out = Vec::new();
    let (ms, ph) = (t * 1e3, h.phase.unwrap_or(0.0) * 1e3);
    let id = h.id();
    let mut part = |sh: Shape, st: &'static str, k: f64, key: String| {
        out.push(HazardPart { sh, st, k, key, pct: l.pct, el: l.el, aim: l.aim })
    };
    let period = if h.period.unwrap_or(0.0) > 0.0 { h.period.unwrap_or(0.0) * 1e3 } else { l.period };
    let cyc = |period: f64, tell: f64, live: f64| {
        let u = wrap_t(ms + ph, period);
        let n = ((ms + ph) / period).floor();
        if u >= period - live {
            Some(("live", 1.0, n, u))
        } else if u >= period - live - tell {
            Some(("tell", (u - (period - live - tell)) / tell, n, u))
        } else {
            None
        }
    };
    match h.kind.as_str() {
        "cascade" => {
            let p = h.lanes.len() as f64 * l.every + l.rest;
            let u = wrap_t(ms + ph, p);
            let n = num_str(((ms + ph) / p).floor());
            for (j, lane) in h.lanes.iter().enumerate() {
                let s0 = j as f64 * l.every;
                if u >= s0 && u < s0 + l.tell {
                    part(lane_sh(lane, h.w), "tell", (u - s0) / l.tell, format!("{id}:{j}:{n}"));
                } else if u >= s0 + l.tell && u < s0 + l.tell + l.live {
                    part(lane_sh(lane, h.w), "live", 1.0, format!("{id}:{j}:{n}"));
                }
            }
        }
        "wisp" => {
            let p = eg_wisp_at(h, t);
            part(sh_disc(p[0], p[1], l.r), "live", 1.0, id);
        }
        "eclipse" => {
            if let Some((st, k, n, _)) = cyc(period, l.tell, l.live) {
                let hv = eg_eclipse_shafts(h, t);
                part(Shape::Out(hv.iter().map(|q| [q[0], q[1], l.r]).collect()), st, k, format!("{id}:{}", num_str(n)));
            }
        }
        "tide" => {
            if let Some((st, k, n, u)) = cyc(period, l.tell, l.live) {
                let key = if st == "live" {
                    format!("{id}:{}:{}", num_str(n), num_str(((u - (period - l.live)) / 1e3).floor()))
                } else {
                    format!("{id}:{}", num_str(n))
                };
                part(sh_disc(h.x, h.z, h.r), st, k, key);
            }
        }
        "slag" => {
            let u = wrap_t(ms + ph, period);
            let n = num_str(((ms + ph) / period).floor());
            let sh = h.sh.unwrap_or([f64::NAN; 4]);
            if u < l.tell {
                part(lane_sh(&sh, h.w), "tell", u / l.tell, format!("{id}:{n}"));
            } else if u < l.tell + l.live {
                part(lane_sh(&sh, h.w), "live", 1.0, format!("{id}:{n}:{}", num_str(((u - l.tell) / 1e3).floor())));
            }
        }
        _ => {
            if let Some((st, k, n, _)) = cyc(period, l.tell, l.live) {
                let key = format!("{id}:{}", num_str(n));
                if !h.spots.is_empty() {
                    let i = (n % h.spots.len() as f64) as usize;
                    let s = h.spots[i];
                    part(sh_disc(s[0], s[1], h.r), st, k, key);
                } else if let Some(sh) = &h.sh {
                    part(lane_sh(sh, h.w), st, k, key);
                }
            }
        }
    }
    out
}

/// `egWispAt`: the wisp's place at `t` seconds (a figure eight about its centre).
pub fn eg_wisp_at(h: &Hazard, t: f64) -> [f64; 2] {
    let [cx, cz, ax, az] = h.path;
    let p = h.period.filter(|p| *p != 0.0 && !p.is_nan()).unwrap_or(10.0);
    let w = 2.0 * std::f64::consts::PI * (t + h.phase.unwrap_or(0.0)) / p;
    [cx + ax * jsmath::sin(w), cz + az * jsmath::sin(2.0 * w)]
}

/// `egEclipseShafts`: the three shafts of moonlight on their ring at `t` seconds.
pub fn eg_eclipse_shafts(h: &Hazard, t: f64) -> [[f64; 2]; 3] {
    let r = h.ring.unwrap_or(EG_ECLIPSE_RING_M);
    let w = 1.5 / r;
    [0.0, 1.0, 2.0].map(|k| {
        let a = t * w + k * 2.0 * std::f64::consts::PI / 3.0;
        [h.x + r * jsmath::sin(a), h.z + r * jsmath::cos(a)]
    })
}

/// `egHazardBites`: a live part takes health from a body in it at its height.
pub fn eg_hazard_bites(h: &Hazard, part: &HazardPart, x: f64, y: f64, z: f64) -> bool {
    if part.st != "live" || !(part.pct > 0.0) {
        return false;
    }
    if h.kind != "eclipse" && (y - h.y.unwrap_or(0.0)).abs() > if h.kind == "fall" { 2.5 } else { 1.5 } {
        return false;
    }
    eg_in_shape(Some(&part.sh), x, z)
}

/// `egMistAt`: the mist's height at `t` seconds (it rises to 3 m, holds and sinks).
pub fn eg_mist_at(h: &Hazard, t: f64) -> f64 {
    let (tell, live, period) = (1000.0, 3000.0, 12_000.0);
    let u = wrap_t(t * 1e3 + h.phase.unwrap_or(0.0) * 1e3, period);
    if u < tell {
        3.0 * (u / tell)
    } else if u < tell + live {
        3.0
    } else if u < 2.0 * tell + live {
        3.0 * (1.0 - (u - tell - live) / tell)
    } else {
        0.0
    }
}

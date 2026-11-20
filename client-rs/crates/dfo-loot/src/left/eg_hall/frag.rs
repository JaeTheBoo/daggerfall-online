//! The fragments' law halves as the hall law lays them (`src/net/eliteGates/egFragLaw.js`): a passage, a shaft, a set
//! piece and a chamber planned (centimetres and milliseconds), the library's names and kits, and the boxes a hero is
//! held apart by.

use serde_json::{json, Value};

use super::{nan, text};
use crate::shared::Rolls;

/// The library's kits: `(key, name, reverb, engine)`.
pub const EG_FRAGS: [(&str, &str, &str, Option<&str>); 10] = [
    ("caverns", "the Oblivion Caverns", "cave", Some("sluice")),
    ("stacks", "the Fallen Stacks", "stoneroom", Some("shelf")),
    ("colonnade", "the Broken Colonnade", "quarry", None),
    ("ossuary", "the Ossuary", "stoneroom", Some("soulbell")),
    ("mist", "the Mist Stair", "cave", None),
    ("gloam", "the Gloam Thicket", "quarry", Some("mirror")),
    ("eclipse", "the Eclipse Vault", "stoneroom", Some("mirror")),
    ("forge", "the Forge Gut", "cave", Some("hammer")),
    ("clanpit", "the Clan Pit", "quarry", None),
    ("deep", "the Oblivion Caverns, deep", "cave", Some("sluice")),
];

/// A kit of the library (`EG_FRAGS[kit] ?? EG_FRAGS.caverns`).
pub fn frag_of(kit: &str) -> (&'static str, &'static str, &'static str, Option<&'static str>) {
    EG_FRAGS.iter().copied().find(|f| f.0 == kit).unwrap_or(EG_FRAGS[0])
}

/// A kit of the library, or None.
pub fn frag_named(kit: &str) -> Option<(&'static str, &'static str, &'static str, Option<&'static str>)> {
    EG_FRAGS.iter().copied().find(|f| f.0 == kit)
}

/// The passages each band's spans run through.
pub const EG_PASSAGE_KITS: [&[&str]; 4] =
    [&["caverns", "stacks", "colonnade"], &["ossuary", "mist"], &["gloam"], &["forge", "deep"]];
/// The chambers each band's courts stand in.
pub const EG_CHAMBER_KITS: [&[&str]; 4] =
    [&["caverns", "stacks"], &["ossuary"], &["gloam", "eclipse"], &["forge", "clanpit", "deep"]];
/// The shafts each band's Deepways go down.
pub const EG_SHAFT_KITS: [&[&str]; 4] = [&["caverns"], &["mist"], &["gloam"], &["forge", "deep"]];
/// The set pieces by band.
pub const EG_SET_PIECES: [&str; 4] = ["tube", "sinking", "moonpath", "forgeline"];
/// The volumes' margin (cm).
pub const EG_FRAG_APART_CM: f64 = 200.0;
/// A socket's tolerance (cm).
pub const EG_FRAG_SOCKET_TOL_CM: f64 = 10.0;
/// A passage's headroom (cm).
pub const EG_FRAG_HEADROOM_PASSAGE_CM: f64 = 350.0;
/// A chamber's headroom (cm).
pub const EG_FRAG_HEADROOM_CHAMBER_CM: f64 = 600.0;
/// A shaft's flight (cm).
pub const EG_SHAFT_FLIGHT_CM: f64 = 90.0;
/// A shaft's Drop, least and most (cm).
pub const EG_SHAFT_DROP_CM: [f64; 2] = [300.0, 450.0];
/// The spec law from which the slag crossing stands.
pub const EG_SLAG_LAW: f64 = 5.0;
/// The spec law from which a passage keeps THE ENVELOPE.
pub const EG_FRAG_BROKEN_LAW: f64 = 10.0;
const EG_SOLVE_LAW: f64 = 8.0;
const EG_GAP_MIN_CM: f64 = 240.0;
const EG_GAP_MAX_CM: f64 = 320.0;
const EG_SLAG_W: f64 = 400.0;
const EG_SLAG_D: f64 = 300.0;
const EG_SLAG_LANE_CM: f64 = 205.0;
const EG_SLAG_LIP_CM: f64 = 150.0;
const EG_SLAG_CYCLE_S: f64 = 20.0;
const EG_MOON_EVERY_S: f64 = 4.0;
const EG_DRUM_MPS: f64 = 2.0;
const EG_SHAFT_RIM_CM: f64 = 300.0;
const EG_SHAFT_FOOT_CM: f64 = 300.0;
const EG_SHAFT_HEIGHT_CM: f64 = 650.0;
const EG_TUBE_MPS: f64 = 4.0;
const EG_TUBE_LEN_CM: [f64; 2] = [6000.0, 8000.0];
const EG_TUBE_START_MS: f64 = 18_000.0;
const EG_BALCONY_OUT_CM: f64 = 250.0;
const EG_BALCONY_R_CM: f64 = 450.0;
const EG_ECLIPSE_REACH_CM: f64 = 2000.0;
const EG_ECLIPSE_RING_CM: f64 = 900.0;
const EG_ECLIPSE_R_M: f64 = 3.0;
const ALCOVE_HOLDS: [&str; 3] = ["lumen", "shard", "page"];
const PLAYS: [&str; 4] = ["balcony", "arch", "surge", "engine"];
const PEND_REACH: f64 = 2.6;
const PEND_HALF: f64 = 0.5;
const SINK_GONE_M: f64 = 3.0;

/// The law's die: a whole number from lo to hi, both in.
pub fn between(r: Rolls, lo: f64, hi: f64) -> f64 {
    lo + (r() * (hi - lo + 1.0)).floor()
}

fn pick<'a>(r: Rolls, a: &[&'a str]) -> &'a str {
    a[((r() * a.len() as f64).floor() as usize).min(a.len() - 1)]
}

/// The integer square root (Newton's).
pub fn isqrt(n: f64) -> f64 {
    dfo_events::elite::law::law_isqrt(n)
}

fn vignettes_of(kit: &str) -> &'static [&'static str] {
    match kit {
        "stacks" => &["barricade", "shelf"],
        "colonnade" => &["staves", "shrine"],
        "ossuary" => &["shrine", "barricade"],
        "mist" => &["staves"],
        "gloam" => &["shrine", "staves"],
        "eclipse" => &["shrine"],
        "forge" => &["rack", "barricade"],
        "clanpit" => &["shrine", "rack"],
        "deep" => &["barricade", "rack"],
        _ => &["barricade", "staves"],
    }
}

fn slag_lanes(x: f64, zs: f64, ze: f64, y: f64, phase: f64) -> Vec<Value> {
    (0..2)
        .map(|k| {
            let lx = x + if k == 0 { -EG_SLAG_LANE_CM } else { EG_SLAG_LANE_CM };
            json!({ "kind": "slag", "sh": [lx, zs, lx, ze + EG_SLAG_LIP_CM], "w": EG_SLAG_W, "y": y,
                "phase": phase + (f64::from(k) * EG_SLAG_CYCLE_S * 1000.0) / 2.0, "period": 0 })
        })
        .collect()
}

fn slag_item(gap: f64, phase: f64) -> Value {
    json!({ "k": "slag", "gap": gap, "x": 0, "dy": 0, "amp": EG_SLAG_LANE_CM, "period": EG_SLAG_CYCLE_S * 1000.0, "phase": phase })
}

fn item(k: &str, gap: f64, x: f64, dy: f64) -> Value {
    json!({ "k": k, "gap": gap, "x": x, "dy": dy })
}

/// A fragment's plan: the passage's, shaft's, set piece's or chamber's record (centimetres).
pub type Plan = Value;

/// `egFragPassage(kit, r, { c, deep, law })`.
pub fn eg_frag_passage(kit: &str, r: Rolls, deep: f64, law: Option<f64>) -> Plan {
    let f = frag_of(kit);
    let (mut course, mut hazards, mut alcoves, mut vignettes, mut lights) = (vec![], vec![], vec![], vec![], vec![]);
    let (mut half_w, mut height, mut len, mut chasm, mut y_b, mut open) = (300.0, 520.0, 2800.0, 1000.0, 0.0, 0);
    let law0 = law.unwrap_or(0.0);
    let env = |r: Rolls, chasm: &mut f64, n: f64, d: f64, lo: f64, hi: f64| {
        if law0 >= EG_FRAG_BROKEN_LAW {
            *chasm = n * d + (n + 1.0) * between(r, lo, hi);
        }
    };
    let across = |course: &mut Vec<Value>, chasm: f64, k: &str, n: usize, d: f64, xs: &dyn Fn(usize) -> f64| {
        let g = ((chasm - n as f64 * d) / (n as f64 + 1.0)).floor();
        for q in 0..n {
            course.push(item(k, g, xs(q), 0.0));
        }
    };
    let alt = |q: usize, v: f64| if q.is_multiple_of(2) { -v } else { v };
    let lamp = "band";
    match kit {
        "stacks" => {
            half_w = 350.0;
            height = 600.0;
            chasm = 1000.0;
            env(r, &mut chasm, 3.0, 200.0, EG_GAP_MIN_CM, EG_GAP_MAX_CM);
            across(&mut course, chasm, "ledge", 3, 200.0, &|q| alt(q, 80.0));
            let za0 = ((len - chasm) / 2.0f64).floor();
            let p0 = between(r, 0.0, 29.0) * 100.0;
            hazards.push(json!({ "kind": "cascade", "lanes": [[-half_w, 250, half_w, 250], [-half_w, za0 - 250.0, half_w, za0 - 250.0]], "w": 400, "y": 0, "phase": p0 }));
            let p1 = between(r, 0.0, 29.0) * 100.0;
            hazards.push(json!({ "kind": "cascade", "lanes": [[-half_w, za0 + chasm + 250.0, half_w, za0 + chasm + 250.0], [-half_w, len - 250.0, half_w, len - 250.0]], "w": 400, "y": 0, "phase": p1 }));
            lights.push(json!([0, 300, 400, lamp]));
            lights.push(json!([0, 300, len - 400.0, lamp]));
        }
        "colonnade" => {
            half_w = 250.0;
            height = 0.0;
            open = 1;
            let (g, amp) = (320.0, 150.0);
            let period = ((4.0 * amp * 1000.0) / (EG_DRUM_MPS * 100.0)).trunc();
            course.push(item("still", 260.0, 0.0, 0.0));
            let ph0 = between(r, 0.0, 9.0) * 100.0;
            course.push(json!({ "k": "drum", "gap": g, "x": 0, "dy": 0, "amp": amp.min(g - 40.0), "period": period, "phase": ph0 }));
            let ph1 = between(r, 0.0, 9.0) * 100.0 + 1500.0;
            course.push(json!({ "k": "drum", "gap": g, "x": 0, "dy": 0, "amp": amp.min(g - 40.0), "period": period, "phase": ph1 }));
            chasm = 260.0 + 260.0 + 2.0 * (g + 300.0) + 260.0;
            lights.push(json!([0, 250, 300, lamp]));
            lights.push(json!([0, 250, len - 300.0, lamp]));
        }
        "ossuary" => {
            half_w = 300.0;
            height = 560.0;
            chasm = 1000.0;
            env(r, &mut chasm, 3.0, 260.0, EG_GAP_MIN_CM, EG_GAP_MAX_CM);
            across(&mut course, chasm, "bone", 3, 260.0, &|_| 0.0);
            let za0 = ((len - chasm) / 2.0f64).floor();
            let p0 = between(r, 0.0, 89.0) * 100.0;
            hazards.push(json!({ "kind": "wisp", "path": [0, (za0 / 2.0).floor(), half_w - 100.0, (za0 / 2.0).floor() - 150.0], "y": 120, "period": 9000, "phase": p0 }));
            let p1 = between(r, 0.0, 109.0) * 100.0;
            hazards.push(json!({ "kind": "wisp", "path": [0, za0 + chasm + ((len - za0 - chasm) / 2.0).floor(), half_w - 100.0, 150], "y": 120, "period": 11000, "phase": p1 }));
            lights.push(json!([0, 260, 300, lamp]));
            lights.push(json!([0, 260, len - 300.0, lamp]));
        }
        "mist" => {
            half_w = 300.0;
            height = 700.0;
            chasm = 1200.0;
            env(r, &mut chasm, 4.0, 200.0, EG_GAP_MIN_CM, EG_GAP_MIN_CM);
            let mut y = 0.0;
            let g = ((chasm - 4.0 * 200.0) / 5.0f64).floor();
            for q in 0..4 {
                y -= 90.0;
                course.push(item("ledge", g, alt(q, 70.0), -90.0));
            }
            y_b = y;
            let p = between(r, 0.0, 119.0) * 100.0;
            hazards.push(json!({ "kind": "mist", "y": y_b - 300.0, "phase": p }));
            lights.push(json!([0, 300, 300, lamp]));
            lights.push(json!([0, 300.0 + y_b, len - 300.0, lamp]));
        }
        "gloam" => {
            half_w = 350.0;
            height = 650.0;
            chasm = 1300.0;
            let (n, d) = (4, 220.0);
            let g = ((chasm - f64::from(n) * d) / f64::from(n + 1)).floor();
            let za0 = ((len - chasm) / 2.0f64).floor();
            let period = EG_MOON_EVERY_S * 1000.0;
            let phase = between(r, 0.0, period / 100.0 - 1.0) * 100.0;
            for q in 0..n as usize {
                course.push(json!({ "k": "moon", "gap": g, "x": alt(q, 60.0), "dy": 0, "amp": 0, "period": period, "phase": phase, "beat": za0 }));
            }
            lights.push(json!([0, 400, za0 + (chasm / 2.0).floor(), "moon"]));
        }
        "forge" => {
            let slag = law.unwrap_or(f64::INFINITY) >= EG_SLAG_LAW;
            half_w = if slag { 420.0 } else { 350.0 };
            height = 650.0;
            if slag {
                len += EG_SLAG_D;
            }
            let g = 320.0;
            if law0 >= EG_FRAG_BROKEN_LAW {
                let p = between(r, 60.0, 80.0) * 100.0;
                let ph = between(r, 0.0, 9.0) * 100.0;
                for _ in 0..2 {
                    course
                        .push(json!({ "k": "rail", "gap": g, "x": 0, "dy": 0, "amp": 200, "period": p, "phase": ph }));
                }
            } else {
                let p = between(r, 60.0, 80.0) * 100.0;
                let ph = between(r, 0.0, 9.0) * 100.0;
                course.push(json!({ "k": "rail", "gap": g, "x": 0, "dy": 0, "amp": 200, "period": p, "phase": ph }));
                let p = between(r, 60.0, 80.0) * 100.0;
                let ph = between(r, 0.0, 9.0) * 100.0 + 2000.0;
                course.push(json!({ "k": "rail", "gap": g, "x": 0, "dy": 0, "amp": 200, "period": p, "phase": ph }));
            }
            chasm = 3.0 * g + 2.0 * 300.0;
            if slag {
                let ph = between(r, 0.0, 199.0) * 100.0;
                course.push(slag_item(g, ph));
                chasm += EG_SLAG_D;
                let ze = ((len - chasm) / 2.0f64).floor() + chasm;
                hazards.extend(slag_lanes(0.0, ze - EG_SLAG_D, ze, 0.0, ph));
            }
            let za0 = ((len - chasm) / 2.0f64).floor();
            let p0 = between(r, 0.0, 59.0) * 100.0;
            hazards.push(json!({ "kind": "hammer", "spots": [[-100, 300], [150, 650], [-50, za0 - 250.0]], "r": 300, "y": 0, "phase": p0 }));
            let p1 = between(r, 0.0, 59.0) * 100.0;
            hazards.push(json!({ "kind": "hammer", "spots": [[100, za0 + chasm + 300.0], [-150, len - 650.0], [50, len - 300.0]], "r": 300, "y": 0, "phase": p1 }));
            lights.push(json!([0, 200, 300, "lava"]));
            lights.push(json!([0, 200, len - 300.0, "lava"]));
        }
        "deep" => {
            half_w = 400.0;
            height = 600.0;
            chasm = 1000.0;
            env(r, &mut chasm, 3.0, 200.0, EG_GAP_MIN_CM, EG_GAP_MAX_CM);
            across(&mut course, chasm, "ledge", 3, 200.0, &|q| alt(q, 90.0));
            let za0 = ((len - chasm) / 2.0f64).floor();
            let p = between(r, 0.0, 49.0) * 100.0;
            hazards.push(json!({ "kind": "fall", "sh": [-half_w, za0 - 120.0, half_w, za0 - 120.0], "w": 120, "y": 0, "phase": p }));
            let p = between(r, 0.0, 49.0) * 100.0;
            hazards.push(json!({ "kind": "fall", "sh": [-half_w, za0 + chasm + 120.0, half_w, za0 + chasm + 120.0], "w": 120, "y": 0, "phase": p }));
            let p = between(r, 0.0, 79.0) * 100.0;
            hazards
                .push(json!({ "kind": "surge", "sh": [-200, 150, -200, za0 - 300.0], "w": 400, "y": 0, "phase": p }));
            let p = between(r, 0.0, 79.0) * 100.0;
            hazards.push(json!({ "kind": "surge", "sh": [200, za0 + chasm + 300.0, 200, len - 150.0], "w": 400, "y": 0, "phase": p }));
            lights.push(json!([0, 160, 300, "lava"]));
            lights.push(json!([0, 160, za0 - 120.0, "lava"]));
            lights.push(json!([0, 160, len - 300.0, "lava"]));
        }
        _ => {
            env(r, &mut chasm, 3.0, 200.0, EG_GAP_MIN_CM, EG_GAP_MAX_CM);
            let za0 = ((len - chasm) / 2.0f64).floor();
            across(&mut course, chasm, "ledge", 3, 200.0, &|q| alt(q, 60.0));
            let p = between(r, 0.0, 49.0) * 100.0;
            hazards.push(json!({ "kind": "fall", "sh": [-half_w, za0 - 120.0, half_w, za0 - 120.0], "w": 120, "y": 0, "phase": p }));
            let p = between(r, 0.0, 79.0) * 100.0;
            hazards.push(json!({ "kind": "surge", "sh": [-100, za0 + chasm + 150.0, -100, len - 150.0], "w": 400, "y": 0, "phase": p }));
            let p = between(r, 0.0, 69.0) * 100.0;
            hazards.push(json!({ "kind": "basalt", "spots": [[100, 300], [-100, 650]], "r": 250, "y": 0, "phase": p }));
            lights.push(json!([0, 160, 300, "lava"]));
            lights.push(json!([0, 160, za0 - 120.0, "lava"]));
            lights.push(json!([0, 160, len - 300.0, "lava"]));
        }
    }
    let za = ((len - chasm) / 2.0f64).floor();
    let zb = za + chasm;
    let lurker = json!([[half_w - 80.0, (za / 2.0).floor()], [-(half_w - 80.0), zb + ((len - zb) / 2.0).floor()]]);
    let n_alc = if deep > 0.0 { between(r, 0.0, 2.0) } else { between(r, 0.0, 1.0) };
    if open == 0 {
        let mut q = 0;
        while f64::from(q) < n_alc {
            let side = if q % 2 == 0 { 1.0 } else { -1.0 };
            let z = if q == 0 { (za / 2.0).floor() + 100.0 } else { zb + ((len - zb) / 2.0).floor() - 100.0 };
            let holds = pick(r, &ALCOVE_HOLDS);
            alcoves.push(json!({ "seal": "seam", "side": side, "x": side * (half_w + 120.0), "z": z, "y": if q == 0 { 0.0 } else { y_b }, "holds": holds }));
            q += 1;
        }
    }
    let vs = vignettes_of(kit);
    let nv = between(r, 1.0, 2.0) as usize;
    for q in 0..nv {
        vignettes.push(
            json!({ "t": vs[q % vs.len()], "x": alt(q, half_w - 90.0), "z": if q == 0 { 200.0 } else { len - 200.0 },
            "y": if q == 0 { 0.0 } else { y_b }, "yaw": if q % 2 == 0 { 90 } else { 270 } }),
        );
    }
    json!({ "kit": kit, "cls": "passage", "name": f.1, "halfW": half_w, "height": height, "len": len, "zA": za, "zB": zb,
        "yB": y_b, "open": open, "course": course, "hazards": hazards, "anchors": { "lurker": lurker, "caster": [], "niche": [] },
        "alcoves": alcoves, "vignettes": vignettes, "lights": lights, "reverb": f.2, "engine": null })
}

/// `egFragShaft(kit, r)`.
pub fn eg_frag_shaft(kit: &str, r: Rolls) -> Plan {
    let f = frag_of(kit);
    let moon = kit == "gloam";
    let (mut course, mut hazards, mut lights) = (vec![], vec![], vec![]);
    let half_w = match kit {
        "forge" => 420.0,
        "deep" => 450.0,
        _ => 400.0,
    };
    let za = EG_SHAFT_RIM_CM;
    let n = if kit == "forge" { 3.0 } else { between(r, 3.0, 4.0) };
    let period = EG_MOON_EVERY_S * 1000.0;
    let mph = if moon { between(r, 0.0, period / 100.0 - 1.0) * 100.0 } else { 0.0 };
    let (mut y, mut run) = (0.0, 0.0);
    let mut q = 0;
    while f64::from(q) < n {
        let side = if q % 2 == 0 { -1.0 } else { 1.0 };
        y -= EG_SHAFT_FLIGHT_CM;
        if moon {
            let gap = between(r, 180.0, 240.0);
            course.push(json!({ "k": "moon", "gap": gap, "x": side * 60.0, "dy": -EG_SHAFT_FLIGHT_CM, "amp": 0, "period": period, "phase": mph, "beat": za }));
            run += gap + 220.0;
        } else {
            let gap = between(r, 240.0, 280.0);
            let x = side * between(r, 7.0, 10.0) * 10.0;
            course.push(item("ledge", gap, x, -EG_SHAFT_FLIGHT_CM));
            run += gap + 200.0;
        }
        q += 1;
    }
    let fall = between(r, EG_SHAFT_DROP_CM[0] / 10.0, EG_SHAFT_DROP_CM[1] / 10.0) * 10.0;
    let dg = between(r, 240.0, 280.0);
    y -= fall;
    course.push(item("drop", dg, 0.0, -fall));
    run += dg + 600.0;
    if kit == "forge" {
        let ph = between(r, 0.0, 199.0) * 100.0;
        let sg = between(r, 240.0, 280.0);
        course.push(slag_item(sg, ph));
        run += sg + EG_SLAG_D;
        hazards.extend(slag_lanes(0.0, za + run - EG_SLAG_D, za + run, y, ph));
    }
    let zb = za + run;
    let len = zb + EG_SHAFT_FOOT_CM;
    let y_b = y;
    if kit == "caverns" || kit == "deep" {
        let p = between(r, 0.0, 49.0) * 100.0;
        hazards.push(
            json!({ "kind": "fall", "sh": [-half_w, za - 120.0, half_w, za - 120.0], "w": 120, "y": 0, "phase": p }),
        );
    } else if kit == "mist" {
        let p = between(r, 0.0, 119.0) * 100.0;
        hazards.push(json!({ "kind": "mist", "y": y_b - 300.0, "phase": p }));
    }
    let glow = if moon {
        "moon"
    } else if kit == "mist" {
        "band"
    } else {
        "lava"
    };
    lights.push(json!([0, 300, (za / 2.0).floor(), glow]));
    lights.push(json!([0, y_b + 300.0, zb + (EG_SHAFT_FOOT_CM / 2.0).floor(), glow]));
    let name = match kit {
        "gloam" => "the Hollow Trunk",
        "forge" => "the Slag Chute",
        _ => f.1,
    };
    json!({ "kit": kit, "cls": "shaft", "name": name, "halfW": half_w, "height": EG_SHAFT_HEIGHT_CM, "len": len, "zA": za, "zB": zb,
        "yB": y_b, "open": 0, "course": course, "hazards": hazards, "anchors": {}, "alcoves": [], "vignettes": [], "lights": lights,
        "reverb": f.2, "engine": null })
}

/// `egSetPiece(kind, r, { short, law })`.
pub fn eg_set_piece(kind: &str, r: Rolls, short: bool, law: Option<f64>) -> Plan {
    let mut course = vec![];
    let mut hazards = vec![];
    let law0 = law.unwrap_or(0.0);
    match kind {
        "tube" => {
            let hi = if short { EG_TUBE_LEN_CM[0] } else { EG_TUBE_LEN_CM[1] };
            let len = between(r, EG_TUBE_LEN_CM[0] / 100.0, hi / 100.0) * 100.0;
            json!({ "kind": kind, "name": "the Collapsing Tube", "len": len, "course": [], "hazards": [], "open": 0, "halfW": 300,
                "height": 520, "yB": 0, "tube": { "start": EG_TUBE_START_MS, "mps": EG_TUBE_MPS } })
        }
        "sinking" => {
            let mut y = 0.0;
            for q in 0..6 {
                y -= 60.0;
                let gap = between(r, 240.0, 280.0);
                course.push(item("sink", gap, if q % 2 == 0 { -40.0 } else { 40.0 }, -60.0));
            }
            let p = between(r, 0.0, 119.0) * 100.0;
            hazards.push(json!({ "kind": "mist", "y": y - 300.0, "phase": p }));
            json!({ "kind": kind, "name": "the Sinking Stair", "len": 0, "course": course, "hazards": hazards, "open": 1, "halfW": 0,
                "height": 0, "yB": y, "tube": null })
        }
        "moonpath" => {
            let period = EG_MOON_EVERY_S * 1000.0;
            let phase = between(r, 0.0, period / 100.0 - 1.0) * 100.0;
            for q in 0..6 {
                let gap = between(r, 140.0, 200.0);
                course.push(json!({ "k": "moon", "gap": gap, "x": if q % 2 == 0 { -50 } else { 50 }, "dy": 0, "amp": 0, "period": period, "phase": phase, "beatRel": 0 }));
            }
            json!({ "kind": kind, "name": "the Moon Path", "len": 0, "course": course, "hazards": [], "open": 1, "halfW": 0,
                "height": 0, "yB": 0, "tube": null })
        }
        _ => {
            let g = if law0 >= EG_SOLVE_LAW { EG_GAP_MIN_CM } else { 320.0 };
            if law0 >= EG_FRAG_BROKEN_LAW {
                let p = between(r, 60.0, 80.0) * 100.0;
                let ph = between(r, 0.0, 9.0) * 100.0;
                for _ in 0..3 {
                    course.push(json!({ "k": "rail", "gap": g, "x": 0, "dy": 0, "amp": 200, "period": p, "phase": ph, "hammer": 1 }));
                }
            } else {
                for q in 0..3 {
                    let p = between(r, 60.0, 80.0) * 100.0;
                    let ph = f64::from(q) * 2000.0 + between(r, 0.0, 9.0) * 100.0;
                    course.push(json!({ "k": "rail", "gap": g, "x": 0, "dy": 0, "amp": 200, "period": p, "phase": ph, "hammer": 1 }));
                }
            }
            json!({ "kind": "forgeline", "name": "the Forge Line", "len": 0, "course": course, "hazards": [], "open": 1, "halfW": 0,
                "height": 0, "yB": 0, "tube": null })
        }
    }
}

fn eclipse_holds(d: f64) -> bool {
    let reach = EG_ECLIPSE_REACH_CM + EG_ECLIPSE_R_M * 100.0;
    d * d + EG_ECLIPSE_RING_CM * EG_ECLIPSE_RING_CM - d * EG_ECLIPSE_RING_CM <= reach * reach
}

/// `egFragChamber(kit, r, R, { law })`.
pub fn eg_frag_chamber(kit: &str, r: Rolls, rr: f64, law: Option<f64>) -> Plan {
    let f = frag_of(kit);
    let (mut hazards, mut floors, mut ramps, mut alcoves, mut vignettes, mut lights) =
        (vec![], vec![], vec![], vec![], vec![], vec![]);
    let (mut caster, mut lurker) = (vec![], vec![]);
    let law0 = law.unwrap_or(0.0);
    let mut play = pick(r, if kit == "stacks" || kit == "deep" { &["balcony"] } else { &PLAYS });
    if kit == "deep" {
        play = "balcony";
    }
    if kit == "eclipse"
        && play == "balcony"
        && law0 >= EG_SOLVE_LAW
        && !eclipse_holds(rr + EG_BALCONY_OUT_CM + EG_BALCONY_R_CM)
    {
        play = "arch";
    }
    let mut arch = Value::Null;
    let mut engine = Value::Null;
    let l10 = law0 >= EG_FRAG_BROKEN_LAW;
    let bear: [&[(f64, f64)]; 3] = [
        &[(10000.0, 0.0)],
        &[(10000.0, 0.0), (-10000.0, 0.0)],
        &[(10000.0, 0.0), (-5000.0, -8660.0), (-5000.0, 8660.0)],
    ];
    if play == "balcony" {
        let n = match kit {
            "stacks" => 2,
            "deep" => 3,
            _ => 1,
        };
        let up = if kit == "deep" {
            if l10 {
                400.0
            } else {
                250.0
            }
        } else {
            between(r, if l10 { 40.0 } else { 30.0 }, if l10 { 45.0 } else { 40.0 }) * 10.0
        };
        for &(sn, cs) in bear[n - 1] {
            let at = |q: f64| [((q * sn) / 10000.0).trunc(), ((q * cs) / 10000.0).trunc()];
            let [bx, bz] = at(rr + EG_BALCONY_OUT_CM);
            floors.push(json!({ "x": bx, "z": bz, "r": EG_BALCONY_R_CM, "y": up, "fight": 1 }));
            let [x0, z0] = at(if l10 { rr - 950.0 } else { rr - 750.0 });
            let [x1, z1] = at(rr - 200.0);
            ramps.push(json!({ "ax": x0, "az": z0, "bx": x1, "bz": z1, "hw": 150, "y0": 0, "y1": up }));
            caster.push(json!([bx, bz]));
        }
    } else if play == "arch" {
        arch = json!({ "z": 0, "w": 600, "h": 650 });
    } else if play == "surge" {
        for k in 0..3 {
            let z = ((f64::from(k) - 1.0) * rr * 2.0 / 3.0).floor();
            hazards.push(json!({ "kind": "surge", "sh": [-rr, z, rr, z], "w": 400, "y": 0, "phase": f64::from(k) * 6000.0, "period": 20000 }));
        }
    } else if let Some(e) = f.3 {
        engine = json!({ "kind": e, "x": 0, "z": (rr / 2.0).floor() });
    } else {
        play = "arch";
        arch = json!({ "z": 0, "w": 600, "h": 650 });
    }
    match kit {
        "caverns" => {
            let p = between(r, 0.0, 69.0) * 100.0;
            hazards.push(json!({ "kind": "basalt", "spots": [[(rr / 3.0).floor(), (rr / 3.0).floor()], [-(rr / 3.0).floor(), -(rr / 4.0).floor()], [0, -(rr / 2.0).floor()]], "r": 250, "y": 0, "phase": p }));
        }
        "ossuary" => {
            let p = between(r, 0.0, 139.0) * 100.0;
            hazards.push(json!({ "kind": "wisp", "path": [0, 0, rr - 300.0, rr - 300.0], "y": 120, "period": 14000, "phase": p }));
        }
        "forge" => {
            let p = between(r, 0.0, 59.0) * 100.0;
            hazards.push(json!({ "kind": "hammer", "spots": [[(rr / 2.0).floor(), 0], [-(rr / 2.0).floor(), (rr / 3.0).floor()], [0, -(rr / 2.0).floor()]], "r": 300, "y": 0, "phase": p }));
        }
        "eclipse" => {
            let p = between(r, 0.0, 399.0) * 100.0;
            hazards.push(json!({ "kind": "eclipse", "ring": EG_ECLIPSE_RING_CM, "y": 0, "phase": p }));
        }
        "deep" => {
            let p = between(r, 0.0, 599.0) * 100.0;
            hazards.push(json!({ "kind": "tide", "r": rr, "y": 0, "phase": p }));
        }
        "stacks" if engine.is_null() => engine = json!({ "kind": "shelf", "x": 0, "z": -(rr / 2.0).floor() }),
        "gloam" if engine.is_null() => engine = json!({ "kind": "mirror", "x": 0, "z": -(rr / 2.0).floor() }),
        _ => {}
    }
    for (sn, cs) in [(8660.0, 5000.0), (0.0, -10000.0), (-8660.0, 5000.0)] {
        lurker.push(json!([(((rr - 150.0) * sn) / 10000.0).trunc(), (((rr - 150.0) * cs) / 10000.0).trunc()]));
    }
    if between(r, 0.0, 1.0) != 0.0 {
        let side = if between(r, 0.0, 1.0) != 0.0 { 1.0 } else { -1.0 };
        let z = -(rr / 3.0).floor();
        let x = side * if l10 { isqrt(rr * rr - z * z) + 120.0 } else { rr + 280.0 };
        let holds = pick(r, &ALCOVE_HOLDS);
        alcoves.push(json!({ "seal": "seam", "side": side, "x": x, "z": z, "y": 0, "holds": holds }));
    }
    let vs = vignettes_of(kit);
    vignettes.push(json!({ "t": vs[0], "x": -(rr * 0.7).floor(), "z": (rr * 0.55).floor(), "y": 0, "yaw": 135 }));
    let glow = match kit {
        "eclipse" | "gloam" => "moon",
        "caverns" | "forge" | "deep" | "clanpit" => "lava",
        _ => "band",
    };
    lights.push(json!([0, 500, 0, glow]));
    json!({ "kit": kit, "cls": "chamber", "name": f.1, "play": play, "hazards": hazards, "floors": floors, "ramps": ramps,
        "arch": arch, "engine": engine, "anchors": { "caster": caster, "lurker": lurker, "rift": [] }, "alcoves": alcoves,
        "vignettes": vignettes, "lights": lights, "reverb": f.2, "horn": if kit == "clanpit" { 1 } else { 0 } })
}

/// `egSetPieceOf(c, kind, band, tubeC)`.
pub fn eg_set_piece_of(c: f64, kind: &str, band: usize, tube_c: f64) -> Option<&'static str> {
    if kind == "brink" && band >= 1 {
        return Some(EG_SET_PIECES[band]);
    }
    if band == 0 && c == tube_c && kind == "span" {
        return Some("tube");
    }
    None
}

/// `egFragInPoly`: does polygon `poly` hold (x, z), its edges and corners its own.
pub fn eg_frag_in_poly(poly: &[[f64; 2]], x: f64, z: f64) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n == 0 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (ax, az, bx, bz) = (poly[j][0], poly[j][1], poly[i][0], poly[i][1]);
        if (bx - ax) * (z - az) - (bz - az) * (x - ax) == 0.0
            && x >= ax.min(bx)
            && x <= ax.max(bx)
            && z >= az.min(bz)
            && z <= az.max(bz)
        {
            return true;
        }
        if (az > z) != (bz > z) && x < ax + ((bx - ax) * (z - az)) / (bz - az) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// `egFragApart`: boxes `[x0, y0, z0, x1, y1, z1]` at least `margin` apart.
pub fn eg_frag_apart(a: &[f64; 6], b: &[f64; 6], margin: f64) -> bool {
    a[3] + margin <= b[0]
        || b[3] + margin <= a[0]
        || a[4] + margin <= b[1]
        || b[4] + margin <= a[1]
        || a[5] + margin <= b[2]
        || b[5] + margin <= a[2]
}

/// `egFragBoxAt`: a record's box laid at (x, y, z).
pub fn eg_frag_box_at(rec: &Value, x: f64, y: f64, z: f64) -> [f64; 6] {
    let b = rec.get("box").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    let n = |i: usize| b.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
    [n(0) + x, n(1) + y, n(2) + z, n(3) + x, n(4) + y, n(5) + z]
}

/// `egFragSwept`: an inner piece's swept box (cm) - the piece a step record (`kind`, `x`, `y`, `z`, `w`, `d`, `amp`, `gap`).
pub fn eg_frag_swept(c: &Value) -> [f64; 6] {
    let kind = text(c, "kind");
    let (x, y, z, w, d, amp, gap) =
        (nan(c, "x"), nan(c, "y"), nan(c, "z"), nan(c, "w"), nan(c, "d"), nan(c, "amp"), nan(c, "gap"));
    let ax = match kind {
        "drift" | "slag" => amp,
        "pend" => crate::shared::round((PEND_REACH + PEND_HALF) * 100.0),
        _ => 0.0,
    };
    let az = if kind == "rail" || kind == "drum" { amp } else { 0.0 };
    [
        x - w / 2.0 - ax,
        y - if kind == "sink" { SINK_GONE_M * 100.0 } else { 0.0 },
        z - d / 2.0 - az - if kind == "pend" { gap } else { 0.0 },
        x + w / 2.0 + ax,
        y,
        z + d / 2.0 + az,
    ]
}

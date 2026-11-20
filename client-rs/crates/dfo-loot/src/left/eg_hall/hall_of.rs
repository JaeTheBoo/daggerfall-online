//! A hall laid whole (`egLaw.js` egHallOf): the tries the timed solver or the ascent's proof refuse laid again, the hero
//! tossed for, the fork's crossings said and the try said as `laid`.

use dfo_events::elite::law::eg_seed;
use dfo_events::elite::rng::sd_rng;
use serde_json::{json, Map, Value};

use super::ascent::eg_ascent_sane;
use super::lay::{eg_hero_cands, json_len, lay_hall, Fit, HeroAsk};
use super::span::{eg_road_cross, eg_span_proof, Proof, EG_SPAN_RUN_MPS};
use super::{law_of, list, nan, num, text};
use crate::shared::js::truthy;
use crate::shared::round;

/// The ascent's law (spec law 9).
pub const EG_ASCENT_LAW: f64 = 9.0;
/// The heroes' law (spec law 7).
pub const EG_HERO_LAW: f64 = 7.0;
/// The broken way's law (spec law 10).
pub const EG_BROKEN_LAW: f64 = 10.0;
/// How often a refused course is laid again before the band's first two pieces stand alone.
pub const EG_RELAY_MAX: f64 = 8.0;
/// The plan's own tries at the broken way's law.
pub const EG_BROKEN_TRIES: f64 = 8.0;
/// The plainest tries past the rest.
pub const EG_ASCENT_LAST_TRIES: f64 = 24.0;
/// The tries a hero's hall is planned on at the ascent's law.
pub const EG_ASCENT_HERO_TRIES: f64 = 4.0;
/// The most characters a hall's spec may run to on the wire.
pub const EG_SPEC_SAID_MAX: usize = 32_768;
const HERO_SALT: f64 = 0x0e6e40 as f64;
const SET_PIECES: [&str; 4] = ["tube", "sinking", "moonpath", "forgeline"];

/// `egHallOf(seed, h, geo, law)`: hall `h`'s spec (metres), or `None` where the ascent lays no way at all (the JS throws).
pub fn eg_hall_of(seed: u32, h: f64, geo: i32, law: f64) -> Option<Value> {
    let (mut spec, mut tries, at);
    if law >= EG_ASCENT_LAW {
        let (s, a) = ascent_laid(seed, h, geo, law)?;
        spec = s;
        at = a;
        tries = a;
    } else {
        let lay = |a: f64| lay_hall(seed, h, geo, a, law, None, None).unwrap_or(Value::Null);
        let walks = |s: &Value| !list(s, "steps").is_empty() && !eg_span_proof(s, true).ok;
        spec = lay(0.0);
        tries = 0.0;
        let mut a = 0.0;
        while walks(&spec) && tries < EG_RELAY_MAX {
            tries += 1.0;
            a = tries;
            spec = lay(a);
        }
        if walks(&spec) {
            a = EG_RELAY_MAX + 1.0;
            spec = lay(a);
        }
        at = a;
    }
    if law >= EG_HERO_LAW {
        let (s, t) = hero_hall(seed, h, geo, law, at, spec);
        spec = s;
        if law >= EG_ASCENT_LAW {
            tries = t;
        }
    }
    if let Some(fork) = spec.get("fork").filter(|f| f.is_object()).cloned() {
        let course = if law >= EG_ASCENT_LAW { fork_course(&spec) } else { spec.clone() };
        let hi = round(eg_road_cross(&course, 0.0, nan(&fork, "z")).fast * 10.0) / 10.0;
        let lo_run = eg_road_cross(&course, 1.0, f64::NEG_INFINITY).fast
            + (2.0 * (nan(&fork, "lowX") - nan(&fork, "x"))) / EG_SPAN_RUN_MPS;
        let lo = round(lo_run * 10.0) / 10.0;
        let mut f = fork;
        f["hi"] = json!(hi);
        f["lo"] = json!(lo);
        spec["fork"] = f;
    }
    spec["laid"] = json!(tries);
    Some(spec)
}

/// `ascentLaid`: the first try whose plan stands, proven and said whole, else the plainest that stands at all.
fn ascent_laid(seed: u32, h: f64, geo: i32, law: f64) -> Option<(Value, f64)> {
    let said = |q: &Value| json_len(q) <= EG_SPEC_SAID_MAX;
    let own = if law >= EG_BROKEN_LAW { EG_BROKEN_TRIES } else { 0.0 };
    let leaps = |q: &Value| {
        law < EG_BROKEN_LAW
            || q.get("route").map_or(&[][..], |r| list(r, "links")).iter().any(|l| text(l, "kind") == "span")
    };
    let mut at = 0.0;
    while at <= EG_RELAY_MAX + own + 1.0 {
        if let Some(spec) = lay_hall(seed, h, geo, at, law, None, None) {
            if eg_ascent_proof(&spec).ok && said(&spec) && leaps(&spec) {
                return Some((spec, at));
            }
        }
        at += 1.0;
    }
    at = EG_RELAY_MAX + own + 1.0;
    while at < EG_RELAY_MAX + own + 1.0 + EG_ASCENT_LAST_TRIES {
        if let Some(spec) = lay_hall(seed, h, geo, at, law, None, None) {
            if eg_ascent_proof(&spec).ok && said(&spec) {
                return Some((spec, at));
            }
        }
        at += 1.0;
    }
    None
}

/// `heroHall`: the hall laid again with the first hero whose coin lands heads and who fits; `(spec, the try)`.
fn hero_hall(seed: u32, h: f64, geo: i32, law: f64, at: f64, spec: Value) -> (Value, f64) {
    let mut slots = Vec::new();
    let mut k = 0usize;
    for f in list(&spec, "frags") {
        if truthy(f.get("room")) {
            continue;
        }
        if !SET_PIECES.contains(&text(f, "play")) {
            let c = eg_hero_cands(text(f, "kit"), text(f, "cls"));
            if !c.is_empty() {
                slots.push((k, c));
            }
        }
        k += 1;
    }
    if slots.is_empty() {
        return (spec, at);
    }
    let mut hr = sd_rng(eg_seed(f64::from(seed), HERO_SALT + h));
    let hero_tries = if law >= EG_ASCENT_LAW { EG_ASCENT_HERO_TRIES } else { 1.0 };
    for (slot, c) in slots {
        let u = hr();
        let n = c.len() as f64;
        let rec = c[(n - 1.0).min((u * 2.0 * n).floor()) as usize].clone();
        if u >= 0.5 {
            continue;
        }
        let mut t = at;
        while t < at + hero_tries {
            let mut fit = Fit::default();
            let laid = lay_hall(seed, h, geo, t, law, Some(HeroAsk { n: slot, rec: rec.clone() }), Some(&mut fit));
            if let Some(hh) = laid {
                let proof = if law >= EG_ASCENT_LAW { eg_ascent_proof(&hh) } else { eg_span_proof(&hh, true) };
                if fit.ok && proof.ok && json_len(&hh) <= EG_SPEC_SAID_MAX {
                    return (hh, t);
                }
            }
            t += 1.0;
        }
    }
    (spec, at)
}

/// `egCourseHolding(G, x, y, z, dy, pad)`: the least in plan of the courses `[x0, x1, z0, z1, y0, y1]` that hold the
/// point.
pub fn eg_course_holding(g: &[[f64; 6]], x: f64, y: f64, z: f64, dy: f64, pad: f64) -> Option<usize> {
    let (mut best, mut area) = (None, f64::INFINITY);
    for (i, q) in g.iter().enumerate() {
        let [x0, x1, z0, z1, y0, y1] = *q;
        if !(x >= x0 - pad && x <= x1 + pad && z >= z0 - pad && z <= z1 + pad && y >= y0 - dy && y <= y1 + dy) {
            continue;
        }
        let a = (x1 - x0) * (z1 - z0);
        if a < area {
            area = a;
            best = Some(i);
        }
    }
    best
}

fn courses_of(spec: &Value) -> Vec<[f64; 6]> {
    let g = spec.get("route").map_or(&[][..], |r| list(r, "courses"));
    g.iter().map(|c| [nan(c, "x0"), nan(c, "x1"), nan(c, "z0"), nan(c, "z1"), nan(c, "y0"), nan(c, "y1")]).collect()
}

/// `egAscentCourses(spec)`: each course of a law-9 hall as a hall of its own (its route dropped).
pub fn eg_ascent_courses(spec: &Value) -> Vec<Value> {
    let steps = list(spec, "steps");
    let g = courses_of(spec);
    let mut bare: Map<String, Value> = spec.as_object().cloned().unwrap_or_default();
    bare.remove("route");
    let one: Option<Vec<Option<usize>>> = (law_of(spec) >= EG_BROKEN_LAW).then(|| {
        steps.iter().map(|s| eg_course_holding(&g, nan(s, "x"), nan(s, "y"), nan(s, "z"), 0.5, 0.01)).collect()
    });
    let mut out = Vec::new();
    for (gi, q) in g.iter().enumerate() {
        let [x0, x1, z0, z1, y0, y1] = *q;
        let in_g = |x: f64, z: f64| x >= x0 - 0.01 && x <= x1 + 0.01 && z >= z0 - 0.01 && z <= z1 + 0.01;
        let own: Vec<&Value> = match &one {
            Some(o) => steps.iter().enumerate().filter(|(i, _)| o[*i] == Some(gi)).map(|(_, s)| s).collect(),
            None => steps
                .iter()
                .filter(|s| in_g(nan(s, "x"), nan(s, "z")) && nan(s, "y") >= y0 - 0.5 && nan(s, "y") <= y1 + 0.5)
                .collect(),
        };
        let mut c = bare.clone();
        c.insert(
            "steps".into(),
            Value::Array(
                own.iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let mut s = (*s).clone();
                        s["i"] = json!(i);
                        s
                    })
                    .collect(),
            ),
        );
        let frags = list(spec, "frags")
            .iter()
            .filter(|f| !truthy(f.get("room")) && in_g(nan(f, "x"), nan(f, "z0")) && in_g(nan(f, "x"), nan(f, "z1")))
            .cloned()
            .collect();
        c.insert("frags".into(), Value::Array(frags));
        let fork = spec
            .get("fork")
            .filter(|f| f.is_object() && in_g(nan(f, "x"), nan(f, "z")))
            .cloned()
            .unwrap_or(Value::Null);
        c.insert("fork".into(), fork);
        out.push(Value::Object(c));
    }
    out
}

/// The fork's course alone (`forkCourse`), else the hall.
fn fork_course(spec: &Value) -> Value {
    eg_ascent_courses(spec)
        .into_iter()
        .find(|q| q.get("fork").is_some_and(|f| f.is_object()))
        .unwrap_or_else(|| spec.clone())
}

/// `egAscentProof(spec)`: every course proven where it stands, every piece in a course, the route's sanity, then the
/// whole hall proven as a routed hall.
pub fn eg_ascent_proof(spec: &Value) -> Proof {
    let mut why = Vec::new();
    let mut n = 0usize;
    for c in eg_ascent_courses(spec) {
        let p = eg_span_proof(&c, false);
        let steps = list(&c, "steps");
        n += steps.len();
        if !p.ok {
            let z =
                steps.first().and_then(|s| num(s, "z")).map_or("?".to_string(), crate::shared::js::number_to_string);
            why.extend(p.why.iter().map(|w| format!("course at {z} m: {w}")));
        }
    }
    let all = list(spec, "steps").len();
    if n != all {
        why.push(format!("{} pieces stand in no course", all as i64 - n as i64));
    }
    if why.is_empty() {
        let sane = eg_ascent_sane(spec);
        if !sane.is_empty() {
            why.push(sane);
        }
    }
    if why.is_empty() {
        let p = eg_span_proof(spec, true);
        if !p.ok {
            why.extend(p.why.iter().map(|w| format!("the way: {w}")));
        }
    }
    Proof { ok: why.is_empty(), why }
}

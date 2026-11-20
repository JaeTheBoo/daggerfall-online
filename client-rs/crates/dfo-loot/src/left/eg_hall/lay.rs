//! THE HALL LAID (`src/net/eliteGates/egLaw.js` layHall): a hall's parts in centimetres - its plates, discs, bands and
//! lanes, its courses through the span generator, its fragments, its heroes and its trial's places - and the spec said
//! in metres. Every closure of the JS is a method of `Lay`, which THE ASCENT (`ascent.rs`) drives as the JS's `H`.

use std::sync::Arc;

use serde_json::{json, Map, Value};

use dfo_events::elite::law::{
    eg_band_of_hall, eg_boss_of, eg_circle_of_hall, eg_circle_plan, eg_hall_name, eg_lord, eg_objective, eg_seed,
    eg_slot_of_hall, eg_tube_circle, law_cos, law_isqrt, law_sin, EG_BAND_PIECES, EG_CHAMPIONS, EG_FRAG_KITS,
};
use dfo_events::elite::rng::sd_rng;

use super::ascent::{self, Asc};
use super::frag::{
    eg_frag_apart, eg_frag_box_at, eg_frag_chamber, eg_frag_in_poly, eg_frag_passage, eg_frag_shaft, eg_frag_swept,
    eg_set_piece, eg_set_piece_of, frag_of, EG_CHAMBER_KITS, EG_FRAG_APART_CM, EG_FRAG_HEADROOM_CHAMBER_CM,
    EG_FRAG_HEADROOM_PASSAGE_CM, EG_FRAG_SOCKET_TOL_CM, EG_PASSAGE_KITS, EG_SHAFT_DROP_CM, EG_SHAFT_FLIGHT_CM,
    EG_SHAFT_KITS, EG_SLAG_LAW,
};
use super::room::{eg_room_hero, eg_room_name, Room};
use super::span::{eg_jump_reach, EG_JUMP_FWD, EG_JUMP_G, EG_JUMP_MPS, EG_SPAN_RUN_MPS};
use super::span_gen::{
    die, eg_step_size, PieceOpts, SpanGen, SpanSave, Start, Step, Tape, EG_BEAT_HALF_MS, EG_DROP_CM, EG_GAP_MIN_CM,
    EG_STEP_DOWN_CM,
};
use super::{list, nan, num, or, text};

/// The spec law this build lays.
pub const EG_SPEC: f64 = 10.0;
/// THE ASCENT's law.
pub const EG_ASCENT_LAW: f64 = 9.0;
/// THE WAYS' law.
pub const EG_WAYS_LAW: f64 = 8.0;
/// The heroes' law.
pub const EG_HERO_LAW: f64 = 7.0;
/// The span decrees' law.
pub const EG_DECREE_LAW: f64 = 6.0;
/// THE BROKEN WAY's law.
pub const EG_BROKEN_LAW: f64 = 10.0;
/// How often a refused course is laid again.
pub const EG_RELAY_MAX: f64 = 8.0;
/// THE BROKEN WAY: the plan's own tries.
pub const EG_BROKEN_TRIES: f64 = 8.0;
/// The plainest tries past every other.
pub const EG_ASCENT_LAST_TRIES: f64 = 24.0;
/// How many tries a hero's hall is planned on under THE ASCENT.
pub const EG_ASCENT_HERO_TRIES: f64 = 4.0;
/// The hall's cap of fragments (laws before THE ASCENT).
pub const EG_FRAGS_MAX: usize = 4;
/// The hanging underside under every piece (cm).
pub const EG_HANG_CM: f64 = 2200.0;
/// A Low Road's vault under the lowest underside over it (cm).
pub const EG_VAULT_UNDER_CM: f64 = 300.0;
/// The most characters a spec may run to on the wire.
pub const EG_SPEC_SAID_MAX: usize = 32_768;
/// The hall's pitch along the Spire (m).
pub const EG_HALL_PITCH: f64 = 500.0;
/// No hall runs longer (m).
pub const EG_HALL_LEN_MAX: f64 = 158.0;
const EG_PILLAR_UP_CM: f64 = 200.0;
const EG_PERCH_UP_CM: f64 = 300.0;
/// The Sinking Stair's island under its last flight (cm).
pub const EG_SINK_LOW_CM: f64 = 50.0;
const EG_LOW_X_CM: f64 = 1500.0;
const EG_FORK_DROP_CM: f64 = 450.0;
const EG_FORK_VAULT_CM: f64 = 1000.0;
const EG_FORK_THIRD_CM: f64 = 3100.0 + 500.0 + 320.0 + 1000.0;
const EG_FORK_COURSE_CM: f64 = 12500.0;
const EG_FORK_FROM_C: f64 = 2.0;
const EG_WAYSTONE_EVERY_M: f64 = 30.0;
/// The narrowest a hero's mouth and exit may be (cm - a ledge's top).
pub const EG_HERO_WAY_CM: f64 = 240.0;
const EG_HERO_LAND_ROOM_CM: f64 = 40.0;
/// A plate's radius (cm).
pub const PLATE_R: f64 = 500.0;
/// An island's radius (cm).
pub const ISLE_R: f64 = 300.0;
/// A bridge's half-width (cm).
pub const BRIDGE_HALF: f64 = 200.0;
const HALL_SALT: f64 = 0x0e6a11 as f64;
const RELAY_SALT: f64 = 0x5a1d as f64;
const ASCENT_SALT: f64 = 0x0e9a5c as f64;
/// The ascent's fragments' cap.
pub const EG_ASCENT_FRAGS_MAX: usize = 11;

fn m(cm: f64) -> f64 {
    cm / 100.0
}

/// A point `r` cm from (x, z) at bearing `deg`, whole centimetres.
pub fn polar(x: f64, z: f64, r: f64, deg: f64) -> [f64; 2] {
    let s = law_sin(deg).unwrap_or(f64::NAN);
    let c = law_cos(deg).unwrap_or(f64::NAN);
    [x + (r * s / 10000.0).trunc(), z + (r * c / 10000.0).trunc()]
}

/// The hero fragments' law halves (`data/eg_hero_frags.json`, `Object.values(EG_HERO_FRAGS)`, checked against the
/// fixture's dump).
pub const EG_HERO_FRAGS_JSON: &str = include_str!("../../../data/eg_hero_frags.json");

/// The hero registry (`EG_HERO_FRAGS`): every baked fragment's law half, in the registry's order.
pub fn eg_hero_frags() -> &'static [Arc<Value>] {
    static FRAGS: std::sync::OnceLock<Vec<Arc<Value>>> = std::sync::OnceLock::new();
    FRAGS.get_or_init(|| {
        let v: Value = serde_json::from_str(EG_HERO_FRAGS_JSON).unwrap_or(Value::Null);
        v.as_array().map(|o| o.iter().cloned().map(Arc::new).collect()).unwrap_or_default()
    })
}

/// `egHeroCands(kit, cls)`: the heroes a slot of kit `kit` and class `cls` may lay.
pub fn eg_hero_cands(kit: &str, cls: &str) -> Vec<Arc<Value>> {
    eg_hero_frags()
        .iter()
        .filter(|l| text(l, "kit") == kit && text(l, "variant") != "reference" && text(l, "class") == cls)
        .cloned()
        .collect()
}

// ── the parts (cm) ─────────────────────────────────────────────────────────────────────────────────────────────────

/// A disc.
#[derive(Clone, Debug)]
pub struct Disc {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
    pub role: &'static str,
}
/// A band along +z.
#[derive(Clone, Debug)]
pub struct Band {
    pub x: f64,
    pub y: f64,
    pub z0: f64,
    pub z1: f64,
    pub half_w: f64,
    pub role: &'static str,
}
/// A lane.
#[derive(Clone, Debug)]
pub struct Lane {
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub hw: f64,
    pub role: &'static str,
    pub y: f64,
}
/// An island.
#[derive(Clone, Debug)]
pub struct Island {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
    pub road: f64,
}
/// A passage's walls.
#[derive(Clone, Debug)]
pub struct Cave {
    pub x: f64,
    pub y: f64,
    pub y_b: f64,
    pub z0: f64,
    pub z1: f64,
    pub z_a: f64,
    pub z_b: f64,
    pub half_w: f64,
    pub height: f64,
    pub kit: String,
    pub open: f64,
    pub road: f64,
    pub tube: f64,
    pub shaft: bool,
}
/// A rift.
#[derive(Clone, Debug)]
pub struct Rift {
    pub x: f64,
    pub z: f64,
    pub y: Option<f64>,
    pub a: bool,
}
/// A Rampart's vent.
#[derive(Clone, Debug)]
pub struct Vent {
    pub x: f64,
    pub z: f64,
    pub d: f64,
    pub half_w: f64,
    pub cycle: f64,
    pub phase: f64,
}
/// A piece of the fight floor.
#[derive(Clone, Debug)]
pub enum Fl {
    D { x: f64, z: f64, r: f64, y: f64 },
    L { ax: f64, az: f64, bx: f64, bz: f64, hw: f64, y: f64 },
    P { poly: Vec<[f64; 2]>, y: f64 },
}
/// A fragment's record.
#[derive(Clone, Debug)]
pub struct Frag {
    pub kit: String,
    pub cls: String,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub z0: f64,
    pub z1: f64,
    pub play: String,
    pub reverb: String,
    pub road: f64,
    pub hero: Option<String>,
    pub room: Option<String>,
}
/// A hazard on the shared clock.
#[derive(Clone, Debug)]
pub struct Hazard {
    pub kind: String,
    pub i: f64,
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub period: f64,
    pub phase: f64,
    pub w: f64,
    pub r: f64,
    pub ring: f64,
    pub sh: Option<Vec<f64>>,
    pub spots: Option<Vec<Vec<f64>>>,
    pub lanes: Option<Vec<Vec<f64>>>,
    pub path: Option<Vec<f64>>,
}
/// A ramp (a stair).
#[derive(Clone, Debug)]
pub struct RampP {
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub hw: f64,
    pub y0: f64,
    pub y1: f64,
}
/// An engine.
#[derive(Clone, Debug)]
pub struct Engine {
    pub i: f64,
    pub kind: String,
    pub x: f64,
    pub z: f64,
    pub y: f64,
}
/// An alcove.
#[derive(Clone, Debug)]
pub struct AlcoveP {
    pub i: f64,
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub seal: Value,
    pub side: Value,
    pub holds: Value,
}
/// A vignette.
#[derive(Clone, Debug)]
pub struct Vignette {
    pub t: Value,
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub yaw: f64,
}
/// The Collapsing Tube.
#[derive(Clone, Debug)]
pub struct Tube {
    pub x: f64,
    pub y: f64,
    pub z0: f64,
    pub z1: f64,
    pub half_w: f64,
    pub start: f64,
    pub mps: f64,
}
/// THE FORK.
#[derive(Clone, Debug)]
pub struct Fork {
    pub x: f64,
    pub z: f64,
    pub low_x: f64,
    pub y: f64,
    pub y_low: f64,
    pub plate: f64,
}
/// The Rampart's gate.
#[derive(Clone, Debug)]
pub struct Gate {
    pub x: f64,
    pub z: f64,
    pub half_w: f64,
    pub bearers: Vec<[f64; 2]>,
}
/// A place with an optional height (the foe).
#[derive(Clone, Debug)]
pub struct Foe {
    pub x: f64,
    pub z: f64,
    pub y: Option<f64>,
}
/// The lord's wake ring.
#[derive(Clone, Debug)]
pub struct Ring {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub y: Option<f64>,
}
/// The Rampart's walkway.
#[derive(Clone, Debug)]
pub struct Walk {
    pub x: f64,
    pub z0: f64,
    pub z1: f64,
    pub half_w: f64,
}
/// A hero laid: its record and its origin.
#[derive(Clone, Debug)]
pub struct HeroAt {
    pub rec: Arc<Value>,
    pub f: usize,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub exit: f64,
    pub road: f64,
}

/// The hall's parts (cm).
#[derive(Clone, Debug, Default)]
pub struct Parts {
    pub discs: Vec<Disc>,
    pub bands: Vec<Band>,
    pub lanes: Vec<Lane>,
    pub islands: Vec<Island>,
    pub caves: Vec<Cave>,
    pub rifts: Vec<Rift>,
    pub vents: Vec<Vent>,
    pub fl: Vec<Fl>,
    pub spots: Vec<(String, Vec<Map<String, Value>>)>,
    pub deco: Vec<Map<String, Value>>,
    pub gate: Option<Gate>,
    pub foe: Option<Foe>,
    pub arrive: Option<Disc>,
    pub end: Option<Disc>,
    pub ring: Option<Ring>,
    pub walk: Option<Walk>,
    pub waystones: Vec<[f64; 2]>,
    pub chamber: f64,
    pub frags: Vec<Frag>,
    pub hazards: Vec<Hazard>,
    pub ramps: Vec<RampP>,
    pub engines: Vec<Engine>,
    pub alcoves: Vec<AlcoveP>,
    pub vignettes: Vec<Vignette>,
    pub lights: Vec<(f64, f64, f64, Value)>,
    pub tube: Option<Tube>,
    pub fork: Option<Fork>,
    pub heroes: Vec<HeroAt>,
}

/// The counts of `Parts` and its scalars, to stand again (snap/undo).
#[derive(Clone, Debug)]
pub struct PartsMark {
    n: [usize; 20],
    spots: Vec<(String, usize)>,
    gate: Option<Gate>,
    foe: Option<Foe>,
    arrive: Option<Disc>,
    end: Option<Disc>,
    ring: Option<Ring>,
    walk: Option<Walk>,
    chamber: f64,
    tube: Option<Tube>,
    fork: Option<Fork>,
}

impl Parts {
    fn mark(&self) -> PartsMark {
        PartsMark {
            n: [
                self.discs.len(),
                self.bands.len(),
                self.lanes.len(),
                self.islands.len(),
                self.caves.len(),
                self.rifts.len(),
                self.vents.len(),
                self.fl.len(),
                self.deco.len(),
                self.waystones.len(),
                self.frags.len(),
                self.hazards.len(),
                self.ramps.len(),
                self.engines.len(),
                self.alcoves.len(),
                self.vignettes.len(),
                self.lights.len(),
                self.heroes.len(),
                0,
                0,
            ],
            spots: self.spots.iter().map(|(k, v)| (k.clone(), v.len())).collect(),
            gate: self.gate.clone(),
            foe: self.foe.clone(),
            arrive: self.arrive.clone(),
            end: self.end.clone(),
            ring: self.ring.clone(),
            walk: self.walk.clone(),
            chamber: self.chamber,
            tube: self.tube.clone(),
            fork: self.fork.clone(),
        }
    }
    fn back(&mut self, o: &PartsMark) {
        let n = &o.n;
        self.discs.truncate(n[0]);
        self.bands.truncate(n[1]);
        self.lanes.truncate(n[2]);
        self.islands.truncate(n[3]);
        self.caves.truncate(n[4]);
        self.rifts.truncate(n[5]);
        self.vents.truncate(n[6]);
        self.fl.truncate(n[7]);
        self.deco.truncate(n[8]);
        self.waystones.truncate(n[9]);
        self.frags.truncate(n[10]);
        self.hazards.truncate(n[11]);
        self.ramps.truncate(n[12]);
        self.engines.truncate(n[13]);
        self.alcoves.truncate(n[14]);
        self.vignettes.truncate(n[15]);
        self.lights.truncate(n[16]);
        self.heroes.truncate(n[17]);
        self.spots.retain(|(k, _)| o.spots.iter().any(|(q, _)| q == k));
        for (k, v) in &mut self.spots {
            if let Some((_, len)) = o.spots.iter().find(|(q, _)| q == k) {
                v.truncate(*len);
            }
        }
        self.gate = o.gate.clone();
        self.foe = o.foe.clone();
        self.arrive = o.arrive.clone();
        self.end = o.end.clone();
        self.ring = o.ring.clone();
        self.walk = o.walk.clone();
        self.chamber = o.chamber;
        self.tube = o.tube.clone();
        self.fork = o.fork.clone();
    }
    /// The spots of `role`.
    pub fn spots_of(&self, role: &str) -> &[Map<String, Value>] {
        self.spots.iter().find(|(k, _)| k == role).map(|(_, v)| v.as_slice()).unwrap_or(&[])
    }
}

/// A hero chamber's court.
#[derive(Clone, Debug)]
pub struct Hc {
    pub rec: Arc<Value>,
    pub z0: f64,
    pub zc: f64,
    pub r: f64,
    pub l: f64,
    pub laid: bool,
}

/// The hero heroHall asks for at its slot.
#[derive(Clone, Debug)]
pub struct HeroAsk {
    pub n: usize,
    pub rec: Arc<Value>,
}

/// The hero's fit (heroHall reads it).
#[derive(Clone, Debug, Default)]
pub struct Fit {
    pub ok: bool,
    pub why: String,
}

/// Where the hall stands (`H.get()`).
#[derive(Clone, Copy, Debug)]
pub struct Here {
    pub x: f64,
    pub y: f64,
    pub edge: f64,
    pub road: f64,
    pub x_road: f64,
}

/// What `H.set` changes.
#[derive(Clone, Copy, Debug, Default)]
pub struct SetTo {
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub edge: Option<f64>,
    pub road: Option<f64>,
    pub x_road: Option<f64>,
}

/// The hall as it stands, to stand again (`snap`).
#[derive(Clone, Debug)]
pub struct Snap {
    x: f64,
    y: f64,
    edge: f64,
    road: f64,
    kit_now: String,
    x_road: f64,
    isle_edge: f64,
    hero_end: f64,
    hc: Option<Hc>,
    s: SpanSave,
    tape: usize,
    p: PartsMark,
}

/// A chamber's kit: drawn from the band's, or none (the trials' own walled floors).
#[derive(Clone, Copy, Debug)]
pub enum ChamberKit<'a> {
    Draw,
    None,
    Kit(&'a str),
}

/// A step's options as layHall's `step` takes them.
#[derive(Clone, Debug, Default)]
pub struct StepO {
    pub x: Option<f64>,
    pub amp: Option<f64>,
    pub period: Option<f64>,
    pub phase: Option<f64>,
    pub beat: Option<f64>,
    pub size: Option<(f64, f64)>,
}

/// THE HALL LAID: `layHall`'s state, its closures its methods.
pub struct Lay {
    pub seed: u32,
    pub h: f64,
    pub c: f64,
    pub slot: f64,
    pub kind: &'static str,
    pub variant: Option<&'static str>,
    pub twist: Option<&'static str>,
    pub bnd: usize,
    pub plain: bool,
    pub gale: f64,
    pub crumbling: f64,
    pub law: f64,
    pub l6: bool,
    pub l8: bool,
    pub l9: bool,
    pub lean: bool,
    pub pieces: Vec<&'static str>,
    pub r: Tape,
    pub rp: Tape,
    pub s: SpanGen,
    pub p: Parts,
    pub x: f64,
    pub y: f64,
    pub edge: f64,
    pub road: f64,
    pub kit_now: String,
    pub x_road: f64,
    pub step_edge: f64,
    pub isle_edge: f64,
    pub hero_end: f64,
    pub hc: Option<Hc>,
    pub hero: Option<HeroAsk>,
    pub fit: Option<Fit>,
    tube_c: f64,
}

fn arr6(v: Option<&Value>) -> [f64; 6] {
    let a = v.and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    let n = |i: usize| a.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
    [n(0), n(1), n(2), n(3), n(4), n(5)]
}

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()).unwrap_or_default()
}

fn poly_of(v: &Value) -> Vec<[f64; 2]> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|p| {
                    let q = nums(p);
                    [q.first().copied().unwrap_or(f64::NAN), q.get(1).copied().unwrap_or(f64::NAN)]
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The hero record's exit (`egHeroExit`): its lowest exit the course's line passes through, or -1.
pub fn eg_hero_exit(rec: &Value) -> i64 {
    let out = rec.get("sockets").map(|s| list(s, "out")).unwrap_or(&[]);
    let mut k: i64 = -1;
    for (i, o) in out.iter().enumerate() {
        let (w, x, y) = (nan(o, "w"), nan(o, "x"), nan(o, "y"));
        if !(w >= EG_HERO_WAY_CM) || x.abs() * 2.0 > w {
            continue;
        }
        if k < 0 {
            k = i as i64;
            continue;
        }
        let b = &out[k as usize];
        let (bx, by) = (nan(b, "x"), nan(b, "y"));
        if y < by || (y == by && x.abs() < bx.abs()) {
            k = i as i64;
        }
    }
    k
}

fn kit_descent(kit: &str) -> f64 {
    let mut zero = || 0.0;
    let q = eg_frag_passage(kit, &mut zero, 0.0, None);
    0.0f64.min(nan(&q, "yB"))
}

/// `egHeroLanding(rec, law)`: why a hero's inner course leaves no room to land ('' when it does).
pub fn eg_hero_landing(rec: &Value, law: f64) -> String {
    let floors = list(rec, "floors");
    let mut prev: Option<&Value> = None;
    for (i, q) in list(rec, "course").iter().enumerate() {
        let (qx, qy, qz, qd, qgap, qamp) =
            (nan(q, "x"), nan(q, "y"), nan(q, "z"), nan(q, "d"), nan(q, "gap"), nan(q, "amp"));
        let kind = text(q, "kind");
        let lz = match prev {
            Some(p) => nan(p, "z") + nan(p, "d") / 2.0,
            None => qz - qd / 2.0 - qgap,
        };
        let ay = match prev {
            Some(p) => nan(p, "y"),
            None => floors
                .iter()
                .filter(|f| eg_frag_in_poly(&poly_of(f.get("poly").unwrap_or(&Value::Null)), qx, lz - 1.0))
                .map(|f| nan(f, "y"))
                .fold(0.0, dfo_items::js::max),
        };
        let dy = qy - ay;
        prev = Some(q);
        let along: &[&str] = if law >= EG_WAYS_LAW { &["rail", "drum"] } else { &["drift", "rail", "drum", "pend"] };
        if qamp > 0.0 && along.contains(&kind) {
            continue;
        }
        let air = eg_jump_reach(dy / 100.0).1;
        let land = lz + (100.0 * (EG_SPAN_RUN_MPS + EG_JUMP_MPS * EG_JUMP_FWD) * air).floor();
        let off = if dy < -30.0 {
            ((EG_SPAN_RUN_MPS * law_isqrt(((-dy * 20000.0) / EG_JUMP_G).floor())) / 10.0).floor()
        } else {
            -1.0
        };
        if off >= qgap + 40.0 && off <= qgap + qd - 50.0 {
            continue;
        }
        let room = qz + qd / 2.0 - land;
        if room < EG_HERO_LAND_ROOM_CM {
            return format!(
                "its course's piece {i} ({kind}) leaves the span build's landing {room} cm before its far edge"
            );
        }
    }
    String::new()
}

fn seg_d2(px: f64, pz: f64, a: [f64; 2], b: [f64; 2]) -> f64 {
    let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
    let l2 = ex * ex + ez * ez;
    let (ax, az) = (px - a[0], pz - a[1]);
    let t = ax * ex + az * ez;
    if t <= 0.0 || l2 == 0.0 {
        return ax * ax + az * az;
    }
    if t >= l2 {
        let (bx, bz) = (px - b[0], pz - b[1]);
        return bx * bx + bz * bz;
    }
    0.0f64.max((ax * ax + az * az - (t * t) / l2).floor())
}

/// `egHeroCourtOf(rec)`: a hero chamber's middle and the reach of its fight floor about it, or None.
pub fn eg_hero_court_of(rec: &Value) -> Option<(f64, f64)> {
    let cz = (arr6(rec.get("box"))[5] / 2.0).floor();
    let main = list(rec, "floors").iter().find(|f| {
        dfo_items::js::truthy(f.get("fight"))
            && nan(f, "y") == 0.0
            && eg_frag_in_poly(&poly_of(f.get("poly").unwrap_or(&Value::Null)), 0.0, cz)
    })?;
    let poly = poly_of(main.get("poly").unwrap_or(&Value::Null));
    let mut d2 = f64::INFINITY;
    for i in 0..poly.len() {
        d2 = d2.min(seg_d2(0.0, cz, poly[i], poly[(i + 1) % poly.len()]));
    }
    let r = law_isqrt(d2);
    (r > 300.0).then_some((cz, r))
}

/// `egHeroStatic(rec, low, law)`: why a hero cannot stand in a slot of its class ('' when it can).
pub fn eg_hero_static(rec: &Value, low: bool, law: f64) -> String {
    let b = arr6(rec.get("box"));
    let s = rec.get("sockets").unwrap_or(&Value::Null);
    if !(b[5] > 0.0) || b[2] < -EG_FRAG_SOCKET_TOL_CM {
        return "its box does not run along +Z from its mouth".into();
    }
    let floors = list(rec, "floors");
    let s_in = s.get("in").unwrap_or(&Value::Null);
    if !(nan(s_in, "w") >= EG_HERO_WAY_CM)
        || !floors
            .iter()
            .any(|f| nan(f, "y") == 0.0 && eg_frag_in_poly(&poly_of(f.get("poly").unwrap_or(&Value::Null)), 0.0, 0.0))
    {
        return "its mouth is narrow or has no floor at its foot".into();
    }
    let k = eg_hero_exit(rec);
    if k < 0 {
        return "no exit on the course's line".into();
    }
    let o = &list(s, "out")[k as usize];
    let cls = text(rec, "class");
    let (lo, hi) = if cls == "shaft" {
        (-(4.0 * EG_SHAFT_FLIGHT_CM + EG_SHAFT_DROP_CM[1]), -1.0)
    } else if cls == "chamber" || low {
        (0.0, 0.0)
    } else {
        (kit_descent(text(rec, "kit")), 0.0)
    };
    let (ox, oy, oz) = (nan(o, "x"), nan(o, "y"), nan(o, "z"));
    if oy < lo || oy > hi {
        return "its course's exit stands outside its slot's heights".into();
    }
    if !floors
        .iter()
        .any(|f| nan(f, "y") == oy && eg_frag_in_poly(&poly_of(f.get("poly").unwrap_or(&Value::Null)), ox, oz))
    {
        return "no floor reaches its course's exit".into();
    }
    if cls == "chamber" && eg_hero_court_of(rec).is_none() {
        return "no fight floor at its mouth's height holds its middle".into();
    }
    eg_hero_landing(rec, law)
}

fn apart_or_joined(a: &[f64; 6], b: &[f64; 6]) -> bool {
    eg_frag_apart(a, b, EG_FRAG_APART_CM)
        || (a[5].min(b[5]) - a[2].max(b[2]) <= EG_FRAG_SOCKET_TOL_CM
            && ((b[5] - a[2]).abs() <= EG_FRAG_SOCKET_TOL_CM || (b[2] - a[5]).abs() <= EG_FRAG_SOCKET_TOL_CM))
}

fn step_value(s: &Step) -> Value {
    json!({ "kind": s.kind, "x": s.x, "y": s.y, "z": s.z, "w": s.w, "d": s.d, "amp": s.amp, "gap": s.gap })
}

impl Lay {
    /// `H.get()`.
    pub fn get(&self) -> Here {
        Here { x: self.x, y: self.y, edge: self.edge, road: self.road, x_road: self.x_road }
    }
    /// `H.set(o)`.
    pub fn set(&mut self, o: SetTo) {
        if let Some(v) = o.x {
            self.x = v;
        }
        if let Some(v) = o.y {
            self.y = v;
        }
        if let Some(v) = o.edge {
            self.edge = v;
        }
        if let Some(v) = o.road {
            self.road = v;
        }
        if let Some(v) = o.x_road {
            self.x_road = v;
        }
        if o.edge.is_some() {
            self.step_edge = f64::NAN;
        }
    }
    /// `H.snap()`.
    pub fn snap(&self) -> Snap {
        Snap {
            x: self.x,
            y: self.y,
            edge: self.edge,
            road: self.road,
            kit_now: self.kit_now.clone(),
            x_road: self.x_road,
            isle_edge: self.isle_edge,
            hero_end: self.hero_end,
            hc: self.hc.clone(),
            s: self.s.save(),
            tape: self.r.mark(),
            p: self.p.mark(),
        }
    }
    /// `H.undo(o)`.
    pub fn undo(&mut self, o: &Snap) {
        self.x = o.x;
        self.y = o.y;
        self.edge = o.edge;
        self.road = o.road;
        self.kit_now = o.kit_now.clone();
        self.x_road = o.x_road;
        self.isle_edge = o.isle_edge;
        self.hero_end = o.hero_end;
        self.hc = o.hc.clone();
        self.s.load(&o.s);
        self.r.rewind(o.tape);
        self.p.back(&o.p);
    }
    /// `between(r, lo, hi)` on the hall's die.
    pub fn bt(&mut self, lo: f64, hi: f64) -> f64 {
        die(&mut self.r, lo, hi)
    }
    /// A draw of the hall's die.
    pub fn rr(&mut self) -> f64 {
        self.r.draw()
    }
    /// `disc(x, z, r, role, y)`.
    pub fn disc(&mut self, x: f64, z: f64, r: f64, role: &'static str, y: f64) -> Disc {
        let d = Disc { x, y, z, r, role };
        self.p.discs.push(d.clone());
        d
    }
    /// `band(z0, z1, half, role, y, x)`.
    pub fn band(&mut self, z0: f64, z1: f64, half: f64, role: &'static str, y: f64, x: Option<f64>) -> Band {
        let b = Band { x: x.unwrap_or(self.x), y, z0, z1, half_w: half, role };
        self.p.bands.push(b.clone());
        b
    }
    /// `lane(ax, az, bx, bz, half, role, y)`.
    #[allow(clippy::too_many_arguments)]
    pub fn lane(&mut self, ax: f64, az: f64, bx: f64, bz: f64, half: f64, role: &'static str, y: f64) {
        self.p.lanes.push(Lane { ax, az, bx, bz, hw: half, role, y });
    }
    /// `flD`.
    pub fn fl_d(&mut self, x: f64, z: f64, r: f64, y: f64) {
        self.p.fl.push(Fl::D { x, z, r, y });
    }
    /// `flL`.
    #[allow(clippy::too_many_arguments)]
    pub fn fl_l(&mut self, ax: f64, az: f64, bx: f64, bz: f64, half: f64, y: f64) {
        self.p.fl.push(Fl::L { ax, az, bx, bz, hw: half, y });
    }
    /// `spot(role, x, z, extra)`: under THE ASCENT every spot says its height.
    pub fn spot(&mut self, role: &str, x: f64, z: f64, extra: Value) {
        let mut o = Map::new();
        o.insert("x".into(), json!(x));
        o.insert("z".into(), json!(z));
        if self.l9 {
            o.insert("y".into(), json!(self.y));
        }
        if let Value::Object(e) = extra {
            for (k, v) in e {
                o.insert(k, v);
            }
        }
        match self.p.spots.iter_mut().find(|(k, _)| k == role) {
            Some((_, v)) => v.push(o),
            None => self.p.spots.push((role.to_string(), vec![o])),
        }
    }
    /// `step(k, gap, o)`: a step laid `gap` past the edge.
    pub fn step(&mut self, k: &str, gap: f64, o: StepO) -> [f64; 3] {
        self.s.at(self.edge, self.y);
        let x = self.x + o.x.unwrap_or(self.x_road);
        let opts = PieceOpts {
            x: Some(x),
            amp: o.amp,
            period: o.period,
            phase: o.phase,
            beat: o.beat,
            kit: Some(self.kit_now.clone()),
            size: o.size,
        };
        let at = self.s.step(k, gap, &opts);
        self.edge = self.s.edge();
        self.step_edge = self.edge;
        at
    }
    /// `gap()`.
    pub fn gap(&mut self) -> f64 {
        self.s.gap(&mut self.r)
    }
    /// `island(g, x)`: an island `g` past the edge; its middle's z.
    pub fn island(&mut self, g: Option<f64>, x: Option<f64>) -> f64 {
        let g = match g {
            Some(g) => g,
            None => self.gap(),
        };
        let x = x.unwrap_or(self.x);
        if self.l9 && self.edge != self.step_edge {
            self.lane(x, self.edge - 50.0, x, self.edge + g + 50.0, BRIDGE_HALF, "bridge", self.y);
        }
        self.s.at(self.edge, self.y);
        let z = self.s.check(g);
        self.p.islands.push(Island { x, y: self.y, z, r: ISLE_R, road: self.road });
        let y = self.y;
        self.disc(x, z, ISLE_R, "island", y);
        self.edge = self.s.edge();
        self.isle_edge = self.edge;
        z
    }
    /// `run(k, n)`.
    pub fn run(&mut self, k: &str, n: f64) {
        self.s.at(self.edge, self.y);
        let x = self.x + self.x_road;
        let kit = self.kit_now.clone();
        self.s.run(&mut self.r, k, n, x, &kit);
        self.edge = self.s.edge();
        self.y = self.s.y();
        if n > 0.0 {
            self.step_edge = self.edge;
        }
    }
    /// `lay(Q, x0, z0, y0)`: a fragment's law half laid into the hall.
    fn lay_frag(&mut self, q: &Value, x0: f64, z0: f64, y0: f64) {
        let passage = text(q, "cls") == "passage";
        let zb = num(q, "zB").unwrap_or(f64::INFINITY);
        let yb = or(q, "yB", 0.0);
        let y_at = |zr: f64| y0 + if passage && zr >= zb { yb } else { 0.0 };
        for h in list(q, "hazards") {
            let sh = h.get("sh").filter(|v| v.is_array());
            let spots = h.get("spots").filter(|v| v.is_array());
            let lanes = h.get("lanes").filter(|v| v.is_array());
            let path = h.get("path").filter(|v| v.is_array());
            let first = |v: &Value| v.as_array().and_then(|a| a.first()).map_or(Value::Null, Clone::clone);
            let z1 = if let Some(s) = sh {
                nums(s).get(1).copied().unwrap_or(f64::NAN)
            } else if let Some(s) = spots {
                nums(&first(s)).get(1).copied().unwrap_or(f64::NAN)
            } else if let Some(s) = lanes {
                nums(&first(s)).get(1).copied().unwrap_or(f64::NAN)
            } else if let Some(s) = path {
                nums(s).get(1).copied().unwrap_or(f64::NAN)
            } else {
                0.0
            };
            let kind = text(h, "kind").to_string();
            let mist = kind == "mist";
            let y = (if mist { y0 } else { y_at(z1) }) + if mist { nan(h, "y") } else { or(h, "y", 0.0) };
            let mut o = Hazard {
                kind,
                i: self.p.hazards.len() as f64,
                x: x0,
                z: z0,
                y,
                period: or(h, "period", 0.0),
                phase: or(h, "phase", 0.0),
                w: or(h, "w", 0.0),
                r: or(h, "r", 0.0),
                ring: or(h, "ring", 0.0),
                sh: None,
                spots: None,
                lanes: None,
                path: None,
            };
            if let Some(s) = sh {
                let v = nums(s);
                let g = |i: usize| v.get(i).copied().unwrap_or(f64::NAN);
                o.sh = Some(vec![x0 + g(0), z0 + g(1), x0 + g(2), z0 + g(3)]);
            }
            if let Some(s) = spots {
                o.spots = Some(
                    s.as_array()
                        .map(|a| {
                            a.iter()
                                .map(|p| {
                                    let v = nums(p);
                                    vec![
                                        x0 + v.first().copied().unwrap_or(f64::NAN),
                                        z0 + v.get(1).copied().unwrap_or(f64::NAN),
                                    ]
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                );
            }
            if let Some(s) = lanes {
                o.lanes = Some(
                    s.as_array()
                        .map(|a| {
                            a.iter()
                                .map(|p| {
                                    let v = nums(p);
                                    let g = |i: usize| v.get(i).copied().unwrap_or(f64::NAN);
                                    vec![x0 + g(0), z0 + g(1), x0 + g(2), z0 + g(3)]
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                );
            }
            if let Some(s) = path {
                let v = nums(s);
                let g = |i: usize| v.get(i).copied().unwrap_or(f64::NAN);
                o.path = Some(vec![x0 + g(0), z0 + g(1), g(2), g(3)]);
            }
            self.p.hazards.push(o);
        }
        if let Some(Value::Object(anchors)) = q.get("anchors") {
            for (k, lst) in anchors {
                for a in lst.as_array().map(Vec::as_slice).unwrap_or(&[]) {
                    let v = nums(a);
                    let (ax, az) =
                        (x0 + v.first().copied().unwrap_or(f64::NAN), z0 + v.get(1).copied().unwrap_or(f64::NAN));
                    let ya = y_at(v.get(1).copied().unwrap_or(f64::NAN));
                    let f = self.p.frags.len() as f64 - 1.0;
                    let road = self.road;
                    self.spot(k, ax, az, json!({ "y": ya, "road": road, "f": f }));
                }
            }
        }
        for a in list(q, "alcoves") {
            self.p.alcoves.push(AlcoveP {
                i: self.p.alcoves.len() as f64,
                x: x0 + nan(a, "x"),
                z: z0 + nan(a, "z"),
                y: y0 + or(a, "y", 0.0),
                seal: a.get("seal").cloned().unwrap_or(Value::Null),
                side: a.get("side").filter(|v| !v.is_null()).cloned().unwrap_or(json!(1)),
                holds: a.get("holds").cloned().unwrap_or(Value::Null),
            });
        }
        for v in list(q, "vignettes") {
            self.p.vignettes.push(Vignette {
                t: v.get("t").cloned().unwrap_or(Value::Null),
                x: x0 + nan(v, "x"),
                z: z0 + nan(v, "z"),
                y: y0 + or(v, "y", 0.0),
                yaw: or(v, "yaw", 0.0),
            });
        }
        for l in list(q, "lights") {
            let a = l.as_array().map(Vec::as_slice).unwrap_or(&[]);
            let g = |i: usize| a.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
            self.p.lights.push((x0 + g(0), y0 + g(1), z0 + g(2), a.get(3).cloned().unwrap_or(Value::Null)));
        }
    }
    fn refuse(&mut self, why: &str) {
        if let Some(f) = &mut self.fit {
            if f.why.is_empty() {
                f.why = why.to_string();
            }
        }
    }
    /// `heroAt(cls, low, kit)`: heroHall's record when this is its slot and it fits.
    fn hero_at(&mut self, cls: &str, low: bool, kit: &str) -> Option<Arc<Value>> {
        let hero = self.hero.as_ref()?;
        let own = self.p.frags.iter().filter(|f| f.room.is_none()).count();
        if text(&hero.rec, "class") != cls
            || own != hero.n
            || self.p.heroes.iter().any(|q| q.rec.get("room").is_none())
            || (!kit.is_empty() && text(&hero.rec, "kit") != kit)
        {
            return None;
        }
        let rec = hero.rec.clone();
        let why = eg_hero_static(&rec, low, self.law);
        if !why.is_empty() {
            self.refuse(&why);
            return None;
        }
        Some(rec)
    }
    /// `heroCourtAt(z0)`: a hero chamber's court at the court's slot.
    pub fn hero_court_at(&mut self, z0: f64) -> Option<Hc> {
        let rec = self.hero_at("chamber", false, "")?;
        if self.kind == "proving" && self.twist == Some("vault") {
            self.refuse("a Reliquary Vault's side span leaves its court");
            return None;
        }
        let (cz, r) = eg_hero_court_of(&rec)?;
        let l = arr6(rec.get("box"))[5];
        let hc = Hc { rec, z0, zc: z0 + cz, r, l, laid: false };
        self.hc = Some(hc.clone());
        Some(hc)
    }
    fn hero_ramp(q: &Value, x0: f64, y0: f64, z0: f64) -> RampP {
        let (qy0, qy1) = (nan(q, "y0"), nan(q, "y1"));
        let corners: Vec<Vec<f64>> = list(q, "poly").iter().map(nums).collect();
        let g = |p: &Vec<f64>, i: usize| p.get(i).copied().unwrap_or(f64::NAN);
        let lo: Vec<&Vec<f64>> = corners.iter().filter(|p| g(p, 1) == qy0).collect();
        let hi: Vec<&Vec<f64>> = corners.iter().filter(|p| g(p, 1) == qy1).collect();
        let mid = |ps: &[&Vec<f64>]| {
            let n = ps.len() as f64;
            [
                crate::shared::round(ps.iter().fold(0.0, |s, p| s + g(p, 0)) / n),
                crate::shared::round(ps.iter().fold(0.0, |s, p| s + g(p, 2)) / n),
            ]
        };
        let mut w2: f64 = 0.0;
        for s in [&lo, &hi] {
            for p in s.iter() {
                for o in s.iter() {
                    w2 = dfo_items::js::max(
                        w2,
                        (g(p, 0) - g(o, 0)) * (g(p, 0) - g(o, 0)) + (g(p, 2) - g(o, 2)) * (g(p, 2) - g(o, 2)),
                    );
                }
            }
        }
        let (a, b) = (mid(&lo), mid(&hi));
        RampP {
            ax: x0 + a[0],
            az: z0 + a[1],
            bx: x0 + b[0],
            bz: z0 + b[1],
            hw: (law_isqrt(w2) / 2.0).floor(),
            y0: y0 + qy0,
            y1: y0 + qy1,
        }
    }
    /// `heroLay(rec, x0, z0, y0, xOff)`: a hero laid at its origin.
    fn hero_lay(&mut self, rec: Arc<Value>, x0: f64, z0: f64, y0: f64, x_off: f64) {
        let k = eg_hero_exit(&rec);
        let socks = rec.get("sockets").unwrap_or(&Value::Null);
        let o = list(socks, "out").get(k.max(0) as usize).cloned().unwrap_or(Value::Null);
        let l = arr6(rec.get("box"))[5];
        let kit = text(&rec, "kit").to_string();
        let fr = frag_of(&kit);
        let play = list(&rec, "play").iter().map(dfo_items::js::value_to_string).collect::<Vec<_>>().join(",");
        self.p.frags.push(Frag {
            kit: kit.clone(),
            cls: text(&rec, "class").to_string(),
            name: fr.1.to_string(),
            x: x0,
            y: y0,
            z0,
            z1: z0 + l,
            play,
            reverb: text(&rec, "reverb").to_string(),
            road: self.road,
            hero: Some(text(&rec, "id").to_string()),
            room: None,
        });
        let f = self.p.frags.len() - 1;
        self.p.heroes.push(HeroAt { rec: rec.clone(), f, x: x0, y: y0, z: z0, exit: k as f64, road: self.road });
        let at = |q: &[f64]| [x0 + q.first().copied().unwrap_or(f64::NAN), z0 + q.get(1).copied().unwrap_or(f64::NAN)];
        for g in list(&rec, "floors") {
            if dfo_items::js::truthy(g.get("fight")) {
                let poly = poly_of(g.get("poly").unwrap_or(&Value::Null)).iter().map(|p| at(p)).collect();
                self.p.fl.push(Fl::P { poly, y: y0 + nan(g, "y") });
            }
        }
        for q in list(&rec, "ramps") {
            self.p.ramps.push(Self::hero_ramp(q, x0, y0, z0));
        }
        for hz in list(&rec, "hazards") {
            let opt = |k: &str| hz.get(k).filter(|v| !v.is_null() && dfo_items::js::truthy(Some(v)));
            let sh = opt("sh").map(|v| {
                let a = nums(v);
                let g = |i: usize| a.get(i).copied().unwrap_or(f64::NAN);
                let (p, q) = (at(&[g(0), g(1)]), at(&[g(2), g(3)]));
                vec![p[0], p[1], q[0], q[1]]
            });
            let spots = opt("spots")
                .map(|v| v.as_array().map(|a| a.iter().map(|p| at(&nums(p)).to_vec()).collect()).unwrap_or_default());
            let lanes = opt("lanes").map(|v| {
                v.as_array()
                    .map(|a| {
                        a.iter()
                            .map(|q| {
                                let n = nums(q);
                                let g = |i: usize| n.get(i).copied().unwrap_or(f64::NAN);
                                let (p, r) = (at(&[g(0), g(1)]), at(&[g(2), g(3)]));
                                vec![p[0], p[1], r[0], r[1]]
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            });
            let path = opt("path").map(|v| {
                let n = nums(v);
                let g = |i: usize| n.get(i).copied().unwrap_or(f64::NAN);
                let p = at(&[g(0), g(1)]);
                vec![p[0], p[1], g(2), g(3)]
            });
            self.p.hazards.push(Hazard {
                kind: text(hz, "kind").to_string(),
                i: self.p.hazards.len() as f64,
                x: x0 + nan(hz, "x"),
                z: z0 + nan(hz, "z"),
                y: y0 + nan(hz, "y"),
                period: nan(hz, "period"),
                phase: nan(hz, "phase"),
                w: nan(hz, "w"),
                r: nan(hz, "r"),
                ring: nan(hz, "ring"),
                sh,
                spots,
                lanes,
                path,
            });
        }
        let engine = fr.3;
        if let Some(Value::Object(anchors)) = rec.get("anchors") {
            for (kk, lst) in anchors {
                for q in lst.as_array().map(Vec::as_slice).unwrap_or(&[]) {
                    let v = nums(q);
                    let g = |i: usize| v.get(i).copied().unwrap_or(f64::NAN);
                    if kk == "engine" {
                        if let Some(e) = engine {
                            self.p.engines.push(Engine {
                                i: self.p.engines.len() as f64,
                                kind: e.to_string(),
                                x: x0 + g(0),
                                z: z0 + g(2),
                                y: y0 + g(1),
                            });
                        }
                        continue;
                    }
                    let road = self.road;
                    self.spot(kk, x0 + g(0), z0 + g(2), json!({ "y": y0 + g(1), "road": road, "f": f }));
                }
            }
        }
        for a in list(&rec, "alcoves") {
            self.p.alcoves.push(AlcoveP {
                i: self.p.alcoves.len() as f64,
                x: x0 + nan(a, "x"),
                z: z0 + nan(a, "z"),
                y: y0 + nan(a, "y"),
                seal: a.get("seal").cloned().unwrap_or(Value::Null),
                side: a.get("side").cloned().unwrap_or(Value::Null),
                holds: a.get("holds").cloned().unwrap_or(Value::Null),
            });
        }
        for l in list(&rec, "lights") {
            let a = l.as_array().map(Vec::as_slice).unwrap_or(&[]);
            let g = |i: usize| a.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
            self.p.lights.push((x0 + g(0), y0 + g(1), z0 + g(2), a.get(3).cloned().unwrap_or(Value::Null)));
        }
        self.kit_now = kit;
        for q in list(&rec, "course") {
            self.edge = z0 + nan(q, "z") - nan(q, "d") / 2.0 - nan(q, "gap");
            self.y = y0 + nan(q, "y");
            let kind = text(q, "kind").to_string();
            let beat = if kind == "moon" { z0 + nan(q, "beat") } else { nan(q, "beat") };
            self.step(
                &kind,
                nan(q, "gap"),
                StepO {
                    x: Some(x_off + nan(q, "x")),
                    amp: Some(nan(q, "amp")),
                    period: Some(nan(q, "period")),
                    phase: Some(nan(q, "phase")),
                    beat: Some(beat),
                    size: Some((nan(q, "w"), nan(q, "d"))),
                },
            );
        }
        self.kit_now = String::new();
        self.edge = z0 + l;
        self.hero_end = self.edge;
        self.y = y0 + nan(&o, "y");
    }
    /// `roomLay(R, outI, x0, y0, z0, id)`: a room laid as a hero; its hero's number.
    pub fn room_lay(&mut self, r: &Room, out_i: usize, x0: f64, y0: f64, z0: f64, id: &str) -> usize {
        let rec = Arc::new(eg_room_hero(r, out_i, &[], id));
        let b = arr6(rec.get("box"));
        self.p.frags.push(Frag {
            kit: text(&rec, "kit").to_string(),
            cls: text(&rec, "class").to_string(),
            name: eg_room_name(r.k).to_string(),
            x: x0,
            y: y0,
            z0: z0 + b[2],
            z1: z0 + b[5],
            play: String::new(),
            reverb: text(&rec, "reverb").to_string(),
            road: 0.0,
            hero: Some(id.to_string()),
            room: Some(r.k.to_string()),
        });
        let f = self.p.frags.len() - 1;
        self.p.heroes.push(HeroAt { rec: rec.clone(), f, x: x0, y: y0, z: z0, exit: 0.0, road: 0.0 });
        for q in list(&rec, "ramps") {
            self.p.ramps.push(Self::hero_ramp(q, x0, y0, z0));
        }
        for a in list(&rec, "alcoves") {
            self.p.alcoves.push(AlcoveP {
                i: self.p.alcoves.len() as f64,
                x: x0 + nan(a, "x"),
                z: z0 + nan(a, "z"),
                y: y0 + nan(a, "y"),
                seal: a.get("seal").cloned().unwrap_or(Value::Null),
                side: a.get("side").cloned().unwrap_or(Value::Null),
                holds: a.get("holds").cloned().unwrap_or(Value::Null),
            });
        }
        for l in list(&rec, "lights") {
            let a = l.as_array().map(Vec::as_slice).unwrap_or(&[]);
            let g = |i: usize| a.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
            self.p.lights.push((x0 + g(0), y0 + g(1), z0 + g(2), a.get(3).cloned().unwrap_or(Value::Null)));
        }
        self.p.heroes.len() - 1
    }
    /// `heroRifts(n)`: a hero chamber's rifts set in its walls, where it names `n` or more.
    pub fn hero_rifts(&self, n: usize) -> Option<Vec<Rift>> {
        let laid = self.hc.as_ref().is_some_and(|h| h.laid);
        if !laid {
            return None;
        }
        let h = self.p.heroes.iter().find(|q| q.rec.get("room").is_none())?;
        let lst = h.rec.get("anchors").map(|a| list(a, "rift")).unwrap_or(&[]);
        if lst.len() < n {
            return None;
        }
        Some(
            lst[..n]
                .iter()
                .map(|q| {
                    let v = nums(q);
                    let g = |i: usize| v.get(i).copied().unwrap_or(f64::NAN);
                    Rift { x: h.x + g(0), z: h.z + g(2), a: true, y: if self.l9 { Some(h.y + g(1)) } else { None } }
                })
                .collect(),
        )
    }
    fn passage_kit(&mut self) -> &'static str {
        let l = EG_PASSAGE_KITS[self.bnd];
        let i = self.bt(0.0, l.len() as f64 - 1.0);
        l[(i as usize).min(l.len() - 1)]
    }
    /// `cave(kit, x)`: a fragment's passage.
    pub fn cave(&mut self, kit: Option<&str>, x: f64) {
        let kit = match kit {
            Some(k) => k.to_string(),
            None => self.passage_kit().to_string(),
        };
        if let Some(h) = self.hero_at("passage", x != 0.0, &kit) {
            let (xx, e, y) = (self.x + x, self.edge, self.y);
            self.hero_lay(h, xx, e, y, x);
            return;
        }
        let q = eg_frag_passage(&kit, &mut || self.r.draw(), self.bnd as f64, Some(self.law));
        let x0 = self.x + x;
        let z0 = self.edge;
        let (za, zb, z1) = (z0 + nan(&q, "zA"), z0 + nan(&q, "zB"), z0 + nan(&q, "len"));
        let y0 = self.y;
        let half_w = nan(&q, "halfW");
        let open = or(&q, "open", 0.0);
        let role = if open != 0.0 && !open.is_nan() { "colonnade" } else { "cave" };
        let y = self.y;
        self.band(z0, za, half_w, role, y, Some(x0));
        self.fl_l(x0, z0, x0, za, half_w, y);
        self.edge = za;
        self.kit_now = kit.clone();
        for it in list(&q, "course") {
            self.y += or(it, "dy", 0.0);
            let beat = match it.get("beat").filter(|v| !v.is_null()) {
                Some(b) => z0 + b.as_f64().unwrap_or(f64::NAN),
                None => 0.0,
            };
            let k = text(it, "k").to_string();
            self.step(
                &k,
                nan(it, "gap"),
                StepO {
                    x: Some(x + or(it, "x", 0.0)),
                    amp: num(it, "amp"),
                    period: num(it, "period"),
                    phase: num(it, "phase"),
                    beat: Some(beat),
                    size: None,
                },
            );
        }
        self.kit_now = String::new();
        let y = self.y;
        self.band(zb, z1, half_w, role, y, Some(x0));
        self.fl_l(x0, zb, x0, z1, half_w, y);
        self.p.caves.push(Cave {
            x: x0,
            y: y0,
            y_b: y,
            z0,
            z1,
            z_a: za,
            z_b: zb,
            half_w,
            height: nan(&q, "height"),
            kit: kit.clone(),
            open,
            road: self.road,
            tube: 0.0,
            shaft: false,
        });
        self.p.frags.push(Frag {
            kit,
            cls: "passage".into(),
            name: text(&q, "name").to_string(),
            x: x0,
            y: y0,
            z0,
            z1,
            play: String::new(),
            reverb: text(&q, "reverb").to_string(),
            road: self.road,
            hero: None,
            room: None,
        });
        self.lay_frag(&q, x0, z0, y0);
        self.edge = z1;
    }
    /// `shaft(kit)`: the band's way down.
    pub fn shaft(&mut self, kit: Option<&str>) {
        let kit = match kit {
            Some(k) => k.to_string(),
            None => {
                let l = EG_SHAFT_KITS[self.bnd];
                let i = self.bt(0.0, l.len() as f64 - 1.0);
                l[(i as usize).min(l.len() - 1)].to_string()
            }
        };
        if let Some(h) = self.hero_at("shaft", false, &kit) {
            let (xx, e, y) = (self.x, self.edge, self.y);
            self.hero_lay(h, xx, e, y, 0.0);
            return;
        }
        let q = eg_frag_shaft(&kit, &mut || self.r.draw());
        let z0 = self.edge;
        let (za, zb, z1) = (z0 + nan(&q, "zA"), z0 + nan(&q, "zB"), z0 + nan(&q, "len"));
        let y0 = self.y;
        let half_w = nan(&q, "halfW");
        self.band(z0, za, half_w, "cave", y0, None);
        self.edge = za;
        self.kit_now = kit.clone();
        for it in list(&q, "course") {
            self.y += or(it, "dy", 0.0);
            let beat = match it.get("beat").filter(|v| !v.is_null()) {
                Some(b) => z0 + b.as_f64().unwrap_or(f64::NAN),
                None => 0.0,
            };
            let k = text(it, "k").to_string();
            self.step(
                &k,
                nan(it, "gap"),
                StepO {
                    x: Some(or(it, "x", 0.0)),
                    amp: num(it, "amp"),
                    period: num(it, "period"),
                    phase: num(it, "phase"),
                    beat: Some(beat),
                    size: None,
                },
            );
        }
        self.kit_now = String::new();
        let y = self.y;
        self.band(zb, z1, half_w, "cave", y, None);
        self.p.caves.push(Cave {
            x: self.x,
            y: y0,
            y_b: y,
            z0,
            z1,
            z_a: za,
            z_b: zb,
            half_w,
            height: nan(&q, "height"),
            kit: kit.clone(),
            open: 0.0,
            road: self.road,
            tube: 0.0,
            shaft: true,
        });
        self.p.frags.push(Frag {
            kit,
            cls: "shaft".into(),
            name: text(&q, "name").to_string(),
            x: self.x,
            y: y0,
            z0,
            z1,
            play: String::new(),
            reverb: text(&q, "reverb").to_string(),
            road: self.road,
            hero: None,
            room: None,
        });
        let xx = self.x;
        self.lay_frag(&q, xx, z0, y0);
        self.edge = z1;
    }
    /// `setPiece(kind, short)`.
    pub fn set_piece(&mut self, kind: &str, short: bool) {
        let q = eg_set_piece(kind, &mut || self.r.draw(), short, Some(self.law));
        if kind == "tube" {
            let z0 = self.edge;
            let z1 = z0 + nan(&q, "len");
            let half_w = nan(&q, "halfW");
            let (x, y) = (self.x, self.y);
            self.band(z0, z1, half_w, "tube", y, None);
            self.fl_l(x, z0, x, z1, half_w, y);
            self.p.caves.push(Cave {
                x,
                y,
                y_b: y,
                z0,
                z1,
                z_a: z1,
                z_b: z1,
                half_w,
                height: nan(&q, "height"),
                kit: "caverns".into(),
                open: 0.0,
                road: self.road,
                tube: 1.0,
                shaft: false,
            });
            self.p.frags.push(Frag {
                kit: "caverns".into(),
                cls: "passage".into(),
                name: text(&q, "name").to_string(),
                x,
                y,
                z0,
                z1,
                play: "tube".into(),
                reverb: "cave".into(),
                road: self.road,
                hero: None,
                room: None,
            });
            let t = q.get("tube").unwrap_or(&Value::Null);
            self.p.tube = Some(Tube { x, y, z0, z1, half_w, start: nan(t, "start"), mps: nan(t, "mps") });
            let lava = json!("lava");
            self.p.lights.push((x, y + 160.0, z0 + 300.0, lava.clone()));
            self.p.lights.push((x, y + 160.0, ((z0 + z1) / 2.0).floor(), lava.clone()));
            self.p.lights.push((x, y + 160.0, z1 - 300.0, lava));
            self.edge = z1;
            return;
        }
        let (z0, y0) = (self.edge, self.y);
        self.kit_now = kind.to_string();
        for it in list(&q, "course") {
            self.y += or(it, "dy", 0.0);
            let beat = match it.get("beatRel").filter(|v| !v.is_null()) {
                Some(b) => z0 + b.as_f64().unwrap_or(f64::NAN),
                None => 0.0,
            };
            let k = text(it, "k").to_string();
            let s0 = self.step(
                &k,
                nan(it, "gap"),
                StepO {
                    x: Some(or(it, "x", 0.0)),
                    amp: num(it, "amp"),
                    period: num(it, "period"),
                    phase: num(it, "phase"),
                    beat: Some(beat),
                    size: None,
                },
            );
            if dfo_items::js::truthy(it.get("hammer")) {
                let phase = self.bt(0.0, 49.0) * 100.0;
                let (x, y) = (self.x, self.y);
                self.p.hazards.push(Hazard {
                    kind: "hammerline".into(),
                    i: self.p.hazards.len() as f64,
                    x,
                    z: s0[2],
                    y,
                    period: 0.0,
                    phase,
                    w: 0.0,
                    r: 300.0,
                    ring: 0.0,
                    sh: None,
                    spots: Some(vec![vec![s0[0], s0[2]]]),
                    lanes: None,
                    path: None,
                });
            }
        }
        self.kit_now = String::new();
        self.p.frags.push(Frag {
            kit: kind.to_string(),
            cls: "passage".into(),
            name: text(&q, "name").to_string(),
            x: self.x,
            y: y0,
            z0,
            z1: self.edge,
            play: kind.to_string(),
            reverb: if kind == "forgeline" { "cave".into() } else { "quarry".into() },
            road: self.road,
            hero: None,
            room: None,
        });
        for h in list(&q, "hazards") {
            self.p.hazards.push(Hazard {
                kind: text(h, "kind").to_string(),
                i: self.p.hazards.len() as f64,
                x: self.x,
                z: z0,
                y: y0 + nan(h, "y"),
                period: 0.0,
                phase: or(h, "phase", 0.0),
                w: 0.0,
                r: 0.0,
                ring: 0.0,
                sh: None,
                spots: None,
                lanes: None,
                path: None,
            });
        }
    }
    /// `chamberAt(zc, R, kit)`.
    pub fn chamber_at(&mut self, zc: f64, r: f64, kit: ChamberKit) {
        let kit: Option<String> = match kit {
            ChamberKit::Draw => {
                let l = EG_CHAMBER_KITS[self.bnd];
                let i = self.bt(0.0, l.len() as f64 - 1.0);
                Some(l[(i as usize).min(l.len() - 1)].to_string())
            }
            ChamberKit::None => None,
            ChamberKit::Kit(k) => Some(k.to_string()),
        };
        self.p.chamber = 1.0;
        let (x, y) = (self.x, self.y);
        let Some(kit) = kit else {
            self.p.deco.push(deco(&[
                ("t", json!("wall")),
                ("x", json!(x)),
                ("z", json!(zc)),
                ("r", json!(r + 150.0)),
                ("h", json!(900)),
                ("y", json!(y)),
            ]));
            return;
        };
        if let Some(hc) = self.hc.clone().filter(|h| !h.laid) {
            if let Some(h) = &mut self.hc {
                h.laid = true;
            }
            self.hero_lay(hc.rec.clone(), x, hc.z0, y, 0.0);
            let horn = eg_frag_chamber(&kit, &mut || 0.0, r, None);
            if dfo_items::js::truthy(horn.get("horn")) {
                self.spot("horn", x, zc, json!({ "r": 600 }));
            }
            return;
        }
        let q = eg_frag_chamber(&kit, &mut || self.r.draw(), r, Some(self.law));
        let floors = list(&q, "floors");
        let rim = if floors.is_empty() { r + 150.0 } else { r + 900.0 };
        self.p.deco.push(deco(&[
            ("t", json!("wall")),
            ("x", json!(x)),
            ("z", json!(zc)),
            ("r", json!(rim)),
            ("h", json!(if kit == "clanpit" { 600 } else { 900 })),
            ("y", json!(y)),
            ("kit", json!(kit)),
        ]));
        for f in floors {
            let (fx, fz, fr, fy) = (nan(f, "x"), nan(f, "z"), nan(f, "r"), nan(f, "y"));
            self.disc(x + fx, zc + fz, fr, "balcony", y + fy);
            self.fl_d(x + fx, zc + fz, fr, y + fy);
            self.spot("balcony", x + fx, zc + fz, json!({ "y": y + fy }));
        }
        for q2 in list(&q, "ramps") {
            self.p.ramps.push(RampP {
                ax: x + nan(q2, "ax"),
                az: zc + nan(q2, "az"),
                bx: x + nan(q2, "bx"),
                bz: zc + nan(q2, "bz"),
                hw: nan(q2, "hw"),
                y0: y + nan(q2, "y0"),
                y1: y + nan(q2, "y1"),
            });
        }
        if let Some(a) = q.get("arch").filter(|v| v.is_object()) {
            self.p.deco.push(deco(&[
                ("t", json!("arch")),
                ("x", json!(x)),
                ("z", json!(zc + nan(a, "z"))),
                ("w", a.get("w").cloned().unwrap_or(Value::Null)),
                ("h", a.get("h").cloned().unwrap_or(Value::Null)),
                ("r", json!(r)),
                ("y", json!(y)),
            ]));
        }
        if let Some(e) = q.get("engine").filter(|v| v.is_object()) {
            self.p.engines.push(Engine {
                i: self.p.engines.len() as f64,
                kind: text(e, "kind").to_string(),
                x: x + nan(e, "x"),
                z: zc + nan(e, "z"),
                y,
            });
        }
        if dfo_items::js::truthy(q.get("horn")) {
            self.spot("horn", x, zc, json!({ "r": 600 }));
        }
        self.p.frags.push(Frag {
            kit,
            cls: "chamber".into(),
            name: text(&q, "name").to_string(),
            x,
            y,
            z0: zc - r,
            z1: zc + r,
            play: dfo_items::js::value_to_string(q.get("play").unwrap_or(&Value::Null)),
            reverb: text(&q, "reverb").to_string(),
            road: self.road,
            hero: None,
            room: None,
        });
        self.lay_frag(&q, x, zc, y);
    }
    /// `back()`: half a metre back over the floor before, unless a hero's exit left it.
    pub fn back(&self) -> f64 {
        if self.edge == self.hero_end {
            0.0
        } else {
            50.0
        }
    }
    /// `court(R, role, H)`: a fight hall's court disc; its middle's z.
    pub fn court(&mut self, r: f64, role: &'static str, h: Option<&Hc>) -> f64 {
        let y = self.y;
        if let Some(h) = h {
            let b = self.back();
            self.band(self.edge - b, h.z0, BRIDGE_HALF, "bridge", y, None);
            self.edge = h.z0 + h.l;
            return h.zc;
        }
        let zc = self.edge + 400.0 + r;
        let b = self.back();
        self.band(self.edge - b, self.edge + 450.0, BRIDGE_HALF, "bridge", y, None);
        let x = self.x;
        self.disc(x, zc, r, role, y);
        self.fl_d(x, zc, r, y);
        self.edge = zc + r;
        zc
    }
    fn down_to_plate(&mut self) {
        if self.y > 0.0 {
            self.island(None, None);
            let n = 2.0f64.max((self.y / EG_STEP_DOWN_CM).ceil());
            self.run("crumble", n);
        }
    }
    /// `decreeSections()`: the span decrees' sections.
    pub fn decree_sections(&mut self) {
        if !self.l6 {
            if self.gale > 0.0 {
                self.island(None, None);
                let n = 2.0f64.max((2.0 + self.gale).min(((10200.0 - self.edge) / 560.0).floor()));
                self.run("gust", n);
            }
            if self.crumbling > 0.0 {
                if self.crumbling < 2.0 {
                    self.island(None, None);
                }
                let n = 2.0f64.max((2.0 + self.crumbling).min(((10200.0 - self.edge) / 560.0).floor()));
                self.run("crumble", n);
            }
            return;
        }
        let mut k = 0.0;
        while k < self.gale {
            if self.edge != self.isle_edge {
                let g = self.gap();
                let x = self.x + self.x_road;
                self.island(Some(g), Some(x));
            }
            let n = self.section_of(self.gale);
            self.run("gust", n);
            k += 1.0;
        }
        if self.crumbling > 0.0 {
            let n = self.section_of(self.crumbling);
            self.run("crumble", n);
        }
    }
    fn section_of(&self, rank: f64) -> f64 {
        if rank >= 2.0 {
            2.0
        } else if self.l9 {
            3.0
        } else {
            2.0f64.max(3.0f64.min(((10200.0 - self.edge) / 560.0).floor()))
        }
    }
    /// `crumbleTwo()`.
    pub fn crumble_two(&mut self) {
        if self.l6 && self.crumbling >= 2.0 {
            self.run("crumble", 2.0);
        }
    }
    fn pick_piece(&mut self) -> &'static str {
        let n = self.pieces.len() as f64;
        let i = self.bt(0.0, n - 1.0);
        self.pieces[(i as usize).min(self.pieces.len() - 1)]
    }
    /// `fork(two, extra)`: THE FORK.
    pub fn fork(&mut self, two: [&'static str; 2], extra: f64) {
        let z_start = self.edge;
        let broken = self.law >= EG_BROKEN_LAW;
        let trunk = self.l8
            && self.c >= 3.0
            && extra <= (if broken { 1.0 } else { 2.0 })
            && (self.c >= 11.0 || self.rr() < 0.5);
        if trunk {
            self.cave(None, 0.0);
        } else {
            let n = if extra > 0.0 { 2.0 } else { self.bt(3.0, 4.0) };
            self.run(two[0], n);
        }
        let g = if trunk { self.bt(200.0, 260.0) } else { self.gap() };
        let zc = self.island(Some(g), None);
        let (y_f, z_f) = (self.y, self.edge);
        let x = self.x;
        self.spot("fork", x, zc, json!({}));
        if self.l8 && self.twist == Some("vault") {
            self.lane(x - ISLE_R + 50.0, zc, x - EG_FORK_VAULT_CM + 350.0, zc, BRIDGE_HALF, "side", y_f);
            self.disc(x - EG_FORK_VAULT_CM, zc, 350.0, "vault", y_f);
            self.spot("vault", x - EG_FORK_VAULT_CM, zc, json!({}));
        }
        self.road = 0.0;
        let hi_not = |k: &str| broken && k == "drop";
        let hi_pieces: Vec<&'static str> =
            if broken { self.pieces.iter().copied().filter(|k| !hi_not(k)).collect() } else { self.pieces.clone() };
        let first = if hi_not(two[1]) {
            hi_pieces.iter().copied().find(|k| *k != two[0]).or_else(|| hi_pieces.first().copied()).unwrap_or("still")
        } else {
            two[1]
        };
        self.run(first, 3.0);
        self.decree_sections();
        let z_cache = self.island(None, None);
        self.spot("hcache", x, z_cache, json!({}));
        let i = self.bt(0.0, hi_pieces.len() as f64 - 1.0);
        let k = hi_pieces[(i as usize).min(hi_pieces.len() - 1)];
        self.run(k, if extra > 0.0 { 2.0 } else { 3.0 });
        self.crumble_two();
        self.y = y_f - EG_FORK_DROP_CM;
        let g = self.gap();
        self.step("drop", g, StepO::default());
        let (z_hi, y_low) = (self.edge, self.y);
        self.road = 1.0;
        let lx = x + EG_LOW_X_CM;
        self.s.road(1.0, Some(Start { x: lx, y: y_f, z: zc, r: ISLE_R }));
        self.lane(x + ISLE_R - 50.0, zc, lx - ISLE_R + 50.0, zc, BRIDGE_HALF, "bridge", y_f);
        self.edge = zc - ISLE_R;
        self.y = y_f;
        self.disc(lx, zc, ISLE_R, "island", y_f);
        self.p.islands.push(Island { x: lx, y: y_f, z: zc, r: ISLE_R, road: 1.0 });
        self.edge = zc + ISLE_R;
        self.y = y_low;
        let g = self.gap();
        self.step("drop", g, StepO { x: Some(EG_LOW_X_CM), ..Default::default() });
        self.x_road = EG_LOW_X_CM;
        self.crumble_two();
        self.x_road = 0.0;
        self.cave(Some(EG_PASSAGE_KITS[self.bnd][0]), EG_LOW_X_CM);
        let z_n = self.edge + 400.0;
        let y = self.y;
        self.band(self.edge, z_n + 300.0, BRIDGE_HALF + 100.0, "cave", y, Some(lx));
        self.fl_l(lx, self.edge, lx, z_n + 300.0, BRIDGE_HALF + 100.0, y);
        self.spot("lniche", lx + BRIDGE_HALF, z_n, json!({ "y": y }));
        self.spot("niche", lx + BRIDGE_HALF, z_n, json!({}));
        self.edge = z_n + 300.0;
        for g in ["harrier", "harrier"] {
            self.spot("lowfoe", lx, z_n - 600.0, json!({ "k": g }));
        }
        let third = self.l8 && self.c >= 11.0 && self.rr() < 0.5;
        self.x_road = EG_LOW_X_CM;
        let room = if broken {
            self.edge - z_start + EG_FORK_THIRD_CM <= EG_FORK_COURSE_CM
        } else {
            self.l9 || self.edge + EG_FORK_THIRD_CM <= EG_HALL_LEN_MAX * 100.0
        };
        if self.l6 && extra > 0.0 {
            self.decree_sections();
        } else if third && room {
            self.cave(None, EG_LOW_X_CM);
        } else {
            self.run("still", 2.0);
        }
        self.x_road = 0.0;
        let z_lo = self.edge;
        self.road = 0.0;
        self.s.road(0.0, None);
        self.edge = z_hi;
        self.y = y_low;
        let mut b = 0.0;
        while self.edge < z_lo {
            if broken {
                self.step(
                    "beat",
                    EG_GAP_MIN_CM,
                    StepO { beat: Some((b % 2.0) * EG_BEAT_HALF_MS), ..Default::default() },
                );
            } else {
                self.step("still", EG_GAP_MIN_CM, StepO::default());
            }
            b += 1.0;
        }
        let z_plate = self.edge + self.gap() + PLATE_R;
        self.lane(lx, z_lo, x + PLATE_R - 100.0, z_plate, BRIDGE_HALF, "bridge", y_low);
        self.p.fork = Some(Fork { x, z: z_f, low_x: lx, y: y_f, y_low, plate: z_plate });
        self.edge = z_plate - PLATE_R;
    }
    /// `meet()`: a landing disc where the roads meet.
    pub fn meet(&mut self) {
        let z = self.edge + PLATE_R;
        let (x, y) = (self.x, self.y);
        self.disc(x, z, PLATE_R, "landing", y);
        self.edge = z + PLATE_R;
    }
    /// `setPieceOf(c, kind, band)`.
    pub fn set_piece_of(&self, c: f64, kind: &str, band: usize) -> Option<&'static str> {
        eg_set_piece_of(c, kind, band, self.tube_c)
    }
    /// The lord's ground.
    pub fn lord_ground(&self) -> &'static str {
        eg_boss_of(f64::from(self.seed), self.c as i64).and_then(eg_lord).map_or("", |l| l.ground)
    }
    /// `rampartWalk()`.
    pub fn rampart_walk(&mut self) {
        let l = self.bt(9.0, 12.0) * 1000.0;
        let half = 250.0;
        let w = self.band(
            self.edge - 50.0,
            self.edge + l,
            half,
            if self.variant == Some("forgebridge") { "belt" } else { "walk" },
            0.0,
            None,
        );
        let x = self.x;
        self.fl_l(x, self.edge - 50.0, x, self.edge + l, half, 0.0);
        self.p.walk = Some(Walk { x, z0: w.z0, z1: w.z1, half_w: half });
        let mut side = if self.rr() < 0.5 { -1.0 } else { 1.0 };
        let mut bastions: Vec<(f64, f64)> = vec![];
        let mut z = self.edge + self.bt(30.0, 40.0) * 100.0;
        while z < self.edge + l - 1500.0 {
            self.disc(x + side * (half + 550.0), z, 600.0, "bastion", 0.0);
            self.fl_d(x + side * (half + 550.0), z, 600.0, 0.0);
            bastions.push((side, z));
            z += self.bt(35.0, 45.0) * 100.0;
            side = -side;
        }
        let mut z = self.edge + EG_WAYSTONE_EVERY_M * 100.0;
        while z < self.edge + l {
            self.p.waystones.push([x, z]);
            z += EG_WAYSTONE_EVERY_M * 100.0;
        }
        if self.variant != Some("gauntlet") {
            let mut z = self.edge + 2000.0;
            while z < self.edge + l - 1400.0 {
                let cycle = self.bt(40.0, 60.0) * 100.0;
                let phase = self.bt(0.0, 39.0) * 100.0;
                self.p.vents.push(Vent { x, z, d: 400.0, half_w: half + 100.0, cycle, phase });
                z += self.bt(16.0, 22.0) * 100.0;
            }
        }
        let l10 = self.law >= EG_BROKEN_LAW;
        let held =
            |sd: f64, z: f64| bastions.iter().any(|&(bs, bz)| bs == sd && (bz - z).abs() < 600.0 + 300.0 + 200.0);
        for k in 0..6 {
            let s0 = if k % 2 == 0 { 1.0 } else { -1.0 };
            let z = self.edge + ((f64::from(k + 1) * l) / 7.0).floor();
            let out = self.bt(10.0, 18.0) * 100.0;
            let s = if l10 && held(s0, z) && !held(-s0, z) { -s0 } else { s0 };
            self.disc(x + s * out, z, 300.0, "pillar", EG_PILLAR_UP_CM);
            if self.l8 {
                self.p.ramps.push(RampP {
                    ax: x + s * half,
                    az: z,
                    bx: x + s * (out - 300.0),
                    bz: z,
                    hw: 150.0,
                    y0: 0.0,
                    y1: EG_PILLAR_UP_CM,
                });
            } else {
                self.lane(x + s * half, z, x + s * (out - 300.0), z, 150.0, "side", 0.0);
            }
            let plate = if l10 { [x + s * (out - 150.0), z] } else { [x + s * (half + 300.0), z] };
            self.spot("pillar", x + s * out, z, json!({ "plate": plate }));
        }
        let zg = self.edge + l - 300.0;
        self.p.gate =
            Some(Gate { x, z: zg, half_w: half, bearers: vec![[x - 150.0, zg - 350.0], [x + 150.0, zg - 350.0]] });
        if self.variant == Some("winch") {
            for s in [-1.0, 1.0] {
                let wx = x + s * (half + if l10 { 250.0 } else { 400.0 });
                self.disc(wx, zg - 600.0, 250.0, "winch", 0.0);
                self.spot("winch", wx, zg - 600.0, json!({}));
            }
        }
        self.edge += l;
    }
    fn flat(&mut self, r: f64) -> f64 {
        let zc = self.edge + r;
        let (x, y) = (self.x, self.y);
        self.disc(x, zc, r, "court", y);
        self.fl_d(x, zc, r, y);
        self.p.foe = Some(Foe { x, z: zc, y: None });
        self.p.ring = Some(Ring { x, z: zc, r: r - 100.0, y: None });
        self.edge = zc + r;
        zc
    }
    /// `layGround(g)`: the lords' grounds.
    pub fn lay_ground(&mut self, g: &str) {
        let (x, y) = (self.x, self.y);
        match g {
            "isles" => {
                let zc = self.edge + 3100.0;
                let isles = [[x, zc - 2000.0], polar(x, zc, 2000.0, 60.0), polar(x, zc, 2000.0, 300.0)];
                for [ix, iz] in isles {
                    self.disc(ix, iz, 1100.0, "isle", y);
                    self.fl_d(ix, iz, 1100.0, y);
                    self.spot("isle", ix, iz, json!({}));
                }
                for [a, b] in [[0, 1], [1, 2], [2, 0]] {
                    let ([ax, az], [bx, bz]) = (isles[a], isles[b]);
                    let d = law_isqrt((bx - ax) * (bx - ax) + (bz - az) * (bz - az));
                    let ox = ((bx - ax) * 1000.0 / d).trunc();
                    let oz = ((bz - az) * 1000.0 / d).trunc();
                    let (p0, p1) = ([ax + ox, az + oz], [bx - ox, bz - oz]);
                    self.lane(p0[0], p0[1], p1[0], p1[1], 300.0, "bridge", y);
                    self.fl_l(p0[0], p0[1], p1[0], p1[1], 300.0, y);
                    self.spot("bridge", p0[0], p0[1], json!({ "bx": p1[0], "bz": p1[1] }));
                }
                self.p.deco.push(deco(&[
                    ("t", json!("magma")),
                    ("x", json!(x)),
                    ("z", json!(zc)),
                    ("r", json!(3600)),
                    ("y", json!(y - 150.0)),
                ]));
                self.p.foe = Some(Foe { x: isles[1][0], z: isles[1][1], y: None });
                self.p.ring = Some(Ring { x: isles[0][0], z: isles[0][1], r: 1000.0, y: None });
                self.edge = zc + 2000.0 + 1100.0;
            }
            "disc18" | "disc20" | "disc22" => {
                let r = if g == "disc18" {
                    1800.0
                } else if g == "disc20" {
                    2000.0
                } else {
                    2200.0
                };
                let zc = self.flat(r);
                if g == "disc18" {
                    for deg in [45.0, 135.0, 225.0, 315.0] {
                        let [px, pz] = polar(x, zc, r - 150.0, deg);
                        self.spot("rune", px, pz, json!({}));
                    }
                    for deg in [0.0, 90.0, 180.0, 270.0] {
                        let [px, pz] = polar(x, zc, 1300.0, deg);
                        self.spot("haven", px, pz, json!({}));
                    }
                }
                if g == "disc20" {
                    for deg in [0.0, 120.0, 240.0] {
                        let [px, pz] = polar(x, zc, 900.0, deg + 30.0);
                        self.spot("brazier", px, pz, json!({}));
                    }
                }
            }
            "rotunda" => {
                let r = 2400.0;
                let zc = self.flat(r);
                for deg in [0.0, 120.0, 240.0] {
                    let [px, pz] = polar(x, zc, r + 300.0, deg);
                    self.disc(px, pz, 500.0, "balcony", y + 400.0);
                    self.fl_d(px, pz, 500.0, y + 400.0);
                    self.spot("balcony", px, pz, if self.l9 { json!({ "y": y + 400.0 }) } else { json!({}) });
                    if self.l8 {
                        for sd in [-1.0, 1.0] {
                            let [ax, az] = polar(x, zc, r - 600.0, deg);
                            let [bx, bz] = polar(x, zc, r + 50.0, deg);
                            let tx = sd * ((250.0 * law_cos(deg).unwrap_or(f64::NAN)) / 10000.0).trunc();
                            let tz = -sd * ((250.0 * law_sin(deg).unwrap_or(f64::NAN)) / 10000.0).trunc();
                            self.p.ramps.push(RampP {
                                ax: ax + tx,
                                az: az + tz,
                                bx: bx + tx,
                                bz: bz + tz,
                                hw: 150.0,
                                y0: y,
                                y1: y + 400.0,
                            });
                        }
                    }
                }
                self.p.deco.push(deco(&[
                    ("t", json!("wall")),
                    ("x", json!(x)),
                    ("z", json!(zc)),
                    ("r", json!(r + 900.0)),
                    ("h", json!(1200)),
                    ("y", json!(y)),
                ]));
                self.edge = zc + r + 900.0;
            }
            "crypt" => {
                let r = 1400.0;
                let zc = self.flat(r);
                for deg in [45.0, 135.0, 225.0, 315.0] {
                    let [px, pz] = polar(x, zc, r - 150.0, deg);
                    self.spot("gem", px, pz, json!({}));
                }
                self.p.deco.push(deco(&[
                    ("t", json!("wall")),
                    ("x", json!(x)),
                    ("z", json!(zc)),
                    ("r", json!(r + 150.0)),
                    ("h", json!(800)),
                    ("y", json!(y)),
                ]));
            }
            "twins" | "soulbridge" => {
                let mid = if g == "twins" { 2400.0 } else { 3000.0 };
                let za = self.edge + 1400.0;
                let zb = za + 1400.0 + mid + 1400.0;
                self.disc(x, za, 1400.0, "court", y);
                self.fl_d(x, za, 1400.0, y);
                self.disc(x, zb, 1400.0, "court", y);
                self.fl_d(x, zb, 1400.0, y);
                self.band(za + 1400.0, zb - 1400.0, 300.0, "bridge", y, None);
                self.fl_l(x, za + 1400.0, x, zb - 1400.0, 300.0, y);
                self.spot("court", x, za, json!({}));
                self.spot("court", x, zb, json!({}));
                let fz = if g == "twins" { za + 500.0 } else { (za + zb) / 2.0 };
                self.p.foe = Some(Foe { x, z: fz, y: None });
                self.p.ring = Some(Ring { x, z: za, r: 1300.0, y: None });
                self.edge = zb + 1400.0;
            }
            "glade" => {
                let r = 2200.0;
                let zc = self.flat(r);
                for deg in [0.0, 120.0, 240.0] {
                    let [px, pz] = polar(x, zc, r - 200.0, deg);
                    self.spot("anchor", px, pz, json!({}));
                }
                for deg in [30.0, 90.0, 150.0, 210.0, 270.0, 330.0] {
                    let rr = if self.law >= EG_BROKEN_LAW { r - 100.0 } else { r + 100.0 };
                    let [px, pz] = polar(x, zc, rr, deg);
                    self.spot("brazier", px, pz, json!({}));
                }
            }
            "vault" => {
                let r = 2200.0;
                let zc = self.flat(r);
                self.spot("shafts", x, zc, json!({ "r": 1200 }));
                self.p.deco.push(deco(&[
                    ("t", json!("wall")),
                    ("x", json!(x)),
                    ("z", json!(zc)),
                    ("r", json!(r + 150.0)),
                    ("h", json!(1100)),
                    ("y", json!(y)),
                ]));
            }
            "forge" => {
                let z0 = self.edge;
                let z1 = z0 + 5500.0;
                self.band(z0, z1, 1000.0, "court", y, None);
                self.fl_l(x, z0, x, z1, 1000.0, y);
                self.p.foe = Some(Foe { x, z: z0 + 800.0, y: None });
                self.p.ring = Some(Ring { x, z: z0 + 600.0, r: 900.0, y: None });
                self.spot("route", x, z0 + 800.0, json!({ "z1": z1 - 800.0 }));
                self.p.deco.push(deco(&[
                    ("t", json!("hall")),
                    ("x", json!(x)),
                    ("z0", json!(z0)),
                    ("z1", json!(z1)),
                    ("hw", json!(1150)),
                    ("h", json!(1200)),
                    ("y", json!(y)),
                ]));
                self.edge = z1;
            }
            "perches" => {
                let r = 2200.0;
                let zc = self.flat(r);
                for deg in [0.0, 120.0, 240.0] {
                    let [px, pz] = polar(x, zc, r + 800.0, deg);
                    let [ex, ez] = polar(x, zc, r - 50.0, deg);
                    let [fx, fz] = polar(x, zc, r + 450.0, deg);
                    self.disc(px, pz, 350.0, "perch", y + EG_PERCH_UP_CM);
                    self.fl_d(px, pz, 350.0, y + EG_PERCH_UP_CM);
                    if self.l8 {
                        self.p.ramps.push(RampP {
                            ax: ex,
                            az: ez,
                            bx: fx,
                            bz: fz,
                            hw: 200.0,
                            y0: y,
                            y1: y + EG_PERCH_UP_CM,
                        });
                    } else {
                        self.lane(ex, ez, fx, fz, 200.0, "side", y);
                        self.fl_l(ex, ez, fx, fz, 200.0, y);
                    }
                    self.spot("pillar", px, pz, if self.l9 { json!({ "y": y + EG_PERCH_UP_CM }) } else { json!({}) });
                }
                self.edge = zc + r + 1200.0;
            }
            _ => {
                let r = 2200.0;
                let zc = self.flat(r);
                self.p.deco.push(deco(&[
                    ("t", json!("tiers")),
                    ("x", json!(x)),
                    ("z", json!(zc)),
                    ("r", json!(r + 200.0)),
                    ("h", json!(600)),
                    ("y", json!(y)),
                ]));
                self.spot("pit", x, zc, json!({}));
            }
        }
    }
}

fn deco(kv: &[(&str, Value)]) -> Map<String, Value> {
    kv.iter().map(|(k, v)| ((*k).to_string(), v.clone())).collect()
}

/// The yard's court and its trial's places, as the laws before laid them and THE ASCENT's recipe lays them (`wide` -
/// the ascent's Wellspring's anchor nearer the rim).
pub fn yard_trial(l: &mut Lay, wellspring_half: bool) {
    let r0 = l.bt(22.0, 26.0) * 100.0;
    let e = l.edge;
    let hc = l.hero_court_at(e + 400.0);
    let r = hc.as_ref().map_or(r0, |h| h.r);
    let zc = l.court(r, "court", hc.as_ref());
    let x = l.x;
    if l.c >= 2.0 && l.rr() * 3.0 < 1.0 {
        l.chamber_at(zc, r, ChamberKit::Draw);
    }
    let turn = l.bt(-1.0, 1.0) * 5.0;
    let v = l.variant.unwrap_or("");
    if v == "riftyard" || v == "wellmouth" {
        let ra = if v == "riftyard" { l.hero_rifts(5) } else { None };
        if let Some(ra) = ra {
            l.p.rifts.extend(ra);
        } else {
            for deg in [60.0, 240.0, 120.0, 300.0, 90.0] {
                let [px, pz] = polar(x, zc, r - 300.0, deg + turn);
                l.p.rifts.push(Rift { x: px, z: pz, y: None, a: false });
            }
        }
        if v == "wellmouth" {
            for k in 0..5 {
                for off in [-35.0, 0.0, 35.0] {
                    let [px, pz] = polar(x, zc, r - 300.0, [60.0, 240.0, 120.0, 300.0, 90.0][k] + turn + off);
                    l.spot("socket", px, pz, json!({ "k": k }));
                }
            }
        }
    } else if v == "wellspring" {
        let gr = if wellspring_half { (r / 2.0).trunc() - (r / 6.0).trunc() } else { (r / 3.0).floor() };
        let [gx, gz] = polar(x, zc, gr, 0.0);
        l.p.rifts.push(Rift { x: gx, z: gz, y: None, a: false });
        for deg in [60.0, 180.0, 300.0] {
            let [px, pz] = polar(x, zc, r - 400.0, deg + turn);
            l.spot("anchor", px, pz, json!({}));
        }
    } else if v == "muster" {
        for deg in [0.0, 120.0, 240.0] {
            let [px, pz] = polar(x, zc, r - 500.0, deg + turn);
            l.spot("rally", px, pz, json!({}));
        }
    } else if v == "holdfast" {
        l.spot("relic", x, zc, json!({ "r": 600 }));
        if let Some(ra) = l.hero_rifts(5) {
            l.p.rifts.extend(ra);
        } else {
            for deg in [60.0, 180.0, 300.0, 120.0, 240.0] {
                let [px, pz] = polar(x, zc, r - 300.0, deg + turn);
                l.p.rifts.push(Rift { x: px, z: pz, y: None, a: false });
            }
        }
    }
}

/// `layHall(seed, h, geo, attempt, law, hero, fit)`: hall `h` laid on try `attempt`, said in metres - None where THE
/// ASCENT's plan finds no way. `fit` is written as heroHall reads it.
pub fn lay_hall(
    seed: u32,
    h: f64,
    geo: i32,
    attempt: f64,
    law: f64,
    hero: Option<HeroAsk>,
    fit: Option<&mut Fit>,
) -> Option<Value> {
    let c = eg_circle_of_hall(h);
    let slot = eg_slot_of_hall(h);
    let plans = eg_circle_plan(f64::from(seed), c as i64, law);
    let plan = plans.get((slot - 1.0) as usize)?.clone();
    let bnd = eg_band_of_hall(h);
    let l9 = law >= EG_ASCENT_LAW;
    let r0 = sd_rng(eg_seed(f64::from(seed), HALL_SALT + h + attempt * RELAY_SALT));
    let plain = attempt > EG_RELAY_MAX + if law >= EG_BROKEN_LAW { EG_BROKEN_TRIES } else { 0.0 };
    let gale = f64::from(geo % 3);
    let crumbling = f64::from((geo / 3) % 3);
    let all: &[&'static str] = EG_BAND_PIECES[bnd];
    let pieces: Vec<&'static str> = if plain { all[..2].to_vec() } else { all.to_vec() };
    let mut l = Lay {
        seed,
        h,
        c,
        slot,
        kind: plan.kind,
        variant: plan.variant,
        twist: plan.twist,
        bnd,
        plain,
        gale,
        crumbling,
        law,
        l6: law >= EG_DECREE_LAW,
        l8: law >= EG_WAYS_LAW,
        l9,
        lean: law >= EG_BROKEN_LAW && attempt > EG_RELAY_MAX,
        pieces,
        r: Tape::new(r0),
        rp: Tape::new(sd_rng(eg_seed(f64::from(seed), ASCENT_SALT + h + attempt * RELAY_SALT))),
        s: SpanGen::new(Start { x: 0.0, y: 0.0, z: 0.0, r: PLATE_R }, ISLE_R, l9, law >= EG_BROKEN_LAW),
        p: Parts::default(),
        x: 0.0,
        y: 0.0,
        edge: 0.0,
        road: 0.0,
        kit_now: String::new(),
        x_road: 0.0,
        step_edge: f64::NAN,
        isle_edge: -1.0,
        hero_end: -1.0,
        hc: None,
        hero,
        fit: fit.as_ref().map(|f| (*f).clone()),
        tube_c: eg_tube_circle(f64::from(seed)) as f64,
    };
    let kind = l.kind;
    let arrive = l.disc(0.0, 0.0, PLATE_R, "arrive", 0.0);
    l.p.arrive = Some(arrive);
    l.edge = PLATE_R;
    let mut asc: Option<Asc> = None;
    if l9 {
        let a = ascent::eg_ascent_lay(&mut l);
        if a.is_none() {
            if let (Some(f), Some(lf)) = (fit, &l.fit) {
                *f = lf.clone();
            }
            return None;
        }
        asc = a;
        l.x = 0.0;
        l.road = 0.0;
        l.x_road = 0.0;
    } else if kind == "yard" {
        yard_trial(&mut l, false);
        let (e, y, b) = (l.edge, l.y, l.back());
        l.band(e - b, e + 600.0, BRIDGE_HALF, "bridge", y, None);
        l.edge += 600.0;
    } else if kind == "span" || kind == "brink" {
        lay_span(&mut l);
    } else if kind == "proving" {
        lay_proving(&mut l);
    } else if kind == "rampart" {
        l.rampart_walk();
    } else if kind == "athenaeum" {
        let k = if l.c <= 1.0 {
            "still"
        } else {
            let i = l.bt(0.0, 1.0);
            l.pieces[i as usize]
        };
        let n = l.bt(3.0, 5.0);
        l.run(k, n);
        let r = 1600.0;
        let zc = l.edge + l.gap() + r;
        let (x, y) = (l.x, l.y);
        l.disc(x, zc, r, "court", y);
        l.fl_d(x, zc, r, y);
        l.chamber_at(zc, r, ChamberKit::None);
        l.spot("orrery", x, zc, json!({}));
        for deg in [30.0, 90.0, 150.0, 210.0, 270.0, 330.0] {
            let [px, pz] = polar(x, zc, 1100.0, deg);
            l.spot("stone", px, pz, json!({}));
        }
        l.edge = zc + r;
        l.run("still", 2.0);
        l.edge += l.gap();
    } else if kind == "deepway" {
        lay_deepway(&mut l);
    } else if kind == "scriptorium" {
        l.run("still", 3.0);
        let r = 1200.0;
        let zc = l.edge + l.gap() + r;
        let (x, y) = (l.x, l.y);
        l.disc(x, zc, r, "court", y);
        l.chamber_at(zc, r, ChamberKit::None);
        l.spot("niche", x, zc, json!({}));
        l.edge = zc + r;
        l.run("still", 2.0);
        l.edge += l.gap();
    } else {
        let k = if l.c <= 1.0 {
            "still"
        } else {
            let i = l.bt(0.0, 1.0);
            l.pieces[i as usize]
        };
        let n = l.bt(3.0, 5.0);
        l.run(k, n);
        l.edge += l.gap();
        let g = l.lord_ground();
        l.lay_ground(g);
    }
    if !l9 && kind != "court" {
        let z = l.edge + PLATE_R;
        let (x, y) = (l.x, l.y);
        let d = l.disc(x, z, PLATE_R, "end", y);
        l.p.end = Some(d);
        l.edge = z + PLATE_R;
    }
    let y_plate = if l9 { json!({ "y": 0 }) } else { json!({}) };
    let x = l.x;
    if l.twist == Some("sutler") {
        l.spot("sutler", x + 300.0, 0.0, y_plate.clone());
    }
    if l.twist == Some("bargain") {
        l.spot("shrine", x - 300.0, 0.0, y_plate.clone());
    }
    if l.twist == Some("captive") {
        let hc_laid = l.hc.as_ref().filter(|h| h.laid).cloned();
        let hero0 = l.p.heroes.iter().find(|q| q.rec.get("room").is_none()).cloned();
        let f0: Option<Fl> = match &hc_laid {
            Some(hc) => Some(Fl::D {
                x: if law >= EG_BROKEN_LAW { hero0.as_ref().map_or(f64::NAN, |q| q.x) } else { x },
                z: hc.zc,
                r: hc.r,
                y: f64::NAN,
            }),
            None => l.p.fl.first().cloned(),
        };
        let f0y = match (&f0, &hc_laid) {
            (Some(Fl::D { .. }), Some(_)) => None,
            (Some(Fl::D { y, .. }), None) | (Some(Fl::L { y, .. }), _) | (Some(Fl::P { y, .. }), _) => Some(*y),
            (None, _) => None,
        };
        let y_f0 = if l9 {
            let y =
                f0y.unwrap_or_else(|| if hc_laid.is_some() { hero0.as_ref().map_or(f64::NAN, |q| q.y) } else { l.y });
            json!({ "y": y })
        } else {
            json!({})
        };
        match f0 {
            Some(Fl::D { x: fx, z: fz, r: fr, .. }) => {
                for deg in [0.0, 120.0, 240.0] {
                    let [px, pz] = polar(fx, fz, (fr / 2.0).floor(), deg);
                    l.spot("chain", px, pz, y_f0.clone());
                }
            }
            Some(Fl::L { ax, az, bz, .. }) if l9 => l.spot("chain", ax, ((az + bz) / 2.0).floor(), y_f0),
            _ => {
                let z = (l.edge / 2.0).floor();
                l.spot("chain", x, z, y_f0);
            }
        }
    }
    if l.slot == 3.0 || kind == "scriptorium" {
        l.spot("niche", x - 350.0, 0.0, y_plate);
    }
    if let Some(end) = l.p.end.clone() {
        if kind != "brink" {
            l.spot("cache", end.x, end.z - 200.0, if l9 { json!({ "y": end.y }) } else { json!({}) });
        }
    }
    let mut steps = l.s.lay();
    let l10 = law >= EG_BROKEN_LAW;
    let segs: Vec<[f64; 6]> =
        asc.as_ref().map(|a| a.segs.iter().map(|g| [g.x0, g.x1, g.z0, g.z1, g.y0, g.y1]).collect()).unwrap_or_default();
    let course_of = |x: f64, z: f64, gy: f64| -> Option<usize> {
        asc.as_ref()?;
        if l10 {
            super::hall_of::eg_course_holding(&segs, x, gy, z, 50.0, 0.0)
        } else {
            segs.iter().position(|g| x >= g[0] && x <= g[1] && z >= g[2] && z <= g[3])
        }
    };
    let n = steps.len();
    for si in 0..n {
        let s = steps[si].clone();
        if s.hd.is_some_and(|v| v != 0.0) {
            continue;
        }
        let far = s.z + s.d / 2.0;
        let next = steps.iter().find(|q| q.road == s.road && q.i > s.i);
        if let Some(nx) = next {
            if !nx.hd.is_some_and(|v| v != 0.0) && (nx.z - nx.d / 2.0 - nx.gap - far).abs() < 1.0 {
                continue;
            }
        }
        let mut best = f64::INFINITY;
        let mut best_y = s.y;
        let own = course_of(s.x, s.z, s.y);
        let mut take = |dz: f64, gy: f64, gx: f64, gz: f64| {
            if asc.is_some() && course_of(gx, gz, gy) != own {
                return;
            }
            if dz < best {
                best = dz;
                best_y = gy;
            }
        };
        for d in &l.p.discs {
            if (d.x - s.x).abs() <= d.r + s.w && d.z - d.r >= far - 1.0 {
                take(d.z - d.r - far, d.y, d.x, d.z);
            }
        }
        for b in &l.p.bands {
            if (b.x - s.x).abs() <= b.half_w + s.w && b.z0 >= far - 1.0 {
                take(b.z0 - far, b.y, b.x, b.z0 + 1.0);
            }
        }
        for ln in &l.p.lanes {
            let lz = ln.az.min(ln.bz);
            if (ln.ax - s.x).abs() <= ln.hw + s.w && lz >= far - 1.0 {
                take(lz - far, ln.y, ln.ax, lz + 1.0);
            }
        }
        for q in &l.p.heroes {
            for g in list(&q.rec, "floors") {
                let poly = poly_of(g.get("poly").unwrap_or(&Value::Null));
                let xs: Vec<f64> = poly.iter().map(|p| q.x + p[0]).collect();
                let z0 = q.z + poly.iter().map(|p| p[1]).fold(f64::INFINITY, dfo_items::js::min);
                let xmin = xs.iter().copied().fold(f64::INFINITY, dfo_items::js::min);
                let xmax = xs.iter().copied().fold(f64::NEG_INFINITY, dfo_items::js::max);
                if xmin - s.w <= s.x && s.x <= xmax + s.w && z0 >= far - 1.0 && q.rec.get("room").is_none() {
                    take(z0 - far, q.y + nan(g, "y"), s.x, z0 + 1.0);
                }
            }
        }
        steps[si].after = if best.is_finite() { 0.0f64.max(best) } else { 0.0 };
        if l.l8 {
            steps[si].ya = Some(best_y);
        }
    }
    if l.p.heroes.iter().any(|q| q.rec.get("room").is_none()) {
        let ok = l.fit.as_ref().is_some_and(|f| f.why.is_empty()) && hero_fit(&mut l, &steps);
        if let Some(f) = &mut l.fit {
            f.ok = ok;
        }
    }
    if let (Some(f), Some(lf)) = (fit, &l.fit) {
        *f = lf.clone();
    }
    Some(say(&l, &steps, asc.as_ref(), geo))
}

fn lay_span(l: &mut Lay) {
    let kind = l.kind;
    let (c, bnd, plain) = (l.c, l.bnd, l.plain);
    let extra = l.gale + l.crumbling;
    let two: [&'static str; 2] = if c <= 1.0 { ["drift", "beat"] } else { [l.pick_piece(), l.pick_piece()] };
    let set = if plain { None } else { l.set_piece_of(c, kind, bnd) };
    if kind == "brink" {
        l.run("still", 2.0);
        l.island(None, None);
        l.cave(Some(EG_FRAG_KITS[bnd.saturating_sub(1)]), 0.0);
        let g = l.bt(200.0, 260.0);
        l.island(Some(g), None);
        l.run(two[0], 3.0);
        l.island(None, None);
        if let Some(s) = set {
            l.set_piece(s, false);
        } else {
            l.cave(Some(EG_FRAG_KITS[bnd]), 0.0);
        }
        if l.l8 && set == Some("sinking") {
            l.y -= EG_SINK_LOW_CM;
        }
        let g = l.bt(200.0, 260.0);
        l.island(Some(g), None);
        l.run(two[1], 2.0);
    } else if c >= EG_FORK_FROM_C && !plain && set.is_none() {
        l.fork(two, extra);
    } else {
        let run_n = if l.l6 && extra >= 2.0 { 2.0 } else { 3.0 };
        if !(l.l6 && set.is_some() && extra >= 2.0) {
            let n = if set.is_some() {
                2.0
            } else if extra > 0.0 {
                run_n
            } else if c <= 1.0 {
                6.0
            } else {
                l.bt(4.0, 5.0)
            };
            l.run(two[0], n);
        }
        if l.l6 {
            l.crumble_two();
            l.island(None, None);
        } else if l.crumbling < 1.0 || set.is_some() {
            l.island(None, None);
        }
        if let Some(s) = set {
            l.set_piece(s, extra > 0.0);
            let g = l.bt(200.0, 260.0);
            l.island(Some(g), None);
        } else if c <= 2.0 || l.rr() < 0.5 {
            l.cave(None, 0.0);
            let g = l.bt(200.0, 260.0);
            l.island(Some(g), None);
        }
        if !(set.is_some() && extra > 0.0) {
            let n = if set.is_some() {
                2.0
            } else if extra > 0.0 {
                run_n
            } else if c <= 1.0 {
                6.0
            } else {
                l.bt(4.0, 5.0)
            };
            l.run(two[1], n);
        }
        l.decree_sections();
        if c >= 3.0 && extra < 2.0 && l.edge < 9000.0 && set.is_none() {
            l.island(None, None);
            let k = l.pick_piece();
            let n = l.bt(3.0, 4.0);
            l.run(k, n);
        }
        if l.twist == Some("vault") {
            let (x, y, e) = (l.x, l.y, l.edge);
            let (vx, vz) = (x + 900.0, e - 300.0);
            l.lane(x, e - 300.0, vx, vz, BRIDGE_HALF, "side", y);
            l.disc(vx, vz, 350.0, "vault", y);
            l.spot("vault", vx, vz, json!({}));
        }
    }
    if l.p.fork.is_none() {
        l.down_to_plate();
        l.edge += l.gap();
    }
}

fn lay_proving(l: &mut Lay) {
    let c = l.c;
    let extra = if l.l6 { l.gale + l.crumbling } else { 0.0 };
    let k = if c <= 1.0 {
        "still"
    } else {
        let i = l.bt(0.0, 1.0);
        l.pieces[i as usize]
    };
    let n = if extra >= 2.0 {
        3.0
    } else if extra > 0.0 {
        4.0
    } else {
        l.bt(5.0, 7.0)
    };
    l.run(k, n);
    if extra > 0.0 {
        l.crumble_two();
    }
    let g = l.gap();
    let e = l.edge;
    let hc = l.hero_court_at(e + g);
    let r = hc.as_ref().map_or(1400.0, |h| h.r);
    let zc = hc.as_ref().map_or(e + g + r, |h| h.zc);
    let (x, y) = (l.x, l.y);
    if hc.is_none() {
        l.disc(x, zc, r, "court", y);
        l.fl_d(x, zc, r, y);
    }
    if c >= 2.0 && l.rr() * 3.0 < 1.0 {
        l.chamber_at(zc, r, ChamberKit::Draw);
    }
    l.p.foe = Some(Foe { x, z: zc + 400.0, y: None });
    for deg in [0.0, 120.0, 240.0] {
        let [px, pz] = polar(x, zc, 900.0, deg + 60.0);
        l.spot("standard", px, pz, json!({}));
    }
    l.edge = hc.as_ref().map_or(zc + r, |h| h.z0 + h.l);
    if l.twist == Some("vault") {
        let (vx, vz) = (x - 900.0, zc);
        l.lane(x - r, zc, vx - 350.0, vz, BRIDGE_HALF, "side", y);
        l.disc(vx - 700.0, vz, 350.0, "vault", y);
        l.spot("vault", vx - 700.0, vz, json!({}));
    }
    if extra > 0.0 {
        l.decree_sections();
    } else {
        let k = if c <= 1.0 {
            "drift"
        } else {
            let i = l.bt(0.0, 2.0);
            l.pieces[i as usize]
        };
        let n = l.bt(4.0, 6.0);
        l.run(k, n);
    }
    l.down_to_plate();
    l.edge += l.gap();
}

fn lay_deepway(l: &mut Lay) {
    l.cave(None, 0.0);
    let e = l.edge;
    let hc = l.hero_court_at(e + 400.0);
    let r = hc.as_ref().map_or(1600.0, |h| h.r);
    let zc = hc.as_ref().map_or(e + 400.0 + r, |h| h.zc);
    let (x, y, b) = (l.x, l.y, l.back());
    l.band(e - b, hc.as_ref().map_or(e + 450.0, |h| h.z0), BRIDGE_HALF, "bridge", y, None);
    if hc.is_none() {
        l.disc(x, zc, r, "court", y);
        l.fl_d(x, zc, r, y);
    }
    l.chamber_at(zc, r, ChamberKit::Draw);
    let obj = l.bt(0.0, 2.0);
    l.spot("chamber", x, zc, json!({ "obj": obj }));
    let ra = if obj == 0.0 { l.hero_rifts(3) } else { None };
    if let Some(ra) = ra {
        l.p.rifts.extend(ra);
    } else if obj == 0.0 {
        for deg in [60.0, 180.0, 300.0] {
            let [px, pz] = polar(x, zc, r - 300.0, deg);
            l.p.rifts.push(Rift { x: px, z: pz, y: None, a: false });
        }
    } else if obj == 1.0 {
        l.p.foe = Some(Foe { x, z: zc + 400.0, y: None });
    } else {
        l.spot("engine", x, zc, json!({}));
    }
    l.spot("niche", x + r - 200.0, zc, json!({}));
    l.edge = hc.as_ref().map_or(zc + r, |h| h.z0 + h.l);
    let (e, y, b) = (l.edge, l.y, l.back());
    l.band(e - b, e + 300.0, BRIDGE_HALF, "bridge", y, None);
    l.edge += 300.0;
    let set = if l.plain { None } else { l.set_piece_of(l.c, "deepway", l.bnd) };
    if let Some(s) = set {
        l.set_piece(s, false);
        let g = l.bt(200.0, 260.0);
        l.island(Some(g), None);
    } else if l.law >= EG_SLAG_LAW {
        l.shaft(None);
    } else {
        for q in 0..3 {
            l.y -= 150.0;
            let x = if q % 2 == 1 { 1.0 } else { -1.0 } * 80.0;
            l.step("ledge", 150.0, StepO { x: Some(x), ..Default::default() });
        }
    }
    l.cave(None, 0.0);
    l.edge += l.gap();
}

/// `heroFit(P, edge, kind, fit, l9)`: the hero's fit over the hall laid.
fn hero_fit(l: &mut Lay, steps: &[Step]) -> bool {
    let l9 = l.l9;
    let edge = l.edge;
    let kind = l.kind;
    let p = &l.p;
    let Some(h) = p.heroes.iter().find(|q| q.rec.get("room").is_none()) else { return true };
    let rec = &h.rec;
    let hb = eg_frag_box_at(rec, h.x, h.y, h.z);
    let mut why = String::new();
    'check: {
        if !l9 && edge > EG_HALL_LEN_MAX * 100.0 {
            why = format!("the hall runs {edge} cm");
            break 'check;
        }
        if p.frags.len() > if l9 { EG_ASCENT_FRAGS_MAX } else { EG_FRAGS_MAX } {
            why = "past the hall's cap of fragments".into();
            break 'check;
        }
        for (i, g) in p.frags.iter().enumerate() {
            if i == h.f {
                continue;
            }
            if g.room.is_some() {
                if let Some(room) = p.heroes.iter().find(|q| q.f == i) {
                    if !apart_or_joined(&hb, &eg_frag_box_at(&room.rec, room.x, room.y, room.z)) {
                        why = format!("its box meets room {i}'s");
                        break 'check;
                    }
                    continue;
                }
            }
            let gb = if let Some(q) = p.caves.iter().find(|cv| cv.z0 == g.z0 && cv.x == g.x) {
                [q.x - q.half_w, q.y.min(q.y_b), q.z0, q.x + q.half_w, q.y.max(q.y_b) + q.height, q.z1]
            } else if g.cls == "chamber" {
                let hw = ((g.z1 - g.z0) / 2.0).floor();
                [g.x - hw, g.y, g.z0, g.x + hw, g.y + EG_FRAG_HEADROOM_CHAMBER_CM, g.z1]
            } else {
                let sw = eg_step_size("still").0;
                [g.x - sw, g.y - EG_DROP_CM, g.z0, g.x + sw, g.y + EG_FRAG_HEADROOM_PASSAGE_CM, g.z1]
            };
            if !apart_or_joined(&hb, &gb) {
                why = format!("its box meets fragment {i}'s");
                break 'check;
            }
        }
        let rkit = text(rec, "kit");
        for s in steps {
            if s.road == h.road && s.z >= hb[2] && s.z <= hb[5] && s.kit == rkit {
                continue;
            }
            let sw = eg_frag_swept(&step_value(s));
            let sb = [sw[0], sw[1] - EG_HANG_CM, sw[2], sw[3], sw[4], sw[5]];
            if !apart_or_joined(&hb, &sb) {
                why = format!("its box meets step {}'s swept box", s.i);
                break 'check;
            }
            if sb[0] < hb[3]
                && hb[0] < sb[3]
                && sb[2] < hb[5]
                && hb[2] < sb[5]
                && sb[1] - hb[4] < EG_VAULT_UNDER_CM
                && sb[4] > hb[4]
            {
                why = format!("its vault under step {}'s underside", s.i);
                break 'check;
            }
        }
        if text(rec, "class") == "chamber" {
            let floors: Vec<&Vec<[f64; 2]>> =
                p.fl.iter().filter_map(|g| if let Fl::P { poly, .. } = g { Some(poly) } else { None }).collect();
            let in_box = |x: f64, z: f64| x >= hb[0] && x <= hb[3] && z >= hb[2] && z <= hb[5];
            let on = |x: f64, z: f64| floors.iter().any(|g| eg_frag_in_poly(g, x, z));
            let mut places: Vec<(f64, f64)> = vec![];
            for (_, v) in &p.spots {
                for q in v {
                    let f = q.get("f").and_then(Value::as_f64);
                    if f == Some(h.f as f64) {
                        continue;
                    }
                    places.push((nan(&Value::Object(q.clone()), "x"), nan(&Value::Object(q.clone()), "z")));
                }
            }
            for q in &p.rifts {
                if !q.a {
                    places.push((q.x, q.z));
                }
            }
            if let Some(f) = &p.foe {
                places.push((f.x, f.z));
            }
            for (x, z) in places {
                if in_box(x, z) && !on(x, z) {
                    why = format!("its {kind}'s place at ({x}, {z}) stands on none of its fight floors");
                    break 'check;
                }
            }
        }
    }
    if why.is_empty() {
        return true;
    }
    if let Some(f) = &mut l.fit {
        f.why = why;
    }
    false
}

fn pt_disc(d: &Disc) -> Value {
    json!({ "x": m(d.x), "y": m(d.y), "z": m(d.z), "r": m(d.r), "role": d.role })
}

fn mm(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|x| json!(m(*x))).collect())
}

fn hero_said(q: &HeroAt) -> Value {
    let rec = &q.rec;
    let (x, y, z) = (q.x, q.y, q.z);
    let at = |p: &[f64; 2]| json!([m(x + p[0]), m(z + p[1])]);
    let so = |s: &Value| json!({ "x": m(x + nan(s, "x")), "y": m(y + nan(s, "y")), "z": m(z + nan(s, "z")), "w": m(nan(s, "w")), "h": m(nan(s, "h")) });
    let socks = rec.get("sockets").unwrap_or(&Value::Null);
    let mut o = json!({
        "id": rec.get("id").cloned().unwrap_or(Value::Null),
        "kit": rec.get("kit").cloned().unwrap_or(Value::Null),
        "cls": rec.get("class").cloned().unwrap_or(Value::Null),
        "f": q.f, "road": q.road, "x": m(x), "y": m(y), "z": m(z), "exit": q.exit,
        "box": mm(&eg_frag_box_at(rec, x, y, z)),
        "sockets": { "in": so(socks.get("in").unwrap_or(&Value::Null)), "out": list(socks, "out").iter().map(so).collect::<Vec<_>>() },
        "floors": list(rec, "floors").iter().map(|g| json!({
            "y": m(y + nan(g, "y")),
            "poly": poly_of(g.get("poly").unwrap_or(&Value::Null)).iter().map(at).collect::<Vec<_>>(),
            "fight": if dfo_items::js::truthy(g.get("fight")) { 1 } else { 0 },
        })).collect::<Vec<_>>(),
        "ramps": list(rec, "ramps").iter().map(|r| json!({
            "poly": list(r, "poly").iter().map(|p| { let v = nums(p); let g = |i: usize| v.get(i).copied().unwrap_or(f64::NAN); json!([m(x + g(0)), m(y + g(1)), m(z + g(2))]) }).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "open": list(rec, "open").iter().map(|e| { let v = e.as_array().map(Vec::as_slice).unwrap_or(&[]); json!([v.first().cloned().unwrap_or(Value::Null), v.get(1).cloned().unwrap_or(Value::Null)]) }).collect::<Vec<_>>(),
        "ceil": match rec.get("ceil") {
            Some(Value::Array(c)) => Value::Array(c.iter().map(|c| json!({ "y": m(y + nan(c, "y")), "poly": poly_of(c.get("poly").unwrap_or(&Value::Null)).iter().map(at).collect::<Vec<_>>() })).collect()),
            _ => Value::Null,
        },
        "graph": {
            "nodes": rec.get("graph").map(|g| list(g, "nodes")).unwrap_or(&[]).iter().map(|n| { let v = nums(n); let g = |i: usize| v.get(i).copied().unwrap_or(f64::NAN); json!([m(x + g(0)), m(y + g(1)), m(z + g(2)), m(g(3))]) }).collect::<Vec<_>>(),
            "edges": rec.get("graph").map(|g| list(g, "edges")).unwrap_or(&[]).iter().map(|e| { let v = e.as_array().map(Vec::as_slice).unwrap_or(&[]); json!([v.first().cloned().unwrap_or(Value::Null), v.get(1).cloned().unwrap_or(Value::Null)]) }).collect::<Vec<_>>(),
        },
    });
    if let Some(r) = rec.get("room").filter(|v| dfo_items::js::truthy(Some(v))) {
        o["room"] = r.clone();
    }
    o
}

fn say(l: &Lay, steps: &[Step], asc: Option<&Asc>, geo: i32) -> Value {
    let p = &l.p;
    let kind = l.kind;
    let l9 = l.l9;
    let lord = if kind == "court" { eg_boss_of(f64::from(l.seed), l.c as i64) } else { None };
    let mut fight = Value::Null;
    if !p.fl.is_empty() {
        let (mut x0, mut z0, mut x1, mut z1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        let mn = dfo_items::js::min;
        let mx = dfo_items::js::max;
        for f in &p.fl {
            match f {
                Fl::D { x, z, r, .. } => {
                    x0 = mn(x0, x - r);
                    x1 = mx(x1, x + r);
                    z0 = mn(z0, z - r);
                    z1 = mx(z1, z + r);
                }
                Fl::P { poly, .. } => {
                    for q in poly {
                        x0 = mn(x0, q[0]);
                        x1 = mx(x1, q[0]);
                        z0 = mn(z0, q[1]);
                        z1 = mx(z1, q[1]);
                    }
                }
                Fl::L { ax, az, bx, bz, hw, .. } => {
                    x0 = mn(mn(x0, ax - hw), bx - hw);
                    x1 = mx(mx(x1, ax + hw), bx + hw);
                    z0 = mn(mn(z0, *az), *bz);
                    z1 = mx(mx(z1, *az), *bz);
                }
            }
        }
        let cx = crate::shared::round((x0 + x1) / 2.0);
        let cz = crate::shared::round((z0 + z1) / 2.0);
        let fy = if l9 {
            match &p.fl[0] {
                Fl::D { y, .. } | Fl::L { y, .. } | Fl::P { y, .. } => *y,
            }
        } else {
            0.0
        };
        let r = ((law_isqrt((x1 - x0) * (x1 - x0) + (z1 - z0) * (z1 - z0)) + 1.0) / 2.0).ceil();
        fight = json!({ "x": m(cx), "y": m(fy), "z": m(cz), "r": m(r), "role": if kind == "rampart" { "walk" } else { "court" } });
    }
    let mut spots = Map::new();
    for (k, v) in &p.spots {
        let out: Vec<Value> = v
            .iter()
            .map(|q| {
                let mut o = q.clone();
                let g = |k: &str| q.get(k).and_then(Value::as_f64);
                o.insert("x".into(), json!(m(g("x").unwrap_or(f64::NAN))));
                o.insert("z".into(), json!(m(g("z").unwrap_or(f64::NAN))));
                if q.get("r").is_some_and(|v| !v.is_null()) {
                    o.insert("r".into(), json!(m(g("r").unwrap_or(f64::NAN))));
                }
                if let Some(pl) = q.get("plate").filter(|v| dfo_items::js::truthy(Some(v))) {
                    let a = nums(pl);
                    o.insert("plate".into(), json!([m(a[0]), m(a[1])]));
                }
                if q.get("bx").is_some_and(|v| !v.is_null()) {
                    o.insert("bx".into(), json!(m(g("bx").unwrap_or(f64::NAN))));
                    o.insert("bz".into(), json!(m(g("bz").unwrap_or(f64::NAN))));
                }
                if q.get("z1").is_some_and(|v| !v.is_null()) {
                    o.insert("z1".into(), json!(m(g("z1").unwrap_or(f64::NAN))));
                }
                Value::Object(o)
            })
            .collect();
        spots.insert(k.clone(), Value::Array(out));
    }
    let name = match lord.and_then(eg_lord) {
        Some(ld) if kind == "court" => json!(format!("{}, {}", ld.name, ld.epithet)),
        _ => eg_hall_name(l.variant.unwrap_or(kind)).map_or(Value::Null, Value::from),
    };
    let mut o = Map::new();
    let mut put = |k: &str, v: Value| {
        o.insert(k.to_string(), v);
    };
    put("v", json!(l.law));
    if l9 {
        put("law", json!(l.law));
    }
    put("seed", json!(l.seed));
    put("h", json!(l.h));
    put("c", json!(l.c));
    put("slot", json!(l.slot));
    put("kind", json!(kind));
    put("variant", l.variant.map_or(Value::Null, Value::from));
    put("twist", l.twist.map_or(Value::Null, Value::from));
    put("band", json!(l.bnd));
    put("geo", json!(geo));
    put("lord", lord.map_or(Value::Null, Value::from));
    put(
        "champ",
        if kind == "proving" || (kind == "deepway" && p.foe.is_some()) {
            json!(EG_CHAMPIONS[l.bnd].key)
        } else {
            Value::Null
        },
    );
    put("name", name);
    put("objective", eg_objective(l.variant.unwrap_or(kind)).map_or(Value::Null, Value::from));
    put("x0", json!((l.slot - 1.0) * EG_HALL_PITCH));
    let len = match asc {
        Some(a) if l9 => m(a.vols.iter().map(|q| q.b[5]).fold(f64::NEG_INFINITY, dfo_items::js::max)),
        _ => m(l.edge),
    };
    put("len", json!(len));
    put("arrive", p.arrive.as_ref().map_or(Value::Null, pt_disc));
    put("end", p.end.as_ref().map_or(Value::Null, pt_disc));
    put("discs", Value::Array(p.discs.iter().map(pt_disc).collect()));
    put(
        "bands",
        Value::Array(
            p.bands.iter().map(|b| json!({ "x": m(b.x), "y": m(b.y), "z0": m(b.z0), "z1": m(b.z1), "halfW": m(b.half_w), "role": b.role })).collect(),
        ),
    );
    put(
        "lanes",
        Value::Array(
            p.lanes
                .iter()
                .map(|q| json!({ "ax": m(q.ax), "az": m(q.az), "bx": m(q.bx), "bz": m(q.bz), "hw": m(q.hw), "role": q.role, "y": m(q.y) }))
                .collect(),
        ),
    );
    put(
        "steps",
        Value::Array(
            steps
                .iter()
                .map(|s| {
                    let mut v = json!({
                        "i": s.i, "kind": s.kind, "span": s.span, "x": m(s.x), "y": m(s.y), "z": m(s.z), "w": m(s.w), "d": m(s.d),
                        "amp": m(s.amp), "period": s.period / 1000.0, "phase": s.phase / 1000.0,
                        "beat": if s.kind == "moon" { m(s.beat) } else { s.beat / 1000.0 },
                        "gap": m(s.gap), "road": s.road, "kit": s.kit, "after": m(s.after),
                    });
                    if let Some(ya) = s.ya {
                        v["ya"] = json!(m(ya));
                    }
                    if let Some(hd) = s.hd.filter(|h| *h != 0.0 && !h.is_nan()) {
                        v["hd"] = json!(hd);
                    }
                    v
                })
                .collect(),
        ),
    );
    put(
        "islands",
        Value::Array(
            p.islands
                .iter()
                .map(|q| json!({ "x": m(q.x), "y": m(q.y), "z": m(q.z), "r": m(q.r), "road": q.road }))
                .collect(),
        ),
    );
    put(
        "caves",
        Value::Array(
            p.caves
                .iter()
                .map(|q| {
                    let mut v = json!({ "x": m(q.x), "y": m(q.y), "yB": m(q.y_b), "z0": m(q.z0), "z1": m(q.z1), "zA": m(q.z_a), "zB": m(q.z_b),
                        "halfW": m(q.half_w), "height": m(q.height), "kit": q.kit, "open": q.open, "road": q.road, "tube": q.tube });
                    if q.shaft {
                        v["shaft"] = json!(1);
                    }
                    v
                })
                .collect(),
        ),
    );
    put(
        "frags",
        Value::Array(
            p.frags
                .iter()
                .map(|q| {
                    let mut v = json!({ "kit": q.kit, "cls": q.cls, "name": q.name, "x": m(q.x), "y": m(q.y), "z0": m(q.z0), "z1": m(q.z1),
                        "play": q.play, "reverb": q.reverb, "road": q.road });
                    if let Some(h) = &q.hero {
                        v["hero"] = json!(h);
                    }
                    if let Some(r) = &q.room {
                        v["room"] = json!(r);
                    }
                    v
                })
                .collect(),
        ),
    );
    put(
        "hazards",
        Value::Array(
            p.hazards
                .iter()
                .map(|q| {
                    json!({ "kind": q.kind, "i": q.i, "x": m(q.x), "z": m(q.z), "y": m(q.y), "period": q.period / 1000.0, "phase": q.phase / 1000.0,
                        "w": m(q.w), "r": m(q.r), "ring": m(q.ring),
                        "sh": q.sh.as_ref().map_or(Value::Null, |v| mm(v)),
                        "spots": q.spots.as_ref().map_or(Value::Null, |v| Value::Array(v.iter().map(|p| mm(p)).collect())),
                        "lanes": q.lanes.as_ref().map_or(Value::Null, |v| Value::Array(v.iter().map(|p| mm(p)).collect())),
                        "path": q.path.as_ref().map_or(Value::Null, |v| mm(v)) })
                })
                .collect(),
        ),
    );
    put(
        "ramps",
        Value::Array(
            p.ramps
                .iter()
                .map(|q| json!({ "ax": m(q.ax), "az": m(q.az), "bx": m(q.bx), "bz": m(q.bz), "hw": m(q.hw), "y0": m(q.y0), "y1": m(q.y1) }))
                .collect(),
        ),
    );
    put(
        "engines",
        Value::Array(
            p.engines
                .iter()
                .map(|q| json!({ "i": q.i, "kind": q.kind, "x": m(q.x), "z": m(q.z), "y": m(q.y) }))
                .collect(),
        ),
    );
    put(
        "alcoves",
        Value::Array(
            p.alcoves
                .iter()
                .map(|q| json!({ "i": q.i, "x": m(q.x), "z": m(q.z), "y": m(q.y), "seal": q.seal, "side": q.side, "holds": q.holds }))
                .collect(),
        ),
    );
    put(
        "vignettes",
        Value::Array(
            p.vignettes
                .iter()
                .map(|q| json!({ "t": q.t, "x": m(q.x), "z": m(q.z), "y": m(q.y), "yaw": q.yaw }))
                .collect(),
        ),
    );
    put("lights", Value::Array(p.lights.iter().map(|q| json!([m(q.0), m(q.1), m(q.2), q.3])).collect()));
    put(
        "tube",
        p.tube.as_ref().map_or(Value::Null, |t| {
            json!({ "x": m(t.x), "y": m(t.y), "z0": m(t.z0), "z1": m(t.z1), "halfW": m(t.half_w), "start": t.start / 1000.0, "mps": t.mps })
        }),
    );
    put(
        "fork",
        p.fork.as_ref().map_or(Value::Null, |f| {
            json!({ "x": m(f.x), "z": m(f.z), "lowX": m(f.low_x), "y": m(f.y), "yLow": m(f.y_low), "plate": m(f.plate), "hi": 0, "lo": 0 })
        }),
    );
    put(
        "fl",
        Value::Array(
            p.fl.iter()
                .map(|f| match f {
                    Fl::D { x, z, r, y } => json!({ "t": "d", "x": m(*x), "z": m(*z), "r": m(*r), "y": m(*y) }),
                    Fl::P { poly, y } => json!({ "t": "p", "poly": poly.iter().map(|q| json!([m(q[0]), m(q[1])])).collect::<Vec<_>>(), "y": m(*y) }),
                    Fl::L { ax, az, bx, bz, hw, y } => {
                        json!({ "t": "l", "ax": m(*ax), "az": m(*az), "bx": m(*bx), "bz": m(*bz), "hw": m(*hw), "y": m(*y) })
                    }
                })
                .collect(),
        ),
    );
    put("fight", fight);
    put(
        "foe",
        p.foe.as_ref().map_or(Value::Null, |f| {
            let mut v = json!({ "x": m(f.x), "z": m(f.z) });
            if l9 {
                v["y"] = json!(m(f.y.unwrap_or(0.0)));
            }
            v
        }),
    );
    put(
        "ring",
        p.ring
            .as_ref()
            .map_or(Value::Null, |q| json!({ "x": m(q.x), "z": m(q.z), "r": m(q.r), "y": m(q.y.unwrap_or(0.0)) })),
    );
    put("spots", Value::Object(spots));
    put("chamber", json!(p.chamber));
    put(
        "deco",
        Value::Array(
            p.deco
                .iter()
                .map(|d| {
                    Value::Object(
                        d.iter()
                            .map(|(k, v)| (k.clone(), if let Some(x) = v.as_f64() { json!(m(x)) } else { v.clone() }))
                            .collect(),
                    )
                })
                .collect(),
        ),
    );
    put(
        "rifts",
        Value::Array(
            p.rifts
                .iter()
                .map(|q| {
                    let mut v = json!({ "x": m(q.x), "z": m(q.z) });
                    if l9 {
                        v["y"] = json!(m(q.y.unwrap_or(0.0)));
                    }
                    v
                })
                .collect(),
        ),
    );
    put(
        "vents",
        Value::Array(
            p.vents
                .iter()
                .map(|q| json!({ "x": m(q.x), "z": m(q.z), "d": m(q.d), "halfW": m(q.half_w), "cycle": q.cycle, "phase": q.phase }))
                .collect(),
        ),
    );
    put(
        "gate",
        p.gate.as_ref().map_or(Value::Null, |g| {
            json!({ "x": m(g.x), "z": m(g.z), "halfW": m(g.half_w), "bearers": g.bearers.iter().map(|b| json!({ "x": m(b[0]), "z": m(b[1]) })).collect::<Vec<_>>() })
        }),
    );
    put(
        "walk",
        p.walk
            .as_ref()
            .map_or(Value::Null, |w| json!({ "x": m(w.x), "z0": m(w.z0), "z1": m(w.z1), "halfW": m(w.half_w) })),
    );
    put("waystones", Value::Array(p.waystones.iter().map(|w| json!({ "x": m(w[0]), "z": m(w[1]) })).collect()));
    if !p.heroes.is_empty() {
        put("heroes", Value::Array(p.heroes.iter().map(hero_said).collect()));
    }
    if let (true, Some(a)) = (l9, asc) {
        put(
            "route",
            json!({
                "nodes": a.nodes.iter().map(|q| json!([m(q[0]), m(q[1]), m(q[2])])).collect::<Vec<_>>(),
                "links": a.links.iter().map(|k| {
                    let mut v = json!({ "a": k.a, "b": k.b, "kind": k.kind, "road": k.road, "len": m(k.len) });
                    if k.one != 0.0 { v["one"] = json!(1); }
                    if let Some(c) = k.climb { v["climb"] = json!(c); }
                    v
                }).collect::<Vec<_>>(),
                "main": a.main,
                "courses": a.segs.iter().map(|g| {
                    let mut v = json!({ "x0": m(g.x0), "x1": m(g.x1), "z0": m(g.z0), "z1": m(g.z1), "y0": m(g.y0), "y1": m(g.y1) });
                    if g.broken { v["b"] = json!(1); }
                    v
                }).collect::<Vec<_>>(),
            }),
        );
        put(
            "climbs",
            Value::Array(
                a.climbs
                    .iter()
                    .map(|q| {
                        json!({ "x0": m(q.x0), "z0": m(q.z0), "x1": m(q.x1), "z1": m(q.z1), "y0": m(q.y0), "y1": m(q.y1),
                            "ledges": mm(&q.ledges), "face": q.face, "d": m(q.d), "road": q.road })
                    })
                    .collect(),
            ),
        );
        put(
            "voids",
            Value::Array(
                a.voids
                    .iter()
                    .map(|q| json!({ "poly": q.poly.iter().map(|p| json!([m(p[0]), m(p[1])])).collect::<Vec<_>>(), "y0": m(q.y0), "y1": m(q.y1) }))
                    .collect(),
            ),
        );
        put("rooms", Value::Array(a.rooms.iter().map(|q| json!({ "k": q.k, "h": q.hero })).collect()));
    }
    Value::Object(o)
}

/// `JSON.stringify(v).length` (ASCII text; numbers as JS writes them).
pub fn json_len(v: &Value) -> usize {
    match v {
        Value::Null => 4,
        Value::Bool(b) => {
            if *b {
                4
            } else {
                5
            }
        }
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(f64::NAN);
            if x.is_finite() {
                dfo_items::js::number_to_string(x).len()
            } else {
                4
            }
        }
        Value::String(s) => serde_json::to_string(s).map_or(2, |q| q.encode_utf16().count()),
        Value::Array(a) => 2 + a.iter().map(json_len).sum::<usize>() + a.len().saturating_sub(1),
        Value::Object(o) => {
            2 + o
                .iter()
                .map(|(k, v)| serde_json::to_string(k).map_or(2, |q| q.encode_utf16().count()) + 1 + json_len(v))
                .sum::<usize>()
                + o.len().saturating_sub(1)
        }
    }
}

//! The Warden's fight as every screen reads it: the courts and walkways, the night's floor plan, the attacks and the
//! profile his marks make of them, his host's kinds and blows, the Vanguard's stages and the small pure laws the court
//! draws by. Ports the constants and pure helpers of `src/net/gate/gateBrain.js` the client imports; the relay's beat
//! (`stepBrain`, `newFight`, `joinFight`, `applyHit` and the rest of the run) stays the relay's.

use std::sync::OnceLock;

use dfo_motor::jsmath;

use super::mods::{
    read_gate_mods, trials_in_order, valid_gate_mods, valid_gate_portents, GateAspect, GateTrial, Valid, Word,
};
use crate::js::{to_int32, JsMath};

/// Where the court's centre stands in the arena's own dungeon frame, metres.
pub const COURT_CENTRE: [f64; 3] = [25.6, 0.0, 25.6];
/// The court's floor radius, metres.
pub const COURT_R: f64 = 24.0;
/// The boss's body: radius and height, metres.
pub const BOSS_R: f64 = 1.8;
pub const BOSS_H: f64 = 5.6;
/// The disc his centre keeps to.
pub const BOSS_REACH_R: f64 = 16.0;
/// How fast he walks, metres a second.
pub const BOSS_SPEED: f64 = 3.2;

/// The courts' centres: his three, then the Muster, the Bridgehead and the Pen.
pub const COURTS: [[f64; 2]; 6] =
    [[0.0, 0.0], [-68.0, -22.0], [-74.0, -94.0], [-40.0, 60.0], [-20.0, 128.0], [70.0, -10.0]];
/// The floors by name (their index in COURTS).
pub mod floor {
    pub const FIRST: usize = 0;
    pub const SECOND: usize = 1;
    pub const THIRD: usize = 2;
    pub const MUSTER: usize = 3;
    pub const BRIDGEHEAD: usize = 4;
    pub const PEN: usize = 5;
}
/// How many of COURTS are his courts.
pub const COURTS_HIS: usize = 3;
/// `finalCourt`: the court his last phase is fought in - the first on a Sundering night.
pub fn final_court(pt: Option<&[&str]>) -> usize {
    if pt.is_some_and(|p| p.contains(&"sunder")) {
        floor::FIRST
    } else {
        floor::THIRD
    }
}
/// `courtOfPhase`.
pub fn court_of_phase(phase: f64) -> usize {
    (to_int32(phase) - 1).clamp(0, COURTS_HIS as i32 - 1) as usize
}
/// `nearestCourt`.
pub fn nearest_court(x: f64, z: f64) -> usize {
    let mut best = 0;
    let mut bd = f64::INFINITY;
    for (k, c) in COURTS.iter().enumerate() {
        let d = jsmath::hypot2(x - c[0], z - c[1]);
        if d < bd {
            bd = d;
            best = k;
        }
    }
    best
}
/// `inCourt`: is (x, z) within `pad` of court `k`'s floor?
pub fn in_court(x: f64, z: f64, k: usize, pad: f64) -> bool {
    COURTS.get(k).is_some_and(|c| jsmath::hypot2(x - c[0], z - c[1]) <= COURT_R + pad)
}

/// The walkways' half width, lead, forming time and sink into each floor.
pub const WALK_HALF_W: f64 = 3.2;
pub const WALK_LEAD_MS: f64 = 1000.0;
pub const WALK_FORM_MS: f64 = 4000.0;
pub const WALK_SINK_M: f64 = 2.0;
/// Each walkway's floors, [from, to].
pub const WALK_ENDS: [[usize; 2]; 6] = [[0, 1], [1, 2], [0, 2], [4, 3], [3, 0], [0, 5]];
/// The walkways by name (their index in WALKS).
pub mod walkway {
    pub const SECOND: usize = 0;
    pub const THIRD: usize = 1;
    pub const RIFT: usize = 2;
    pub const MUSTER: usize = 3;
    pub const WARDEN: usize = 4;
    pub const PEN: usize = 5;
}
/// One walkway's line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walk {
    pub k: usize,
    pub a: usize,
    pub b: usize,
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub ux: f64,
    pub uz: f64,
    pub len: f64,
}
/// `walkwayOf`.
pub fn walkway_of(k: usize) -> Option<Walk> {
    let e = WALK_ENDS.get(k)?;
    let (a, b) = (COURTS[e[0]], COURTS[e[1]]);
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let d = jsmath::hypot2(dx, dz);
    let (ux, uz) = (dx / d, dz / d);
    let r = COURT_R - WALK_SINK_M;
    let (ax, az, bx, bz) = (a[0] + ux * r, a[1] + uz * r, b[0] - ux * r, b[1] - uz * r);
    Some(Walk { k, a: e[0], b: e[1], ax, az, bx, bz, ux, uz, len: jsmath::hypot2(bx - ax, bz - az) })
}
/// `WALKS`.
pub fn walks() -> &'static [Walk; 6] {
    static W: OnceLock<[Walk; 6]> = OnceLock::new();
    W.get_or_init(|| {
        std::array::from_fn(|k| {
            walkway_of(k).unwrap_or(Walk {
                k,
                a: 0,
                b: 0,
                ax: 0.0,
                az: 0.0,
                bx: 0.0,
                bz: 0.0,
                ux: 0.0,
                uz: 0.0,
                len: 0.0,
            })
        })
    })
}
/// `walkFormed`: how much of walkway k is laid at `now` (0..1). `xa` the crossings' words, NaN for a hole.
pub fn walk_formed(xa: &[f64], k: usize, now: f64) -> f64 {
    match xa.get(k) {
        Some(&at) if at.is_finite() => 0f64.js_max(1f64.js_min((now - at - WALK_LEAD_MS) / WALK_FORM_MS)),
        _ => 0.0,
    }
}

/// A night's plan: the floors and walkways its portents stand, and where its fighters arrive.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorPlan {
    pub key: String,
    pub pt: Option<Vec<&'static str>>,
    pub root: usize,
    pub floors: Vec<usize>,
    pub walks: Vec<usize>,
}
/// `nightPlan`: anything but valid portents is a plain night.
pub fn night_plan(pt: Option<Option<&[Word]>>) -> FloorPlan {
    let ok = match valid_gate_portents(pt) {
        Valid::Ok(v) => Some(v),
        _ => None,
    };
    let has = |id: &str| ok.as_ref().is_some_and(|v| v.contains(&id));
    let mut floors = vec![floor::FIRST, floor::SECOND, floor::THIRD];
    let mut ws = vec![walkway::SECOND];
    ws.push(if has("sunder") { walkway::RIFT } else { walkway::THIRD });
    if has("vanguard") {
        floors.extend([floor::MUSTER, floor::BRIDGEHEAD]);
        ws.extend([walkway::MUSTER, walkway::WARDEN]);
    }
    if has("captive") {
        floors.push(floor::PEN);
        ws.push(walkway::PEN);
    }
    floors.sort_unstable();
    ws.sort_unstable();
    FloorPlan {
        key: ok.as_ref().map_or(String::new(), |v| v.join(",")),
        root: if has("vanguard") { floor::BRIDGEHEAD } else { floor::FIRST },
        pt: ok,
        floors,
        walks: ws,
    }
}
/// `PLAN_PLAIN`: a plain night's plan.
pub fn plan_plain() -> &'static FloorPlan {
    static P: OnceLock<FloorPlan> = OnceLock::new();
    P.get_or_init(|| night_plan(None))
}
/// `liveFloors`: the floors that are floor at `now`.
pub fn live_floors(plan: &FloorPlan, xa: &[f64], now: f64) -> Vec<usize> {
    let mut live = vec![plan.root];
    let w = walks();
    let mut grew = true;
    while grew {
        grew = false;
        for &k in &plan.walks {
            let wk = &w[k];
            if live.contains(&wk.b)
                || !live.contains(&wk.a)
                || !plan.floors.contains(&wk.b)
                || walk_formed(xa, k, now) < 1.0
            {
                continue;
            }
            live.push(wk.b);
            grew = true;
        }
    }
    live
}
/// `onFloor`: may a body stand at (x, z) at `now`?
pub fn on_floor(x: f64, z: f64, xa: &[f64], now: f64, pad: f64, plan: &FloorPlan) -> bool {
    if !x.is_finite() || !z.is_finite() {
        return false;
    }
    let live = live_floors(plan, xa, now);
    if live.iter().any(|&k| in_court(x, z, k, pad)) {
        return true;
    }
    let w = walks();
    for &k in &plan.walks {
        let wk = &w[k];
        let f = walk_formed(xa, k, now);
        if !(f > 0.0) || !live.contains(&wk.a) {
            continue;
        }
        let t = (x - wk.ax) * wk.ux + (z - wk.az) * wk.uz;
        let side = ((x - wk.ax) * wk.uz - (z - wk.az) * wk.ux).abs();
        if t >= -pad && t <= wk.len * f + pad && side <= WALK_HALF_W + pad {
            return true;
        }
    }
    false
}
/// `clampToFloor`: the nearest point of the floor (drawn in by `inset`), or `None` when (x, z) stands on it.
pub fn clamp_to_floor(x: f64, z: f64, xa: &[f64], now: f64, inset: f64, plan: &FloorPlan) -> Option<[f64; 2]> {
    let mut best: Option<[f64; 2]> = None;
    let mut bd = f64::INFINITY;
    let mut consider = |px: f64, pz: f64| {
        let d = jsmath::hypot2(px - x, pz - z);
        if d < bd {
            bd = d;
            best = Some([px, pz]);
        }
    };
    let live = live_floors(plan, xa, now);
    for &k in &live {
        let [cx, cz] = COURTS[k];
        let r = 0f64.js_max(COURT_R - inset);
        let d = jsmath::hypot2(x - cx, z - cz);
        if d <= r {
            return None;
        }
        consider(cx + ((x - cx) / d) * r, cz + ((z - cz) / d) * r);
    }
    let w = walks();
    for &k in &plan.walks {
        let wk = &w[k];
        let f = walk_formed(xa, k, now);
        if !(f > 0.0) || !live.contains(&wk.a) {
            continue;
        }
        let hw = 0f64.js_max(WALK_HALF_W - inset);
        let l = wk.len * f;
        let t = (x - wk.ax) * wk.ux + (z - wk.az) * wk.uz;
        let s2 = (x - wk.ax) * wk.uz - (z - wk.az) * wk.ux;
        if t >= 0.0 && t <= l && s2.abs() <= hw {
            return None;
        }
        let tc = 0f64.js_max(l.js_min(t));
        let sc = (-hw).js_max(hw.js_min(s2));
        consider(wk.ax + wk.ux * tc + wk.uz * sc, wk.az + wk.uz * tc - wk.ux * sc);
    }
    best
}

/// The brain's beat and the state's cadence, ms.
pub const BRAIN_TICK_MS: f64 = 250.0;
pub const HP_SEND_MS: f64 = 250.0;
pub const STATE_SEND_MS: f64 = 5000.0;
pub const CHECKPOINT_MS: f64 = 2000.0;
pub const STEP_MAX_MS: f64 = 1000.0;
/// He stands this long after the first fighter enters before he moves.
pub const OPENING_MS: f64 = 8000.0;
pub const MOVE_RESAY_M: f64 = 1.5;
pub const MOVE_RESAY_MS: f64 = 1000.0;
pub const TARGET_HOLD_MS: f64 = 6000.0;
pub const BREATH_MS: f64 = 300.0;
pub const GATE_FIGHTERS_MAX: f64 = 256.0;
pub const LV_MIN: f64 = 1.0;
pub const LV_MAX: f64 = 60.0;
/// `clampLv`: a level claim as the fight reads it.
pub fn clamp_lv(lv: f64) -> f64 {
    LV_MIN.js_max(LV_MAX.js_min(if lv.is_finite() { lv.floor() } else { LV_MIN }))
}
/// `dpsRef`: the reference damage a second at a level.
pub fn dps_ref(lv: f64) -> f64 {
    5.0 + clamp_lv(lv)
}
pub const BOSS_TTK_S: f64 = 240.0;
pub const BUCKET_RATE_X: f64 = 3.0;
pub const BUCKET_DEPTH_X: f64 = 15.0;
pub const HIT_CAP_X: f64 = 12.0;
pub const GATE_HIT_HZ_MAX: f64 = 4.0;
pub const BLOW_GROUP_MS: f64 = 250.0;
pub const BLOW_BODIES_MAX: f64 = 8.0;
pub const MELEE_REACH: f64 = 2.5;
pub const POSE_SLACK: f64 = 3.0;
/// The blow kinds on the wire: a swing, a shaft, a spell.
pub mod hit_kinds {
    pub const MELEE: u8 = 0;
    pub const SHAFT: u8 = 1;
    pub const SPELL: u8 = 2;
}
/// The health fractions he changes phase at, and how long he stands shielded.
pub const PHASE_AT: [f64; 2] = [0.66, 0.33];
pub const SHIELD_MS: f64 = 3000.0;
pub const PHASE3_WINDUP: f64 = 0.8;
/// `PHASE_NAMES`.
pub const PHASE_NAMES: [&str; 3] = ["The Warden", "The Burning Court", "Dagon's Champion"];
pub const POOL_TICK_MS: f64 = 1000.0;

/// Burning ground: radius, span, and each tick's share and base.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pool {
    pub r: f64,
    pub ms: f64,
    pub pct: f64,
    pub base: f64,
}
/// `POOLS`.
pub const POOL_HELLFIRE: Pool = Pool { r: 3.0, ms: 6000.0, pct: 0.08, base: 3.0 };
pub const POOL_METEOR: Pool = Pool { r: 5.0, ms: 9000.0, pct: 0.1, base: 4.0 };
pub const CHAIN_HOLD_M: f64 = 16.0;
pub const CHAIN_PULL_TO_M: f64 = 4.0;
pub const CHAIN_PULL_MAX_M: f64 = 12.0;
pub const GAZE_HALF_DEG: f64 = 50.0;
pub const GAZE_RANGE_M: f64 = 60.0;
pub const GAZE_BLIND_MS: f64 = 2000.0;

/// One attack of his arsenal. `None` where the JS row has no such field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attack {
    pub id: u8,
    pub key: &'static str,
    pub name: &'static str,
    pub windup: f64,
    pub active: f64,
    pub recover: f64,
    pub shape: &'static str,
    pub r: Option<f64>,
    pub arc: Option<f64>,
    pub width: Option<f64>,
    pub len: Option<f64>,
    pub n: Option<f64>,
    pub r0: Option<f64>,
    pub r1: Option<f64>,
    pub max: Option<f64>,
    pub pool: Option<Pool>,
    pub pct: f64,
    pub base: f64,
    pub el: Option<&'static str>,
    pub aim: &'static str,
    pub phase: f64,
    pub range: f64,
    pub w: f64,
    pub min_gap: f64,
    pub cd: Option<f64>,
    pub n_min: Option<f64>,
    pub relay: Option<bool>,
    pub self_pct: Option<f64>,
    pub self_base: Option<f64>,
    pub spin: Option<f64>,
}
const A0: Attack = Attack {
    id: 0,
    key: "",
    name: "",
    windup: 0.0,
    active: 0.0,
    recover: 0.0,
    shape: "",
    r: None,
    arc: None,
    width: None,
    len: None,
    n: None,
    r0: None,
    r1: None,
    max: None,
    pool: None,
    pct: 0.0,
    base: 0.0,
    el: None,
    aim: "",
    phase: 0.0,
    range: 0.0,
    w: 0.0,
    min_gap: 0.0,
    cd: None,
    n_min: None,
    relay: None,
    self_pct: None,
    self_base: None,
    spin: None,
};

/// `ATTACK_BY_ID`: the attacks by their wire id (the index).
pub const ATTACKS: [Attack; 19] = [
    Attack {
        id: 0,
        key: "cleave",
        name: "Cleave",
        windup: 1400.0,
        active: 200.0,
        recover: 900.0,
        shape: "cone",
        r: Some(9.0),
        arc: Some(110.0),
        pct: 0.45,
        base: 12.0,
        aim: "target",
        phase: 1.0,
        range: 7.0,
        w: 3.0,
        ..A0
    },
    Attack {
        id: 1,
        key: "slam",
        name: "Ground Slam",
        windup: 1600.0,
        active: 200.0,
        recover: 1700.0,
        shape: "disc",
        r: Some(7.0),
        pct: 0.52,
        base: 14.0,
        aim: "self",
        phase: 1.0,
        range: 4.0,
        w: 2.0,
        ..A0
    },
    Attack {
        id: 2,
        key: "charge",
        name: "Charge",
        windup: 1200.0,
        active: 900.0,
        recover: 1200.0,
        shape: "lane",
        w: 2.0,
        width: Some(3.5),
        len: Some(22.0),
        pct: 0.4,
        base: 12.0,
        aim: "target",
        phase: 1.0,
        range: 40.0,
        min_gap: 8.0,
        ..A0
    },
    Attack {
        id: 3,
        key: "hellfire",
        name: "Hellfire",
        windup: 2000.0,
        active: 300.0,
        recover: 900.0,
        shape: "disc",
        r: Some(3.5),
        max: Some(5.0),
        pct: 0.4,
        base: 9.0,
        el: Some("fire"),
        aim: "players",
        phase: 2.0,
        range: 40.0,
        w: 2.0,
        pool: Some(POOL_HELLFIRE),
        ..A0
    },
    Attack {
        id: 4,
        key: "nova",
        name: "Flame Nova",
        windup: 2200.0,
        active: 300.0,
        recover: 1900.0,
        shape: "ring",
        r0: Some(4.0),
        r1: Some(16.0),
        pct: 0.58,
        base: 14.0,
        el: Some("fire"),
        aim: "self",
        phase: 2.0,
        range: 40.0,
        w: 1.0,
        ..A0
    },
    Attack {
        id: 5,
        key: "wrath",
        name: "Dagon's Wrath",
        windup: 6000.0,
        active: 500.0,
        recover: 0.0,
        shape: "all",
        pct: 9.99,
        base: 0.0,
        el: Some("fire"),
        aim: "self",
        phase: 99.0,
        range: 999.0,
        w: 0.0,
        ..A0
    },
    Attack {
        id: 6,
        key: "leap",
        name: "Crushing Leap",
        windup: 1500.0,
        active: 300.0,
        recover: 1500.0,
        shape: "disc",
        r: Some(6.0),
        pct: 0.45,
        base: 12.0,
        aim: "point",
        phase: 2.0,
        range: 40.0,
        w: 2.0,
        min_gap: 10.0,
        ..A0
    },
    Attack {
        id: 7,
        key: "meteor",
        name: "Meteor of Oblivion",
        windup: 2800.0,
        active: 300.0,
        recover: 700.0,
        shape: "disc",
        r: Some(6.5),
        pct: 0.64,
        base: 16.0,
        el: Some("fire"),
        aim: "point",
        phase: 2.0,
        range: 40.0,
        w: 1.0,
        pool: Some(POOL_METEOR),
        ..A0
    },
    Attack {
        id: 8,
        key: "spokes",
        name: "Spokes of Dagon",
        windup: 1800.0,
        active: 200.0,
        recover: 500.0,
        shape: "spokes",
        n: Some(4.0),
        width: Some(3.5),
        len: Some(30.0),
        pct: 0.52,
        base: 14.0,
        el: Some("fire"),
        aim: "self",
        phase: 3.0,
        range: 40.0,
        w: 2.0,
        ..A0
    },
    Attack {
        id: 9,
        key: "cross",
        name: "Bound Across the Fire",
        windup: 2400.0,
        active: 300.0,
        recover: 600.0,
        shape: "disc",
        r: Some(7.0),
        pct: 0.45,
        base: 12.0,
        aim: "point",
        phase: 99.0,
        range: 999.0,
        w: 0.0,
        ..A0
    },
    Attack {
        id: 10,
        key: "reckon",
        name: "Dagon's Reckoning",
        windup: 22000.0,
        active: 600.0,
        recover: 1800.0,
        shape: "all",
        pct: 9.99,
        base: 0.0,
        el: Some("fire"),
        aim: "self",
        phase: 99.0,
        range: 999.0,
        w: 0.0,
        ..A0
    },
    Attack {
        id: 11,
        key: "chains",
        name: "Chains of the Warden",
        windup: 3000.0,
        active: 150.0,
        recover: 1000.0,
        shape: "tether",
        r: Some(CHAIN_HOLD_M),
        pct: 0.15,
        base: 4.0,
        aim: "target",
        phase: 1.0,
        range: 14.0,
        w: 1.0,
        cd: Some(22_000.0),
        relay: Some(false),
        ..A0
    },
    Attack {
        id: 12,
        key: "brand",
        name: "Dagon's Brand",
        windup: 5000.0,
        active: 200.0,
        recover: 900.0,
        shape: "brand",
        r: Some(5.0),
        max: Some(3.0),
        pct: 0.4,
        base: 10.0,
        self_pct: Some(0.15),
        self_base: Some(4.0),
        el: Some("fire"),
        aim: "players",
        phase: 2.0,
        range: 40.0,
        w: 1.0,
        cd: Some(28_000.0),
        n_min: Some(2.0),
        ..A0
    },
    Attack {
        id: 13,
        key: "torment",
        name: "Shared Torment",
        windup: 5000.0,
        active: 200.0,
        recover: 900.0,
        shape: "torment",
        r: Some(4.0),
        pct: 0.8,
        base: 20.0,
        el: Some("fire"),
        aim: "players",
        phase: 2.0,
        range: 40.0,
        w: 1.0,
        cd: Some(28_000.0),
        n_min: Some(3.0),
        ..A0
    },
    Attack {
        id: 14,
        key: "wheel",
        name: "Scything Wheel",
        windup: 2200.0,
        active: 6000.0,
        recover: 900.0,
        shape: "wheel",
        n: Some(2.0),
        width: Some(3.5),
        len: Some(16.0),
        spin: Some(0.36),
        pct: 0.4,
        base: 12.0,
        aim: "self",
        phase: 3.0,
        range: 40.0,
        w: 1.0,
        cd: Some(30_000.0),
        ..A0
    },
    Attack {
        id: 15,
        key: "gaze",
        name: "The Burning Gaze",
        windup: 3000.0,
        active: 200.0,
        recover: 900.0,
        shape: "gaze",
        r: Some(GAZE_RANGE_M),
        arc: Some(2.0 * GAZE_HALF_DEG),
        pct: 0.35,
        base: 10.0,
        aim: "self",
        phase: 3.0,
        range: 40.0,
        w: 1.0,
        cd: Some(35_000.0),
        relay: Some(false),
        ..A0
    },
    Attack {
        id: 16,
        key: "unmake",
        name: "The Unmaking",
        windup: 3000.0,
        active: 300.0,
        recover: 1000.0,
        shape: "wedges",
        n: Some(8.0),
        r: Some(COURT_R + 1.0),
        pct: 0.45,
        base: 12.0,
        aim: "point",
        phase: 3.0,
        range: 40.0,
        w: 1.0,
        cd: Some(45_000.0),
        ..A0
    },
    Attack {
        id: 17,
        key: "sunder",
        name: "The Sundering",
        windup: 2600.0,
        active: 300.0,
        recover: 600.0,
        shape: "disc",
        r: Some(8.0),
        pct: 0.45,
        base: 12.0,
        aim: "self",
        phase: 99.0,
        range: 999.0,
        w: 0.0,
        ..A0
    },
    Attack {
        id: 18,
        key: "rejoin",
        name: "The Rejoining",
        windup: 3200.0,
        active: 300.0,
        recover: 800.0,
        shape: "disc",
        r: Some(9.0),
        pct: 0.5,
        base: 14.0,
        aim: "self",
        phase: 99.0,
        range: 999.0,
        w: 0.0,
        ..A0
    },
];
/// The attack named `key` (`ATTACKS[key]`).
pub fn attack(key: &str) -> &'static Attack {
    ATTACKS.iter().find(|a| a.key == key).unwrap_or(&ATTACKS[0])
}
/// `ATTACK_BY_ID[id]`: the attack a wire id names, if any.
pub fn attack_by_id(id: f64) -> Option<&'static Attack> {
    if id.fract() != 0.0 || id < 0.0 {
        return None;
    }
    ATTACKS.get(id as usize)
}
/// `screenJudged`: an attack only a fighter's own screen can judge.
pub fn screen_judged(a: Option<&Attack>) -> bool {
    a.is_some_and(|a| a.relay == Some(false))
}
/// `isDagons`: the Wrath and the Reckoning.
pub fn is_dagons(a: &Attack) -> bool {
    a.key == "wrath" || a.key == "reckon"
}

/// One entry of a phase's turn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurnEntry {
    pub a: Option<&'static str>,
    pub court: Option<usize>,
    pub wait: Option<&'static str>,
    pub turn: Option<f64>,
    pub centre: bool,
}
const E0: TurnEntry = TurnEntry { a: None, court: None, wait: None, turn: None, centre: false };
/// `PHASE_TURN[2]` and `PHASE_TURN[3]`.
pub const PHASE_TURN_2: [TurnEntry; 3] = [
    TurnEntry { a: Some("cross"), court: Some(1), ..E0 },
    TurnEntry { wait: Some("arrive"), ..E0 },
    TurnEntry { a: Some("nova"), ..E0 },
];
pub const PHASE_TURN_3: [TurnEntry; 4] = [
    TurnEntry { a: Some("cross"), court: Some(2), ..E0 },
    TurnEntry { wait: Some("arrive"), ..E0 },
    TurnEntry { a: Some("spokes"), ..E0 },
    TurnEntry { a: Some("spokes"), turn: Some(std::f64::consts::PI / 4.0), ..E0 },
];
pub const CROSS_AIR_MS: f64 = 2000.0;
pub const CROSS_WAIT_MAX_MS: f64 = 30_000.0;
pub const CROSS_WARD_MAX_MS: f64 = 45_000.0;
pub const SUNDER_SPLIT_MIN: f64 = 4.0;
pub const SUNDER_LAST: f64 = 0.26;
pub const SUNDER_PAIR_MS: f64 = 20_000.0;
pub const SUNDER_RISE: f64 = 0.3;
pub const SUNDER_RISE_MIN: f64 = 0.05;
pub const SUNDER_LONE_MS: f64 = 10_000.0;
pub const SUNDER_MEND: f64 = 0.01;
/// The halves by number: the Blade, the Flame.
pub mod half {
    pub const BLADE: usize = 0;
    pub const FLAME: usize = 1;
}
pub const SUNDER_SIZE: [f64; 2] = [0.85, 0.75];
pub const SUNDER_KITS: [&[&str]; 2] =
    [&["cleave", "slam", "charge", "leap", "chains"], &["hellfire", "meteor", "nova", "brand"]];
pub const SUNDER_SIDE_M: f64 = 5.0;
pub const SUNDER_TURN: [TurnEntry; 2] =
    [TurnEntry { a: Some("leap"), centre: true, ..E0 }, TurnEntry { a: Some("sunder"), ..E0 }];
/// `sunders`: is this fight's second phase a Sundering's?
pub fn sunders(pt: Option<&[&str]>) -> bool {
    pt.is_some_and(|p| p.contains(&"sunder"))
}
pub const RECKON_FIRST_MS: f64 = 18_000.0;
pub const RECKON_EVERY_MS: f64 = 60_000.0;
pub const RECKON_CRYSTALS: [f64; 2] = [3.0, 8.0];
pub const CRYSTAL_R: f64 = 1.3;
pub const CRYSTAL_H: f64 = 4.4;
pub const RECKON_RING: [f64; 2] = [6.0, COURT_R - 3.0];
pub const CRYSTAL_GAP_M: f64 = 7.0;
/// `crystalCountFor`.
pub fn crystal_count_for(n: f64) -> f64 {
    RECKON_CRYSTALS[0].js_max(RECKON_CRYSTALS[1].js_min(2.0 + (0f64.js_max(n) / 2.0).ceil()))
}
pub const RECKON_TEAM_S: f64 = 8.0;
pub const RECKON_CRYSTAL_MIN: f64 = 20.0;
/// `crystalHpFor`.
pub fn crystal_hp_for(lvs: &[f64], n: f64) -> f64 {
    let sum = lvs.iter().fold(0.0, |s, &lv| s + dps_ref(lv));
    RECKON_CRYSTAL_MIN.js_max(crate::js::round((RECKON_TEAM_S * sum) / 1f64.js_max(n)))
}
pub const STUN_MS: f64 = 8000.0;
pub const STUN_HIT_X: f64 = 1.5;
pub const TURN_BREATH_MS: f64 = 150.0;
pub const THREAT_PICK: f64 = 0.6;
pub const THREAT_DECAY: f64 = 0.1;
pub const RECEIPT_SHARE: f64 = 0.02;
pub const STOOD_SHARE: f64 = 0.5;
pub const ABSENT_RETIRE_MS: f64 = 30_000.0;
pub const SEAT_KEEP_MS: f64 = 30_000.0;
/// `hasPart`: a blow worth RECEIPT_SHARE of the share, or SEAT_KEEP_MS stood.
pub fn has_part(dealt: f64, share: f64, stood_ms: f64) -> bool {
    dealt >= RECEIPT_SHARE * share || stood_ms >= SEAT_KEEP_MS
}
pub const COURT_WATCH_ASK_MS: f64 = 15_000.0;
/// `SCAR_POOLS`: the Scarring trial's ground under his slam and his leap.
pub fn scar_pool(key: &str) -> Option<Pool> {
    match key {
        "slam" => Some(Pool { r: 3.0, ms: 6000.0, pct: 0.08, base: 3.0 }),
        "leap" => Some(Pool { r: 3.5, ms: 6000.0, pct: 0.08, base: 3.0 }),
        _ => None,
    }
}
/// `FAVOURED_PHASE`: the phases Dagon's Favoured brings these in.
pub fn favoured_phase(key: &str) -> Option<f64> {
    match key {
        "hellfire" | "meteor" | "brand" | "torment" => Some(1.0),
        "spokes" => Some(2.0),
        _ => None,
    }
}

/// One attack's line under a profile.
#[derive(Debug, Clone, PartialEq)]
pub struct AtkLine {
    pub r: Option<f64>,
    pub phase: f64,
    pub el: Option<&'static str>,
    pub name: &'static str,
    pub pool: Option<Pool>,
    pub pct: f64,
    pub base: f64,
}

/// A fight's profile: the numbers his marks move.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub md: Option<Vec<&'static str>>,
    pub aspect: &'static GateAspect,
    pub trials: Vec<&'static GateTrial>,
    pub el: &'static str,
    pub size: f64,
    pub boss_r: f64,
    pub boss_h: f64,
    pub hp_x: f64,
    pub shield_ms: f64,
    pub hit_x: f64,
    pub dmg_x: f64,
    pub threat_pick: f64,
    pub threat_decay: f64,
    pub feed: f64,
    pub feeds_max: f64,
    pub echo: bool,
    pub legion: bool,
    /// By attack id.
    pub atk: Vec<AtkLine>,
    pub trials_line: String,
    /// The half this profile is (`halfProfile`), none for his whole body.
    pub half: Option<usize>,
}
impl Profile {
    /// `P.atk[A.key]`.
    pub fn line(&self, a: &Attack) -> &AtkLine {
        &self.atk[a.id as usize]
    }
}

/// `fightProfile`: anything but valid marks is the Warden unmarked. `md` `None` for anything but an array of strings.
pub fn fight_profile(md: Option<&[&str]>) -> Profile {
    let words: Option<Vec<Word>> = md.map(|m| m.iter().map(|s| Word::Str(s)).collect());
    let ok = match valid_gate_mods(words.as_deref().map(Some)) {
        Valid::Ok(v) => Some(v),
        _ => None,
    };
    let ok_ref: Option<Vec<&str>> = ok.as_ref().map(|v| v.iter().map(String::as_str).collect());
    let read = ok_ref.as_deref().map(|v| read_gate_mods(Some(v)));
    let aspect = read.as_ref().map_or_else(|| read_gate_mods(None).aspect, |r| r.aspect);
    let trials = read.as_ref().map_or_else(Vec::new, |r| trials_in_order(&r.trials));
    let key: Option<Vec<&'static str>> =
        read.as_ref().map(|_| std::iter::once(aspect.id).chain(trials.iter().map(|t| t.id)).collect());
    let tr = |id: &str| trials.iter().find(|t| t.id == id).copied();
    let colossal = tr("colossal");
    let unyielding = tr("unyielding");
    let vengeful = tr("vengeful");
    let scarring = tr("scarring");
    let grudge = tr("grudge");
    let hungry = tr("soulhungry");
    let size = colossal.and_then(|t| t.size).unwrap_or(1.0);
    let dmg_x = vengeful.and_then(|t| t.dmg).unwrap_or(1.0);
    let ground_ms_x = scarring.and_then(|t| t.ground_ms).unwrap_or(1.0);
    let ground = |g: Option<Pool>| {
        g.map(|g| Pool { r: g.r, ms: crate::js::round(g.ms * ground_ms_x), pct: g.pct * dmg_x, base: g.base * dmg_x })
    };
    let favoured = tr("favoured").is_some();
    let atk = ATTACKS
        .iter()
        .map(|a| {
            let el = if a.el == Some("fire") && !is_dagons(a) { Some(aspect.el) } else { a.el };
            AtkLine {
                r: if a.key == "slam" && colossal.is_some() {
                    colossal.and_then(|t| t.slam_r)
                } else if a.shape == "cone" {
                    a.r.map(|r| r + BOSS_R * (size - 1.0))
                } else {
                    a.r
                },
                phase: if favoured { favoured_phase(a.key).unwrap_or(a.phase) } else { a.phase },
                el,
                name: aspect.name_of(a.key).unwrap_or(a.name),
                pool: ground(a.pool.or(if scarring.is_some() { scar_pool(a.key) } else { None })),
                pct: a.pct * dmg_x,
                base: a.base * dmg_x,
            }
        })
        .collect();
    Profile {
        md: key,
        aspect,
        el: aspect.el,
        size,
        boss_r: BOSS_R * size,
        boss_h: BOSS_H * size,
        hp_x: colossal.and_then(|t| t.hp).unwrap_or(1.0),
        shield_ms: unyielding.and_then(|t| t.shield_ms).unwrap_or(SHIELD_MS),
        hit_x: unyielding.and_then(|t| t.hit).unwrap_or(1.0),
        dmg_x,
        threat_pick: grudge.and_then(|t| t.threat_pick).unwrap_or(THREAT_PICK),
        threat_decay: grudge.and_then(|t| t.threat_decay).unwrap_or(THREAT_DECAY),
        feed: hungry.and_then(|t| t.heal).unwrap_or(0.0),
        feeds_max: hungry.and_then(|t| t.feeds).unwrap_or(0.0),
        echo: tr("echoing").is_some(),
        legion: tr("legion").is_some_and(|t| t.legion),
        atk,
        trials_line: trials.iter().map(|t| t.name).collect::<Vec<_>>().join(" - "),
        trials,
        half: None,
    }
}
/// `BASE_PROFILE`: the Warden unmarked.
pub fn base_profile() -> &'static Profile {
    static P: OnceLock<Profile> = OnceLock::new();
    P.get_or_init(|| fight_profile(None))
}
/// `halfProfile`: a half's profile - its body SUNDER_SIZE of his.
pub fn half_profile(p: &Profile, b: usize) -> Profile {
    let i = if b < SUNDER_SIZE.len() { b } else { half::BLADE };
    let k = SUNDER_SIZE[i];
    Profile { size: p.size * k, boss_r: p.boss_r * k, boss_h: p.boss_h * k, half: Some(i), ..p.clone() }
}
/// `profileOf`: a fight's profile from its marks, its half (`half`) and whether it is sundered (`sd`).
pub fn profile_of(md: Option<&[&str]>, half_of: Option<f64>, sd: bool) -> Profile {
    let p = fight_profile(md);
    if half_of == Some(half::FLAME as f64) {
        half_profile(&p, half::FLAME)
    } else if sd {
        half_profile(&p, half::BLADE)
    } else {
        p
    }
}
/// `flameProfileOf`.
pub fn flame_profile_of(md: Option<&[&str]>, half_of: Option<f64>, sd: bool) -> Profile {
    let p = if sd { profile_of(md, None, false) } else { profile_of(md, half_of, sd) };
    half_profile(&p, half::FLAME)
}
/// `keepInCourt`: a point kept inside a disc of radius `r` about court centre `c`.
pub fn keep_in_court(x: f64, z: f64, r: f64, c: [f64; 2]) -> [f64; 2] {
    let (dx, dz) = (x - c[0], z - c[1]);
    let d = jsmath::hypot2(dx, dz);
    if d <= r {
        [x, z]
    } else {
        [c[0] + (dx / d) * r, c[1] + (dz / d) * r]
    }
}
/// `standsAt`: the fraction he stands at.
pub fn stands_at(hp: f64, max: f64, idle: Option<f64>) -> f64 {
    if max > 0.0 {
        hp / max
    } else {
        idle.filter(|v| v.is_finite()).unwrap_or(1.0)
    }
}
pub const LEAP_AIR_MS: f64 = 650.0;
/// `airOf`.
pub fn air_of(a: &Attack) -> f64 {
    if a.key == "cross" {
        CROSS_AIR_MS
    } else {
        LEAP_AIR_MS
    }
}

/// An attack as the wire says it (`atk`): its number, which, when it lands, where he stood, his facing, its targets
/// and the marked fighters. `at` NaN where the word carries none.
#[derive(Debug, Clone, PartialEq)]
pub struct AtkWord {
    pub i: f64,
    pub a: f64,
    pub at: f64,
    pub x: f64,
    pub z: f64,
    pub yw: f64,
    pub tg: Vec<[f64; 2]>,
    pub pk: Option<Vec<String>>,
}

/// `leapAt`: where a leap carries him at `now`, or `None` while he stands.
pub fn leap_at(atk: &AtkWord, now: f64) -> Option<[f64; 2]> {
    let a = attack_by_id(atk.a)?;
    let e = atk.tg.first()?;
    if a.key != "leap" && a.key != "cross" {
        return None;
    }
    let air = air_of(a);
    if !(now >= atk.at - air) {
        return None;
    }
    let k = 1f64.js_min((now - (atk.at - air)) / air);
    Some([atk.x + (e[0] - atk.x) * k, atk.z + (e[1] - atk.z) * k])
}
pub const DAMAGE_CHART_MAX: f64 = 32.0;
pub const HEAL_REF_BASE: f64 = 40.0;
pub const HEAL_REF_LV: f64 = 12.0;
/// `healRef`.
pub fn heal_ref(lv: f64) -> f64 {
    HEAL_REF_BASE + HEAL_REF_LV * 1f64.js_max(f64::from(to_int32(lv)))
}
pub const HEAL_REFILL_S: f64 = 3.0;
pub const HEAL_DEPTH_X: f64 = 2.0;
/// `windupOf`: the attack's wind-up in this phase.
pub fn windup_of(a: &Attack, phase: f64) -> f64 {
    if phase >= 3.0 && !matches!(a.key, "wrath" | "reckon" | "cross" | "chains") {
        crate::js::round(a.windup * PHASE3_WINDUP)
    } else {
        a.windup
    }
}
pub const REPEAT_MAX: f64 = 2.0;
pub const REPEAT_WALK_MS: f64 = 6000.0;
/// `wrapYaw`: an angle into [-PI, PI).
pub fn wrap_yaw(a: f64) -> f64 {
    let tau = 2.0 * std::f64::consts::PI;
    let mut x = (a + std::f64::consts::PI) % tau;
    if x < 0.0 {
        x += tau;
    }
    x - std::f64::consts::PI
}
pub const RECKON_CLOSE_MS: f64 = 500.0;
/// `reckonOpen`: may a crystal still be struck? `atk` the attack in flight.
pub fn reckon_open(atk: Option<&AtkWord>, now: f64) -> bool {
    atk.is_some_and(|a| a.a == f64::from(attack("reckon").id) && now < a.at - RECKON_CLOSE_MS)
}

/// One kind of his host's body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostKind {
    pub id: u8,
    pub key: &'static str,
    pub r: f64,
    pub h: f64,
    pub speed: f64,
}
/// `HOST_KINDS`.
pub const HOST_KINDS: [HostKind; 8] = [
    HostKind { id: 0, key: "harrier", r: 0.5, h: 1.5, speed: 5.0 },
    HostKind { id: 1, key: "sapper", r: 0.7, h: 2.3, speed: 1.6 },
    HostKind { id: 2, key: "bearer", r: 0.6, h: 2.2, speed: 0.0 },
    HostKind { id: 3, key: "brute", r: 0.8, h: 2.4, speed: 2.8 },
    HostKind { id: 4, key: "caster", r: 0.6, h: 2.2, speed: 2.0 },
    HostKind { id: 5, key: "markynaz", r: 0.9, h: 3.0, speed: 3.0 },
    HostKind { id: 6, key: "tithe", r: 0.65, h: 1.95, speed: 6.8 },
    HostKind { id: 7, key: "gaoler", r: 0.6, h: 2.2, speed: 0.0 },
];
/// `HOST`: the kinds by name.
pub mod host {
    pub const HARRIER: usize = 0;
    pub const SAPPER: usize = 1;
    pub const BEARER: usize = 2;
    pub const BRUTE: usize = 3;
    pub const CASTER: usize = 4;
    pub const MARKYNAZ: usize = 5;
    pub const TITHE: usize = 6;
    pub const GAOLER: usize = 7;
}
/// One of his host's blows: a disc about the body that strikes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostBlow {
    pub kind: u8,
    pub key: &'static str,
    pub name: &'static str,
    pub windup: f64,
    pub active: f64,
    pub recover: f64,
    pub r: f64,
    pub pct: f64,
    pub base: f64,
    /// `None` plain, `Some("aspect")` his aspect's (`hostBlowUnder` reads it).
    pub el: Option<&'static str>,
}
/// `HOST_BLOWS`, by kind (`None` strikes nobody).
pub const HOST_BLOWS: [Option<HostBlow>; 8] = [
    Some(HostBlow {
        kind: 0,
        key: "bite",
        name: "Bite",
        windup: 900.0,
        active: 200.0,
        recover: 900.0,
        r: 2.0,
        pct: 0.12,
        base: 4.0,
        el: None,
    }),
    None,
    Some(HostBlow {
        kind: 2,
        key: "pulse",
        name: "Ward Pulse",
        windup: 1400.0,
        active: 200.0,
        recover: 0.0,
        r: 3.5,
        pct: 0.18,
        base: 6.0,
        el: Some("aspect"),
    }),
    Some(HostBlow {
        kind: 3,
        key: "smash",
        name: "Smash",
        windup: 1300.0,
        active: 200.0,
        recover: 1100.0,
        r: 3.0,
        pct: 0.28,
        base: 9.0,
        el: None,
    }),
    Some(HostBlow {
        kind: 4,
        key: "bolt",
        name: "Bolt",
        windup: 1600.0,
        active: 200.0,
        recover: 400.0,
        r: 3.0,
        pct: 0.22,
        base: 7.0,
        el: Some("aspect"),
    }),
    Some(HostBlow {
        kind: 5,
        key: "rend",
        name: "Rend",
        windup: 1300.0,
        active: 200.0,
        recover: 1100.0,
        r: 4.5,
        pct: 0.38,
        base: 11.0,
        el: None,
    }),
    None,
    Some(HostBlow {
        kind: 7,
        key: "pulse",
        name: "Ward Pulse",
        windup: 1400.0,
        active: 200.0,
        recover: 0.0,
        r: 3.5,
        pct: 0.18,
        base: 6.0,
        el: Some("aspect"),
    }),
];
/// The host blow of kind `k`, if that kind strikes.
pub fn host_blow(k: f64) -> Option<&'static HostBlow> {
    if k.fract() != 0.0 || k < 0.0 {
        return None;
    }
    HOST_BLOWS.get(k as usize).and_then(Option::as_ref)
}
/// `hostBlowUnder`: a host blow under a profile - its element his aspect's, Vengeful's weight on it.
pub fn host_blow_under(k: f64, p: &Profile) -> Option<HostBlow> {
    host_blow(k).map(|b| HostBlow {
        el: if b.el == Some("aspect") { Some(p.el) } else { b.el },
        pct: b.pct * p.dmg_x,
        base: b.base * p.dmg_x,
        ..*b
    })
}
pub const HOST_HP_MIN: f64 = 20.0;
pub const HARRIER_S: f64 = 3.0;
pub const SAPPER_TEAM_S: f64 = 6.0;
pub const BEARER_TEAM_S: f64 = 8.0;
/// `harrierCountFor`.
pub fn harrier_count_for(n: f64) -> f64 {
    2f64.js_max(5f64.js_min(1.0 + (0f64.js_max(n) / 3.0).ceil()))
}
/// `sapperCountFor`.
pub fn sapper_count_for(n: f64) -> f64 {
    1f64.js_max(4f64.js_min(1.0 + (0f64.js_max(n) / 4.0).floor()))
}
/// `bearerCountFor`.
pub fn bearer_count_for(n: f64) -> f64 {
    2f64.js_max(4f64.js_min(2.0 + (0f64.js_max(n) / 6.0).floor()))
}
pub const HARRIERS_MAX: f64 = 6.0;
pub const SAPPERS_MAX: f64 = 6.0;
pub const VG_STANDING_MAX: f64 = 12.0;
/// `HOST_STANDING_MAX`: the most of his host standing at once.
pub const HOST_STANDING_MAX: f64 = 12.0;
fn dps_sum(lvs: &[f64]) -> f64 {
    lvs.iter().fold(0.0, |s, &lv| s + dps_ref(lv))
}
/// `harrierHpFor`.
pub fn harrier_hp_for(lvs: &[f64]) -> f64 {
    let v = if lvs.is_empty() { 0.0 } else { (HARRIER_S * dps_sum(lvs)) / lvs.len() as f64 };
    HOST_HP_MIN.js_max(crate::js::round(v))
}
/// `hostTeamHpFor`.
pub fn host_team_hp_for(team_s: f64, lvs: &[f64], k: f64) -> f64 {
    HOST_HP_MIN.js_max(crate::js::round((team_s * dps_sum(lvs)) / 1f64.js_max(k)))
}
pub const HARRY_FIRST_MS: f64 = 24_000.0;
pub const HARRY_EVERY_MS: f64 = 28_000.0;
pub const SAP_FIRST_MS: f64 = 10_000.0;
pub const SAP_EVERY_MS: f64 = 32_000.0;
pub const HOST_RETARGET_MS: f64 = 3000.0;
pub const HARRIER_STOP_M: f64 = 1.0;
pub const HARRIER_BITE_REACH: f64 = 1.8;
pub const HOST_RIM_R: f64 = COURT_R - 2.0;
pub const HOST_SPAWN_CLEAR: f64 = 5.0;
pub const HOST_GAP_M: f64 = 2.5;
pub const SAP_SPREAD: f64 = 1.2;
pub const SAP_FROM_HIM: f64 = 12.0;
pub const SAP_SPAWN_CLEAR: f64 = 8.0;
/// How long each kind takes to rise, by wire id.
pub const HOST_RISE_MS: [f64; 8] = [800.0, 2500.0, 1500.0, 1500.0, 1500.0, 2500.0, 800.0, 1500.0];
pub const SAP_REACH_SLACK: f64 = 0.6;
pub const SAP_HEAL: f64 = 0.02;
pub const SAP_FEEDS_MAX: f64 = 6.0;
pub const BEARER_RING_R: f64 = 9.0;
pub const BEARER_WARD_MAX_MS: f64 = 25_000.0;
pub const BEARER_PULSE_MS: f64 = 6000.0;
pub const BEARER_PULSE_FIRST_MS: f64 = 3000.0;
pub const BEARER_PULSE_STAGGER_MS: f64 = 900.0;
pub const BEARER_PULSE_NEAR: f64 = 6.0;
/// `HOST_GONE`: how one of his host left the floor.
pub mod host_gone {
    pub const SLAIN: u8 = 0;
    pub const FED: u8 = 1;
    pub const CRUMBLED: u8 = 2;
    pub const FLED: u8 = 3;
}
/// A host body's walk as the wire says it: from (x, z) at `at` toward (tx, tz) at `v` metres a second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub x: f64,
    pub z: f64,
    pub tx: f64,
    pub tz: f64,
    pub v: f64,
    pub at: f64,
}
/// `hostAt` (and src/net/gate/gateLink.js `bossAt`, the same law): where a walker stands at `now` - standing at (x, z) without a walk.
pub fn host_at(x: f64, z: f64, mv: Option<&Move>, now: f64) -> [f64; 2] {
    let Some(m) = mv.filter(|m| m.v > 0.0) else { return [x, z] };
    let len = jsmath::hypot2(m.tx - m.x, m.tz - m.z);
    if len < 1e-6 {
        return [m.tx, m.tz];
    }
    let along = len.js_min((0f64.js_max(now - m.at) / 1000.0) * m.v);
    [m.x + ((m.tx - m.x) / len) * along, m.z + ((m.tz - m.z) / len) * along]
}
pub const RIM_SWEEP: f64 = 72.0;
pub const VG_OPEN_MS: f64 = 6000.0;
pub const VG_WAVE_MAX_MS: f64 = 30_000.0;
pub const VG_WAVE_LEFT: f64 = 0.25;
/// `vanguardCountFor`.
pub fn vanguard_count_for(n: f64) -> f64 {
    3f64.js_max(10f64.js_min(2.0 + (0f64.js_max(n) / 2.0).ceil()))
}
/// A body's share of its wave's health, by kind.
pub const VG_KIND_W: [f64; 6] = [1.0, 0.0, 0.0, 2.5, 1.5, 6.0];
/// One wave of the Vanguard: its kinds, its team seconds, and whether its lord rises with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VgWave {
    pub kinds: &'static [usize],
    pub s: f64,
    pub lord: bool,
}
/// One stage of the Vanguard: its platform, the walkway its clearing lays, and its waves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VgStage {
    pub floor: usize,
    pub walk: usize,
    pub waves: [VgWave; 3],
}
/// `VG_STAGES`.
pub const VG_STAGES: [VgStage; 2] = [
    VgStage {
        floor: floor::BRIDGEHEAD,
        walk: walkway::MUSTER,
        waves: [
            VgWave { kinds: &[host::HARRIER], s: 7.0, lord: false },
            VgWave { kinds: &[host::HARRIER, host::BRUTE], s: 9.0, lord: false },
            VgWave { kinds: &[host::BRUTE, host::CASTER], s: 10.0, lord: false },
        ],
    },
    VgStage {
        floor: floor::MUSTER,
        walk: walkway::WARDEN,
        waves: [
            VgWave { kinds: &[host::CASTER, host::HARRIER], s: 10.0, lord: false },
            VgWave { kinds: &[host::BRUTE, host::CASTER, host::HARRIER], s: 11.0, lord: false },
            VgWave { kinds: &[host::HARRIER], s: 14.0, lord: true },
        ],
    },
];
/// `VG_TEAM_S`: the waves' team seconds.
pub const VG_TEAM_S: f64 = 61.0;
/// `VG_SHARE_X`.
pub const VG_SHARE_X: f64 = (BOSS_TTK_S - VG_TEAM_S) / BOSS_TTK_S;
pub const VG_PATIENCE_MS: f64 = 240_000.0;
pub const VG_PATIENCE_EVERY_MS: f64 = 15_000.0;
pub const VG_CALL_MS: f64 = 15_000.0;
pub const VG_CALL_N: f64 = 2.0;
pub const VG_MELEE_REACH: f64 = 1.4;
pub const VG_CASTER_KEEP: [f64; 2] = [10.0, 16.0];
pub const VG_CASTER_REACH: f64 = 22.0;
pub const VG_CASTER_EVERY_MS: f64 = 5000.0;
/// `VG_WORD`: the Vanguard's words on the wire.
pub mod vg_word {
    pub const WAVE: u8 = 0;
    pub const CLEAR: u8 = 1;
    pub const LORD: u8 = 2;
    pub const BROKEN: u8 = 3;
    pub const PATIENCE: u8 = 4;
    pub const OPEN: u8 = 5;
}
pub const TITHE_LIFE_MS: f64 = 22_000.0;
pub const TITHE_S: f64 = 10.0;
pub const TITHE_FLEE_M: f64 = 8.0;
pub const TITHE_CORNER_M: f64 = 2.0;
/// `titheHpFor`.
pub fn tithe_hp_for(lvs: &[f64]) -> f64 {
    let v = if lvs.is_empty() { 0.0 } else { (TITHE_S * dps_sum(lvs)) / lvs.len() as f64 };
    HOST_HP_MIN.js_max(crate::js::round(v))
}
pub const CAPTIVE_RING_R: f64 = 7.0;
/// A night's captive as the state says him: `[at, n, f, w, s]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Captive {
    pub at: f64,
    pub n: f64,
    pub f: f64,
    pub w: f64,
    pub s: f64,
}
/// `wardTakes`: does the Covenant's ward take `atk` - the Reckoning its `w` names?
pub fn ward_takes(cp: Option<&Captive>, atk: Option<&AtkWord>) -> bool {
    match (cp, atk) {
        (Some(cp), Some(atk)) => cp.w > 0.0 && atk.i == cp.w && atk.a == f64::from(attack("reckon").id),
        _ => false,
    }
}
/// `captiveSpent`: is the ward spent at `now`?
pub fn captive_spent(cp: Option<&Captive>, atk: Option<&AtkWord>, now: f64) -> bool {
    cp.is_some_and(|c| c.s > 0.0 || (ward_takes(cp, atk) && atk.is_some_and(|a| now >= a.at)))
}
/// `brandCountFor`: Dagon's Brand marks among `n` living challengers.
pub fn brand_count_for(n: f64) -> f64 {
    1f64.js_max(attack("brand").max.unwrap_or(3.0).js_min(1.0 + (0f64.js_max(n) / 3.0).floor()))
}
/// `xaWire`: the crossings on the wire - a hole null (`None`), none after the last laid.
pub fn xa_wire(xa: &[f64]) -> Vec<Option<f64>> {
    let mut out: Vec<Option<f64>> =
        xa.iter().take(walks().len()).map(|&v| if v.is_finite() { Some(v) } else { None }).collect();
    while out.last() == Some(&None) {
        out.pop();
    }
    out
}

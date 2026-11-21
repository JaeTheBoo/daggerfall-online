//! src/world/ketch/ketchStates.js: one kept record of the Sky Ketch's state that every pass, board, sound and HUD line reads
//! (her three states, the cells, the lift, the hazards' wind-ups, the spiders' next pour, the Watch's wave, the bridge's
//! sections, the Warden's song), each field from the link's folded state or the shared clock, so every screen reads the
//! same number. And the PVS: the part groups each zone of her can see.
//!
//! Left out: the record's `voyage` (src/net/ketch/ketchLaw.js `ketchVoyageOf(n)`, ported as dfo-events'
//! `ketch::law::ketch_voyage_of`; the caller reads it by `n`). The deck's zone (src/net/ketch/ketchDeck.js `deckZoneAt`,
//! dfo-events' `ketch::deck::deck_zone_at`) comes in as a function: this crate does not depend on dfo-events.

#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's `!(a >= b)` reads NaN as false; kept as written

use dfo_motor::jsmath;
use serde_json::Value;

/// src/net/ketch/ketchLaw.js `KT_STAGE`: the voyage's stages.
pub const KT_STAGE_WATCH: f64 = 0.0;
pub const KT_STAGE_ENGINE: f64 = 2.0;
pub const KT_STAGE_SAILWALK: f64 = 3.0;
/// src/net/ketch/ketchLaw.js `KT_CREW_MAX`.
pub const KT_CREW_MAX: f64 = 8.0;
/// src/net/ketch/ketchBrain.js: how long a loose cell lies, a hold cradle and a bridge cradle refill, the spiders' pour,
/// and the Watch's gap between waves (ms).
pub const KT_CELL_LIES_MS: f64 = 15_000.0;
pub const KT_CRADLE_BACK_MS: f64 = 28_000.0;
pub const KT_BRIDGE_CRADLE_BACK_MS: f64 = 12_000.0;
pub const KT_SPIDER_EVERY_MS: f64 = 6000.0;
pub const KT_WAVE_GAP_MS: f64 = 3000.0;
/// src/net/ketch/ketchWarden.js `KW_SECTION_WARN_MS`: a bridge section's warning before it drops.
pub const KW_SECTION_WARN_MS: f64 = 3000.0;
/// src/net/ketch/ketchConstructs.js: the spider's wire number (`KT_KIND_BY_K[2]`).
pub const KT_SPIDER_K: f64 = 2.0;

/// src/net/ketch/ketchDeck.js: how many hold cradles, bridge cradles, engine sockets and bridge sections she has.
pub const KT_CRADLES_N: usize = 6;
pub const KT_BRIDGE_CRADLES_N: usize = 2;
pub const KT_SOCKETS_N: usize = 7;
pub const KT_SECTIONS: usize = 8;
/// src/net/ketch/ketchDeck.js `KT_LIFT`: the cage's axis, its foot and top heights (the deck's y), its rise and wait (s).
pub const KT_LIFT_X: f64 = 9.0;
pub const KT_LIFT_Z: f64 = 58.0;
pub const KT_LIFT_Y0: f64 = -12.0;
pub const KT_LIFT_Y1: f64 = 16.0;
pub const KT_LIFT_RISE: f64 = 9.0;
pub const KT_LIFT_WAIT: f64 = 7.0;
/// The cage's cycle (s).
pub const KT_LIFT_CYCLE: f64 = 2.0 * (KT_LIFT_RISE + KT_LIFT_WAIT);
/// src/net/ketch/ketchDeck.js `KT_HAMMER`: its rows and lanes, its cycle (s) and wind-up (ms).
pub const KT_HAMMER_ROWS: usize = 6;
pub const KT_HAMMER_LANES: usize = 3;
pub const KT_HAMMER_CYCLE: f64 = 3.0;
pub const KT_HAMMER_WU: f64 = 1000.0;
/// src/net/ketch/ketchDeck.js: how many steam lanes and arcs.
pub const KT_STEAM_N: usize = 2;
pub const KT_ARCS_N: usize = 3;

/// A hazard's clock: its cycle (s), its wind-up and its burst (ms).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HazardCycle {
    pub cycle: f64,
    pub wu: f64,
    pub sp: f64,
}
/// src/net/ketch/ketchDeck.js `KT_STEAM` and `KT_ARCS`.
pub const KT_STEAM: HazardCycle = HazardCycle { cycle: 4.0, wu: 900.0, sp: 1200.0 };
pub const KT_ARCS: HazardCycle = HazardCycle { cycle: 5.0, wu: 800.0, sp: 1400.0 };

/// Her three states: asleep until the engine is fed, awake from then, singing while the Warden's fight lives.
pub const KT_SHIP_ASLEEP: u8 = 0;
pub const KT_SHIP_AWAKE: u8 = 1;
pub const KT_SHIP_SINGING: u8 = 2;
/// The lift's four parts of its round.
pub const KT_LIFT_FOOT: u8 = 0;
pub const KT_LIFT_RISING: u8 = 1;
pub const KT_LIFT_TOP: u8 = 2;
pub const KT_LIFT_FALLING: u8 = 3;
/// How many loose cells and tuning forks the record holds.
pub const KT_STATES_LOOSE: usize = 16;
pub const KT_STATES_FORKS: usize = 8;

/// The JS's clamp: -0 reads +0 (`f64::clamp` keeps -0), NaN stays NaN.
#[allow(clippy::manual_clamp)]
fn clamp01(v: f64) -> f64 {
    if v <= 0.0 {
        0.0
    } else if v >= 1.0 {
        1.0
    } else {
        v
    }
}
fn wrap(t: f64, c: f64) -> f64 {
    ((t % c) + c) % c
}

/// src/net/ketch/ketchDeck.js `liftYAt`: the cage's top's height at shared second `t`; at its foot while the engine is
/// unfed (`on` false).
pub fn lift_y_at(t: f64, on: bool) -> f64 {
    if !on || !t.is_finite() {
        return KT_LIFT_Y0;
    }
    let u = wrap(t, KT_LIFT_CYCLE);
    let (r, w, h) = (KT_LIFT_RISE, KT_LIFT_WAIT, KT_LIFT_Y1 - KT_LIFT_Y0);
    let ease = |k: f64| k * k * (3.0 - 2.0 * k);
    if u < w {
        KT_LIFT_Y0
    } else if u < w + r {
        KT_LIFT_Y0 + h * ease((u - w) / r)
    } else if u < 2.0 * w + r {
        KT_LIFT_Y1
    } else {
        KT_LIFT_Y1 - h * ease((u - 2.0 * w - r) / r)
    }
}

/// src/net/ketch/ketchDeck.js `hammerPhase`: row `ri`, lane `li`'s offset in the hammers' cycle.
pub fn hammer_phase(ri: f64, li: f64) -> f64 {
    (ri * 0.5 + li * 1.0) % KT_HAMMER_CYCLE
}

/// A steam lane's or an arc's state now: bursting, winding up, and the wind-up's share.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HazardState {
    pub live: bool,
    pub warn: bool,
    pub k: f64,
}

/// src/world/ketch/ketchPose.js `hazardState`: steam lane (`steam` true) or arc `j` at shared second `t`.
pub fn hazard_state(steam: bool, j: f64, t: f64) -> HazardState {
    let h = if steam { KT_STEAM } else { KT_ARCS };
    let phase = if steam { (j * KT_STEAM.cycle) / 2.0 } else { (j * KT_ARCS.cycle) / 3.0 };
    let u = wrap(t - phase, h.cycle);
    let (sp, wu) = (h.sp / 1000.0, h.wu / 1000.0);
    if u < sp {
        HazardState { live: true, warn: false, k: 1.0 }
    } else if u >= h.cycle - wu {
        HazardState { live: false, warn: true, k: (u - (h.cycle - wu)) / wu }
    } else {
        HazardState::default()
    }
}

/// The lift's part of the record: its height, its place in the round, its part, whether it runs, and whether its
/// gates hold at the foot and at the top.
#[derive(Clone, Debug, PartialEq)]
pub struct LiftState {
    pub y: f64,
    pub phase: f64,
    pub part: u8,
    pub runs: bool,
    pub gate_hold: bool,
    pub gate_top: bool,
}

/// `ketchStatesRecord`: her state, kept a frame to the next. The arrays the JS keeps as Float32Array hold their
/// numbers rounded to single precision, as it stores them.
#[derive(Clone, Debug, PartialEq)]
pub struct KetchStates {
    pub ship: u8,
    pub sg: f64,
    pub sga: f64,
    pub n: f64,
    pub cradles: [f64; KT_CRADLES_N],
    pub bcradles: [f64; KT_BRIDGE_CRADLES_N],
    pub sockets: [u8; KT_SOCKETS_N],
    pub loose: [f64; KT_STATES_LOOSE],
    pub loose_n: usize,
    pub carried: f64,
    pub banked: f64,
    pub need: f64,
    pub appetite: f64,
    pub wake_age: f64,
    pub lift: LiftState,
    pub hammers: [f64; KT_HAMMER_ROWS * KT_HAMMER_LANES],
    pub steam: [f64; KT_STEAM_N],
    pub arcs: [f64; KT_ARCS_N],
    pub pour_at: f64,
    pub wave: f64,
    pub wave_at: f64,
    pub wave_gap: f64,
    pub sec_warn: [f64; KT_SECTIONS],
    pub sec_gone: [u8; KT_SECTIONS],
    pub sec_back: [f64; KT_SECTIONS],
    pub resonators: [i8; 4],
    pub discord_at: f64,
    pub song_at: f64,
    pub forks: [f64; KT_STATES_FORKS],
    pub forks_n: usize,
    pub stun_from: f64,
    pub stun_until: f64,
    pub turn_until: f64,
    pub ends: f64,
    pub fell_at: f64,
    pub lost_at: f64,
    pub crew: f64,
    pub chest: f64,
}

impl Default for KetchStates {
    fn default() -> Self {
        KetchStates {
            ship: KT_SHIP_ASLEEP,
            sg: KT_STAGE_WATCH,
            sga: 0.0,
            n: -1.0,
            cradles: [0.0; KT_CRADLES_N],
            bcradles: [0.0; KT_BRIDGE_CRADLES_N],
            sockets: [0; KT_SOCKETS_N],
            loose: [0.0; KT_STATES_LOOSE],
            loose_n: 0,
            carried: 0.0,
            banked: 0.0,
            need: 0.0,
            appetite: 0.0,
            wake_age: -1.0,
            lift: LiftState {
                y: KT_LIFT_Y0,
                phase: 0.0,
                part: KT_LIFT_FOOT,
                runs: false,
                gate_hold: false,
                gate_top: false,
            },
            hammers: [0.0; KT_HAMMER_ROWS * KT_HAMMER_LANES],
            steam: [0.0; KT_STEAM_N],
            arcs: [0.0; KT_ARCS_N],
            pour_at: 0.0,
            wave: 0.0,
            wave_at: 0.0,
            wave_gap: 1.0,
            sec_warn: [0.0; KT_SECTIONS],
            sec_gone: [0; KT_SECTIONS],
            sec_back: [0.0; KT_SECTIONS],
            resonators: [0; 4],
            discord_at: 0.0,
            song_at: 0.0,
            forks: [0.0; KT_STATES_FORKS],
            forks_n: 0,
            stun_from: 0.0,
            stun_until: 0.0,
            turn_until: 0.0,
            ends: 0.0,
            fell_at: 0.0,
            lost_at: 0.0,
            crew: 0.0,
            chest: 0.0,
        }
    }
}

/// A field of the link's state, as `v?.[k]`: None for missing or null.
fn get<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v.and_then(|v| v.get(k)).filter(|x| !x.is_null())
}
/// An element, as `v?.[i]`.
fn at(v: Option<&Value>, i: usize) -> Option<&Value> {
    v.and_then(|v| v.get(i)).filter(|x| !x.is_null())
}
/// A field as it stands (a null kept: arithmetic reads it 0).
fn fld<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v.and_then(|v| v.get(k))
}
/// An element as it stands (a null kept: arithmetic reads it 0).
fn raw(v: Option<&Value>, i: usize) -> Option<&Value> {
    v.and_then(|v| v.get(i))
}
/// A value as JS arithmetic reads it: numbers as they are, booleans 0 or 1, null 0, missing NaN.
fn n(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(x)) => x.as_f64().unwrap_or(f64::NAN),
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::String(s)) if s.trim().is_empty() => 0.0,
        Some(Value::String(s)) => s.trim().parse().unwrap_or(f64::NAN),
        Some(Value::Null) => 0.0,
        _ => f64::NAN,
    }
}
/// `v ?? d` for a number.
fn or(v: Option<&Value>, d: f64) -> f64 {
    if v.is_some() {
        n(v)
    } else {
        d
    }
}
/// JS truthiness.
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(x)) => x.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
/// `v?.length` of a list.
fn len(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_array).map(|a| a.len() as f64)
}
fn items(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

/// `ketchStatesOf`: her state now, into `out`. `v` the link's state (None, or a voyage not begun: asleep and empty),
/// `t` the shared clock's seconds, `now` its ms, `owed` my chest. The record keeps two moments of its own: when a stun
/// began and when the Watch's wave last moved. A field the JS would leave undefined reads NaN here.
pub fn ketch_states_of(v: Option<&Value>, t: f64, now: f64, owed: Option<f64>, out: &mut KetchStates) {
    let begun = n(fld(v, "n")) >= 0.0;
    let sg = if begun { n(fld(v, "sg")) } else { KT_STAGE_WATCH };
    let ws = if begun { get(v, "ws") } else { None };
    let cl = if begun { get(v, "cl") } else { None };
    out.n = or(get(v, "n"), -1.0);
    out.sg = sg;
    out.sga = or(get(v, "sga"), 0.0);
    let singing =
        ws.is_some() && now >= or(get(ws, "op"), f64::INFINITY) && !truthy(get(ws, "fell")) && !truthy(get(ws, "lost"));
    out.ship = if singing {
        KT_SHIP_SINGING
    } else if sg >= KT_STAGE_SAILWALK {
        KT_SHIP_AWAKE
    } else {
        KT_SHIP_ASLEEP
    };
    // the cells: the cradles' fills (1, or its refill's share of the wait), the sockets, each loose cell's time left
    let fill = |v: Option<&Value>, ms: f64| {
        let x = n(v);
        if matches!(v, Some(Value::Number(_))) && x == 1.0 {
            1.0
        } else {
            clamp01(1.0 - (x - now) / ms)
        }
    };
    let cr = get(cl, "cr");
    for (j, c) in out.cradles.iter_mut().enumerate() {
        *c = jsmath::fround(if truthy(cr) { fill(raw(cr, j), KT_CRADLE_BACK_MS) } else { 1.0 });
    }
    let br = get(cl, "br");
    for (j, c) in out.bcradles.iter_mut().enumerate() {
        *c = jsmath::fround(if truthy(br) { fill(raw(br, j), KT_BRIDGE_CRADLE_BACK_MS) } else { 1.0 });
    }
    let sk = get(cl, "sk");
    for (j, s) in out.sockets.iter_mut().enumerate() {
        *s = u8::from(truthy(at(sk, j)));
    }
    out.loose_n = 0;
    for l in items(get(cl, "lo")) {
        if out.loose_n >= KT_STATES_LOOSE {
            break;
        }
        out.loose[out.loose_n] = jsmath::fround(clamp01((n(raw(Some(l), 4)) - now) / KT_CELL_LIES_MS));
        out.loose_n += 1;
    }
    for l in out.loose.iter_mut().skip(out.loose_n) {
        *l = 0.0;
    }
    out.carried = len(get(cl, "ca")).unwrap_or(0.0);
    out.banked = or(get(cl, "bk"), 0.0);
    out.need = or(get(cl, "nd"), 0.0);
    out.appetite = if out.need > 0.0 { clamp01(out.banked / out.need) } else { 0.0 };
    out.wake_age = if sg >= KT_STAGE_SAILWALK && out.sga > 0.0 { jsmath::max(0.0, now - out.sga) } else { -1.0 };
    // the lift: its height, its place in the round, its gates
    let runs = sg >= KT_STAGE_SAILWALK;
    let lift = &mut out.lift;
    lift.runs = runs;
    lift.y = lift_y_at(t, runs);
    lift.phase = if runs { wrap(t, KT_LIFT_CYCLE) } else { 0.0 };
    let (w, r) = (KT_LIFT_WAIT, KT_LIFT_RISE);
    lift.part = if !runs || lift.phase < w {
        KT_LIFT_FOOT
    } else if lift.phase < w + r {
        KT_LIFT_RISING
    } else if lift.phase < 2.0 * w + r {
        KT_LIFT_TOP
    } else {
        KT_LIFT_FALLING
    };
    lift.gate_hold = runs && lift.y <= KT_LIFT_Y0 + 0.05;
    lift.gate_top = runs && lift.y >= KT_LIFT_Y1 - 0.05;
    // the hazards' wind-ups: each hammer's share of its draw-up (0 at rest, 1 at its slam), the lanes' and the coils'
    let (c, wu) = (KT_HAMMER_CYCLE, KT_HAMMER_WU / 1000.0);
    for ri in 0..KT_HAMMER_ROWS {
        for li in 0..KT_HAMMER_LANES {
            let u = wrap(t - hammer_phase(ri as f64, li as f64), c);
            out.hammers[ri * KT_HAMMER_LANES + li] =
                jsmath::fround(if u >= c - wu { (u - (c - wu)) / wu } else { 0.0 });
        }
    }
    let wind = |s: HazardState| {
        jsmath::fround(if s.live {
            1.0
        } else if s.warn {
            s.k
        } else {
            0.0
        })
    };
    for (j, s) in out.steam.iter_mut().enumerate() {
        *s = wind(hazard_state(true, j as f64, t));
    }
    for (j, s) in out.arcs.iter_mut().enumerate() {
        *s = wind(hazard_state(false, j as f64, t));
    }
    // the spiders' next pour: the first at the waking's half-step, then every step while they stand under the most
    out.pour_at = 0.0;
    if sg == KT_STAGE_ENGINE && out.sga > 0.0 {
        let alive = items(get(v, "bodies"))
            .iter()
            .filter(|b| n(fld(Some(b), "h")) > 0.0 && n(fld(Some(b), "k")) == KT_SPIDER_K)
            .count() as f64;
        let first = out.sga + KT_SPIDER_EVERY_MS / 2.0;
        let crew = match get(v, "crew") {
            Some(Value::Array(a)) => a.len() as f64,
            Some(_) => f64::NAN,
            None => 1.0,
        };
        let most = 5.0 + jsmath::max(1.0, jsmath::min(KT_CREW_MAX, f64::from(crate::js::to_i32(crew))));
        if alive < most {
            out.pour_at = if now < first {
                first
            } else {
                first + jsmath::ceil((now - first) / KT_SPIDER_EVERY_MS) * KT_SPIDER_EVERY_MS
            };
        }
    }
    // the Watch: its wave, and how far through the gap before the next
    let wave = if begun { or(get(v, "wv"), 0.0) } else { 0.0 };
    if wave != out.wave {
        out.wave = wave;
        out.wave_at = now;
    }
    out.wave_gap = if out.wave_at > 0.0 { clamp01((now - out.wave_at) / KT_WAVE_GAP_MS) } else { 1.0 };
    // the bridge's ring: each section's warning share, gone, and its return's share
    out.sec_warn = [0.0; KT_SECTIONS];
    out.sec_gone = [0; KT_SECTIONS];
    out.sec_back = [0.0; KT_SECTIONS];
    for e in items(get(ws, "sec")) {
        let (k, at_, back) = (n(raw(Some(e), 0)), n(raw(Some(e), 1)), n(raw(Some(e), 2)));
        // a typed array ignores a write at a fractional index
        if !(k >= 0.0 && k < KT_SECTIONS as f64) || now >= back || k.fract() != 0.0 {
            continue;
        }
        let k = k as usize;
        if now < at_ {
            out.sec_warn[k] = jsmath::fround(clamp01(1.0 - (at_ - now) / KW_SECTION_WARN_MS));
        } else {
            out.sec_gone[k] = 1;
            out.sec_back[k] = jsmath::fround(clamp01((now - at_) / jsmath::max(1.0, back - at_)));
        }
    }
    // the Warden's song: the resonators, the Discord, the Keel-Song and its forks, the stun, the turn, the end
    let rs = get(ws, "rs");
    for (j, r) in out.resonators.iter_mut().enumerate() {
        *r = i8::from(truthy(at(rs, j)));
    }
    out.discord_at = or(get(ws, "da"), 0.0);
    let fk = get(ws, "fk");
    out.song_at = or(get(fk, "at"), 0.0);
    out.forks_n = 0;
    for q in items(get(fk, "c")) {
        if out.forks_n >= KT_STATES_FORKS {
            break;
        }
        out.forks[out.forks_n] = jsmath::fround(clamp01(n(raw(Some(q), 2)) / jsmath::max(1.0, n(fld(fk, "m")))));
        out.forks_n += 1;
    }
    for x in out.forks.iter_mut().skip(out.forks_n) {
        *x = 0.0;
    }
    let su = or(get(ws, "su"), 0.0);
    if su > now {
        if out.stun_until != su {
            out.stun_until = su;
            out.stun_from = now;
        }
    } else {
        out.stun_until = 0.0;
        out.stun_from = 0.0;
    }
    out.turn_until = or(get(ws, "ou"), 0.0);
    out.ends = or(get(ws, "ends"), 0.0);
    out.fell_at = match get(get(ws, "fell"), "at") {
        Some(x) => n(Some(x)),
        None => or(get(get(v, "fell"), "at"), 0.0),
    };
    out.lost_at = or(get(ws, "lost"), 0.0);
    out.crew = if begun { len(get(v, "crew")).unwrap_or(0.0) } else { 0.0 };
    out.chest = owed.unwrap_or(0.0);
}

/// `KT_GROUP`: the part groups the deck draws.
pub const KT_GROUPS: [&str; 7] = ["decks", "aloft", "sailwalk", "gundeck", "hold", "bridge", "cabin"];
/// The PVS's five views.
pub const KT_VIEWS: [&str; 5] = ["decks", "aloft", "below", "bridge", "cabin"];

/// `KT_PVS`: the groups each view sees (none for a name that is no view).
pub fn kt_pvs(view: &str) -> &'static [&'static str] {
    match view {
        "decks" => &["decks", "aloft", "sailwalk"],
        "aloft" => &["decks", "aloft", "sailwalk", "bridge"],
        "below" => &["gundeck", "hold"],
        "bridge" => &["bridge", "decks", "aloft", "sailwalk"],
        "cabin" => &["cabin", "bridge"],
        _ => &[],
    }
}

/// Within this of an opening both sides' groups stand (m); a zone is held this far past its edge (m).
pub const KT_PVS_DOOR_M: f64 = 6.0;
pub const KT_PVS_HOLD_M: f64 = 4.0;
/// The Watch's hatch reaches further: the gallery's hammers are seen down its stair from the waist (m).
pub const KT_PVS_HATCH_M: f64 = 14.0;
const HOLD_STEPS: [[f64; 2]; 4] =
    [[KT_PVS_HOLD_M, 0.0], [-KT_PVS_HOLD_M, 0.0], [0.0, KT_PVS_HOLD_M], [0.0, -KT_PVS_HOLD_M]];

/// An opening between the PVS's sides: where it is (deck [x, y, z]), the views it joins, and its reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PvsDoor {
    pub at: [f64; 3],
    pub join: &'static [&'static str],
    pub r: f64,
}

/// src/net/ketch/ketchDeck.js `KT_GANGWAY`'s bridge foot (bx, bz), as the JS lays it from the course.
const KT_GANGWAY_BX: f64 = 16.461331076631723;
const KT_GANGWAY_BZ: f64 = 184.22455771822803;

/// `KT_PVS_DOORS`: the Watch's hatch, the hold's hatch, the lift's foot, the cabin's door and the gangway's foot.
pub const KT_PVS_DOORS: [PvsDoor; 5] = [
    PvsDoor { at: [(-2.0 + 2.0) / 2.0, -3.0, (52.0 + 60.0) / 2.0], join: &["decks", "below"], r: KT_PVS_HATCH_M },
    PvsDoor { at: [(-2.0 + 2.0) / 2.0, -9.0, (116.0 + 124.0) / 2.0], join: &["below"], r: KT_PVS_DOOR_M },
    PvsDoor { at: [KT_LIFT_X, KT_LIFT_Y0 + 1.6, KT_LIFT_Z], join: &["below", "decks", "aloft"], r: KT_PVS_DOOR_M },
    PvsDoor { at: [(-7.0 + 7.0) / 2.0, 1.6, 224.0], join: &["cabin", "bridge"], r: KT_PVS_DOOR_M },
    PvsDoor { at: [KT_GANGWAY_BX, 1.6, KT_GANGWAY_BZ], join: &["aloft", "bridge"], r: KT_PVS_DOOR_M },
];

/// `pvsViewOf`: the view a deck zone belongs to, or None (off her floors).
pub fn pvs_view_of(zone: Option<&str>) -> Option<&'static str> {
    match zone? {
        "anchor" | "waist" | "lift" => Some("decks"),
        "top" | "sailwalk" | "gangway" => Some("aloft"),
        "gallery" | "landing" | "hold" => Some("below"),
        "bridge" => Some("bridge"),
        "cabin" => Some("cabin"),
        _ => None,
    }
}

/// `pvsGroupsAt`: the view the eye holds at deck point `p` (feet; the next frame's `keep`) and the groups it sees, in
/// the order the JS adds them. `zone_at` is src/net/ketch/ketchDeck.js `deckZoneAt`. A `keep` that is no view (the JS
/// throws on it) holds an empty view that sees nothing of its own.
pub fn pvs_groups_at(
    p: [f64; 3],
    keep: Option<&str>,
    zone_at: &dyn Fn(f64, f64, f64) -> Option<String>,
) -> (&'static str, Vec<&'static str>) {
    let keep_view = keep.map(|k| KT_VIEWS.into_iter().find(|v| *v == k).unwrap_or(""));
    let here = pvs_view_of(zone_at(p[0], p[1], p[2]).as_deref());
    let mut view = here;
    if let Some(k) = keep {
        if view != Some(k) {
            // the view held while the eye stands within the hold of its old zone's floor
            for [dx, dz] in HOLD_STEPS {
                if pvs_view_of(zone_at(p[0] + dx, p[1], p[2] + dz).as_deref()) == Some(k) {
                    view = keep_view;
                    break;
                }
            }
        }
    }
    let view = view.or(keep_view).unwrap_or(if p[1] < -1.0 { "below" } else { "decks" });
    let mut out: Vec<&'static str> = Vec::new();
    let mut add = |gs: &[&'static str]| {
        for g in gs {
            if !out.contains(g) {
                out.push(g);
            }
        }
    };
    add(kt_pvs(view));
    if let Some(h) = here.filter(|h| *h != view) {
        add(kt_pvs(h));
    }
    for d in &KT_PVS_DOORS {
        if jsmath::hypot3(p[0] - d.at[0], p[1] - d.at[1], p[2] - d.at[2]) <= d.r {
            for v in d.join {
                add(kt_pvs(v));
            }
        }
    }
    (view, out)
}

//! The NPC lane's laws (src/characters/npcBodies.js): the caps each tier stands bodies under, the one frame budget
//! every NPC lane shares (the nearest k across the lanes, and each lane's share of the frame's skins), the pose a body
//! layer reads off an actor, and the Overworld's hold.
//!
//! The lane itself (createNpcBodies, createPopulationLane: PeerBodies' rigs, the GPU skin, the body pass) is
//! dfo-app's wiring over these.

/// A lane's caps under a tier: the most bodies, the range they stand to (metres), the skins a frame, the spares kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaneCaps {
    pub max: usize,
    pub range: f64,
    pub skin_budget: usize,
    pub spare_max: usize,
}
/// NPC_BODY_TIERS: None for Off (no lane at all) and an unknown tier.
pub fn npc_body_tier(tier: &str) -> Option<LaneCaps> {
    match tier {
        "near" => Some(LaneCaps { max: 12, range: 30.0, skin_budget: 4, spare_max: 4 }),
        "all" => Some(LaneCaps { max: 24, range: 60.0, skin_budget: 8, spare_max: 8 }),
        _ => None,
    }
}
/// WATCH_BODY_TIERS: the watch's own lane under the same tier.
pub fn watch_body_tier(tier: &str) -> Option<LaneCaps> {
    match tier {
        "near" => Some(LaneCaps { max: 4, range: 30.0, skin_budget: 2, spare_max: 2 }),
        "all" => Some(LaneCaps { max: 8, range: 60.0, skin_budget: 4, spare_max: 4 }),
        _ => None,
    }
}
/// The tier a player who never chose stands under.
pub const NPC_BODIES_DEFAULT: &str = "near";
/// NPC_FRAME_TIERS: every NPC lane's one frame - the most bodies standing and the most skins a frame.
pub fn npc_frame_tier(tier: &str) -> Option<(usize, usize)> {
    match tier {
        "near" => Some((24, 8)),
        "all" => Some((48, 16)),
        _ => None,
    }
}
/// A standing body keeps its place this much past the frame's cut.
pub const NPC_BUDGET_HYSTERESIS: f64 = 1.15;
/// A lane's report is the frame's while it is of this round of reports or the last.
pub const NPC_BUDGET_ROUNDS: i64 = 1;

struct LaneReport {
    lane: u64,
    d2: Vec<f64>,
    round: i64,
    i: usize,
    in_cut: usize,
}

/// createFrameBudget: the frame budget the NPC lanes share. Lanes are keyed by the caller's id.
#[derive(Default)]
pub struct FrameBudget {
    lanes: Vec<LaneReport>,
    live: Vec<usize>,
    cut_d2: f64,
    round: i64,
}

impl FrameBudget {
    pub fn new() -> FrameBudget {
        FrameBudget { cut_d2: f64::INFINITY, ..FrameBudget::default() }
    }
    fn fresh(&mut self) {
        let floor = self.round - NPC_BUDGET_ROUNDS;
        self.live =
            (0..self.lanes.len()).filter(|&i| self.lanes[i].round >= floor && !self.lanes[i].d2.is_empty()).collect();
    }
    /// This lane's candidates this frame: squared distances, sorted ascending.
    pub fn report(&mut self, lane: u64, d2: &[f64]) {
        let idx = match self.lanes.iter().position(|r| r.lane == lane) {
            Some(i) => i,
            None => {
                self.lanes.push(LaneReport { lane, d2: Vec::new(), round: -1, i: 0, in_cut: 0 });
                self.lanes.len() - 1
            }
        };
        if self.lanes[idx].round == self.round {
            self.round += 1;
        }
        let r = &mut self.lanes[idx];
        r.d2.clear();
        r.d2.extend_from_slice(d2);
        r.round = self.round;
        r.in_cut = 0;
    }
    /// A lane let go.
    pub fn drop_lane(&mut self, lane: u64) {
        self.lanes.retain(|r| r.lane != lane);
    }
    /// The squared distance the `k` nearest candidates across the lanes stand within (infinite: fewer than k).
    pub fn cut(&mut self, k: usize) -> f64 {
        self.fresh();
        for &i in &self.live {
            self.lanes[i].i = 0;
        }
        self.cut_d2 = f64::INFINITY;
        for _ in 0..k {
            let mut best: Option<usize> = None;
            for &i in &self.live {
                let r = &self.lanes[i];
                if r.i < r.d2.len() && best.is_none_or(|b| r.d2[r.i] < self.lanes[b].d2[self.lanes[b].i]) {
                    best = Some(i);
                }
            }
            let Some(b) = best else {
                self.cut_d2 = f64::INFINITY;
                break;
            };
            let r = &mut self.lanes[b];
            self.cut_d2 = r.d2[r.i];
            r.i += 1;
        }
        self.cut_d2
    }
    /// This lane's skins of `skins` under the last cut: one each lane with a body in it, the rest by its share.
    pub fn skins(&mut self, lane: u64, skins: usize) -> usize {
        let (mut lanes_in, mut total) = (0usize, 0usize);
        for &i in &self.live {
            let r = &mut self.lanes[i];
            let c = r.d2.iter().take_while(|&&d| d <= self.cut_d2).count();
            r.in_cut = c;
            if c > 0 {
                lanes_in += 1;
                total += c;
            }
        }
        let mine = self.lanes.iter().find(|r| r.lane == lane).map_or(0, |r| r.in_cut);
        if mine == 0 {
            return 0;
        }
        1 + (skins.saturating_sub(lanes_in) * mine) / total
    }
    /// The lanes reporting now.
    pub fn lanes(&mut self) -> usize {
        self.fresh();
        self.live.len()
    }
}

/// npcPeerId: an actor's id among the body layers (never a relay id, nor a family member's).
pub fn npc_peer_id(lane: &str, id: &str) -> String {
    format!("npc:{lane}:{id}")
}

/// An actor's own state as the lane reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NpcActor {
    pub feet: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    pub running: bool,
    pub drawn: bool,
    pub swings: f64,
    pub strike: f64,
    pub casts: f64,
    pub cast_range: f64,
    pub hits: f64,
    pub dead: f64,
    pub wolf: bool,
}
/// The pose a body layer reads (npcShown): the peer pose's wire fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpcShown {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub mv: i32,
    pub wd: i32,
    pub an: i32,
    pub as_: i32,
    pub cn: i32,
    pub cr: i32,
    pub ht: i32,
    pub dd: i32,
    pub wb: i32,
}
pub fn npc_shown(a: &NpcActor) -> NpcShown {
    let finite = |v: f64| if v.is_finite() { v } else { 0.0 };
    let count = |v: f64| if v.is_finite() { dfo_js::to_int32(v) } else { 0 };
    NpcShown {
        x: finite(a.feet[0]),
        y: finite(a.feet[1]),
        z: finite(a.feet[2]),
        yaw: finite(a.yaw),
        mv: if a.moving {
            if a.running {
                2
            } else {
                1
            }
        } else {
            0
        },
        wd: a.drawn as i32,
        an: count(a.swings),
        as_: count(a.strike),
        cn: count(a.casts),
        cr: count(a.cast_range),
        ht: count(a.hits),
        dd: count(a.dead),
        wb: a.wolf as i32,
    }
}

/// The Overworld's hold lasts this long past the frame that asked it (ms).
pub const NPC_HOLD_MS: f64 = 250.0;
/// The Overworld's hold: while it is on, a lane stands nobody. The host asks it each frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpcHold {
    until: f64,
}
impl Default for NpcHold {
    fn default() -> Self {
        NpcHold { until: f64::NEG_INFINITY }
    }
}
impl NpcHold {
    pub fn hold(&mut self, on: bool, now_ms: f64) {
        self.until = if on { now_ms + NPC_HOLD_MS } else { f64::NEG_INFINITY };
    }
    pub fn held(&self, now_ms: f64) -> bool {
        now_ms < self.until
    }
}

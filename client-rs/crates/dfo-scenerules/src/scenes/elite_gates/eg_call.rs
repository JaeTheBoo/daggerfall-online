//! The Elite Breach's call (`src/scenes/eliteGates/egCall.js`): the prompt's model and the call's portal - the Portal
//! Stone's own pool holding one portal at a time, with no event-ground refusal (this portal is the way into the event).
//! The horn's sound and the strip are the drawing thread's.

use dfo_events::elite::law::{eg_count_text, eg_phase, eg_times, BreachRec};
use dfo_events::elite::text;
use dfo_sysb::nr::portal_stone::{portal_place, Probe, PORTAL_OPEN_MS};
use serde_json::{json, Value};

use crate::scenes::top::portal_gates::{PortalGates, PortalStep, PortalWorld};

/// The prompt's model: the strip's line, whether a press answers, and the time left (ms).
#[derive(Clone, Debug, PartialEq)]
pub struct CallPrompt {
    pub text: String,
    pub answerable: bool,
    pub left: f64,
}

/// `egCallPromptModel`: `co` the call's company rows (`[name, ...]`), `op` its opening, `wk` when its first hall woke.
/// None when it stands for nothing: no call naming me, in the Spire, answered, over, or under a window.
#[allow(clippy::too_many_arguments)]
pub fn eg_call_prompt_model(
    co: Option<&Value>,
    op: f64,
    me: Option<&str>,
    now: f64,
    in_spire: bool,
    answered: bool,
    exterior: bool,
    window_up: bool,
    wk: f64,
) -> Option<CallPrompt> {
    let me = me.filter(|m| !m.is_empty())?;
    let named = co.and_then(Value::as_array).is_some_and(|rows| rows.iter().any(|r| r.get(0) == Some(&json!(me))));
    if !named || in_spire || answered || window_up {
        return None;
    }
    let t = eg_times(&BreachRec { opened_at: op, ..Default::default() });
    let phase = eg_phase(&BreachRec { opened_at: op, woke_at: wk, ..Default::default() }, now);
    if phase == "rising" || phase == "sealed" {
        let left = t.open_at - now;
        return Some(CallPrompt { text: text::sealed(&eg_count_text(left)), answerable: false, left });
    }
    if phase != "open" {
        return None;
    }
    let left = t.admit_until - now;
    Some(if exterior {
        CallPrompt { text: text::answer(&eg_count_text(left)), answerable: true, left }
    } else {
        CallPrompt { text: text::INDOORS.to_string(), answerable: false, left }
    })
}

/// `EG_CALL_DEST`: the portal's destination as the pool keeps one (never on the wire).
pub fn eg_call_dest() -> Value {
    json!({ "pixel": { "x": 0, "y": 0 }, "name": "the Spire" })
}

/// The host's world with the event-ground refusal taken off (`eventGround: false`).
struct NoEventGround<'a>(&'a dyn PortalWorld);
impl PortalWorld for NoEventGround<'_> {
    fn to_scene(&self, p: [f64; 3]) -> [f64; 3] {
        self.0.to_scene(p)
    }
    fn to_wire(&self, p: [f64; 3]) -> [f64; 3] {
        self.0.to_wire(p)
    }
    fn dest_of(&self, x: f64, y: f64) -> Option<Value> {
        self.0.dest_of(x, y)
    }
    fn ground_at(&self, p: [f64; 3]) -> Option<f64> {
        self.0.ground_at(p)
    }
    fn off_ground(&self, _: [f64; 3]) -> bool {
        false
    }
}

/// `createEgCallPortal`'s state: the pool.
#[derive(Clone, Debug, Default)]
pub struct EgCallPortal {
    pub pool: PortalGates,
}

/// `life`: how long a call's portal stands.
pub const EG_CALL_LIFE: f64 = PORTAL_OPEN_MS;

impl EgCallPortal {
    /// `open(feet, yaw, probes)`: a portal ahead of `feet` (portalPlace), or why not (`room` or `ground`).
    pub fn open(
        &mut self,
        w: &dyn PortalWorld,
        now: f64,
        feet: [f64; 3],
        yaw: f64,
        ground: Option<Probe>,
        wall: Option<Probe>,
    ) -> Result<[f64; 3], &'static str> {
        let at = portal_place(feet, yaw, ground, wall)?;
        self.pool.open(&NoEventGround(w), now, at, eg_call_dest());
        Ok(at)
    }
    /// `standing()`: whether my portal still stands.
    pub fn standing(&self, now: f64) -> bool {
        self.pool.mine(now).is_some()
    }
    /// `tick(feet)`: the feet step in, or not, under the host's hold.
    pub fn tick(
        &mut self,
        w: &dyn PortalWorld,
        now: f64,
        feet: Option<[f64; 3]>,
        hold: impl FnOnce() -> Option<String>,
    ) -> PortalStep {
        self.pool.tick(&NoEventGround(w), now, feet, hold)
    }
    /// `clear()`: the portal closed (the step taken, a window ended, the host away).
    pub fn clear(&mut self) {
        self.pool.clear();
    }
}

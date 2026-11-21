//! The Portal Stone's pool (`src/scenes/portalGates.js` `createPortalGates`) as a plain struct: my portal and the
//! peers' it believes, their run-out and grounding, a step in through one and my portal on the wire. The vortexes
//! (src/scenes/portalFx.js) are the drawing thread's; the host answers the frames and the places through [`PortalWorld`].

use dfo_sysb::nr::portal_stone::{
    portal_step_in, portal_wire, valid_portal_record, Gate, PORTAL_OPEN_MS, PORTAL_PEER_REACH, PORTAL_REGROUND,
    PORTAL_SAY_REACH, PORTAL_STEP_GAP_MS, PORTAL_STEP_JUMP,
};
use serde_json::Value;

use crate::js::jsmath;

/// src/scenes/portalFx.js `PORTAL_MS.close`: a portal sealing this long before its end takes nobody.
pub const PORTAL_CLOSE_MS: f64 = 420.0;

/// What the host answers the pool: its frames, a pixel's place, the ground and an event's gate's ground.
pub trait PortalWorld {
    /// The world's (native) point in this scene.
    fn to_scene(&self, p: [f64; 3]) -> [f64; 3];
    /// This scene's point in the world's frame.
    fn to_wire(&self, p: [f64; 3]) -> [f64; 3];
    /// A map pixel's place as `{ pixel: { x, y }, name }`, or None (no place: the record refused).
    fn dest_of(&self, x: f64, y: f64) -> Option<Value>;
    /// The ground's height under a scene point, or None (not streamed yet, or no ground probe).
    fn ground_at(&self, p: [f64; 3]) -> Option<f64>;
    /// Whether a scene point is an event's gate's ground (always false for a pool that keeps none).
    fn off_ground(&self, p: [f64; 3]) -> bool;
}

/// One portal of the pool: its id, opener (None mine), place in the world's frame, destination, end, whether the
/// feet stood in it last frame, and whether it has found this player's ground.
#[derive(Clone, Debug, PartialEq)]
pub struct PoolGate {
    pub id: String,
    pub owner: Option<String>,
    pub native: [f64; 3],
    pub dest: Value,
    pub until: f64,
    pub was: Option<bool>,
    pub grounded: bool,
}

/// What a frame's step came to: nothing, a portal entered (its id), or one refused by the host's hold.
#[derive(Clone, Debug, PartialEq)]
pub enum PortalStep {
    None,
    Entered(String),
    Refused(String, String),
}

/// The pool's state.
#[derive(Clone, Debug, Default)]
pub struct PortalGates {
    pub gates: Vec<PoolGate>,
    seq: u64,
    last_tick: Option<f64>,
    last_feet: Option<[f64; 3]>,
}

fn across(a: [f64; 3], b: [f64; 3]) -> f64 {
    jsmath::hypot2(a[0] - b[0], a[2] - b[2])
}
/// A whole number in base 36, as JS `Number.prototype.toString(36)` writes it.
fn base36(n: f64) -> String {
    if n == 0.0 {
        return "0".into();
    }
    let (neg, mut v) = (n < 0.0, n.abs() as u64);
    let mut out = Vec::new();
    while v > 0 {
        out.push(char::from_digit((v % 36) as u32, 36).unwrap_or('0'));
        v /= 36;
    }
    if neg {
        out.push('-');
    }
    out.iter().rev().collect()
}
fn point(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
}

impl PortalGates {
    fn drop_at(&mut self, i: usize) {
        self.gates.remove(i);
    }
    /// `open(pos, dest)`: my portal at scene point `pos` to `dest`, one of mine at a time.
    pub fn open(&mut self, w: &dyn PortalWorld, now: f64, pos: [f64; 3], dest: Value) -> &PoolGate {
        self.gates.retain(|g| g.owner.is_some());
        let id = format!("{}{}", base36(now.floor()), base36(self.seq as f64));
        self.seq += 1;
        self.gates.push(PoolGate {
            id,
            owner: None,
            native: w.to_wire(pos),
            dest,
            until: now + PORTAL_OPEN_MS,
            was: None,
            grounded: true,
        });
        self.gates.last().expect("just pushed")
    }
    /// `mine()`: my portal still standing.
    pub fn mine(&self, now: f64) -> Option<&PoolGate> {
        self.gates.iter().find(|g| g.owner.is_none() && now < g.until)
    }
    /// `applyOwner(owner, raw, from)`: a peer's word of its portal, believed only whole, with a place, within
    /// PORTAL_PEER_REACH of the opener's feet `from` and off an event's gate's ground. Answers whether it stands.
    pub fn apply_owner(
        &mut self,
        w: &dyn PortalWorld,
        now: f64,
        owner: &str,
        raw: &Value,
        from: Option<[f64; 3]>,
    ) -> bool {
        let Some(from) = from else { return false };
        let Some(r) = valid_portal_record(raw) else { return false };
        let d = |i: usize| r["d"][i].as_f64().unwrap_or(f64::NAN);
        let Some(mut dest) = w.dest_of(d(0), d(1)) else { return false };
        if let Some(a) = r.get("a") {
            dest["at"] = a.clone();
        }
        let p = point(&r["p"]).unwrap_or([f64::NAN; 3]);
        if across(w.to_scene(p), from) > PORTAL_PEER_REACH || w.off_ground(w.to_scene(p)) {
            return false;
        }
        let id = r["i"].as_str().unwrap_or_default().to_string();
        let rr = r["r"].as_f64().unwrap_or(f64::NAN);
        if let Some(i) = self.gates.iter().position(|g| g.owner.as_deref() == Some(owner)) {
            let old = &mut self.gates[i];
            if now < old.until {
                if old.id != id {
                    return false;
                }
                old.until = jsmath::min(old.until, now + rr);
                return true;
            }
            self.drop_at(i);
        }
        self.gates.push(PoolGate {
            id,
            owner: Some(owner.into()),
            native: p,
            dest,
            until: now + rr,
            was: None,
            grounded: false,
        });
        true
    }
    /// `clear()`: a teardown - every portal gone (the ids' count and the last frame's moment kept).
    pub fn clear(&mut self) {
        self.gates.clear();
        self.last_feet = None;
    }
    /// `forgetSteps()`: the host's change of place.
    pub fn forget_steps(&mut self) {
        for g in &mut self.gates {
            g.was = None;
        }
        self.last_feet = None;
    }
    /// `tick(feet, { hold })`: one frame - portals run out or close on an event's ground, a peer's finds this
    /// player's ground, and the feet (None: not walking the open world) step in. `hold` the host's word on a step;
    /// "busy" refuses it silently.
    pub fn tick(
        &mut self,
        w: &dyn PortalWorld,
        now: f64,
        feet: Option<[f64; 3]>,
        hold: impl FnOnce() -> Option<String>,
    ) -> PortalStep {
        let gap = match (self.last_tick, feet, self.last_feet) {
            (Some(lt), Some(f), Some(lf)) => {
                now - lt > PORTAL_STEP_GAP_MS
                    || across(f, lf) > PORTAL_STEP_JUMP
                    || (f[1] - lf[1]).abs() > PORTAL_STEP_JUMP
            }
            _ => true,
        };
        self.last_tick = Some(now);
        self.last_feet = feet;
        if gap {
            for g in &mut self.gates {
                g.was = None;
            }
        }
        for i in (0..self.gates.len()).rev() {
            if now >= self.gates[i].until {
                self.drop_at(i);
                continue;
            }
            let at = w.to_scene(self.gates[i].native);
            if w.off_ground(at) {
                self.drop_at(i);
                continue;
            }
            let g = &mut self.gates[i];
            if !g.grounded {
                if let Some(y) = w.ground_at(at).filter(|y| y.is_finite()) {
                    if (y - at[1]).abs() <= PORTAL_REGROUND {
                        g.native = w.to_wire([at[0], y, at[2]]);
                    }
                    g.grounded = true;
                }
            }
        }
        let Some(feet) = feet else { return PortalStep::None };
        let mut entered: Option<String> = None;
        for g in &mut self.gates {
            let (inside, stepped) = portal_step_in(g.was, feet, w.to_scene(g.native));
            g.was = Some(inside);
            if entered.is_none() && stepped && now < g.until - PORTAL_CLOSE_MS {
                entered = Some(g.id.clone());
            }
        }
        let Some(id) = entered else { return PortalStep::None };
        match hold().filter(|h| !h.is_empty()) {
            Some(h) if h == "busy" => PortalStep::None,
            Some(h) => PortalStep::Refused(h, id),
            None => PortalStep::Entered(id),
        }
    }
    /// `wireRecord(near)`: my portal for my foes frame while I stand within PORTAL_SAY_REACH of it.
    pub fn wire_record(&self, w: &dyn PortalWorld, now: f64, near: Option<[f64; 3]>) -> Option<Value> {
        let g = self.mine(now)?;
        let near = near?;
        if across(w.to_scene(g.native), near) > PORTAL_SAY_REACH {
            return None;
        }
        let n = |k: &str| g.dest["pixel"][k].as_f64().unwrap_or(f64::NAN);
        let gate = Gate {
            id: g.id.clone(),
            native: g.native,
            pixel: [n("x"), n("y")],
            at: point(&g.dest["at"]),
            until: g.until,
        };
        Some(portal_wire(&gate, now))
    }
}

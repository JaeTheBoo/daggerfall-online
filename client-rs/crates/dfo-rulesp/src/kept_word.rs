//! Another character's team thrown by the town watch: `src/scenes/wagon/wagonWardenHost.js` `createWagonWarden`'s
//! `keptWord`. The cell's word about a team not mine (a park word with a throw `y` it did not have) is played from where
//! that team was drawn: from the live team where it stands on the spot thrown from, else from the cell's kept one.
//! This decides whether a throw is played, from which snapshot and for whom; the show itself (`shows.start`, the guard's
//! walk, its `alive` check) is drawn (src/scenes/wagon/wagonWardenShow.js).

use serde_json::Value;

use dfo_trades::wagon::warden::{horse_thrown_with, park_spot_of, WARDEN_SAME_NATIVES};

/// `WARDEN_SHOW_REACH`: how far from the eye a throw is played, metres.
pub const WARDEN_SHOW_REACH: f64 = 200.0;

/// What `keptWord` reads of the host: the pool's kept records, the shows, the street, the eye and the pose's frame.
pub trait KeptWordHost {
    /// The `(k, y)` of every record the pool keeps (`hcc.kept.values()`).
    fn kept(&self) -> Vec<(Value, Value)>;
    /// `shows.playing(key)`.
    fn playing(&self, key: &str) -> bool;
    /// `street()`: whether the street is up.
    fn street(&self) -> bool;
    /// `hcc.keptOwner(k)`.
    fn kept_owner(&self, k: &str) -> Value;
    /// `hcc.teamSnapshot(owner, horse)`: the team's scene point `at`, or none.
    fn team_snapshot(&self, owner: &Value, horse: bool) -> Option<[f64; 3]>;
    /// `eye()`: the camera's scene point, or none.
    fn eye(&self) -> Option<[f64; 3]>;
    /// `toWire(scene)`.
    fn to_wire(&self, at: [f64; 3]) -> [f64; 3];
}

/// The throw to play: `shows.start({ key, owners, snap, origin, landing })`.
#[derive(Clone, Debug, PartialEq)]
pub struct KeptShow {
    pub key: String,
    pub owners: Vec<Value>,
    /// The snapshot played from: its owner (the live team's id, or the kept owner) and its scene point.
    pub snap_owner: Value,
    pub snap_at: [f64; 3],
    pub origin: [f64; 3],
    pub landing: Value,
}

/// `keptWord(room, e)`: the throw to play for a word `e` about another's team, or none (a word said already, one
/// already playing, the street down, no snapshot, or drawn too far from the eye).
pub fn kept_word(host: &dyn KeptWordHost, e: &Value) -> Option<KeptShow> {
    let k = e.get("k")?.as_str()?;
    let y = e.get("y").and_then(Value::as_f64).filter(|y| y.is_finite())?;
    let r = e.get("r")?;
    if !r.get("ly").is_some_and(Value::is_array) || !r.get("w").is_some_and(Value::is_array) {
        return None;
    }
    if host.kept().iter().any(|(xk, xy)| xk.as_str() == Some(k) && xy.as_f64() == Some(y)) {
        return None; // said already
    }
    let key = format!("kept:{k}");
    if host.playing(&key) || !host.street() {
        return None;
    }
    let spot = park_spot_of(r);
    let horse = r.get("h").and_then(Value::as_array).is_some_and(|h| {
        let n = |i: usize| h.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
        horse_thrown_with(spot, Some([n(0), n(2)]))
    });
    let id = e.get("id").filter(|v| v.is_string());
    let live = id.and_then(|id| host.team_snapshot(id, horse));
    let kept = host.kept_owner(k);
    let on_spot = |at: [f64; 3]| {
        spot.is_some_and(|s| {
            let w = host.to_wire(at);
            (w[0] - s[0]).abs() <= WARDEN_SAME_NATIVES && (w[2] - s[1]).abs() <= WARDEN_SAME_NATIVES
        })
    };
    let (snap_owner, at, owners) = match (id, live) {
        (Some(id), Some(at)) if on_spot(at) => (id.clone(), at, vec![id.clone(), kept]),
        _ => (kept.clone(), host.team_snapshot(&kept, horse)?, vec![kept]),
    };
    let eye = host.eye()?;
    if ((eye[0] - at[0]).powi(2) + (eye[2] - at[2]).powi(2)).sqrt() > WARDEN_SHOW_REACH {
        return None;
    }
    Some(KeptShow { key, owners, snap_owner, snap_at: at, origin: host.to_wire(at), landing: r["ly"].clone() })
}

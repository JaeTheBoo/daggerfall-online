//! `src/scenes/gsWearHost.js`: what the player wears, told to the game server as it changes (`wear`). The server
//! judges each set on its own copy of the character; a set it refuses (`worn`) is laid back here as it holds it, with
//! one plain line. What each other player of the room wears comes down as the server holds it (`kit`).

use super::Send;
use crate::js::num;
use dfo_wire::gs::down::read_down;
use dfo_wire::gs::laws::{GS_WEAR_N_MAX, GS_WEAR_WHY};
use indexmap::IndexMap;
use serde_json::{json, Map, Value};

/// `WEAR_LOOK_MS`: how often the worn set is looked at with no change told.
pub const WEAR_LOOK_MS: f64 = 500.0;

/// A worn set: each named piece's id and its slot (`wornOf`).
pub type Worn = Vec<(String, u32)>;

/// `wearRefusedLine`: the line a refused set shows, by the server's reason.
pub fn refused_line(why: &str) -> &'static str {
    match why {
        "unheld" => "That piece is not in your pack on the server yet. Try again in a moment.",
        "hands" => "Your hands are full.",
        "forbidden" => "Your class cannot wear that.",
        _ => "That piece cannot be worn there.",
    }
}

/// `wornKey`: one string for a set and its unnamed slots.
pub fn worn_key(worn: &[(String, u32)], keep: &[u32]) -> String {
    let w: Vec<String> = worn.iter().map(|(u, s)| format!("{u}@{s}")).collect();
    let k: Vec<String> = keep.iter().map(u32::to_string).collect();
    format!("{}|{}", w.join(","), k.join(","))
}

fn worn_of(v: &Value) -> Option<Worn> {
    v.as_array()?
        .iter()
        .map(|p| {
            let a = p.as_array()?;
            Some((a.first()?.as_str()?.to_string(), a.get(1)?.as_u64()? as u32))
        })
        .collect()
}

/// What the wear host tells the game.
#[derive(Debug, Clone, PartialEq)]
pub enum WearEvent {
    /// The server refused the latest set: this line is shown (`setMidScreenText`), its set laid back already.
    Refused(&'static str),
}

/// What the page wears now, read when the host looks.
pub struct WearNow<'a> {
    /// The page's clock, ms.
    pub now: f64,
    /// `(wornOf(entity), unnamedSlots(entity))`.
    pub look: &'a dyn Fn() -> (Worn, Vec<u32>),
}

/// The wear host for one socket.
#[derive(Debug, Clone)]
pub struct WearHost {
    live: bool,
    q: f64,
    sent_key: Option<String>,
    dirty: bool,
    looked_at: f64,
    kits: IndexMap<String, Vec<Value>>,
}

impl Default for WearHost {
    fn default() -> Self {
        Self::new()
    }
}

impl WearHost {
    /// A host that tells nothing yet.
    pub fn new() -> Self {
        Self {
            live: false,
            q: 0.0,
            sent_key: None,
            dirty: false,
            looked_at: f64::NEG_INFINITY,
            kits: IndexMap::new(),
        }
    }
    /// The last wear's number the server took.
    pub fn q(&self) -> f64 {
        self.q
    }
    /// What the server holds each other player of the room wears, by relay id: the app dresses each peer's look in
    /// it (`dressedLook`).
    pub fn kits(&self) -> &IndexMap<String, Vec<Value>> {
        &self.kits
    }

    /// The player's equipment changed (`addEquipChangeListener`).
    pub fn equip_changed(&mut self) {
        self.dirty = true;
    }

    /// A welcome: the set is told afresh.
    pub fn welcome(&mut self) {
        self.live = true;
        self.sent_key = None;
        self.dirty = true;
        self.kits.clear();
    }
    /// The socket closed or left the room.
    pub fn stop(&mut self) {
        self.live = false;
        self.kits.clear();
    }

    /// Each pump: the set told when it differs from the one told last.
    pub fn pump(&mut self, at: &WearNow, send: Send) {
        if !self.live || (!self.dirty && at.now - self.looked_at < WEAR_LOOK_MS) {
            return;
        }
        self.dirty = false;
        self.looked_at = at.now;
        let (worn, keep) = (at.look)();
        let key = worn_key(&worn, &keep);
        if self.sent_key.as_ref() == Some(&key) {
            return;
        }
        let n = (self.q % GS_WEAR_N_MAX) + 1.0;
        let mut f = Map::new();
        f.insert("t".into(), json!("wear"));
        f.insert("q".into(), num(n));
        f.insert(
            "worn".into(),
            json!(worn.iter().map(|(u, s)| json!([u, s])).collect::<Vec<_>>()),
        );
        if !keep.is_empty() {
            f.insert("x".into(), json!(keep));
        }
        if !send(&Value::Object(f)) {
            return;
        }
        self.q = n;
        self.sent_key = Some(key);
    }

    /// The server's answer to a set: a refusal of the latest one lays the server's set back through `lay`, which
    /// answers what the player wears after it.
    pub fn worn(
        &mut self,
        frame: &Value,
        lay: impl FnOnce(&Worn) -> (Worn, Vec<u32>),
    ) -> Option<WearEvent> {
        if read_down(frame) != Some(true) || frame.get("ok").and_then(Value::as_f64) == Some(1.0) {
            return None;
        }
        if frame.get("q").and_then(Value::as_f64) != Some(self.q) {
            return None;
        }
        let worn = worn_of(frame.get("worn")?)?;
        let why = frame
            .get("why")
            .and_then(Value::as_u64)
            .and_then(|i| GS_WEAR_WHY.get(i as usize))?;
        let (now, keep) = lay(&worn);
        self.sent_key = Some(worn_key(&now, &keep));
        Some(WearEvent::Refused(refused_line(why)))
    }

    /// What the server holds other players of the room wear.
    ///
    /// shortcut: rows are kept as the frame carries them, where the JS drops a row wire.js validLookItem refuses;
    /// upgrade when dfo-wire exposes that law.
    pub fn kit(&mut self, frame: &Value) {
        if read_down(frame) != Some(true) {
            return;
        }
        for e in frame
            .get("k")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let (Some(id), Some(items)) = (e.get(0).and_then(Value::as_str), e.get(1)) else {
                continue;
            };
            match items.as_array() {
                Some(rows) => {
                    self.kits.insert(id.to_string(), rows.clone());
                }
                None => {
                    self.kits.shift_remove(id);
                }
            }
        }
    }
}

//! `src/scenes/gsFoesHost.js`: the server's dungeon foes. A server whose welcome says it runs the foes streams them
//! (`foes`, every GS_FOES_MS) under the owner GS_FOE_OWNER, which the dungeon stands as a room host's stream; while
//! it does, the dungeon steps none of its own and takes no relay foes frame. A blow of this player's on a layout foe
//! or a rest's encounter goes up as `hit` (the server rolls it), a companion's as `ally`, a rest's ask as `rest`. The
//! server's verdicts (`blow`), its foes' blows at this player (`harm`) and a calmed foe (`calm`) come down.

use super::{centimetres, Send};
use dfo_wire::gs::down::read_down;
use dfo_wire::gs::{GS_HIT_DMG_MAX, GS_HIT_KINDS};
use serde_json::{json, Map, Value};

pub use dfo_wire::gs::{GS_FOES_MS, GS_FOE_OWNER};

/// What the foes host tells the game.
#[derive(Debug, Clone, PartialEq)]
pub enum FoesEvent {
    /// The dungeon's authority over its own foes is off while the server runs them (`setDungeonAuthority(false)`).
    AuthorityOff,
    /// The layout foe at this index is the server's (`serverOwnsFoe`): no revenant of the page's own, no fate.
    OwnFoe(usize),
    /// The stream's frame, stood as a room host's under GS_FOE_OWNER (`adoptGsMarks`, `applyDungeonFoes`).
    Apply(Value),
    /// A foe this player's language check calmed: the HUD says so (`calmLine(m, s)`).
    Calm {
        /// The foe's kind.
        m: u32,
        /// The language skill.
        s: u32,
    },
    /// A foe's blow at this player the server rolled, to land once in the dungeon (`servedFoeBlow`); a spell's lands
    /// by [`super::magic::landing`]. The game answers whether it landed.
    Harm(Value),
    /// The server's verdict on this player's swing, played as its hit or miss (`landServedBlow`).
    Blow(Value),
}

/// How a blow the session would send the relay's host goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitRoute {
    /// To the relay, as without a server.
    Relay,
    /// Taken here: whether it is done (sent, or dropped on purpose).
    Taken(bool),
}

/// A companion as an `ally` frame reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Companion {
    /// It is dead.
    pub dead: bool,
    /// Its feet, when it has a body.
    pub feet: Option<[f64; 3]>,
    /// Its species, when whole.
    pub mobile_type: Option<f64>,
}

fn int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|n| n.fract() == 0.0)
}
fn is1(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64) == Some(1.0)
}
fn nullish(v: Option<&Value>) -> bool {
    v.is_none_or(Value::is_null)
}

fn own_blow(b: &Value) -> bool {
    b.is_object()
        && int(b.get("i")).is_some()
        && !is1(b.get("own"))
        && ["nv", "al", "fb", "cs"].iter().all(|k| nullish(b.get(*k)))
}
/// `layoutBlow`: a blow of this player's own hand on a layout foe by its index.
pub fn layout_blow(b: &Value) -> bool {
    own_blow(b) && int(b.get("i")).is_some_and(|i| i >= 0.0) && !is1(b.get("xs"))
}
/// `encounterBlow`: one on a rest's encounter by the room's number for it, from 1.
pub fn encounter_blow(b: &Value) -> bool {
    own_blow(b) && int(b.get("i")).is_some_and(|i| i >= 1.0) && is1(b.get("xs"))
}
fn room_blow(b: &Value) -> bool {
    let Some(i) = int(b.get("i")) else {
        return false;
    };
    b.is_object()
        && !is1(b.get("own"))
        && if is1(b.get("xs")) {
            i >= 1.0
        } else {
            i >= 0.0 && nullish(b.get("xs"))
        }
}
/// `allyBlow`: a companion's blow, naming it by its number on this player's lane.
pub fn ally_blow(b: &Value) -> bool {
    room_blow(b) && is1(b.get("al")) && int(b.get("ac")).is_some()
}
/// `corpseSpell`: a spell at a dead foe's body, which the server has nothing to land on.
pub fn corpse_spell(b: &Value) -> bool {
    room_blow(b) && is1(b.get("cs"))
}

/// `gsHitOf`: the server's `hit` frame for a blow, or None for a kind it takes none of.
pub fn hit_of(b: &Value) -> Option<Value> {
    let kind = match b.get("kind") {
        None | Some(Value::Null) => "melee",
        Some(Value::String(k)) => k.as_str(),
        _ => return None,
    };
    if !GS_HIT_KINDS.contains(&kind) {
        return None;
    }
    let mut f = Map::new();
    f.insert("t".into(), json!("hit"));
    f.insert("i".into(), b.get("i").cloned().unwrap_or(Value::Null));
    f.insert("kind".into(), json!(kind));
    if kind != "melee" {
        let dmg = b
            .get("dmg")
            .and_then(Value::as_f64)
            .filter(|d| d.is_finite() && *d > 0.0);
        f.insert(
            "dmg".into(),
            crate::js::num(dmg.map_or(0.0, |d| d.min(GS_HIT_DMG_MAX))),
        );
    }
    if is1(b.get("xs")) {
        f.insert("xs".into(), json!(1));
    }
    Some(Value::Object(f))
}

/// `gsAllyOf`: the `ally` frame for a companion's blow, or None when this page stands no such companion.
pub fn ally_of(b: &Value, companion: Option<&Companion>) -> Option<Value> {
    let c = companion.filter(|c| !c.dead)?;
    let feet = c.feet?;
    let m = c.mobile_type.filter(|m| m.fract() == 0.0)?;
    let mut f = Map::new();
    f.insert("t".into(), json!("ally"));
    f.insert("i".into(), b.get("i").cloned().unwrap_or(Value::Null));
    // JSON.stringify leaves out an `ac` the blow lacks
    if let Some(ac) = b.get("ac") {
        f.insert("n".into(), ac.clone());
    }
    f.insert("m".into(), crate::js::num(m));
    f.insert(
        "f".into(),
        json!(feet.map(|x| crate::js::num(centimetres(x)))),
    );
    if is1(b.get("xs")) {
        f.insert("xs".into(), json!(1));
    }
    Some(Value::Object(f))
}

/// The foes host for one socket.
#[derive(Debug, Clone, Default)]
pub struct FoesHost {
    live: bool,
    layout: f64,
}

impl FoesHost {
    /// A host whose server runs no foes yet.
    pub fn new() -> Self {
        Self::default()
    }
    /// The server runs this room's foes.
    pub fn live(&self) -> bool {
        self.live
    }
    /// The layout's count as the last full frame said it.
    pub fn layout(&self) -> f64 {
        self.layout
    }

    /// The welcome's word: the server runs this room's foes, or not.
    pub fn welcome(&mut self, on: bool) -> Option<FoesEvent> {
        self.live = on;
        on.then_some(FoesEvent::AuthorityOff)
    }

    /// One `foes` frame's data (the led host's records taken out), stood as a room host's stream: the layout foes it
    /// names under this page's own run are the server's first.
    pub fn apply(
        &mut self,
        data: &Value,
        in_dungeon: bool,
        layout_foes: Option<f64>,
    ) -> Vec<FoesEvent> {
        if !self.live || !in_dungeon || !(data.is_object() || data.is_array()) {
            return Vec::new();
        }
        if let Some(lc) = int(data.get("lc")) {
            self.layout = lc;
        }
        // under the server's count and this page's own run: past its run the page's slot is a quest's foe or a summon
        let run = self.layout.min(layout_foes.unwrap_or(self.layout));
        let mut out = Vec::new();
        for r in data
            .get("f")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(i) = r.get("i").and_then(Value::as_f64) {
                if i < run && i >= 0.0 && i.fract() == 0.0 {
                    out.push(FoesEvent::OwnFoe(i as usize));
                }
            }
        }
        out.push(FoesEvent::Apply(data.clone()));
        out
    }

    /// One `calm` frame.
    pub fn calm(&self, frame: &Value, in_dungeon: bool) -> Option<FoesEvent> {
        if !self.live || !in_dungeon || read_down(frame) != Some(true) {
            return None;
        }
        let u = |k: &str| frame.get(k).and_then(Value::as_u64).unwrap_or(0) as u32;
        Some(FoesEvent::Calm {
            m: u("m"),
            s: u("s"),
        })
    }

    /// One `harm` frame, for the dungeon to land once.
    pub fn harm(&self, frame: &Value, in_dungeon: bool) -> Option<FoesEvent> {
        (self.live && in_dungeon && read_down(frame) == Some(true))
            .then(|| FoesEvent::Harm(frame.clone()))
    }

    /// One `blow` frame: the server's verdict on this player's swing.
    pub fn blow(&self, frame: &Value, in_dungeon: bool) -> Option<FoesEvent> {
        (self.live && in_dungeon && read_down(frame) == Some(true))
            .then(|| FoesEvent::Blow(frame.clone()))
    }

    /// A blow the session would send the relay's host (`relay.sendHit`): to the server while it runs the foes.
    /// `companion` is the companion an ally blow names (`ac`), when the page stands it.
    pub fn route_hit(
        &self,
        data: &Value,
        in_dungeon: bool,
        companion: Option<&Companion>,
        send: Send,
    ) -> HitRoute {
        if !self.live || !in_dungeon {
            return HitRoute::Relay;
        }
        if ally_blow(data) {
            return HitRoute::Taken(ally_of(data, companion).is_none_or(|f| send(&f)));
        }
        if corpse_spell(data) {
            return HitRoute::Taken(true);
        }
        if !(layout_blow(data) || encounter_blow(data)) {
            return HitRoute::Relay;
        }
        // an arrow's shot and a spell's cast went up as they were loosed
        if matches!(
            data.get("kind").and_then(Value::as_str),
            Some("arrow" | "spell")
        ) {
            return HitRoute::Taken(true);
        }
        HitRoute::Taken(hit_of(data).is_some_and(|h| send(&h)))
    }

    /// An act the session would send the relay (`relay.sendAct`): a rest's ask goes up whole as `rest`.
    pub fn route_act(&self, data: &Value, in_dungeon: bool, send: Send) -> HitRoute {
        match data.get("rs").filter(|r| !r.is_null()) {
            Some(rs) if self.live && in_dungeon => {
                HitRoute::Taken(send(&json!({"t": "rest", "rs": rs})))
            }
            _ => HitRoute::Relay,
        }
    }

    /// The socket closed or left the room: the dungeon steps its own foes again.
    pub fn stop(&mut self) {
        self.live = false;
    }
}

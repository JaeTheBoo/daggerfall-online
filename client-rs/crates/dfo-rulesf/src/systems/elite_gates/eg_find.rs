//! A Weir Key's find on an elite foe's death, and the faces it leaves on bodies (`src/systems/eliteGates/egFind.js`
//! registerEgFind's find, egFindPlace, EG_FIND_HANDLER; `src/systems/eliteGates/weirKey.js` throwWeirKeyFace,
//! weirKeysLying and the visit door setWeirKeyFacesHere). The account service decides the find (its `find` answer);
//! the page asks once a body and shows the key it answered. dfo-events `elite::spire` holds the find's test
//! (`eg_find_asks`), its words, the dungeon tier and the pack's restack, which takes `WeirKeyFaces::lying` as the
//! faces out of the pack. src/systems/eliteGates/weirKey.js's WEIR_KEY_ROW is the template row (dfo-events WEIR_KEY_LAW_ROW plus its name
//! and picture: drawing). The death handler's and the use handler's registrations are the host's.

use std::collections::HashSet;
use std::hash::Hash;

use serde_json::Value;

use dfo_events::elite::spire::eg_find_asks;

/// `EG_FIND_HANDLER`: the death handler's name.
pub const EG_FIND_HANDLER: &str = "eg-find";

/// `egFindPlace(mode, modes)`: in a dungeon, its tier and the visit (the dungeon's context, new at every entry);
/// None anywhere else. `dungeon` is the dungeon's tier and visit when the world's modes hold one.
pub fn eg_find_place<V>(mode: Option<&str>, dungeon: Option<(Option<String>, V)>) -> Option<(Option<String>, V)> {
    if mode == Some("dungeon") {
        dungeon
    } else {
        None
    }
}

/// `death(entity, by)`: the owner's half asks only for its own kills (`by` none, or this client).
pub fn death_is_mine(by: Option<&str>, self_id: Option<&str>) -> bool {
    by.is_none() || by == self_id
}

/// A body's find: the bodies asked for (each once).
#[derive(Clone, Debug)]
pub struct EgFind<E> {
    asked: HashSet<E>,
}

impl<E> Default for EgFind<E> {
    fn default() -> Self {
        EgFind { asked: HashSet::new() }
    }
}

impl<E: Eq + Hash + Clone> EgFind<E> {
    /// Whether to ask the service for `entity`'s find (and the tier to ask with): an elite foe, in a dungeon of a tier,
    /// online, never asked before. Marks it asked.
    pub fn ask_for(&mut self, entity: &E, elite_foe: bool, tier: Option<&str>, online: bool) -> Option<String> {
        let tier = tier?;
        if !eg_find_asks(elite_foe, Some(tier), online) || self.asked.contains(entity) {
            return None;
        }
        self.asked.insert(entity.clone());
        Some(tier.into())
    }
}

/// The service's answer (None: the ask threw): `{ ok, data: { found, keys } }`. A find answers the account's balance of
/// keys and whether its face lies on the body (false: a room's body, or the player stands in another visit now: the
/// pack takes it). The JS compares the visits by identity; `V` compares by value, so the host hands a value unique
/// to each entry (an entry counter, never the dungeon's name), or two entries of one dungeon read as one visit.
pub fn eg_find_answered<V: PartialEq>(
    a: Option<&Value>,
    room: bool,
    asked_in: Option<&V>,
    here: Option<&V>,
) -> Option<(bool, f64)> {
    let a = a?;
    if !dfo_items::js::truthy(a.get("ok")) {
        return None;
    }
    let d = a.get("data")?;
    if d.get("found") != Some(&Value::Bool(true)) {
        return None;
    }
    let keys =
        d.get("keys").and_then(Value::as_f64).filter(|k| k.fract() == 0.0 && k.abs() <= 9_007_199_254_740_991.0)?;
    Some((!room && here == asked_in, keys))
}

/// One face lying on a body: the body, the face's own id, and the visit it was thrown in.
#[derive(Clone, Debug, PartialEq)]
struct Face<B, V> {
    body: B,
    face: u64,
    at: Option<V>,
}

/// The faces thrown onto bodies (src/systems/eliteGates/weirKey.js `_lying`). `here` is the visit door: None away from a dungeon (and with
/// no door, every stay is one visit: hand `Some` of one constant). A visit is unique to its entry, as in
/// [`eg_find_answered`].
#[derive(Clone, Debug)]
pub struct WeirKeyFaces<B, V> {
    lying: Vec<Face<B, V>>,
}

impl<B, V> Default for WeirKeyFaces<B, V> {
    fn default() -> Self {
        WeirKeyFaces { lying: Vec::new() }
    }
}

impl<B: PartialEq + Clone, V: PartialEq + Clone> WeirKeyFaces<B, V> {
    /// `throwWeirKeyFace(list)`: face `face` (one key) thrown onto `body`'s items, in the visit `here`.
    pub fn throw(&mut self, body: B, face: u64, here: Option<V>) {
        self.lying.push(Face { body, face, at: here });
    }

    /// `setWeirKeyFacesHere(null)` and the load's fold: no face is kept as lying.
    pub fn clear(&mut self) {
        self.lying.clear();
    }

    /// `weirKeysLying()`: how many keys the faces still on bodies show. Away (`here` None), every face is taken off its
    /// body (`take`) and none lies; else the faces of another visit are taken off, and a face no longer on its body
    /// (`holds`) leaves the count.
    pub fn lying(&mut self, here: Option<&V>, holds: impl Fn(&B, u64) -> bool, mut take: impl FnMut(&B, u64)) -> f64 {
        let Some(here) = here else {
            for f in self.lying.iter().rev() {
                take(&f.body, f.face);
            }
            self.lying.clear();
            return 0.0;
        };
        let mut i = self.lying.len();
        while i > 0 {
            i -= 1;
            if self.lying[i].at.as_ref() != Some(here) {
                let f = self.lying.remove(i);
                take(&f.body, f.face);
            }
        }
        self.lying.retain(|f| holds(&f.body, f.face));
        self.lying.len() as f64
    }
}

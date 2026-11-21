//! The net's cast in the streaming world: src/scenes/fishHost.js `fishKind`'s `looseNodesOf` (HELM-NET: no cast while
//! the hands are the ship's; SHORE-CAST: the cast's own point over water the feet would swim in; HIGH-CAST: no higher
//! than CAST_OVER_WATER_M over the water's surface; the cast's key minted anew at a new pixel, a new day, or once its
//! haul is asked) and its `answered` (the act heard by the quests, the species into the gathered log once, a trophy
//! once).
//!
//! Ported elsewhere and used here: castAt, castOverWater, haulId and haulKey (dfo-seats `fish`), speciesOfHaul
//! (dfo-rulesg `haul_species`), parseNodeKey (dfo-trades `professions::ground`). The host answers the foraging checks
//! (`has_net`: foragingToolIn; `in_water`: the net's water, actChecksRefusal(['water'])), and on `Answered` calls
//! src/systems/questlines/qlActs.js noteAct (`crate::acts::ActHub::note_act`), src/systems/hunt/gatheredLog.js
//! noteGathered (dfo-trades `hunt::trophies::GatheredLog::note`) and its own `trophy`.

use std::collections::{HashMap, HashSet};

use dfo_rulesg::haul_species::species_of_haul;
use dfo_seats::fish::{cast_at, cast_over_water, haul_id, haul_key};
use dfo_trades::professions::ground::{parse_node_key, NodeKey};
use dfo_worldrules::fish::Species;

/// `CAST_REACH_M`: the cast is reached from this far.
pub const CAST_REACH_M: f64 = 6.0;

/// What looseNodesOf asks of the host and the act this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CastAsk {
    /// The player is in a dungeon.
    pub dungeon: bool,
    /// HELM-NET: `host.busy()` - the helm, the guns laid, a boarding.
    pub busy: bool,
    /// `foragingToolIn(entity, FishingNet)`: a net in the pack, not broken.
    pub has_net: bool,
    /// The net's water (`actChecksRefusal(['water'])` passes).
    pub in_water: bool,
    /// The net is thrown: an act of this kind live, not done or cancelled, past its wind.
    pub acting: bool,
    /// SHORE-CAST: `host.waterAt(cast)` - None where the host has no such read, Some(None) for ground not built.
    pub water_at: Option<Option<bool>>,
    /// HIGH-CAST: `host.waterY(cast)` - None where the host has no such read, Some(None) for ground not built.
    pub water_y: Option<Option<f64>>,
    pub eye_pos: [f64; 3],
    pub eye_dir: [f64; 3],
    /// `host.pixel()`.
    pub pixel: Option<(f64, f64)>,
    /// `host.day()`.
    pub day: f64,
}

/// The cast that stands: its key and its point.
#[derive(Clone, Debug, PartialEq)]
pub struct LooseCast {
    pub key: String,
    pub at: [f64; 3],
}

impl LooseCast {
    /// The node's lift (0), reach and `yields` (the look itself stands it), as looseNodesOf hands them.
    pub const LIFT: f64 = 0.0;
    pub const YIELDS: bool = true;
}

/// A haul the service answered (`answered(d, toast)`), as the host acts on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Answered {
    /// noteAct's kind: every answered haul is a catch.
    pub act: &'static str,
    /// noteGathered('fish', template, day), once a haul.
    pub gathered: Option<(f64, f64)>,
    /// A trophy to put in the pack (the host's `trophy(species, d)`; `trophy_line` when it took).
    pub trophy: Option<&'static Species>,
}

/// The toast when the host put the trophy in the pack.
pub fn trophy_line(species: &Species) -> String {
    format!("A trophy {}. It is in your pack.", species.item_name)
}

#[derive(Clone, Debug, PartialEq)]
struct Cast {
    key: String,
    x: f64,
    y: f64,
    day: f64,
}

/// One fishKind's state.
#[derive(Clone, Debug, Default)]
pub struct FishCast {
    cast: Option<Cast>,
    trophied: HashSet<String>,
    logged: HashSet<String>,
    /// The climate each cast was made on, by key (the kind's `start` sets it).
    pub climates: HashMap<String, f64>,
}

impl FishCast {
    pub fn new() -> Self {
        Self::default()
    }

    /// `castNow()`: the cast's key now, minted anew where it must be.
    fn cast_now(
        &mut self,
        pixel: Option<(f64, f64)>,
        day: f64,
        taken: &dyn Fn(&str) -> bool,
        counting: &dyn Fn(&str) -> bool,
        rand: &mut dyn FnMut() -> f64,
    ) -> Option<String> {
        let (x, y) = pixel?;
        let stale = match &self.cast {
            None => true,
            Some(c) => c.x != x || c.y != y || c.day != day || taken(&c.key) || counting(&c.key),
        };
        if stale {
            let id = haul_id(&mut *rand);
            self.cast = Some(Cast { key: haul_key(x, y, day, &id), x, y, day });
        }
        self.cast.as_ref().map(|c| c.key.clone())
    }

    /// `looseNodesOf({ entity, dungeon })`: the cast ahead of the look, or none. `taken` and `counting` are the book's
    /// for the fish; `rand` the host's draws (a new key's twelve digits).
    pub fn loose_node(
        &mut self,
        a: &CastAsk,
        taken: &dyn Fn(&str) -> bool,
        counting: &dyn Fn(&str) -> bool,
        rand: &mut dyn FnMut() -> f64,
    ) -> Option<LooseCast> {
        if a.dungeon || a.busy || !a.has_net || !a.in_water {
            return None;
        }
        let at = cast_at(a.eye_pos, a.eye_dir);
        if !a.acting && a.water_at == Some(Some(false)) {
            return None;
        }
        if !a.acting && a.water_y.is_some_and(|y| cast_over_water(at, y)) {
            return None;
        }
        let key = self.cast_now(a.pixel, a.day, taken, counting, rand)?;
        Some(LooseCast { key, at })
    }

    /// `climateOf(key)`: the climate a haul was cast on, else its key's pixel's (`climate_at`).
    fn climate_of(&self, key: &str, climate_at: &dyn Fn(f64, f64) -> Option<f64>) -> Option<f64> {
        if let Some(&c) = self.climates.get(key) {
            return Some(c);
        }
        match parse_node_key(key) {
            Some(NodeKey::Haul { x, y, .. }) => climate_at(x, y),
            _ => None,
        }
    }

    /// `answered(d, toast)`: `node` the haul's key (None where the answer names none), `trophy` whether it carries
    /// one; `climate_at` the host's climateAt; `now_ms` the clock (a key that names no day logs on today's).
    pub fn answered(
        &mut self,
        node: Option<&str>,
        trophy: bool,
        climate_at: &dyn Fn(f64, f64) -> Option<f64>,
        now_ms: f64,
    ) -> Answered {
        let species = |s: &Self, key: &str| species_of_haul(key, s.climate_of(key, climate_at).unwrap_or(0.0));
        let mut out = Answered { act: "fish-caught", gathered: None, trophy: None };
        if let Some(key) = node.filter(|k| !k.is_empty()) {
            if self.logged.insert(key.to_string()) {
                if let Some(kind) = species(self, key) {
                    let day = match parse_node_key(key) {
                        Some(NodeKey::Body { day, .. })
                        | Some(NodeKey::Haul { day, .. })
                        | Some(NodeKey::Dvein { day, .. })
                        | Some(NodeKey::Node { day, .. }) => day,
                        None => (now_ms / 86_400_000.0).floor(),
                    };
                    out.gathered = Some((kind.template_index, day));
                }
            }
        }
        // the trophies are kept by the answer's key, a missing one apart from any string (a JS Set's null)
        let mark = node.map_or_else(|| "\0null".to_string(), |k| format!("s{k}"));
        if !trophy || !self.trophied.insert(mark) {
            return out;
        }
        // String(key): a haul with no key draws as "null"
        out.trophy = species(self, node.unwrap_or("null"));
        out
    }
}

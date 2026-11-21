//! Port of src/scenes/naval/passageBerths.js: a berth's booked ship. Which harbour ship a player on foot could book
//! passage on (moored, friendly, a passenger's hull, the look's ray on her hull), her word as the look comes onto her,
//! where her boat is placed when the passage is booked, and the booked ships every player lets go that day.
//!
//! The naval host's sea and harbours come in as plain rows. Minting her deed (`mintDeed` at `prizeDeedValue`) and
//! launching her boat (Come Sail Away's `LaunchFromDeed`) stay the host's: [`charter_plan`] answers where and how.

use dfo_sea::ballistics::{segment_box_entry, OrientedBox};
use dfo_sea::helm::forward_of_yaw;
use dfo_sea::wire::NAVAL_WIRE_GONE;
use dfo_society::town_js::hypot;
use dfo_sysb::naval::passage::{PASSAGE_HULLS, PASSAGE_RAY_M};
use dfo_sysb::naval::ship_life::alongside;
use std::collections::HashSet;

/// `shipLife.js` BERTH_SNAP_M: a ship this near a berth lies at it (m).
pub const BERTH_SNAP_M: f64 = 18.0;
/// `shipLife.js` BERTH_WAY: under this way she lies still (m/s).
pub const BERTH_WAY: f64 = 3.0;

/// A ship's errand as the sea entry carries it (`ship.errand`).
#[derive(Clone, Debug, PartialEq)]
pub struct Errand {
    pub kind: String,
    pub harbour: String,
    pub berth: usize,
}

/// One of the naval host's sea entries, as far as a passage reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct SeaEntry {
    pub id: String,
    /// Another player stands her (`e.owner`).
    pub owner: bool,
    /// The harbour she is of (`e.fromHarbour`), none for another's copy.
    pub from_harbour: Option<String>,
    pub liner: bool,
    pub prize: bool,
    pub retiring: bool,
    pub hull: i64,
    pub variant: i64,
    pub errand: Option<Errand>,
    pub speed: Option<f64>,
    pub pos: [f64; 3],
    pub seed: Option<i64>,
    pub name: Option<String>,
    /// `host.stanceOf(ship).friendly`.
    pub friendly: bool,
    /// `host.hullBox(e.boat)`, none without a boat.
    pub hull_box: Option<OrientedBox>,
}

/// A harbour's berth: its place on the quay (`[x, z]`), the quay's outward normal and her heading there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Berth {
    pub pos: [f64; 2],
    pub normal: [f64; 2],
    pub yaw: f64,
}

/// A harbour the host stands: its key, its berths and its own hull size.
#[derive(Clone, Debug, PartialEq)]
pub struct HarbourBerths {
    pub key: String,
    pub berths: Vec<Berth>,
    pub hull: i64,
}

/// `mooredAt(e)`: her own errand's berth, else (another's copy carries no errand) the berth of a harbour she lies
/// still at: within BERTH_SNAP_M, under BERTH_WAY.
pub fn moored_at(e: &SeaEntry, harbours: &[HarbourBerths]) -> Option<(String, usize)> {
    if let Some(r) = e.errand.as_ref().filter(|r| r.kind == "moored") {
        return e.from_harbour.as_ref().map(|_| (r.harbour.clone(), r.berth));
    }
    if !e.owner || e.errand.is_some() || e.speed.unwrap_or(0.0) >= BERTH_WAY {
        return None;
    }
    for h in harbours {
        for (i, b) in h.berths.iter().enumerate() {
            if hypot(b.pos[0] - e.pos[0], b.pos[1] - e.pos[2]) <= BERTH_SNAP_M {
                return Some((h.key.clone(), i));
            }
        }
    }
    None
}

/// `passageShip()`: the index of the ship the look's ray (`origin`, `dir`) strikes first within PASSAGE_RAY_M of
/// those a passenger could book: a harbour's own, moored, friendly, of a passenger's hull that `crosses` a sea under
/// this helm. The host answers none itself at a helm, in a boarding, with the switch off or no passage door.
pub fn passage_ship(
    origin: [f64; 3],
    dir: [f64; 3],
    sea: &[SeaEntry],
    harbours: &[HarbourBerths],
    crosses: Option<&dyn Fn(i64) -> bool>,
) -> Option<usize> {
    let b =
        [origin[0] + dir[0] * PASSAGE_RAY_M, origin[1] + dir[1] * PASSAGE_RAY_M, origin[2] + dir[2] * PASSAGE_RAY_M];
    let mut best = None;
    let mut best_t = f64::INFINITY;
    for (k, e) in sea.iter().enumerate() {
        if e.liner || e.prize || e.retiring || !PASSAGE_HULLS.contains(&e.hull) || !e.friendly {
            continue;
        }
        if moored_at(e, harbours).is_none() || crosses.is_some_and(|c| !c(e.hull)) {
            continue;
        }
        let t = e.hull_box.as_ref().and_then(|bx| segment_box_entry(origin, b, bx, 0.0)).map(|h| h.0);
        if let Some(t) = t.filter(|t| *t < best_t) {
            best = Some(k);
            best_t = t;
        }
    }
    best
}

/// Where her boat is placed when the passage is booked: alongside her berth on the sea's face, heading her berth's way;
/// her deed is the host's to mint (her hull, her variant) at her worth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharterPlan {
    pub pos: [f64; 3],
    pub forward: [f64; 3],
    pub hull: i64,
    pub variant: i64,
}

/// `charter(id, record)`'s placing: none where she is gone or lies at no berth. The host launches the boat, writes
/// `charter` on it and marks it never packable.
pub fn charter_plan(e: &SeaEntry, harbours: &[HarbourBerths], sea_y: f64) -> Option<CharterPlan> {
    let (key, i) = moored_at(e, harbours)?;
    let h = harbours.iter().find(|h| h.key == key)?;
    let b = h.berths.get(i)?;
    let at = alongside(b.pos, b.normal, e.hull, h.hull);
    Some(CharterPlan { pos: [at[0], sea_y, at[1]], forward: forward_of_yaw(b.yaw), hull: e.hull, variant: e.variant })
}

/// What the host does when a booked voyage is under way (`charterSailed`): adopt her where another stands her, mark
/// her seed departed from her harbour today, and let her go from the sea without sinking.
#[derive(Clone, Debug, PartialEq)]
pub struct Sailed {
    pub adopt: bool,
    pub departed_from: Option<String>,
    pub seed: Option<i64>,
}

/// The passage seam's state: the ship whose word was said, and the booked ships every player lets go.
#[derive(Default)]
pub struct PassageBerths {
    said_hint: Option<String>,
    gone: HashSet<i64>,
    said: Vec<i64>,
}

impl PassageBerths {
    /// `passageHint()`: her name's word (once a ship) as the look comes onto her; `ship` is the passage ship's entry.
    /// Answers `Some(name)` to say `passageHintText(name)` for 3 s.
    pub fn hint(&mut self, ship: Option<&SeaEntry>) -> Option<Option<String>> {
        let out = ship.filter(|e| self.said_hint.as_deref() != Some(e.id.as_str())).map(|e| e.name.clone());
        self.said_hint = ship.map(|e| e.id.clone());
        out
    }

    /// `charterSailed(id)`: the voyage under way; her seed noted gone for every player.
    pub fn charter_sailed(&mut self, e: &SeaEntry, harbours: &[HarbourBerths]) -> Sailed {
        let m = moored_at(e, harbours);
        let departed_from = e.from_harbour.clone().or(m.map(|m| m.0));
        if let Some(seed) = e.seed {
            self.note_gone(seed);
        }
        Sailed { adopt: e.owner, departed_from, seed: e.seed }
    }

    /// `noteGone(seed)`: a booked ship let go; answers whether she is new to the list (the host retires every
    /// entry of that seed still standing).
    pub fn note_gone(&mut self, seed: i64) -> bool {
        if !self.gone.insert(seed) {
            return false;
        }
        self.said.push(seed);
        let cut = self.said.len().saturating_sub(NAVAL_WIRE_GONE);
        self.said.drain(..cut);
        true
    }

    pub fn gone_seed(&self, seed: i64) -> bool {
        self.gone.contains(&seed)
    }

    /// The last NAVAL_WIRE_GONE let go, said on in my word.
    pub fn gone_said(&self) -> &[i64] {
        &self.said
    }

    /// `hearGone(seeds)`: another's word; answers the seeds new to the list.
    pub fn hear_gone(&mut self, seeds: &[i64]) -> Vec<i64> {
        seeds.iter().copied().filter(|s| self.note_gone(*s)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str) -> SeaEntry {
        SeaEntry {
            id: id.into(),
            owner: false,
            from_harbour: Some("port:1".into()),
            liner: false,
            prize: false,
            retiring: false,
            hull: 2,
            variant: 0,
            errand: Some(Errand { kind: "moored".into(), harbour: "port:1".into(), berth: 0 }),
            speed: Some(0.0),
            pos: [10.0, 0.0, 0.0],
            seed: Some(7),
            name: Some("Gull".into()),
            friendly: true,
            hull_box: Some(OrientedBox {
                c: [10.0, 0.0, 0.0],
                ax: [1.0, 0.0, 0.0],
                ay: [0.0, 1.0, 0.0],
                az: [0.0, 0.0, 1.0],
                h: [2.0, 2.0, 6.0],
            }),
        }
    }

    fn harbour() -> Vec<HarbourBerths> {
        vec![HarbourBerths {
            key: "port:1".into(),
            berths: vec![Berth { pos: [10.0, 0.0], normal: [1.0, 0.0], yaw: 0.0 }],
            hull: 4,
        }]
    }

    #[test]
    fn the_ray_finds_a_moored_friendly_hull() {
        let sea = [entry("a")];
        assert_eq!(passage_ship([4.0, 0.0, 0.0], [1.0, 0.0, 0.0], &sea, &harbour(), None), Some(0));
        assert_eq!(passage_ship([4.0, 0.0, 0.0], [-1.0, 0.0, 0.0], &sea, &harbour(), None), None);
        let no = |_: i64| false;
        assert_eq!(passage_ship([4.0, 0.0, 0.0], [1.0, 0.0, 0.0], &sea, &harbour(), Some(&no)), None);
        let mut copy = entry("b");
        copy.errand = None;
        copy.owner = true;
        assert_eq!(moored_at(&copy, &harbour()), Some(("port:1".into(), 0)));
        copy.speed = Some(BERTH_WAY);
        assert_eq!(moored_at(&copy, &harbour()), None);
    }

    #[test]
    fn a_word_once_a_ship_and_gone_ships_kept_to_the_wire() {
        let mut pb = PassageBerths::default();
        let e = entry("a");
        assert_eq!(pb.hint(Some(&e)), Some(Some("Gull".into())));
        assert_eq!(pb.hint(Some(&e)), None);
        assert_eq!(pb.hint(None), None);
        assert_eq!(pb.hint(Some(&e)), Some(Some("Gull".into())));
        let s = pb.charter_sailed(&e, &harbour());
        assert_eq!(s.departed_from.as_deref(), Some("port:1"));
        assert!(pb.gone_seed(7));
        let fresh = pb.hear_gone(&(0..20).collect::<Vec<_>>());
        assert_eq!(fresh.len(), 19);
        assert_eq!(pb.gone_said().len(), NAVAL_WIRE_GONE);
        assert_eq!(*pb.gone_said().last().unwrap(), 19);
        let plan = charter_plan(&e, &harbour(), -0.5).unwrap();
        assert_eq!(plan.pos[1], -0.5);
    }
}

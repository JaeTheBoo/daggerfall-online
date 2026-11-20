//! `src/player/activationRace.js`: everything the one ray struck, raced. Nearest wins and a tie goes to the earlier
//! family in one precedence list (`race_winner`); `race_activation` reads which arm the press takes from it. The
//! small rules it shares with `src/player/activate.js` (a pick that yields, the firm answer first, what answers a
//! press) are here too.

use crate::shared::jsmath;

/// `MOBILE_NPC_ACTIVATION_DISTANCE` (src/player/activate.js): 256 x GLOBAL_SCALE.
pub const MOBILE_NPC_ACTIVATION_DISTANCE: f64 = 256.0 * 0.025;
/// `GROUND_KEY`.
pub const GROUND_KEY: &str = "__ground__";
/// `PERSON_KEY`.
pub const PERSON_KEY: &str = "__person__";

/// One pick under the ray. `yields`: another player's team, raced only from nothing; `ally`: a companion's hit.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub key: String,
    pub distance: f64,
    pub reach: f64,
    pub yields: bool,
    pub ally: bool,
}

impl Pick {
    /// A firm pick.
    pub fn new(key: &str, distance: f64, reach: f64) -> Self {
        Self { key: key.into(), distance, reach, yields: false, ally: false }
    }
}

/// `answersPress(p)`: a firm pick within its own reach.
pub fn answers_press(p: Option<&Pick>) -> bool {
    p.is_some_and(|p| !p.yields && p.distance <= p.reach)
}

/// The race's families, in precedence order: on a tie the earlier wins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Gate,
    Broker,
    Camp,
    Water,
    Wagon,
    HorseCart,
    Dragon,
    Boat,
    Torch,
    Corpse,
    Pile,
    Ground,
    Person,
    Peer,
    Foe,
}

/// The entrants of `race_winner`, one optional pick per family.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entrants {
    pub gate: Option<Pick>,
    pub broker: Option<Pick>,
    pub camp: Option<Pick>,
    pub water: Option<Pick>,
    pub wagon: Option<Pick>,
    pub horse_cart: Option<Pick>,
    pub dragon: Option<Pick>,
    pub boat: Option<Pick>,
    pub torch: Option<Pick>,
    pub corpse: Option<Pick>,
    pub pile: Option<Pick>,
    pub ground: Option<Pick>,
    pub person: Option<Pick>,
    pub peer: Option<Pick>,
    pub foe: Option<Pick>,
}

impl Entrants {
    fn list(&self) -> [(Family, Option<&Pick>); 15] {
        use Family::*;
        [
            (Gate, self.gate.as_ref()),
            (Broker, self.broker.as_ref()),
            (Camp, self.camp.as_ref()),
            (Water, self.water.as_ref()),
            (Wagon, self.wagon.as_ref()),
            (HorseCart, self.horse_cart.as_ref()),
            (Dragon, self.dragon.as_ref()),
            (Boat, self.boat.as_ref()),
            (Torch, self.torch.as_ref()),
            (Corpse, self.corpse.as_ref()),
            (Pile, self.pile.as_ref()),
            (Ground, self.ground.as_ref()),
            (Person, self.person.as_ref()),
            (Peer, self.peer.as_ref()),
            (Foe, self.foe.as_ref()),
        ]
    }
}

/// `nearestInOrder`: nearest wins, `<` keeps the earlier.
fn nearest_in_order<'a>(picks: impl Iterator<Item = (Family, &'a Pick)>) -> Option<(Family, &'a Pick)> {
    let mut best: Option<(Family, &Pick)> = None;
    for (f, p) in picks {
        if best.is_none_or(|b| p.distance < b.1.distance) {
            best = Some((f, p));
        }
    }
    best
}

/// `raceWinner(...)`: the winning family and its pick. A companion foe passes to what answers behind him.
pub fn race_winner(e: &Entrants) -> Option<(Family, Pick)> {
    if e.foe.as_ref().is_some_and(|f| f.ally) {
        let without = Entrants { foe: None, ..e.clone() };
        let next = race_winner(&without);
        if answers_press(next.as_ref().map(|n| &n.1)) {
            return next;
        }
    }
    let list = e.list();
    let present = || list.iter().filter_map(|(f, p)| p.map(|p| (*f, p)));
    let won = if !present().any(|(_, p)| p.yields) {
        nearest_in_order(present())
    } else {
        nearest_in_order(present().filter(|(_, p)| !p.yields))
            .or_else(|| nearest_in_order(present().filter(|(_, p)| p.yields)))
    };
    won.map(|(f, p)| (f, p.clone()))
}

/// `raceActivation`'s inputs: the picks the host's pickers hand over, the door set's pick (or only its distance),
/// and the townsfolk's distances.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaceInput {
    pub corpse: Option<Pick>,
    pub pile: Option<Pick>,
    pub torch: Option<Pick>,
    pub wagon: Option<Pick>,
    pub horse_cart: Option<Pick>,
    pub dragon: Option<Pick>,
    pub camp: Option<Pick>,
    pub water: Option<Pick>,
    pub gate: Option<Pick>,
    pub broker: Option<Pick>,
    pub boat: Option<Pick>,
    pub door: Option<Pick>,
    /// None takes the door's own distance, else Infinity.
    pub door_distance: Option<f64>,
    pub person_distances: Vec<f64>,
}

/// `raceActivation`'s answer: which arm the press takes, the rivals the foe and person arms must beat, and `next`.
#[derive(Clone, Debug, PartialEq)]
pub struct RaceResult {
    pub loot: Option<Pick>,
    pub drop: Option<Pick>,
    pub torch_wins: bool,
    pub wagon_wins: bool,
    pub horse_cart_wins: bool,
    pub dragon_wins: bool,
    pub gate_wins: bool,
    pub broker_wins: bool,
    pub boat_wins: bool,
    pub camp_wins: bool,
    pub water_wins: bool,
    pub non_person_rival: f64,
    pub rival: f64,
    pub door_distance: f64,
    pub next: Option<Pick>,
}

/// `raceActivation(opts)`.
pub fn race_activation(i: &RaceInput) -> RaceResult {
    let door_distance = i.door_distance.unwrap_or_else(|| i.door.as_ref().map_or(f64::INFINITY, |d| d.distance));
    let pile_nearer = i.pile.is_some()
        && !i.corpse.as_ref().is_some_and(|c| c.distance <= i.pile.as_ref().map_or(f64::NAN, |p| p.distance));
    let body = if pile_nearer { None } else { i.corpse.clone() };
    let heap = if pile_nearer { i.pile.clone() } else { None };
    let firm = |p: &Option<Pick>| p.as_ref().filter(|p| !p.yields).map_or(f64::INFINITY, |p| p.distance);
    let mut npr = door_distance;
    for d in
        [&body, &heap, &i.torch, &i.wagon, &i.horse_cart, &i.dragon, &i.camp, &i.water, &i.gate, &i.broker, &i.boat]
            .iter()
            .map(|p| firm(p))
    {
        npr = jsmath::min(d, npr);
    }
    let rival = i.person_distances.iter().fold(npr, |a, &d| jsmath::min(a, d));
    let ground = door_distance.is_finite().then(|| Pick::new(GROUND_KEY, door_distance, f64::NAN));
    let base = Entrants {
        gate: i.gate.clone(),
        broker: i.broker.clone(),
        camp: i.camp.clone(),
        water: i.water.clone(),
        wagon: i.wagon.clone(),
        horse_cart: i.horse_cart.clone(),
        dragon: i.dragon.clone(),
        boat: i.boat.clone(),
        torch: i.torch.clone(),
        corpse: body.clone(),
        pile: heap.clone(),
        ground: ground.clone(),
        ..Entrants::default()
    };
    let won = race_winner(&base).map(|w| w.0);
    let near_person = i.person_distances.iter().fold(f64::INFINITY, |a, &d| jsmath::min(a, d));
    let next = race_winner(&Entrants {
        ground: i.door.clone().or(ground),
        person: near_person.is_finite().then(|| Pick::new(PERSON_KEY, near_person, MOBILE_NPC_ACTIVATION_DISTANCE)),
        ..base
    })
    .map(|w| w.1);
    let is = |f: Family| won == Some(f);
    RaceResult {
        loot: if is(Family::Corpse) { body } else { None },
        drop: if is(Family::Pile) { heap } else { None },
        torch_wins: is(Family::Torch),
        wagon_wins: is(Family::Wagon),
        horse_cart_wins: is(Family::HorseCart),
        dragon_wins: is(Family::Dragon),
        gate_wins: is(Family::Gate),
        broker_wins: is(Family::Broker),
        boat_wins: is(Family::Boat),
        camp_wins: is(Family::Camp),
        water_wins: is(Family::Water),
        non_person_rival: npr,
        rival,
        door_distance,
        next,
    }
}

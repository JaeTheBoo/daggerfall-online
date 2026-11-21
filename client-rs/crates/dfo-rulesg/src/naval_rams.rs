//! The rams at sea (`// src/scenes/naval/navalRams.js`), over the ram's own law (dfo-sysb naval_ram.rs, navalRam.js):
//! my helm's ram on a fighting ship, once a frame; a captain's galley ramming the ship she fights, each step of the sea's
//! clock; and another player's ram on a ship I stand.
//!
//! The port decides what each ram does and answers it ([`HelmRam`], [`GalleyRam`]). The galleys lay their hurts on the
//! ships' damage themselves; the host lays my helm's, the splinters, the crash, the shake and the words, and sends the hit.
//!
//! CLIENT-DECIDES: src/scenes/naval/navalRams.js:92 `helm`, :157 `onMine`, :183 `onShip`: the rammer's client deals the
//! blow and rolls the men, and a page-run galley rams the ships near it. Server: the game server would stand both hulls
//! and judge the contact, the closing way and the blow.
// The JS's own shape: `!(a > b)` is true for a NaN where `a <= b` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::collections::HashMap;

use dfo_sea::ballistics::flat_unit;
use dfo_sea::damage::{BRACE_TAKEN, PLAYER_CREW_TOUGHNESS, SHIP_TOUGHNESS};
use dfo_sea::gunnery::{hull_build, quat_rotate};
use dfo_sea::helm::forward_of_yaw;
use dfo_sea::wire::{naval_hit_data, Blow, NAVAL_HIT_MAX};
use dfo_sysb::naval::naval_ram::{
    ram_blow, ram_closing, ram_contact, ram_line, ram_men, ram_men_said, ram_paid, ram_room, recoil_room, recoil_share,
    RamBox, RAM_COOLDOWN_S, RAM_MEMORY_S, RAM_REACH, RAM_SPEED,
};
use serde_json::Value;

use dfo_motor::jsmath::{max, min};

use crate::ship_damage::{ShipDamage, ShipState};

/// The hull built to ram (navalShips.js HULL_BUILDS: the Large Galley's `ram`).
pub const LARGE_GALLEY: i64 = 3;

/// Whether a hull is built to ram (`hullBuild(hull).ram`).
pub fn hull_rams(hull: i64) -> bool {
    hull == LARGE_GALLEY
}

/// The seconds the rest of a volley that struck a ship cannot take her under one hull (navalHost.js STRUCK_GRACE_S).
pub const STRUCK_GRACE_S: f64 = 2.0;

/// The stem of the mod's own build of a hull (navalShips.js MOD_BUILDS' `bowZ`: the Large Boat, the Small Ship, the
/// Carrack), stood while that hull's port model does not stand.
const MOD_BOW_Z: [(i64, f64); 3] = [(1, 6.51), (2, 19.88), (4, 23.71)];

/// My helm's stem along her keel (`hullBuild(hull).bowZ`): the mod's build where `mod_build` and it has one.
pub fn helm_bow_z(hull: i64, mod_build: bool) -> f64 {
    match MOD_BOW_Z.iter().find(|m| mod_build && m.0 == hull) {
        Some(&(_, z)) => z,
        None => hull_build(hull).bow_z,
    }
}

/// A ship of the sea as the rams read her (the naval host's entry `e`).
#[derive(Clone, Debug, PartialEq)]
pub struct RamShip {
    pub id: String,
    /// Her stander's id, for a ship another player stands; None for one of my sea.
    pub owner: Option<String>,
    /// Her number on her stander's wire (`e.n`).
    pub n: f64,
    /// Her hull box where she has a boat standing (`hullBox(e.boat)`).
    pub boat_box: Option<RamBox>,
    pub hull: i64,
    pub damage: ShipDamage,
    pub boarded: bool,
    pub speed: f64,
    pub yaw: f64,
    pub pos: [f64; 3],
    /// `engage`, `board` or any other mode.
    pub mode: String,
    /// The ship (or player) she fights.
    pub target: String,
    /// Whether she is fair game to me (`fair(e)`).
    pub fair: bool,
    /// Who last made her strike and when, on the sea's clock (the host's `entry.struck`: `by`, `at`).
    pub struck: Option<(String, f64)>,
}

/// A ship's world velocity (navalAI.js velocityOf).
pub fn velocity_of(s: &RamShip) -> [f64; 3] {
    let f = forward_of_yaw(s.yaw);
    [f[0] * s.speed, 0.0, f[2] * s.speed]
}

/// A boat of mine as the rams read her.
#[derive(Clone, Debug, PartialEq)]
pub struct MyBoat {
    /// A booked ship's master never rams.
    pub charter: bool,
    pub hull: i64,
    /// The mod's own build of her hull stands, its port model does not (navalShips.js `!standing[hull]`).
    pub mod_build: bool,
    pub position: [f64; 3],
    pub rotation: [f64; 4],
    pub velocity: [f64; 3],
    pub damage: ShipDamage,
    pub braced: bool,
    pub boat_box: Option<RamBox>,
}

/// The hurt a ram lands on a ship of my sea (`strike(e, hurt, by)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RamHurt {
    pub hull: f64,
    pub crew: f64,
    /// Her line: the hull she is never taken under.
    pub floor: f64,
}

/// What my helm's ram did.
#[derive(Clone, Debug, PartialEq)]
pub struct HelmRam {
    /// The ship struck (her place in `ships`).
    pub ship: usize,
    pub galley: bool,
    /// Where the blow lands and the way it goes (the splinters, the crash, a shake of 3).
    pub stem: [f64; 3],
    pub fwd: [f64; 3],
    /// A ship of my sea: the hurt laid on her by me.
    pub strike: Option<RamHurt>,
    /// A ship another player stands: the directed hit frame's body, hers to take.
    pub hit: Option<Value>,
    /// The hull my own boat takes back.
    pub recoil: f64,
}

/// What a galley's ram did this step.
#[derive(Clone, Debug, PartialEq)]
pub enum GalleyRam {
    /// On a boat of mine (`boat` its place in `my_boats`): the hurt, its men, her line (already laid on her); the
    /// splinters at `bow` and a shake of 3.5; the galley's own recoil (already laid on her).
    Mine { galley: usize, boat: usize, hull: f64, crew: f64, floor: f64, bow: [f64; 3], fwd: [f64; 3], recoil: f64 },
    /// On a ship of my sea she fights; `change` the state the hurt put her in (her strike's `stateChanged`), if any.
    Ship {
        galley: usize,
        ship: usize,
        hurt: RamHurt,
        change: Option<ShipState>,
        bow: [f64; 3],
        fwd: [f64; 3],
        recoil: f64,
    },
}

/// A ship a ram lands on: afloat, not being boarded (nor the ship my boarding takes).
fn fighting(e: &RamShip, boarding: Option<&str>) -> bool {
    e.damage.afloat() && !e.boarded && boarding != Some(e.id.as_str())
}

fn contact(bx: &RamBox, p: [f64; 3]) -> Option<(bool, [f64; 3])> {
    ram_contact(bx, p, RAM_REACH)
}

/// The rams' memory (`createNavalRams`): when my stem last struck each ship, when each galley last rammed, and my
/// boat's way over the last RAM_MEMORY_S.
#[derive(Clone, Debug, Default)]
pub struct NavalRams {
    rammed_at: HashMap<String, f64>,
    galley_at: HashMap<String, f64>,
    way_in: Vec<(f64, [f64; 3])>,
}

impl NavalRams {
    pub fn new() -> Self {
        Self::default()
    }

    /// The sea cleared: my way's memory with it.
    pub fn clear(&mut self) {
        self.way_in.clear();
    }

    /// A ship's entry dropped from the sea (the JS memory is a WeakMap by entry): her cooldowns go with it, so a new
    /// entry under the same id starts with none. The host calls this whenever it drops an entry.
    pub fn forget(&mut self, id: &str) {
        self.rammed_at.remove(id);
        self.galley_at.remove(id);
    }

    /// My helm's ram (`helm`), on the hulls as this frame poses them. `due` the Captain's Due's hull share; `random`
    /// the men's roll.
    ///
    /// It changes no damage. The JS lays both hurts inside the call, so the host applies the answer before anything
    /// else reads the ships this frame (and before [`NavalRams::galleys`]): `strike` on `ships[ship]` with the floor
    /// `max(strike.floor, grace)` (its strike's STRUCK_GRACE_S rule, by me), then `recoil` on my boat with floor 0.
    #[allow(clippy::too_many_arguments)]
    pub fn helm(
        &mut self,
        boat: Option<&MyBoat>,
        ships: &[RamShip],
        boarding: Option<&str>,
        now: f64,
        due: f64,
        random: &mut dyn FnMut() -> f64,
    ) -> Option<HelmRam> {
        let Some(boat) = boat.filter(|b| !b.charter) else {
            self.way_in.clear();
            return None;
        };
        let fwd = flat_unit(quat_rotate(boat.rotation, [0.0, 0.0, 1.0])).unwrap_or([0.0, 0.0, 1.0]);
        self.way_in.push((now, [boat.velocity[0], 0.0, boat.velocity[2]]));
        while self.way_in.first().is_some_and(|w| now - w.0 > RAM_MEMORY_S) {
            self.way_in.remove(0);
        }
        if !self.way_in.iter().any(|w| w.1[0] * fwd[0] + w.1[2] * fwd[2] >= RAM_SPEED) {
            return None; // my stem driven: my own way on
        }
        if !boat.damage.afloat() {
            return None; // a wreck rams nothing
        }
        let galley = hull_rams(boat.hull);
        let bow_z = helm_bow_z(boat.hull, boat.mod_build);
        let stem = [boat.position[0] + fwd[0] * bow_z, boat.position[1] + 1.0, boat.position[2] + fwd[2] * bow_z];
        for (i, e) in ships.iter().enumerate() {
            let Some(bx) = &e.boat_box else { continue };
            if !fighting(e, boarding)
                || now - self.rammed_at.get(&e.id).copied().unwrap_or(f64::NEG_INFINITY) < RAM_COOLDOWN_S
            {
                continue;
            }
            let Some((side, normal)) = contact(bx, stem) else { continue };
            if !e.fair {
                continue; // a lawful ship at peace with me is bumped
            }
            let k = recoil_share(galley) * if boat.braced { BRACE_TAKEN } else { 1.0 } * due;
            let ways: Vec<[f64; 3]> = self.way_in.iter().map(|w| w.1).collect();
            let closing = ram_closing(&ways, velocity_of(e), normal);
            let blow = ram_paid(
                ram_blow(closing, side, boat.damage.max_hull, e.damage.max_hull, galley),
                recoil_room(boat.damage.hull, boat.damage.max_hull),
                k,
            );
            if blow < 1.0 {
                continue; // a bump
            }
            self.rammed_at.insert(e.id.clone(), now);
            self.way_in.clear(); // the way spent on her
            let dealt = min(blow, ram_room(e.damage.hull, e.damage.max_hull));
            let (strike, hit) = match &e.owner {
                None => {
                    let crew = ram_men(dealt, random(), SHIP_TOUGHNESS);
                    (Some(RamHurt { hull: blow, crew, floor: ram_line(e.damage.max_hull) }), None)
                }
                Some(owner) => {
                    let b = Blow {
                        n: e.n,
                        hull: min(NAVAL_HIT_MAX, dealt.ceil()),
                        crew: ram_men_said(dealt),
                        zone: "holed".into(),
                        ram: true,
                        ..blank_blow()
                    };
                    (None, Some(naval_hit_data(owner, &b)))
                }
            };
            let recoil = min(dfo_js::round(blow * k), recoil_room(boat.damage.hull, boat.damage.max_hull));
            return Some(HelmRam { ship: i, galley, stem, fwd, strike, hit, recoil });
        }
        None
    }

    /// Each captain's galley that rams the ship she fights, this step (`galleys`). `my_boats` my boats in Come Sail
    /// Away's order; `sea_y` the sea's level.
    ///
    /// Each ram is laid as the JS lays it, before the next galley reads: the hurt on its target (my boat to her line;
    /// a sea ship to her line, or one hull in her strike's grace), then the galley's own recoil (floor 0). The answers
    /// carry what the host still does: the splinters, the words, its strike's provoking and the state change. The
    /// host must not apply their hurts again, and must have applied my helm's ram ([`NavalRams::helm`]) first.
    #[allow(clippy::too_many_arguments)]
    pub fn galleys(
        &mut self,
        ships: &mut [RamShip],
        my_boats: &mut [MyBoat],
        boarding: Option<&str>,
        now: f64,
        my_id: &str,
        sea_y: f64,
        due: f64,
        random: &mut dyn FnMut() -> f64,
    ) -> Vec<GalleyRam> {
        let mut out = Vec::new();
        for gi in 0..ships.len() {
            let e = &ships[gi];
            if e.owner.is_some() || !hull_rams(e.hull) || !e.damage.afloat() || e.boarded || e.speed < RAM_SPEED {
                continue;
            }
            if (e.mode != "engage" && e.mode != "board")
                || now - self.galley_at.get(&e.id).copied().unwrap_or(f64::NEG_INFINITY) < RAM_COOLDOWN_S
            {
                continue;
            }
            let f = forward_of_yaw(e.yaw);
            let bow_z = hull_build(e.hull).bow_z;
            let bow = [e.pos[0] + f[0] * bow_z, sea_y + 1.0, e.pos[2] + f[2] * bow_z];
            let (mine_hull, room, vel) =
                (e.damage.max_hull, recoil_room(e.damage.hull, e.damage.max_hull), velocity_of(e));
            let galley_blow = |closing: f64, side: bool, hers: f64| {
                ram_paid(ram_blow(closing, side, mine_hull, hers, true), room, recoil_share(true))
            };
            let recoil_of = |blow: f64| min(dfo_js::round(blow * recoil_share(true)), room);
            if e.target == my_id {
                for (bi, b) in my_boats.iter_mut().enumerate() {
                    let at = match &b.boat_box {
                        Some(bx) if b.damage.afloat() => contact(bx, bow),
                        _ => None, // a wreck of mine is not rammed
                    };
                    let Some((side, normal)) = at else { continue };
                    let blow = galley_blow(
                        ram_closing(&[vel], [b.velocity[0], 0.0, b.velocity[2]], normal),
                        side,
                        b.damage.max_hull,
                    );
                    let hurt = dfo_js::round(blow * if b.braced { BRACE_TAKEN } else { 1.0 } * due);
                    let dealt = min(hurt, ram_room(b.damage.hull, b.damage.max_hull));
                    if blow < 1.0 || !(dealt > 0.0) {
                        continue; // a bump, or a hull at its line
                    }
                    let id = ships[gi].id.clone();
                    self.galley_at.insert(id, now);
                    let crew = ram_men(dealt, random(), PLAYER_CREW_TOUGHNESS);
                    let floor = ram_line(b.damage.max_hull);
                    b.damage.apply(hurt, crew, floor);
                    let recoil = recoil_of(blow);
                    ships[gi].damage.apply(recoil, 0.0, 0.0);
                    out.push(GalleyRam::Mine { galley: gi, boat: bi, hull: hurt, crew, floor, bow, fwd: f, recoil });
                    break;
                }
                continue;
            }
            let Some(xi) = ships.iter().position(|x| x.id == e.target) else { continue };
            let x = &ships[xi];
            if xi == gi || x.owner.is_some() || !fighting(x, boarding) {
                continue;
            }
            let Some(Some((side, normal))) = x.boat_box.as_ref().map(|bx| contact(bx, bow)) else { continue };
            let blow = galley_blow(ram_closing(&[vel], velocity_of(x), normal), side, x.damage.max_hull);
            let dealt = min(blow, ram_room(x.damage.hull, x.damage.max_hull));
            if blow < 1.0 || !(dealt > 0.0) {
                continue;
            }
            let id = e.id.clone();
            let grace = match &x.struck {
                Some((by, at)) if *by == id && now - at <= STRUCK_GRACE_S => 1.0,
                _ => 0.0,
            };
            let crew = ram_men(dealt, random(), SHIP_TOUGHNESS);
            let hurt = RamHurt { hull: blow, crew, floor: ram_line(x.damage.max_hull) };
            let recoil = recoil_of(blow);
            self.galley_at.insert(id, now);
            let change = ships[xi].damage.apply(hurt.hull, hurt.crew, max(hurt.floor, grace));
            ships[gi].damage.apply(recoil, 0.0, 0.0);
            out.push(GalleyRam::Ship { galley: gi, ship: xi, hurt, change, bow, fwd: f, recoil });
        }
        out
    }
}

/// Another player's ram on a ship I stand (`peer`): it lands on a fighting ship alone, with her line as its floor.
pub fn peer_ram_floor(e: &RamShip, boarding: Option<&str>) -> Option<f64> {
    fighting(e, boarding).then(|| ram_line(e.damage.max_hull))
}

fn blank_blow() -> Blow {
    Blow {
        n: 0.0,
        hull: 0.0,
        sail: 0.0,
        crew: 0.0,
        fire: Default::default(),
        zone: String::new(),
        grapple: false,
        cask: None,
        answer: false,
        ram: false,
    }
}

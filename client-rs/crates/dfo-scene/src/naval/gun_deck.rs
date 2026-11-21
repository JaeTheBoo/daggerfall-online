//! The gun deck at work (src/systems/naval/galleonGunDeck.js): a ship's gunport shutters and the guns behind them as a
//! broadside is laid and fired. A side laid opens its shutters and runs its guns out, and stays laid HOLD_S after its
//! last word; a gun fired kicks back and is hauled out again, its shutter snapped open first (a ball leaves only
//! through an open port); at rest the guns run in and the shutters close. The host finds a boat's `Gun<Side><i>` and
//! `Gunport<Side><i>` nodes, hands them here once a tree, and lays each gun's `local_x` and each shutter's Opened.

// `!(x > y)`: a NaN reads as the JS's own test reads it.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::collections::{BTreeSet, HashMap};

/// A battery stays laid this long (s) after its last word.
pub const HOLD_S: f64 = 2.5;
/// Where a gun stands along its own +x (m, from her centreline): src/world/ships/galleonModel.js GUN's run-in and run-out.
pub const RUN_IN_X: f64 = 3.06;
pub const RUN_OUT_X: f64 = 4.16;
/// How fast a gun is run out and in (m/s).
pub const RUN_SPEED: f64 = 0.95;
/// A fired gun's kick back (m), how long the kick takes (s), and how long the crew haul it out again (s).
pub const RECOIL: f64 = 0.95;
pub const KICK_S: f64 = 0.12;
pub const HAUL_S: f64 = 2.2;

/// recoilAt: a gun's offset inboard of where it stands, `t` s after it fired.
pub fn recoil_at(t: f64) -> f64 {
    if !(t >= 0.0) {
        return 0.0;
    }
    if t < KICK_S {
        return RECOIL * (t / KICK_S);
    }
    let u = ((t - KICK_S) / HAUL_S).min(1.0);
    RECOIL * (1.0 - u * u * (3.0 - 2.0 * u))
}

/// A broadside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Side {
    Starboard,
    Port,
}

/// A node of a boat's tree as the deck reads it: its name, a GunCarriage's own stations (`(run_in_x, run_out_x)`),
/// and its local x as it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct DeckNode {
    pub name: String,
    pub carriage: Option<(f64, f64)>,
    pub local_x: f64,
}

/// One side's guns (by index; None for a gap) and shutters as they stand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Battery {
    pub guns: Vec<Option<f64>>,
    pub lids: Vec<bool>,
    has_lid: Vec<bool>,
    laid_until: f64,
    fired_at: Vec<f64>,
    x: Vec<f64>,
    in_x: Vec<f64>,
    out_x: Vec<f64>,
}

impl Battery {
    fn new() -> Battery {
        Battery { laid_until: f64::NEG_INFINITY, ..Default::default() }
    }
}

/// A boat's two batteries.
#[derive(Clone, Debug, PartialEq)]
pub struct Rig {
    pub starboard: Battery,
    pub port: Battery,
}

impl Rig {
    fn side(&mut self, s: Side) -> &mut Battery {
        match s {
            Side::Starboard => &mut self.starboard,
            Side::Port => &mut self.port,
        }
    }
}

fn parse(name: &str) -> Option<(bool, Side, usize)> {
    let (gun, rest) =
        if let Some(r) = name.strip_prefix("Gunport") { (false, r) } else { (true, name.strip_prefix("Gun")?) };
    let (side, digits) = if let Some(d) = rest.strip_prefix("Starboard") {
        (Side::Starboard, d)
    } else {
        (Side::Port, rest.strip_prefix("Port")?)
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((gun, side, digits.parse().ok()?))
}

/// rigOf's finding: a boat's guns and shutters by their names, or None for a hull with neither.
pub fn rig_of(nodes: &[DeckNode]) -> Option<Rig> {
    let mut rig = Rig { starboard: Battery::new(), port: Battery::new() };
    let mut gun_nodes: [Vec<Option<&DeckNode>>; 2] = [Vec::new(), Vec::new()];
    let mut any = false;
    for n in nodes {
        let Some((gun, side, i)) = parse(&n.name) else { continue };
        any = true;
        let k = side as usize;
        if gun {
            if gun_nodes[k].len() <= i {
                gun_nodes[k].resize(i + 1, None);
            }
            gun_nodes[k][i] = Some(n);
        } else {
            let b = rig.side(side);
            if b.has_lid.len() <= i {
                b.has_lid.resize(i + 1, false);
                b.lids.resize(i + 1, false);
            }
            b.has_lid[i] = true;
        }
    }
    if !any {
        return None;
    }
    for (k, side) in [Side::Starboard, Side::Port].into_iter().enumerate() {
        let b = rig.side(side);
        let g = &gun_nodes[k];
        b.fired_at = vec![f64::NEG_INFINITY; g.len()];
        b.in_x = g.iter().map(|n| n.and_then(|n| n.carriage).map_or(RUN_IN_X, |c| c.0)).collect();
        b.out_x = g.iter().map(|n| n.and_then(|n| n.carriage).map_or(RUN_OUT_X, |c| c.1)).collect();
        b.x = g.iter().zip(&b.in_x).map(|(n, ix)| n.map_or(*ix, |n| n.local_x).abs()).collect();
        b.guns = g.iter().map(|n| n.map(|n| n.local_x)).collect();
    }
    Some(rig)
}

/// Stand a boat as `now` stands her, her guns run `dt` on: answers whether she is at rest.
fn stand(r: &mut Rig, now: f64, dt: f64) -> bool {
    let mut rest = true;
    for side in [Side::Starboard, Side::Port] {
        let s = r.side(side);
        let laid = now < s.laid_until;
        if laid {
            rest = false;
        }
        for (open, has) in s.lids.iter_mut().zip(&s.has_lid) {
            if *has {
                *open = laid;
            }
        }
        let sign = if side == Side::Starboard { 1.0 } else { -1.0 };
        for i in 0..s.guns.len() {
            if s.guns[i].is_none() {
                continue;
            }
            let want = if laid { s.out_x[i] } else { s.in_x[i] };
            let x = s.x[i];
            s.x[i] = if x < want { want.min(x + RUN_SPEED * dt) } else { want.max(x - RUN_SPEED * dt) };
            let kick = recoil_at(now - s.fired_at[i]);
            if s.x[i] != s.in_x[i] || kick > 0.0 {
                rest = false;
            }
            s.guns[i] = Some(sign * (s.x[i] - kick));
        }
    }
    rest
}

/// createGalleonGunDeck: every ship's gun deck, by the host's boat id.
#[derive(Clone, Debug, Default)]
pub struct GunDeck {
    rigs: HashMap<u64, Option<Rig>>,
    settling: BTreeSet<u64>,
    last_now: f64,
}

impl GunDeck {
    /// A boat's tree, found once (again when her tree changes).
    pub fn set_boat(&mut self, boat: u64, nodes: &[DeckNode]) {
        self.rigs.insert(boat, rig_of(nodes));
    }

    fn rig(&mut self, boat: u64) -> Option<&mut Rig> {
        self.rigs.get_mut(&boat).and_then(|r| r.as_mut())
    }

    /// A side laid (or run out) now.
    pub fn lay(&mut self, boat: u64, side: Side, now: f64) {
        if let Some(r) = self.rig(boat) {
            let s = r.side(side);
            s.laid_until = s.laid_until.max(now + HOLD_S);
            self.settling.insert(boat);
        }
    }

    /// A gun of a side fired now (its index in the battery): it kicks back from the port, its shutter snapped open,
    /// and the side is laid.
    pub fn fired(&mut self, boat: u64, side: Side, index: usize, now: f64) {
        let Some(r) = self.rig(boat) else { return };
        let s = r.side(side);
        s.laid_until = s.laid_until.max(now + HOLD_S);
        self.settling.insert(boat);
        let s = self.rig(boat).unwrap().side(side);
        if index >= s.fired_at.len() {
            return;
        }
        s.fired_at[index] = now;
        if s.x[index] < s.out_x[index] {
            s.x[index] = s.out_x[index];
        }
        if s.has_lid.get(index) == Some(&true) {
            s.lids[index] = true;
        }
    }

    /// Every boat's shutters and guns as `now` stands them: those named and every one still settling.
    pub fn step(&mut self, boats: &[u64], now: f64) {
        let dt = (now - self.last_now).max(0.0);
        self.last_now = now;
        let mut seen = BTreeSet::new();
        let settling: Vec<u64> = self.settling.iter().copied().collect();
        for boat in boats.iter().copied().chain(settling) {
            if !seen.insert(boat) {
                continue;
            }
            let at_rest = match self.rig(boat) {
                Some(r) => stand(r, now, dt),
                None => true,
            };
            if at_rest {
                self.settling.remove(&boat);
            }
        }
    }

    /// Every boat at rest at once: no lay held, no kick, her guns run in and her shutters told to shut.
    pub fn clear(&mut self) {
        let now = self.last_now;
        for boat in std::mem::take(&mut self.settling) {
            if let Some(r) = self.rig(boat) {
                for side in [Side::Starboard, Side::Port] {
                    let s = r.side(side);
                    s.laid_until = f64::NEG_INFINITY;
                    s.fired_at.fill(f64::NEG_INFINITY);
                    s.x.clone_from(&s.in_x);
                }
                stand(r, now, 0.0);
            }
        }
    }

    /// A boat's batteries as they stand (gun positions signed, shutters' Opened), or None.
    pub fn read(&self, boat: u64) -> Option<&Rig> {
        self.rigs.get(&boat).and_then(|r| r.as_ref())
    }

    /// Whether a side is laid at `now`.
    pub fn laid(&self, boat: u64, side: Side, now: f64) -> bool {
        self.read(boat).is_some_and(|r| now < if side == Side::Starboard { &r.starboard } else { &r.port }.laid_until)
    }
}

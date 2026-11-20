//! A fight weighs what the party weighs (`src/systems/party/partyScale.js`): a shared foe's toughness and damage by
//! how many players fight it, and how many more foes an outdoor encounter stands for a party.
//!
//! CLIENT-DECIDES: the foe's authority (a dungeon's host, an outdoor foe's owner) applies these to the damage a
//! shared foe takes and deals (`partyFoeLoses`, `partyFoeHits`). The port keeps today's behaviour; the JS keeps each
//! remainder in a WeakMap by foe or victim, here the caller owns it.

/// The most seats a party has (`PARTY_MAX`, net/wire.js).
pub const PARTY_MAX: f64 = 8.0;
/// Health a fighter past the first, per cent.
pub const PARTY_SCALE_HP_PCT: f64 = 50.0;
/// Damage a fighter past the first, per cent.
pub const PARTY_SCALE_DAMAGE_PCT: f64 = 10.0;
/// Outdoors, one foe more for every this many partymates past the first, and never more than the max.
pub const PARTY_SCALE_EXTRA_EVERY: f64 = 2.0;
pub const PARTY_SCALE_EXTRA_MAX: f64 = 3.0;
/// A player is one of a foe's fighters for this long after their last blow on it, ms.
pub const PARTY_FIGHT_WINDOW_MS: f64 = 30_000.0;

/// `partySizeOf(n)`: whole, from 1 (alone) to `PARTY_MAX`.
pub fn party_size_of(n: f64) -> f64 {
    if n.is_finite() {
        n.floor().clamp(1.0, PARTY_MAX)
    } else {
        1.0
    }
}

/// `partyToughness(n)`: how many times its health a shared foe fights `n` fighters with.
pub fn party_toughness(n: f64) -> f64 {
    1.0 + (PARTY_SCALE_HP_PCT * (party_size_of(n) - 1.0)) / 100.0
}

/// `partyDamageFactor(n)`: how much harder a shared foe hits with `n` fighters on it.
pub fn party_damage_factor(n: f64) -> f64 {
    1.0 + (PARTY_SCALE_DAMAGE_PCT * (party_size_of(n) - 1.0)) / 100.0
}

/// `partyExtraFoes(n)`: how many more foes an outdoor encounter stands for a party of `n`.
pub fn party_extra_foes(n: f64) -> f64 {
    PARTY_SCALE_EXTRA_MAX.min(((party_size_of(n) - 1.0) / PARTY_SCALE_EXTRA_EVERY).floor())
}

/// `partyGroupMembers(types, n)`: a camp's members, then `partyExtraFoes(n)` more drawn from its own in order.
pub fn party_group_members<T: Clone>(types: &[T], n: f64) -> Vec<T> {
    let mut out = types.to_vec();
    if !types.is_empty() {
        for k in 0..party_extra_foes(n) as usize {
            out.push(types[k % types.len()].clone());
        }
    }
    out
}

/// Who struck a foe: the local player, or a peer by id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Striker {
    Me,
    Peer(String),
}

/// One foe's fighters: who struck it and when (ms), in the order each first struck.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fighters {
    blows: Vec<(Striker, f64)>,
}

impl Fighters {
    /// `noteFighter(foe, who, now)`.
    pub fn note(&mut self, who: Striker, now: f64) {
        if !now.is_finite() {
            return;
        }
        match self.blows.iter_mut().find(|(w, _)| *w == who) {
            Some(b) => b.1 = now,
            None => self.blows.push((who, now)),
        }
    }

    /// `foeFighters(foe, now)`: those who struck within the window, 1..`PARTY_MAX`; the rest are forgotten.
    pub fn count(&mut self, now: f64) -> f64 {
        if !now.is_finite() {
            return 1.0;
        }
        self.blows.retain(|(_, at)| now - at <= PARTY_FIGHT_WINDOW_MS);
        party_size_of(self.blows.len() as f64)
    }

    /// `foeFightersUpTo(foe, now, max)`: the same window, counted to `max`; at least one.
    pub fn count_up_to(&self, now: f64, max: f64) -> f64 {
        if !now.is_finite() {
            return 1.0;
        }
        let n = self.blows.iter().filter(|(_, at)| now - at <= PARTY_FIGHT_WINDOW_MS).count() as f64;
        dfo_sheet::js::max(1.0, dfo_sheet::js::min(max, n))
    }

    /// `foeStrikers(foe, now, max)`: who struck within the window, the latest first, `max` at most.
    pub fn strikers(&self, now: f64, max: usize) -> Vec<Striker> {
        if !now.is_finite() {
            return Vec::new();
        }
        let mut lately: Vec<&(Striker, f64)> =
            self.blows.iter().filter(|(_, at)| now - at <= PARTY_FIGHT_WINDOW_MS).collect();
        lately.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        lately.into_iter().take(max).map(|(w, _)| w.clone()).collect()
    }
}

/// `amount` over `t`, kept whole by the remainder in `carry` (`None`: no remainder kept).
fn weigh_down(carry: Option<&mut f64>, amount: f64, t: f64) -> f64 {
    let exact = amount / t + carry.as_deref().copied().unwrap_or(0.0);
    // 1.2 + 0.8 is 1.9999999999999998 in a double: a point owed is a point paid.
    let whole = (exact + 1e-9).floor();
    if let Some(c) = carry {
        *c = dfo_sheet::js::max(0.0, exact - whole);
    }
    whole
}

/// `partyFoeLoses(foe, damage, n)`: the health a shared foe loses to `damage`, its remainder in `carry`.
pub fn party_foe_loses(carry: Option<&mut f64>, damage: f64, n: f64) -> f64 {
    if !(damage > 0.0) {
        return damage;
    }
    let t = party_toughness(n);
    if t == 1.0 {
        return damage;
    }
    weigh_down(carry, damage, t)
}

/// `partyFoeHeals(foe, amount, n)`: a heal of the bigger pool, its own remainder in `carry`.
pub fn party_foe_heals(carry: Option<&mut f64>, amount: f64, n: f64) -> f64 {
    if !(amount > 0.0) {
        return amount;
    }
    let t = party_toughness(n);
    if t == 1.0 {
        return amount;
    }
    weigh_down(carry, amount, t)
}

/// `partyFoeHits(damage, n, victim)`: a shared foe's hit on a victim, never less than the hit, the remainder in
/// `carry` (the victim's); without a victim, rounded.
pub fn party_foe_hits(damage: f64, n: f64, carry: Option<&mut f64>) -> f64 {
    if !(damage > 0.0) {
        return damage;
    }
    let f = party_damage_factor(n);
    if f == 1.0 {
        return damage;
    }
    let Some(c) = carry else {
        return dfo_sheet::js::round(damage * f);
    };
    let exact = damage * f + *c;
    let whole = (exact + 1e-9).floor();
    *c = dfo_sheet::js::max(0.0, exact - whole);
    whole
}

/// The remainders the JS keeps per foe (`_carry`, `_healCarry`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FoeCarry {
    pub lose: f64,
    pub heal: f64,
}

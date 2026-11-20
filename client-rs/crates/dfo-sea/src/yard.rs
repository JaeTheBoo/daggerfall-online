//! The shipwright's yard and her hands' mending at sea (`src/systems/naval/navalYard.js`): what the yard offers a hurt
//! boat, what her provisions cost, and the hull and canvas her crew make good between fights.
//!
//! The client shows the yard's offer and asks for a purchase; where the server holds the fleet, the judge prices it
//! and answers.

use dfo_motor::jsmath::{ceil, floor, max, min};

use crate::js::{round, to_int32};

/// `src/systems/naval/navalDamage.js` REPAIR_PRICE: a hull point, a canvas point and a hand at the yard (gold).
pub const REPAIR_PRICE_HULL: f64 = 7.0;
pub const REPAIR_PRICE_SAIL: f64 = 4.0;
pub const REPAIR_PRICE_CREW: f64 = 30.0;
/// `src/systems/naval/navalShips.js` BARREL.stock: the fire barrels a boat carries full.
pub const BARREL_STOCK: f64 = 4.0;
/// A fire barrel at the yard (gold).
pub const BARREL_PRICE: f64 = 40.0;

pub const FIELD_QUIET_S: f64 = 15.0;
pub const FIELD_MEND_PER_S: f64 = 0.004;
pub const FIELD_MEND_ALONE: f64 = 0.5;
pub const FIELD_MEND_CAP: f64 = 0.5;
pub const FIELD_REFLOAT: f64 = 0.15;

/// The order MAKE HER WHOLE buys in.
pub const YARD_ORDER: [&str; 4] = ["hull", "sail", "crew", "barrels"];

/// `YARD_PRICE`: each row's price a piece.
pub fn yard_price(id: &str) -> Option<f64> {
    match id {
        "hull" => Some(REPAIR_PRICE_HULL),
        "sail" => Some(REPAIR_PRICE_SAIL),
        "crew" => Some(REPAIR_PRICE_CREW),
        "barrels" => Some(BARREL_PRICE),
        _ => None,
    }
}

/// A rank's favour off the yard's prices is never more than this.
pub const YARD_DISCOUNT_MAX: f64 = 0.5;

/// A boat's hurt as the yard reads it. The mending reads only the hull and canvas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Damage {
    pub hull: f64,
    pub max_hull: f64,
    pub sail: f64,
    pub max_sail: f64,
    pub crew: f64,
    pub max_crew: f64,
}

/// One row of the yard's offer.
#[derive(Clone, Debug, PartialEq)]
pub struct YardRow {
    pub id: &'static str,
    pub missing: f64,
    pub price: f64,
    pub whole: f64,
    pub afford: f64,
    pub cost: f64,
}

/// `yardOffer`'s answer: the rows, the whole bill and the purse.
#[derive(Clone, Debug, PartialEq)]
pub struct YardOffer {
    pub rows: Vec<YardRow>,
    pub whole: f64,
    pub gold: f64,
}

/// `Math.max(0, Math.floor(Number(gold) || 0))`.
fn purse_of(gold: f64) -> f64 {
    max(0.0, floor(if gold.is_nan() { 0.0 } else { gold }))
}

/// `yardOffer`: each row's pieces missing, its price (a rank's `discount` off, kept to the copper), what the whole of
/// it costs, and how much of it the purse pays for.
pub fn yard_offer(damage: &Damage, barrels: f64, gold: f64, discount: f64) -> YardOffer {
    let discount = if discount.is_nan() { 0.0 } else { discount };
    let k = 1.0 - max(0.0, min(YARD_DISCOUNT_MAX, discount));
    let purse = purse_of(gold);
    let missing = |id: &str| match id {
        "hull" => max(0.0, ceil(damage.max_hull - damage.hull - 1e-9)),
        "sail" => max(0.0, ceil(damage.max_sail - damage.sail - 1e-9)),
        "crew" => max(0.0, round(damage.max_crew - damage.crew)),
        _ => max(0.0, BARREL_STOCK - max(0.0, to_int32(barrels) as f64)),
    };
    let rows: Vec<YardRow> = YARD_ORDER
        .iter()
        .map(|&id| {
            let n = missing(id);
            let price = round(yard_price(id).unwrap_or(0.0) * k * 100.0) / 100.0;
            let afford = min(n, floor(purse / price));
            YardRow { id, missing: n, price, whole: ceil(n * price - 1e-9), afford, cost: ceil(afford * price - 1e-9) }
        })
        .collect();
    YardOffer { whole: rows.iter().fold(0.0, |s, r| s + r.whole), rows, gold: purse }
}

/// `yardAll`: MAKE HER WHOLE - each row in YARD_ORDER as far as the purse goes, `(id, n, cost)`.
pub fn yard_all(damage: &Damage, barrels: f64, gold: f64, discount: f64) -> Vec<(&'static str, f64, f64)> {
    let mut purse = purse_of(gold);
    let mut out = Vec::new();
    for r in yard_offer(damage, barrels, purse, discount).rows {
        let n = min(r.missing, floor(purse / r.price));
        if n <= 0.0 {
            continue;
        }
        let cost = ceil(n * r.price - 1e-9);
        out.push((r.id, n, cost));
        purse -= cost;
    }
    out
}

/// `fieldMend`: `dt` seconds of her hands' free mending, `(hull, sail)` made good, each up to FIELD_MEND_CAP of its
/// whole.
pub fn field_mend(damage: &Damage, dt: f64, crewed: bool, crew_share: f64, scale: f64) -> (f64, f64) {
    let share = if crewed { max(0.0, min(1.0, crew_share)) } else { FIELD_MEND_ALONE };
    let rate = FIELD_MEND_PER_S * share * max(0.0, scale) * max(0.0, dt);
    let part = |have: f64, whole: f64| max(0.0, min(whole * FIELD_MEND_CAP - have, whole * rate));
    let sail = if damage.max_sail > 0.0 { part(damage.sail, damage.max_sail) } else { 0.0 };
    (part(damage.hull, damage.max_hull), sail)
}

/// A store makes good this much work; it costs this share of what the yard asks for that work.
pub const STORE_POINTS: f64 = 64.0;
pub const STORE_YARD_SHARE: f64 = 0.7;
/// Canvas work at its yard price's share of the hull's.
pub const SAIL_WORK: f64 = REPAIR_PRICE_SAIL / REPAIR_PRICE_HULL;

/// `storePrice`: a store's price (gold).
pub fn store_price() -> f64 {
    round(STORE_POINTS * REPAIR_PRICE_HULL * STORE_YARD_SHARE)
}

/// `workToWhole`: the work (points) between her hurts and whole.
pub fn work_to_whole(d: &Damage) -> f64 {
    max(0.0, d.max_hull - d.hull) + if d.max_sail > 0.0 { max(0.0, d.max_sail - d.sail) * SAIL_WORK } else { 0.0 }
}

/// `storesToWhole`: the stores that work takes.
pub fn stores_to_whole(d: &Damage) -> f64 {
    ceil(work_to_whole(d) / STORE_POINTS - 1e-9)
}

pub const STORES_STOCK: f64 = 10.0;
pub const GROG_PER_HAND: f64 = 1.0;
pub const GROG_MIN: f64 = 10.0;
pub const SEA_REPAIR_PER_S: f64 = 0.016;
pub const SEA_REPAIR_ALONE: f64 = 0.5;
pub const SEA_REPAIR_UNDER_FIRE: f64 = 0.125;

/// `grogPrice`: a round of grog for a crew of `crew`.
pub fn grog_price(crew: f64) -> f64 {
    max(GROG_MIN, round(max(0.0, crew) * GROG_PER_HAND))
}

/// One row of the provisions: as a yard row, with what she has (`have`) and, for grog, whether the day's round is
/// drunk (`drunk`).
#[derive(Clone, Debug, PartialEq)]
pub struct ProvisionRow {
    pub id: &'static str,
    pub missing: f64,
    pub price: f64,
    pub whole: f64,
    pub afford: f64,
    pub have: f64,
    pub cost: f64,
    pub drunk: Option<bool>,
}

/// `provisionOffer`'s asks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Provisions {
    pub stores: f64,
    pub stock: f64,
    pub morale: Option<f64>,
    pub crew: f64,
    pub crewed: bool,
    pub gold: f64,
    pub grog_today: bool,
}

/// `provisionOffer`: her stores to fill her hold to `stock`, and a round of grog while her spirits are short of the top
/// and the day's round is not drunk. Answers the rows and the purse.
pub fn provision_offer(o: &Provisions) -> (Vec<ProvisionRow>, f64) {
    let purse = purse_of(o.gold);
    let price = store_price();
    let stores = max(0.0, to_int32(o.stores) as f64);
    let n = max(0.0, max(0.0, to_int32(o.stock) as f64) - stores);
    let afford = min(n, floor(purse / price));
    let mut rows = vec![ProvisionRow {
        id: "stores",
        missing: n,
        price,
        whole: n * price,
        afford,
        have: stores,
        cost: afford * price,
        drunk: None,
    }];
    if let (true, Some(morale)) = (o.crewed, o.morale) {
        let price = grog_price(o.crew);
        let short = morale < 100.0;
        let want = if short && !o.grog_today { 1.0 } else { 0.0 };
        let afford = min(want, floor(purse / price));
        rows.push(ProvisionRow {
            id: "grog",
            missing: want,
            price,
            whole: want * price,
            afford,
            have: morale,
            cost: afford * price,
            drunk: Some(short && o.grog_today),
        });
    }
    (rows, purse)
}

/// `seaRepair`'s answer: hull and canvas made good (points) and the work it was.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Repair {
    pub hull: f64,
    pub sail: f64,
    pub work: f64,
}

/// `seaRepair`: `dt` seconds of repairs at sea, her hull first, up to whole; `budget` the work her stores still pay
/// for (points, `f64::INFINITY` for no bound).
pub fn sea_repair(damage: &Damage, dt: f64, crewed: bool, crew_share: f64, scale: f64, budget: f64) -> Repair {
    let share = if crewed && crew_share > 0.0 { min(1.0, crew_share) } else { SEA_REPAIR_ALONE };
    let mut left = SEA_REPAIR_PER_S * share * max(0.0, scale) * max(0.0, dt);
    let mut out = Repair::default();
    let hull_gap = if damage.max_hull > 0.0 { max(0.0, 1.0 - damage.hull / damage.max_hull) } else { 0.0 };
    let h = min(hull_gap, left);
    out.hull = h * damage.max_hull;
    left -= h;
    if left > 0.0 && damage.max_sail > 0.0 {
        out.sail = min(max(0.0, 1.0 - damage.sail / damage.max_sail), left) * damage.max_sail;
    }
    out.work = out.hull + out.sail * SAIL_WORK;
    let cap = max(0.0, budget);
    if out.work > cap {
        // the stores run short: the hull first, then what is left of the budget on her canvas
        out.hull = min(out.hull, cap);
        out.sail = min(out.sail, max(0.0, cap - out.hull) / SAIL_WORK);
        out.work = out.hull + out.sail * SAIL_WORK;
    }
    out
}

/// `paidDamage`: her hurts as the stores pay for them - with `free`, a part under FIELD_MEND_CAP of its whole reads
/// whole (her hands make it good for nothing). The crew fields pass through.
pub fn paid_damage(damage: &Damage, free: bool) -> Damage {
    let past = |have: f64, whole: f64| {
        if free && whole > 0.0 && have < whole * FIELD_MEND_CAP - 1e-9 {
            whole
        } else {
            have
        }
    };
    Damage { hull: past(damage.hull, damage.max_hull), sail: past(damage.sail, damage.max_sail), ..*damage }
}

/// `wantsRepair`: whether she wants anything the repairs make good.
pub fn wants_repair(d: &Damage) -> bool {
    d.hull < d.max_hull - 1e-6 || (d.max_sail > 0.0 && d.sail < d.max_sail - 1e-6)
}

//! A sigil's chance, roll, drink and blow (`src/systems/sigil/sigil.js`). A sigil's rank, stage, per cent and words
//! are `dfo_items::sigils`.

use dfo_items::lawdata::LawData;
use dfo_items::marks::{sigil_floor, valid_sigil};
use dfo_items::sigils::{sigil_percent, sigil_rank, SigilSession};
use dfo_items::Item;
use serde_json::{json, Map, Value};

use crate::js::num;

/// `SIGIL_CHANCE_BASE`: the chance (per mille) a weapon won alone carries a sigil.
pub const SIGIL_CHANCE_BASE: f64 = 200.0;
/// `SIGIL_CHANCE_PER`: the chance added a fighter past the first.
pub const SIGIL_CHANCE_PER: f64 = 40.0;
/// `SIGIL_XP_MAX`: a sigil drinks no more than its last stage asks.
pub const SIGIL_XP_MAX: f64 = 37_500.0;

/// `PARTY_MAX`: the most fighters a fight counts.
pub fn party_max() -> f64 {
    LawData::get().consts.party_max
}

/// `sigilParty(n)`: a fight's size as a sigil records it, whole, 1 to `PARTY_MAX`; 1 for anything not a finite number.
pub fn sigil_party(n: Option<&Value>) -> f64 {
    match n.and_then(Value::as_f64) {
        Some(x) if x.is_finite() => x.floor().clamp(1.0, party_max()),
        _ => 1.0,
    }
}

/// `sigilHasBlow(s)`: a valid sigil that carries a power (a set's armour does not).
pub fn sigil_has_blow(s: Option<&Value>) -> bool {
    let top = band("legendary").map_or(f64::NAN, |b| b[1]);
    valid_sigil(s)
        && s.and_then(|s| s.get("power"))
            .and_then(Value::as_f64)
            .is_some_and(|p| p.fract() == 0.0 && p >= 1.0 && p <= top)
}

/// `sigilSetId(s)`: the set a valid sigil names.
pub fn sigil_set_id(s: Option<&Value>) -> Option<&str> {
    if !valid_sigil(s) {
        return None;
    }
    s.and_then(|s| s.get("set")).and_then(Value::as_str)
}

/// `SIGIL_BANDS[tier]`: a tier's power band, per cent at full rank.
pub fn band(tier: &str) -> Option<[f64; 2]> {
    LawData::get().sigil_bands.get(tier).copied()
}

/// `sigilChance(party)`: the chance (per mille) a weapon won in a fight of `party` carries a sigil.
pub fn sigil_chance(party: Option<&Value>) -> f64 {
    SIGIL_CHANCE_BASE + SIGIL_CHANCE_PER * (sigil_party(party) - 1.0)
}

/// `rollSigil(tier, party, rolls)`: a won weapon's sigil - none most times, else `{ power, party, xp: 0 }`.
pub fn roll_sigil(tier: &str, party: Option<&Value>, rolls: &mut impl FnMut() -> f64) -> Option<Value> {
    let [_, hi] = band(tier)?;
    if rolls() * 1000.0 >= sigil_chance(party) {
        return None;
    }
    let lo = sigil_floor(tier, party);
    let power = lo + (rolls() * (hi + 1.0 - lo)).floor();
    Some(json!({ "power": num(power), "party": num(sigil_party(party)), "xp": 0 }))
}

/// `renownOpens(min, { online, renown })`: offline always; online once a known Renown reaches `min`.
pub fn renown_opens(min: f64, online: bool, renown: Option<f64>) -> bool {
    !online || renown.is_some_and(|r| r.fract() == 0.0 && r.abs() <= 9_007_199_254_740_991.0 && r >= min)
}

/// `drinkSigil(item, xp)`: the weapon drinks `xp` while the Renown is known, never past `SIGIL_XP_MAX`. Writes a new
/// sigil record (the old one's keys, `xp` changed) and answers the rank it rose to, if it rose.
pub fn drink_sigil(item: Option<&mut Item>, xp: f64, session: &SigilSession) -> Option<usize> {
    let item = item?;
    if session.renown().is_none() || !valid_sigil(item.get("sigil")) || !(xp > 0.0) {
        return None;
    }
    let was = sigil_rank(item.get("sigil"));
    let mut s: Map<String, Value> = item.get("sigil").and_then(Value::as_object).cloned().unwrap_or_default();
    let had = s.get("xp").and_then(Value::as_f64).unwrap_or(0.0);
    s.insert("xp".into(), num(SIGIL_XP_MAX.min(had + xp.floor())));
    item.set("sigil", Value::Object(s));
    let now = sigil_rank(item.get("sigil"));
    (now > was).then_some(now)
}

/// Who a blow is between, as `sigilBlow` reads its attacker and target.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlowSides {
    pub attacker_is_player: bool,
    /// A peer's blow resolved here.
    pub attacker_peer: bool,
    pub target: bool,
    pub target_is_player: bool,
}

/// `sigilBlow(weapon, damage, attacker, target, info)`: my weapon's sigil on my blow at a foe, online - its per cent
/// of the blow, the fraction carried on the weapon (`carry`, the JS's per-weapon WeakMap entry, 0 at first). `held`
/// is the weapon, or the fist's wraps. `room` is `blowRoom(pct, 'sigil')` (the power ceiling's runner owns it). An
/// `estimate` keeps nothing.
pub fn sigil_blow(
    held: Option<&Item>,
    carry: &mut f64,
    damage: f64,
    sides: BlowSides,
    session: &SigilSession,
    room: impl FnOnce(f64) -> f64,
    estimate: bool,
) -> f64 {
    let Some(held) = held else { return damage };
    if !(damage > 0.0)
        || !sides.attacker_is_player
        || sides.attacker_peer
        || !sides.target
        || sides.target_is_player
        || session.dueling
    {
        return damage;
    }
    let pct = room(sigil_percent(held.get("sigil"), session.renown()));
    if !(pct > 0.0) {
        return damage;
    }
    let exact = (damage * pct) / 100.0 + *carry;
    let more = (exact + 1e-9).floor();
    if !estimate {
        *carry = (exact - more).max(0.0);
    }
    damage + more
}

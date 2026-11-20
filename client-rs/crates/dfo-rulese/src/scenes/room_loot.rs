//! The dice of a room's shared loot (`src/systems/roomLoot.js`): a container's name, the level and gender its base is
//! rolled at, the roller that stands in for a player, the terms' order, a base list's signature and the personal
//! bonus's supplies. The base's chain itself is the loot crates'; this file names what it is seeded and handed.
//!
//! Left out: the word's projection (`validRoomWord`, in dfo-wire), the claim state (`mergeRoomWord`,
//! `judgeRoomClaim`, `composeRoomView`, `listMovesSince`, the legacy diff) and the hands (`liftPiece`, `givePiece`),
//! which are the room host's, and the spent record's save. The client rolls a container's base and its bonus today:
//! see the crate README's CLIENT-DECIDES.

use dfo_items::js::{number_to_string, round, template_string};
use dfo_loot::shared::{hash_stream, seeded_rolls};
use dfo_sysa::healing_supply::healing_supply_chances;
use dfo_travel::rest_items::{rest_loot_chances, REST_FOE_CHANCES, REST_PILE_CHANCES};
use serde_json::Value;

/// `ROOM_BASE_KINDS`: the keys whose container has a shared base.
pub const ROOM_BASE_KINDS: [&str; 4] = ["loot", "corpse", "enc", "srch"];
/// `ROOM_BASE_LUCK`: the base's Luck.
pub const ROOM_BASE_LUCK: f64 = 50.0;
/// `ROOM_BASE_QUARTERS`: RENOWN-LOOT's first stage (src/systems/renownLoot.js `RENOWN_LOOT_QUARTERS[0]`; the test holds the two
/// equal).
pub const ROOM_BASE_QUARTERS: f64 = 2.0;
/// `ROOM_BASE_FIND`: the base's finders' multiplier.
pub const ROOM_BASE_FIND: f64 = 1.0;
/// `ROOM_LEVEL_MAX`: the highest level a term names.
pub const ROOM_LEVEL_MAX: f64 = 100.0;

/// A u32 in base 36, as `Number.prototype.toString(36)` writes a whole number.
fn base36(mut n: u32) -> String {
    const D: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    loop {
        out.push(D[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// `signatureOf(s)`: two draws of the string's hash stream, in base 36.
pub fn signature_of(s: &str) -> String {
    let mut h = hash_stream(s);
    let a = h();
    let b = h();
    base36(a) + &base36(b)
}

/// `isRoomBaseKind(canon)`: whether a canonical key's kind has a shared base.
pub fn is_room_base_kind(canon: &str) -> bool {
    ROOM_BASE_KINDS.contains(&canon.split(':').next().unwrap_or(""))
}

/// `roomContainerName(room, canon, g)`: what a container's dice are seeded by.
pub fn room_container_name(room: &str, canon: &str, g: f64) -> String {
    format!("{room}|{canon}#{}", number_to_string(g))
}

/// src/systems/mentorMode.js `groupReferenceLevel`: the harmonic mean of the levels of at least 1, or None.
fn group_reference_level(levels: &[f64]) -> Option<f64> {
    let ls: Vec<f64> = levels.iter().copied().filter(|l| l.is_finite() && *l >= 1.0).collect();
    if ls.is_empty() {
        return None;
    }
    Some(ls.len() as f64 / ls.iter().fold(0.0, |a, l| a + 1.0 / l))
}

/// `roomBaseLevel(own, partners)`: the party's level at a container's birth, 1 to ROOM_LEVEL_MAX.
pub fn room_base_level(own: f64, partners: &[f64]) -> f64 {
    let mut all = vec![own];
    all.extend_from_slice(partners);
    let lv = round(match group_reference_level(&all) {
        Some(r) if r.is_finite() => r,
        _ => {
            if own.is_nan() || own == 0.0 {
                1.0
            } else {
                own
            }
        }
    });
    // Math.max(1, Math.min(MAX, lv)): lv is never NaN here
    lv.clamp(1.0, ROOM_LEVEL_MAX)
}

/// `roomBaseGender(name)`: a draw off the container's own name.
pub fn room_base_gender(name: &str) -> &'static str {
    if seeded_rolls(&format!("{name}|gender"))() < 0.5 {
        "male"
    } else {
        "female"
    }
}

/// `roomRoller(lv, gender)`: the stand-in the base's chain reads where it reads a player.
pub fn room_roller(lv: f64, gender: &str) -> Value {
    serde_json::json!({
        "level": lv,
        "gender": gender,
        "stats": { "luck": ROOM_BASE_LUCK },
        "activeEffects": [],
        "items": [],
    })
}

/// A container's terms: the generation, the level, the fight's count, the mint's time and, for a carried base, its
/// signature.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RoomTerms {
    pub g: f64,
    pub lv: f64,
    /// None reads as 1.
    pub n: Option<f64>,
    pub tm: f64,
    pub h: Option<String>,
}

impl RoomTerms {
    fn count(&self) -> f64 {
        self.n.unwrap_or(1.0)
    }
}

/// `sameRoomTerms(a, b)`: one base (one generation, level and count).
pub fn same_room_terms(a: Option<&RoomTerms>, b: Option<&RoomTerms>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.g == b.g && a.lv == b.lv && a.count() == b.count(),
        _ => false,
    }
}

/// `roomTermsBeat(a, b)`: whether terms `a` replace `b` - a newer generation, then the earlier mint, the lower level,
/// the lower count, the lower signature.
pub fn room_terms_beat(a: &RoomTerms, b: Option<&RoomTerms>) -> bool {
    let Some(b) = b else { return true };
    if a.g != b.g {
        return a.g > b.g;
    }
    if a.tm != b.tm {
        return a.tm < b.tm;
    }
    if a.lv != b.lv {
        return a.lv < b.lv;
    }
    if a.count() != b.count() {
        return a.count() < b.count();
    }
    match (&a.h, &b.h) {
        // JS compares strings by UTF-16 units
        (Some(x), Some(y)) => x.encode_utf16().lt(y.encode_utf16()),
        _ => false,
    }
}

/// A field as `${it?.k ?? d}` writes it.
fn field(it: &Value, k: &str, d: &str) -> String {
    match it.get(k) {
        None | Some(Value::Null) => d.into(),
        v => template_string(v),
    }
}

/// `baseSignature(items)`: what each piece is (template, material, count, tier, enchantments), in order.
pub fn base_signature(items: &[Value]) -> String {
    let parts: Vec<String> = items
        .iter()
        .map(|it| {
            let ench = it.get("enchantments").and_then(Value::as_array).map_or(0, Vec::len);
            format!(
                "{}.{}.{}.{}.{}.{}",
                field(it, "group", ""),
                field(it, "templateIndex", ""),
                field(it, "material", ""),
                field(it, "stackCount", "1"),
                field(it, "rarity", ""),
                ench
            )
        })
        .collect();
    signature_of(&parts.join(","))
}

/// `bonusShare(baseP, ownP)`: the chance over what the base let go that the player's own step keeps.
pub fn bonus_share(base_p: f64, own_p: f64) -> f64 {
    if own_p > base_p && base_p < 1.0 {
        // Math.min(1, x): x is never NaN here (both compares held)
        ((own_p - base_p) / (1.0 - base_p)).min(1.0)
    } else {
        0.0
    }
}

/// A supply the bonus adds: the caller mints it (src/systems/healingSupply.js mintHealingPotion, mintMagickaPotion; src/systems/rest/restItems.js
/// createRestItem by template).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BonusSupply {
    Healing,
    Magicka,
    Rest(i64),
}

/// `rollBonusSupplies(items, side, baseQ, ownQ, rolls)`: one draw for every supply chance whatever it lands - the
/// healing potion, the magicka potion, then each rest supply of the side's table - each a hit under the bonus's
/// share between the base's chance and the player's own. `pile` a deep pile's table, else a looting foe's; `open`
/// whether the rest supplies are minted at all (restItemsAvailable).
pub fn roll_bonus_supplies(
    pile: bool,
    base_q: f64,
    own_q: f64,
    open: bool,
    rolls: &mut dyn FnMut() -> f64,
) -> Vec<BonusSupply> {
    let (b, o) = (healing_supply_chances(base_q), healing_supply_chances(own_q));
    let ((bh, bm), (oh, om)) = if pile {
        ((b.pile_healing, b.pile_magicka), (o.pile_healing, o.pile_magicka))
    } else {
        ((b.enemy_healing, b.enemy_magicka), (o.enemy_healing, o.enemy_magicka))
    };
    let mut out = Vec::new();
    if rolls() < bonus_share(bh / 100.0, oh / 100.0) {
        out.push(BonusSupply::Healing);
    }
    if rolls() < bonus_share(bm / 100.0, om / 100.0) {
        out.push(BonusSupply::Magicka);
    }
    let table: &[(i64, f64)] = if pile { &REST_PILE_CHANCES } else { &REST_FOE_CHANCES };
    let was = rest_loot_chances(table, base_q);
    for (t, pct) in rest_loot_chances(table, own_q) {
        let w = was.iter().find(|(k, _)| *k == t).map_or(0.0, |x| x.1);
        let hit = rolls() < bonus_share(w / 100.0, pct / 100.0);
        if hit && open {
            out.push(BonusSupply::Rest(t));
        }
    }
    out
}

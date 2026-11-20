//! The pure picks of `src/combat/rriEnemyEquipment.js` (Roleplay & Realism: Items' realistic enemy equipment): the
//! mod's custom template indices, the armor piece a class's preference rolls for a slot, and which materials the Orcs
//! convert to Orcish.
//!
//! CLIENT-DECIDES: `assignRriEnemyEquipment` (src/combat/rriEnemyEquipment.js:240) and `convertOrcish` (:434) roll a foe's kit
//! on the page, and the kit is the corpse's loot. Its mint interleaves the item crate's own draws (createWeapon,
//! mintCondition), so it is not ported here; the server would roll and mint the kit at spawn.

/// `RRI_ITEM`: the mod's custom template indices.
pub mod rri_item {
    pub const ARCHERS_AXE: i32 = 513;
    pub const LIGHT_FLAIL: i32 = 514;
    pub const HAUBERK: i32 = 515;
    pub const CHAUSSES: i32 = 516;
    pub const LEFT_SPAULDER: i32 = 517;
    pub const RIGHT_SPAULDER: i32 = 518;
    pub const SOLLERETS: i32 = 519;
    pub const JERKIN: i32 = 520;
    pub const CUISSE: i32 = 521;
    pub const HELMET: i32 = 522;
    pub const BOOTS: i32 = 523;
    pub const GLOVES: i32 = 524;
    pub const LEFT_VAMBRACE: i32 = 525;
    pub const RIGHT_VAMBRACE: i32 = 526;
}
use rri_item as R;

/// `ARMOR_ENUM` (`src/combat/enemyEquipment.js`).
pub mod armor {
    pub const CUIRASS: i32 = 102;
    pub const GAUNTLETS: i32 = 103;
    pub const GREAVES: i32 = 104;
    pub const LEFT_PAULDRON: i32 = 105;
    pub const RIGHT_PAULDRON: i32 = 106;
    pub const HELM: i32 = 107;
    pub const BOOTS: i32 = 108;
}
use armor as A;

/// `coinFlip`: `Range(0, 2) == 0`, one roll.
fn coin_flip(rolls: &mut dyn FnMut() -> f64) -> bool {
    (rolls() * 2.0).floor() == 0.0
}

/// `getArmorTemplateIndex(slot, prefChain, prefLeather, rolls)`: the classic piece, or under `new_armor` (the mod's
/// `newArmor` module) and a preference a coin flip with the chain or leather piece. -1 for a slot it does not know.
pub fn get_armor_template_index(
    slot: &str,
    pref_chain: bool,
    pref_leather: bool,
    new_armor: bool,
    rolls: &mut dyn FnMut() -> f64,
) -> i32 {
    let rand = (pref_chain || pref_leather) && new_armor;
    let mut pick = |classic: i32, chain: i32, leather: i32| {
        if !rand || coin_flip(rolls) {
            classic
        } else if pref_chain {
            chain
        } else {
            leather
        }
    };
    match slot {
        "ChestArmor" => pick(A::CUIRASS, R::HAUBERK, R::JERKIN),
        "LegsArmor" => pick(A::GREAVES, R::CHAUSSES, R::CUISSE),
        "LeftArm" => pick(A::LEFT_PAULDRON, R::LEFT_SPAULDER, R::LEFT_VAMBRACE),
        "RightArm" => pick(A::RIGHT_PAULDRON, R::RIGHT_SPAULDER, R::RIGHT_VAMBRACE),
        "Feet" => pick(A::BOOTS, R::SOLLERETS, R::BOOTS),
        "Gloves" => pick(A::GAUNTLETS, R::GLOVES, R::GLOVES),
        "Head" => pick(A::HELM, R::HELMET, R::HELMET),
        _ => -1,
    }
}

/// `WEAPON_MATERIALS.Mithril` / `Ebony` / `Orcish` and `ARMOR_MATERIAL.Orcish`.
pub const MITHRIL: i32 = 5;
pub const EBONY: i32 = 7;
pub const WEAPON_ORCISH: i32 = 8;
pub const ARMOR_ORCISH: i32 = 0x0208;
/// `MOBILE_TYPES.OrcWarlord`.
pub const ORC_WARLORD: i32 = 24;

/// `convertOrcish`'s gate: an Orc (team `Orcs`) converts four times in five. One roll, drawn only for an Orc.
pub fn orcish_converts_now(team_orcs: bool, rolls: &mut dyn FnMut() -> f64) -> bool {
    team_orcs && (rolls() * 100.0).floor() < 80.0
}

/// `convertOrcish`'s material test: Ebony and up (a Warlord's Mithril and up) under the low byte's mask, so leather
/// and chain never convert.
pub fn orcish_material(material: i32, mobile_type: i32) -> bool {
    let from = if mobile_type == ORC_WARLORD { MITHRIL } else { EBONY };
    (material & 0xff) >= from
}

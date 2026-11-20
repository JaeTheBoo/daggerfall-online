//! The effects on a character as the sheet, the HUD and the motor read them (src/systems/effects.js): the classic
//! effect keys that become a listed buff, the concealment and paralysis reads, and the `served` markers a game
//! server holds on the body. Casting, rolling and ticking an effect stay with the server (and the JS page).

use crate::character::Character;
use crate::js;
use crate::jsval::JsNum;

/// `BUFF_KINDS`: a classic `type,subType` to the entry kind it lists.
pub const BUFF_KINDS: [((i64, i64), &str); 19] = [
    ((25, 255), "slowfall"),
    ((31, 255), "waterWalking"),
    ((23, 0), "chameleonNormal"),
    ((14, 255), "levitate"),
    ((30, 255), "waterBreathing"),
    ((13, 0), "invisNormal"),
    ((13, 1), "invisTrue"),
    ((24, 0), "shadeNormal"),
    ((24, 1), "shadeTrue"),
    ((23, 1), "chameleonTrue"),
    ((26, 255), "freeAction"),
    ((27, 255), "jumping"),
    ((28, 255), "climbing"),
    ((39, 0), "detectMagic"),
    ((39, 1), "detectEnemy"),
    ((39, 2), "detectTreasure"),
    ((19, 255), "silenced"),
    ((15, 255), "light"),
    ((46, 255), "sharedCartography"),
];

/// `CONCEALMENT_KINDS`.
pub const CONCEALMENT_KINDS: [&str; 6] = [
    "invisNormal",
    "invisTrue",
    "chameleonNormal",
    "chameleonTrue",
    "shadeNormal",
    "shadeTrue",
];

/// `CURE_KINDS`: what a Cure effect's sub-type cures.
pub const CURE_KINDS: [&str; 3] = ["disease", "poison", "paralyze"];

/// `WATER_WALKING_SILENT_KIND`.
pub const WATER_WALKING_SILENT_KIND: &str = "waterWalkingSilent";

/// `classicSub(e)`: the classic sub-type, the low byte.
pub fn classic_sub(sub_type: &JsNum) -> i32 {
    js::to_int32(sub_type.num()) & 0xff
}

/// `buffKind(e)`: the listed kind of a classic effect, `None` for one that lists none.
pub fn buff_kind(effect_type: &JsNum, sub_type: &JsNum) -> Option<&'static str> {
    // the JS keys its table by the string `${type},${sub}`
    let key = format!("{},{}", effect_type.to_js_string(), classic_sub(sub_type));
    BUFF_KINDS
        .iter()
        .find(|((t, s), _)| format!("{t},{s}") == key)
        .map(|(_, v)| *v)
}

/// `hasActiveEffect(entity, kind)`: a live (not ended) entry of the kind.
pub fn has_active_effect(e: &Character, kind: &str) -> bool {
    e.effects().iter().any(|a| a.is(kind) && !a.ended)
}

/// `isInvisible(entity)`.
pub fn is_invisible(e: &Character) -> bool {
    has_active_effect(e, "invisNormal") || has_active_effect(e, "invisTrue")
}

/// `isBlending(entity)`.
pub fn is_blending(e: &Character) -> bool {
    has_active_effect(e, "chameleonNormal") || has_active_effect(e, "chameleonTrue")
}

/// `isAShade(entity)`.
pub fn is_a_shade(e: &Character) -> bool {
    has_active_effect(e, "shadeNormal") || has_active_effect(e, "shadeTrue")
}

/// `isMagicallyConcealed(entity)`.
pub fn is_magically_concealed(e: &Character) -> bool {
    is_invisible(e) || is_blending(e) || is_a_shade(e)
}

/// `concealBits(entity)`: invisible 1, blending 2, shade 4; a staff pilot says all three.
pub fn conceal_bits(e: &Character) -> u8 {
    (if e.staff_pilot { 7 } else { 0 })
        | (if is_invisible(e) { 1 } else { 0 })
        | (if is_blending(e) { 2 } else { 0 })
        | (if is_a_shade(e) { 4 } else { 0 })
}

/// `isImmuneToParalysis(entity)`: Free Action, or a staff event's mini boss.
pub fn is_immune_to_paralysis(e: &Character) -> bool {
    has_active_effect(e, "freeAction") || e.staff_boss
}

/// `servedHolds(entity, kind)`: a game server holds the character under an effect of `kind`; its word stands over
/// the page's own wards.
pub fn served_holds(e: &Character, kind: &str) -> bool {
    e.effects()
        .iter()
        .any(|a| a.served && a.is(kind) && !a.ended)
}

/// `entityIsParalyzed(entity)`.
pub fn entity_is_paralyzed(e: &Character) -> bool {
    has_active_effect(e, "paralyze") && (!is_immune_to_paralysis(e) || served_holds(e, "paralyze"))
}

/// `isEntityWaterWalking(entity)`.
pub fn is_entity_water_walking(e: &Character) -> bool {
    has_active_effect(e, "waterWalking") || has_active_effect(e, WATER_WALKING_SILENT_KIND)
}

/// `maxRoundsRemaining(bundle)`: the most rounds any of a bundle's effects has left (`None` reads 0).
pub fn max_rounds_remaining(rounds: &[JsNum]) -> f64 {
    rounds.iter().fold(0.0, |m, r| js::max(m, r.or(0.0)))
}

/// The HUD's spell icon blinks while its bundle has under 2 rounds left (`activeSpellIcons`' `expiring`).
pub fn bundle_expiring(rounds: &[JsNum]) -> bool {
    max_rounds_remaining(rounds) < 2.0
}

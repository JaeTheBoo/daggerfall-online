// The Hand Wraps' template index and its test, and nothing else: no imports, so weapons.js, equipTable.js and
// fpsWeapon.js can ask it without closing a cycle through the home (systems/handWraps.js, which registers its row
// through itemTemplates.js, which imports weapons.js). The page is bible/05-Combat/Hand-Wraps.md.

/** The template: past Climates & Calories' rows, before the crossbow's 564. */
export const HAND_WRAPS_TEMPLATE = 563;

/** Whether an item (or a look's item) is a pair of Hand Wraps. */
export const isHandWraps = (item) => !!item && item.templateIndex === HAND_WRAPS_TEMPLATE;

/** The Hand Wraps a fist strikes with, given what its hand (`own`) and the other hand hold: its own pair, or with its
 *  hand empty the other hand's - both fists are up (combat/twoHands/handsLaw.js), so both wear them. Else null. */
export const fistWrapsOf = (own, other) => (isHandWraps(own) ? own : !own && isHandWraps(other) ? other : null);

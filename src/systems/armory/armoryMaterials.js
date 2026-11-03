// The Armory's materials: what a weapon or a piece of armour is made of. Tamriel's own materials under their own
// names, in the professions' seven tiers. A material is a profile on four axes of 0 to 7 points; every material in
// a tier spends the same points (TIER_BUDGET), so the top of each tier is several equals, not one winner. Each axis
// maps onto a span Daggerfall's own metals already reach (armory.js), so no material passes today's ceiling.
//
// A row's `id` and `code` are its identity in saves, the ledger and the wire: never renumber or reuse one.

/** The points a material of each tier spends across its four axes, tier 1 first. */
export const TIER_BUDGET = Object.freeze([6, 8, 10, 12, 14, 17, 20]);
/** The most points one axis holds. */
export const AXIS_TOP = 7;
/** The axes, in the order a row's `points` lists them. */
export const AXES = Object.freeze(['might', 'lightness', 'durability', 'arcana']);

/** The first material code. Codes sit above Daggerfall's weapon metals (0..9) and below its armour codes
 *  (0x0100 and up), so a code can never be read as one of Daggerfall's. */
export const ARMORY_CODE_FIRST = 64;

/**
 * `points` are might (a weapon's edge, an armour's guard), lightness, durability and arcana. `makes` names the form
 * families it can be made into. `strike` is the Daggerfall metal (0 Iron .. 9 Daedric) that laws still speaking
 * Daggerfall's metals read it as: a foe's least metal to hit, a class's forbidden metals. `sources` are the templates
 * the professions make it from, empty until its node exists. `bane` is Silver's: it bites undead and werecreatures.
 */
const METAL_MAKES = Object.freeze(['blade', 'axe', 'blunt', 'polearm', 'bow', 'crossbow', 'staff', 'mail', 'plate', 'shield']);
const HIDE_MAKES = Object.freeze(['light', 'shield']);
const WOOD_MAKES = Object.freeze(['bow', 'crossbow', 'staff']);

const row = (id, code, name, kind, tier, [might, lightness, durability, arcana], makes, strike, sources, extra = {}) =>
  Object.freeze({
    id,
    code,
    name,
    kind,
    tier,
    points: Object.freeze({ might, lightness, durability, arcana }),
    makes: Object.freeze([...makes]),
    strike,
    sources: Object.freeze([...sources]),
    bane: false,
    ...extra,
  });

export const ARMORY_MATERIALS = Object.freeze([
  // Tier 1
  row('iron', 64, 'Iron', 'metal', 1, [0, 2, 3, 1], METAL_MAKES, 0, [620]),
  row('chitin', 65, 'Chitin', 'shell', 1, [1, 4, 1, 0], ['blade', 'axe', 'polearm', 'bow', 'light', 'shield'], 0, [683]),
  row('pine', 66, 'Pine', 'wood', 1, [1, 3, 1, 1], WOOD_MAKES, 0, [645]),
  // Tier 2
  row('steel', 67, 'Steel', 'metal', 2, [1, 2, 4, 1], METAL_MAKES, 1, [621]),
  row('leather', 68, 'Leather', 'hide', 2, [1, 5, 2, 0], HIDE_MAKES, 1, [665]),
  row('fur', 69, 'Fur', 'hide', 2, [1, 4, 2, 1], HIDE_MAKES, 1, [681, 657]),
  row('oak', 70, 'Oak', 'wood', 2, [2, 3, 2, 1], WOOD_MAKES, 1, [646]),
  // Tier 3
  row('silver', 71, 'Silver', 'metal', 3, [1, 3, 2, 4], METAL_MAKES, 2, [622], { bane: true }),
  row('bonemold', 72, 'Bonemold', 'shell', 3, [3, 3, 3, 1], ['plate', 'shield'], 1, []),
  row('cherry', 73, 'Cherry', 'wood', 3, [2, 3, 2, 3], WOOD_MAKES, 1, [647]),
  // Tier 4
  row('moonstone', 74, 'Moonstone', 'metal', 4, [2, 4, 2, 4], METAL_MAKES, 3, [623]),
  row('dwarven', 75, 'Dwarven', 'metal', 4, [3, 1, 6, 2], METAL_MAKES, 4, [624]),
  row('teak', 76, 'Teak', 'wood', 4, [3, 3, 3, 3], WOOD_MAKES, 3, [648]),
  // Tier 5
  row('mithril', 77, 'Mithril', 'metal', 5, [4, 4, 3, 3], METAL_MAKES, 5, [625]),
  row('glass', 78, 'Glass', 'crystal', 5, [4, 6, 1, 3], ['blade', 'axe', 'polearm', 'bow', 'light', 'shield'], 5, [6]),
  row('hardened-leather', 79, 'Hardened Leather', 'hide', 5, [3, 6, 4, 1], HIDE_MAKES, 5, [666]),
  row('dreugh', 80, 'Dreugh', 'shell', 5, [4, 3, 5, 2], ['plate', 'shield'], 5, [663]),
  row('mahogany', 81, 'Mahogany', 'wood', 5, [4, 3, 3, 4], WOOD_MAKES, 5, [649]),
  // Tier 6
  row('adamantium', 82, 'Adamantium', 'metal', 6, [4, 3, 7, 3], METAL_MAKES, 6, [626]),
  row('ebony', 83, 'Ebony', 'metal', 6, [5, 2, 5, 5], METAL_MAKES, 7, [627, 630]),
  row('orichalcum', 84, 'Orichalcum', 'metal', 6, [6, 1, 6, 4], METAL_MAKES, 8, [628]),
  row('stalhrim', 85, 'Stalhrim', 'crystal', 6, [5, 3, 3, 6], ['blade', 'axe', 'blunt', 'polearm', 'bow', 'plate', 'shield'], 7, []),
  row('dragonscale', 86, 'Dragonscale', 'hide', 6, [5, 6, 4, 2], HIDE_MAKES, 7, [664]),
  row('ironwood', 87, 'Ironwood', 'wood', 6, [5, 2, 7, 3], WOOD_MAKES, 6, [650]),
  row('ghostwood', 88, 'Ghostwood', 'wood', 6, [4, 4, 3, 6], WOOD_MAKES, 7, [651]),
  // Tier 7
  row('daedric', 89, 'Daedric', 'metal', 7, [7, 0, 6, 7], METAL_MAKES, 9, [629]),
]);

const BY_ID = new Map(ARMORY_MATERIALS.map((m) => [m.id, m]));
const BY_CODE = new Map(ARMORY_MATERIALS.map((m) => [m.code, m]));

/** @param {string} id */
export const armoryMaterial = (id) => BY_ID.get(id) ?? null;
/** @param {number} code */
export const armoryMaterialByCode = (code) => BY_CODE.get(code) ?? null;
/** A material's points summed over its four axes. */
export const materialPoints = (/** @type {{ points: Record<string, number> }} */ m) =>
  AXES.reduce((sum, axis) => sum + m.points[axis], 0);

/** Daggerfall's ten metals, Iron 0 .. Daedric 9, as the Armory's materials: the conversion's metal map and each
 *  metal's own strike. */
export const DAGGERFALL_METALS = Object.freeze([
  'iron',
  'steel',
  'silver',
  'moonstone',
  'dwarven',
  'mithril',
  'adamantium',
  'ebony',
  'orichalcum',
  'daedric',
]);

// The Armory's forms: the shape of a weapon or a piece of armour, before its material. One template a form, in the
// reserved range 700..799. A weapon form names its first-person swing; a form whose swing the forge has not made yet
// names it under `awaits` and is not ready, and nothing mints it. Its numbers are the form's own; its material adds
// the rest (armory.js).
//
// A row's `id` and `templateIndex` are its identity in saves, the ledger and the wire: never renumber or reuse one.

export const ARMORY_TEMPLATE_FIRST = 700;
export const ARMORY_TEMPLATE_LAST = 799;

/** The weapon families and the armour families a material's `makes` names. */
export const WEAPON_FAMILIES = Object.freeze(['blade', 'axe', 'blunt', 'polearm', 'bow', 'crossbow', 'staff']);
export const ARMOR_FAMILIES = Object.freeze(['light', 'mail', 'plate', 'shield']);
export const FAMILIES = Object.freeze([...WEAPON_FAMILIES, ...ARMOR_FAMILIES]);

/** The first-person swings a ready weapon form may take: the classic sheets `src/combat/fpsWeapon.js` draws. */
export const SWINGS = Object.freeze(['Dagger', 'LongBlade', 'Staff', 'Mace', 'Flail', 'Warhammer', 'Battleaxe', 'Bow']);

const weapon = (id, templateIndex, name, family, skill, hands, swing, [minDamage, maxDamage], weightKg, price, enchantPoints) =>
  Object.freeze({
    id,
    templateIndex,
    name,
    group: 'Weapons',
    family,
    skill,
    hands,
    swing: SWINGS.includes(swing) ? swing : null,
    awaits: SWINGS.includes(swing) ? null : swing,
    minDamage,
    maxDamage,
    weightKg,
    price,
    enchantPoints,
  });

const armor = (id, templateIndex, name, family, slot, weightKg, hitPoints, price, enchantPoints, shieldGuard = null) =>
  Object.freeze({ id, templateIndex, name, group: 'Armor', family, slot, weightKg, hitPoints, price, enchantPoints, shieldGuard });

export const WEAPON_FORMS = Object.freeze([
  weapon('dagger', 700, 'Dagger', 'blade', 'ShortBlade', 1, 'Dagger', [1, 7], 0.5, 2, 200),
  weapon('shortsword', 701, 'Shortsword', 'blade', 'ShortBlade', 1, 'LongBlade', [1, 9], 2.25, 6, 420),
  weapon('arming-sword', 702, 'Arming Sword', 'blade', 'LongBlade', 1, 'LongBlade', [1, 12], 4, 10, 500),
  weapon('sabre', 703, 'Sabre', 'blade', 'LongBlade', 1, 'LongBlade', [3, 12], 3.75, 12, 525),
  weapon('scimitar', 704, 'Scimitar', 'blade', 'LongBlade', 1, 'LongBlade', [2, 13], 3.5, 14, 525),
  weapon('longsword', 705, 'Longsword', 'blade', 'LongBlade', 1, 'LongBlade', [2, 16], 4.5, 15, 600),
  weapon('katana', 706, 'Katana', 'blade', 'LongBlade', 1, 'LongBlade', [3, 16], 2.5, 25, 600),
  weapon('greatsword', 707, 'Greatsword', 'blade', 'LongBlade', 2, 'LongBlade', [3, 19], 7, 40, 700),
  weapon('hand-axe', 708, 'Hand Axe', 'axe', 'Axe', 1, 'Battleaxe', [1, 10], 2.5, 8, 450),
  weapon('war-axe', 709, 'War Axe', 'axe', 'Axe', 1, 'Battleaxe', [2, 12], 6, 20, 525),
  weapon('battle-axe', 710, 'Battle Axe', 'axe', 'Axe', 2, 'Battleaxe', [2, 16], 7.5, 20, 500),
  weapon('halberd', 711, 'Halberd', 'polearm', 'Axe', 2, 'Halberd', [2, 18], 8, 30, 550),
  weapon('mace', 712, 'Mace', 'blunt', 'BluntWeapon', 1, 'Mace', [1, 12], 4.5, 10, 500),
  weapon('flail', 713, 'Flail', 'blunt', 'BluntWeapon', 2, 'Flail', [2, 14], 7, 15, 450),
  weapon('warhammer', 714, 'Warhammer', 'blunt', 'BluntWeapon', 2, 'Warhammer', [3, 18], 7, 20, 550),
  weapon('staff', 715, 'Staff', 'staff', 'BluntWeapon', 2, 'Staff', [1, 8], 2, 5, 700),
  weapon('spear', 716, 'Spear', 'polearm', 'LongBlade', 2, 'Spear', [2, 17], 4.5, 12, 500),
  weapon('short-bow', 717, 'Short Bow', 'bow', 'Archery', 2, 'Bow', [5, 17], 1, 10, 200),
  weapon('long-bow', 718, 'Long Bow', 'bow', 'Archery', 2, 'Bow', [5, 19], 1.5, 20, 350),
  weapon('crossbow', 719, 'Crossbow', 'crossbow', 'Archery', 2, 'Crossbow', [6, 19], 4, 30, 300),
]);

export const ARMOR_FORMS = Object.freeze([
  armor('cap', 740, 'Cap', 'light', 'Head', 1.25, 1400, 50, 900),
  armor('jerkin', 741, 'Jerkin', 'light', 'ChestArmor', 6.25, 1600, 60, 400),
  armor('left-bracer', 742, 'Left Bracer', 'light', 'LeftArm', 1, 1024, 40, 40),
  armor('right-bracer', 743, 'Right Bracer', 'light', 'RightArm', 1, 1024, 40, 40),
  armor('gloves', 744, 'Gloves', 'light', 'Gloves', 0.75, 1024, 36, 400),
  armor('leggings', 745, 'Leggings', 'light', 'LegsArmor', 1.5, 1400, 54, 50),
  armor('boots', 746, 'Boots', 'light', 'Feet', 1.25, 1250, 35, 175),
  armor('coif', 750, 'Coif', 'mail', 'Head', 2, 1536, 60, 900),
  armor('hauberk', 751, 'Hauberk', 'mail', 'ChestArmor', 10, 2048, 80, 400),
  armor('left-spaulder', 752, 'Left Spaulder', 'mail', 'LeftArm', 1.5, 1024, 52, 40),
  armor('right-spaulder', 753, 'Right Spaulder', 'mail', 'RightArm', 1.5, 1024, 52, 40),
  armor('mitts', 754, 'Mitts', 'mail', 'Gloves', 1, 1536, 40, 400),
  armor('chausses', 755, 'Chausses', 'mail', 'LegsArmor', 2, 1536, 62, 50),
  armor('sollerets', 756, 'Sollerets', 'mail', 'Feet', 1.5, 1536, 42, 175),
  armor('helm', 760, 'Helm', 'plate', 'Head', 2.5, 2560, 80, 900),
  armor('cuirass', 761, 'Cuirass', 'plate', 'ChestArmor', 12.5, 4096, 100, 400),
  armor('left-pauldron', 762, 'Left Pauldron', 'plate', 'LeftArm', 2, 2048, 60, 40),
  armor('right-pauldron', 763, 'Right Pauldron', 'plate', 'RightArm', 2, 2048, 60, 40),
  armor('gauntlets', 764, 'Gauntlets', 'plate', 'Gloves', 1.25, 2048, 50, 400),
  armor('greaves', 765, 'Greaves', 'plate', 'LegsArmor', 2.5, 3072, 80, 50),
  armor('sabatons', 766, 'Sabatons', 'plate', 'Feet', 2, 2560, 50, 175),
  armor('buckler', 770, 'Buckler', 'shield', 'LeftHand', 2, 512, 10, 500, 1),
  armor('round-shield', 771, 'Round Shield', 'shield', 'LeftHand', 4.5, 1280, 20, 650, 2),
  armor('kite-shield', 772, 'Kite Shield', 'shield', 'LeftHand', 7.5, 2048, 30, 1000, 3),
  armor('tower-shield', 773, 'Tower Shield', 'shield', 'LeftHand', 12.5, 2560, 50, 1500, 4),
]);

export const ARMORY_FORMS = Object.freeze([...WEAPON_FORMS, ...ARMOR_FORMS]);

const BY_ID = new Map(ARMORY_FORMS.map((f) => [f.id, f]));
const BY_TEMPLATE = new Map(ARMORY_FORMS.map((f) => [f.templateIndex, f]));

/** @param {string} id */
export const armoryForm = (id) => BY_ID.get(id) ?? null;
/** @param {number} templateIndex */
export const armoryFormByTemplate = (templateIndex) => BY_TEMPLATE.get(templateIndex) ?? null;
/** A weapon form is ready once it has a swing to draw; armour is always ready. */
export const formReady = (/** @type {{ group: string, swing?: string | null }} */ f) => f.group !== 'Weapons' || !!f.swing;

// The crossbow: a one-handed ranged weapon that can be dual wielded, and the bolts it shoots. A custom template past
// DFU's table, fired on the crossbow lane's machines one crossbow or a pair (combat/playerWeapon.js), its own
// full-colour frames (combat/crossbow/crossbowArt.js), scored on Archery. It is a common weapon: sold and found in the six
// metals it is made in (characters/crossbowIds.js CROSSBOW_METALS). Its bolts fly as shafts, as arrows do, and are found
// and sold as arrows are; a rare find of bolts is the loot door's last draw, and the Last Lock its Dwemer record.

import {
  registerCustomTemplates,
  registerCustomItemsForGroup,
  registerAmmunition,
  registerTemplateLore,
  registerOwnItemImage,
  mintCondition,
  setItemFields,
} from './item/itemTemplates.js';
import { addVendorTextures, vendorTextureCount } from './textureReplacement.js';
import { registerUniqueFind, registerLegendary, FOE_FAMILIES } from './loot/lootRarity.js';
import { APP_ROOT } from './appRoot.js';
import { SKILLS } from './skills.js';
import { EQUIP_SLOTS } from '../characters/paperdoll/paperdoll.js'; // the slot a hand's weapon is worn in
import {
  CROSSBOW_TEMPLATE,
  BOLT_TEMPLATE,
  CROSSBOW_ARCHIVE,
  BOLT_ARCHIVE,
  CROSSBOW_SPAN,
  CROSSBOW_METALS,
  crossbowMetal,
} from '../characters/crossbowIds.js';

export { CROSSBOW_TEMPLATE, BOLT_TEMPLATE, CROSSBOW_ARCHIVE, BOLT_ARCHIVE, CROSSBOW_METALS };

/** The group both are in: weapons, as arrows are. */
const CROSSBOW_GROUP = 'Weapons';

/** The rows, in DFU's ItemTemplates.txt columns. The crossbow: 3 kg and 220 gold before its metal, one-handed, as common
 *  as a bow (rarity 1). The bolts: an arrow's row, a stack a find. */
export const CROSSBOW_TEMPLATES = Object.freeze([
  {
    index: CROSSBOW_TEMPLATE,
    name: 'Crossbow',
    baseWeight: 3,
    hitPoints: 600,
    basePrice: 220,
    enchantmentPoints: 300,
    rarity: 1,
    drawOrderOrEffect: 100, // BlitItems' layer: weapons draw last, over the hand
    isBluntWeapon: false,
    isOneHanded: true,
    worldTextureArchive: CROSSBOW_ARCHIVE,
    worldTextureRecord: 0,
    playerTextureArchive: CROSSBOW_ARCHIVE,
    playerTextureRecord: 0,
  },
  {
    index: BOLT_TEMPLATE,
    name: 'Crossbow Bolt',
    baseWeight: 0.1,
    hitPoints: 1,
    basePrice: 1,
    enchantmentPoints: 60,
    rarity: 1,
    drawOrderOrEffect: 0,
    stackable: true,
    isNotRepairable: true,
    hasNoEncumbrance: true, // an arrow's: ammunition weighs nothing in classic
    worldTextureArchive: BOLT_ARCHIVE,
    worldTextureRecord: 0,
    playerTextureArchive: 0, // ammunition is never worn
    playerTextureRecord: 0,
  },
]);
registerCustomTemplates(CROSSBOW_TEMPLATES);
registerAmmunition(BOLT_TEMPLATE);
// both on the Weapons shelves and in the random weapon roll, as DFU's custom items are (DaggerfallLoot.cs:255-287,
// ItemBuilder.cs:382-390): the crossbow at a random metal it is made in, the bolts as the arrow's arm mints a stack
export const crossbowItemsForGroup = (group) => (group === CROSSBOW_GROUP ? [CROSSBOW_TEMPLATE, BOLT_TEMPLATE] : []);
registerCustomItemsForGroup(crossbowItemsForGroup);

export const isCrossbow = (item) => item?.templateIndex === CROSSBOW_TEMPLATE;
export const isBolt = (item) => item?.templateIndex === BOLT_TEMPLATE;

/** What it is, under its name. */
export const CROSSBOW_LORE = Object.freeze({
  crossbow:
    'A short crossbow, light enough for one hand: a steel prod on a wooden stock, spanned by a lever along the tiller. It looses a bolt harder than a short bow, and slowly enough that a pair is carried.',
  bolt: 'A short, heavy crossbow bolt with a square iron head and leather fletching.',
});
registerTemplateLore(CROSSBOW_TEMPLATE, CROSSBOW_LORE.crossbow);
registerTemplateLore(BOLT_TEMPLATE, CROSSBOW_LORE.bolt);

/** The skill a hit with it is scored on. */
export const CROSSBOW_SKILL = SKILLS.Archery;
export const CROSSBOW_DAMAGE = CROSSBOW_SPAN;

/** Mint one, in a metal it is made in (a finer one asked for is its finest). */
export function createCrossbow({ material = CROSSBOW_METALS.Steel, condition = null } = {}) {
  const item = mintCondition(
    setItemFields({
      group: CROSSBOW_GROUP,
      templateIndex: CROSSBOW_TEMPLATE,
      material: crossbowMetal(material),
      flags: 0,
      variant: 0,
      message: 0,
      stackCount: 1,
    }),
  );
  if (condition != null) item.currentCondition = Math.max(0, Math.min(item.maxCondition ?? condition, condition));
  return item;
}

/** Mint a stack of bolts. Material 0, as CreateWeapon's arrow arm does: ammunition takes no metal. */
export function createBolts(stackCount = 20) {
  return mintCondition(
    setItemFields({
      group: CROSSBOW_GROUP,
      templateIndex: BOLT_TEMPLATE,
      material: 0,
      flags: 0,
      variant: 0,
      message: 0,
      stackCount: Math.max(1, stackCount | 0),
    }),
  );
}

// ── THE RARE FIND AND THE DWEMER RECORD ─────────────────────────────

/** THE HELD DRAW: a find of no prize, on the rarest curve (UNIQUE_WEIGHTS from tier 4), that takes its chance's draw and
 *  one more when it fires - so every seeded list draws what it drew (the owner). It is the unique pass's one find. */
registerUniqueFind({
  id: 'held-draw',
  minTier: 4,
  mint: (rolls = Math.random) => {
    rolls();
    return [];
  },
});

/** The bolts' rare find, a final one (lootRarity.js rollFinalFinds, the loot door's last draw): its curve per mille of
 *  a list, the tier it begins at, and its stack, counted on one draw. It rolls with the loot ladder off too. */
export const BOLT_FIND_WEIGHTS = Object.freeze({ base: 6, perTier: 2.5, cap: 60 });
export const BOLT_FIND_MIN_TIER = 1;
export const BOLT_FIND_STACK = Object.freeze({ min: 4, max: 12 });
export const boltFindStack = (rolls = Math.random) =>
  BOLT_FIND_STACK.min +
  Math.min(BOLT_FIND_STACK.max - BOLT_FIND_STACK.min, Math.floor(rolls() * (BOLT_FIND_STACK.max - BOLT_FIND_STACK.min + 1)));
registerUniqueFind({
  id: 'crossbow-bolts',
  final: true,
  minTier: BOLT_FIND_MIN_TIER,
  weights: BOLT_FIND_WEIGHTS,
  mint: (rolls = Math.random) => [createBolts(boltFindStack(rolls))],
});

/** THE LAST LOCK: a Dwemer crossbow's Legendary record. No roll lands on it (`unrolled`), so every crossbow rolls up as
 *  it did; a held one keeps it. Its signature is what it does to the user, and its power the Dwemer's quarrel with the
 *  Daedra (lootPowers.js's bane, on its own shots). */
registerLegendary({
  id: 'the-last-lock',
  name: 'The Last Lock',
  group: CROSSBOW_GROUP,
  templates: [CROSSBOW_TEMPLATE],
  unrolled: true,
  affixes: [
    { id: 'damage', value: 20 },
    { id: 'stat', param: 'agility', value: 10 },
    { id: 'skill', param: SKILLS.Archery, value: 30 },
  ],
  enchantment: { type: 3, param: 20 }, // CastWhenStrikes - the bolt carries a spell
  lore: 'The Dwemer left no instructions and no second one.',
  power: Object.freeze({
    name: 'Dwemer Defiance',
    kind: 'bane',
    foes: FOE_FAMILIES.daedra,
    pct: 50,
    brief: '+50% vs daedra and atronachs',
    text: 'Its bolts deal 50% more damage to daedra, atronachs, imps and gargoyles. The Dwemer knelt to none of them',
  }),
  hint: 'No longer found',
});

// ── ITS PICTURES ─────────────────────────────────────────────────────
//
// Rendered from the owner's Crossbows.blend, a metal apiece and undyed: the inventory's from above, and the doll's the
// same view held front down toward the other hand, the fist's gap cut across the stock behind the trigger. Archive 564
// holds three records a metal; 565 the bolts' one.

/** The records of archive 564 for a metal, by job: `metal * 3 + job`. */
export const CROSSBOW_ART_JOBS = Object.freeze({ icon: 0, doll: 1, dollLeft: 2 });
const ART_METALS = Object.freeze(['iron', 'steel', 'silver', 'elven', 'dwarven', 'mithril']);
/** Where each hand's picture is laid on the doll, in screen px: its grip on that hand's fist. */
export const CROSSBOW_PAPERDOLL_OFFSET = Object.freeze({
  right: Object.freeze({ x: 208, y: 93 }),
  left: Object.freeze({ x: 246, y: 86 }),
});
export const crossbowArtRecord = (material, job) => crossbowMetal(material) * 3 + job;
export const CROSSBOW_ICON_FILES = Object.freeze([
  ...ART_METALS.flatMap((metal, i) => [
    { archive: CROSSBOW_ARCHIVE, record: i * 3 + CROSSBOW_ART_JOBS.icon, frame: 0, file: `crossbow/crossbow-icon-${metal}.png` },
    { archive: CROSSBOW_ARCHIVE, record: i * 3 + CROSSBOW_ART_JOBS.doll, frame: 0, file: `crossbow/crossbow-doll-${metal}.png`, offset: CROSSBOW_PAPERDOLL_OFFSET.right },
    { archive: CROSSBOW_ARCHIVE, record: i * 3 + CROSSBOW_ART_JOBS.dollLeft, frame: 0, file: `crossbow/crossbow-doll-left-${metal}.png`, offset: CROSSBOW_PAPERDOLL_OFFSET.left },
  ]),
  { archive: BOLT_ARCHIVE, record: 0, frame: 0, file: 'crossbow/bolt-icon.png' },
]);
/** The record an item wears: on the doll its hand's (the left's only when worn there), in a list the whole crossbow. */
export function crossbowImageRecord(item, forPaperDoll) {
  if (!forPaperDoll) return crossbowArtRecord(item?.material, CROSSBOW_ART_JOBS.icon);
  const left = item?.equipSlot === EQUIP_SLOTS.LeftHand;
  return crossbowArtRecord(item?.material, left ? CROSSBOW_ART_JOBS.dollLeft : CROSSBOW_ART_JOBS.doll);
}
registerOwnItemImage(CROSSBOW_TEMPLATE, (item, { forPaperDoll = false } = {}) => ({
  archive: CROSSBOW_ARCHIVE,
  record: crossbowImageRecord(item, forPaperDoll),
}));
registerOwnItemImage(BOLT_TEMPLATE, () => ({ archive: BOLT_ARCHIVE, record: 0 }));

export const crossbowIconUrl = (file) =>
  new URL(`art/${file}`, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href;

let _installed = false;
/** Register the pictures once - archives 564 and 565 exist only as this art (`standIn`). `fetchBytes` is the test's door. */
export function installCrossbowIcons({ fetchBytes = null } = {}) {
  if (_installed && vendorTextureCount() > 0) return 0;
  _installed = true;
  const load =
    fetchBytes ??
    (async (name) => {
      const response = await fetch(crossbowIconUrl(name));
      if (!response.ok) throw new Error(`${name}: ${response.status}`);
      return new Uint8Array(await response.arrayBuffer());
    });
  return addVendorTextures(
    CROSSBOW_ICON_FILES.map(({ archive, record, frame, file, offset }) => ({
      archive,
      record,
      frame,
      fileName: file,
      standIn: true,
      offset,
      load: () => load(file),
    })),
  );
}

// @ts-check
// ═══════════════════════════════════════════════════════════════════
// GEM2 (2026-10-09) — THE GRADED GEMS.
//
// Gem Sockets (bible/06-Systems/Gem-Sockets.md section 4; Mac: "Id
// like to have and show weapons with physical gem slots that can be
// slotted into, along with introducing new gem items into the world
// loot pool and world bosses"). DFU's eight gems are the plain grade;
// this file owns the port's four others of each - Chipped, Flawed,
// Flawless, Perfect - thirty-two rows of its own (1900-1931,
// lootRarity.js GEM_GRADE_TEMPLATE_BASE), and where they are found:
//   - THE WORLD'S GEM FIND (rollGemFind): every door the ladder rolls
//     at has a chance at one, by the source's tier, its kind and luck -
//     registered with the door (lootRarity.js registerGemFind), whose
//     very last draw it is (law 9: every draw before it stays its
//     seed's);
//   - THE BOSSES' GEMS (bossGems): the Warden's, the Old Coil's and the
//     Brass Remnant's spoils, at a boss's grade, after their cards.
//
// A graded gem is a gem in every way DFU's are: the Gems group (worn as
// a crystal, as a Ruby is - equipTable.js getEquipSlot), an ingredient
// that stacks with its own row alone (inventory.js isStackable /
// stacksWith: one template, one stack), on its kind's own DFU art
// (TEXTURE.254), the grade in its name. No counter stocks one: the rows
// are in no group's enum a shelf draws from (the Sigil Stone's law).
// Its line, by grade, is lootRarity.js GEM_GRADE_LINES - one table for
// the plain grade and the four.
//
// Registered at import: systems/worldTick.js and scenes/shared.js
// import this, as they import the Ayleid stones and the gate's spoils,
// so every host has the rows before a save carrying one loads.
// ═══════════════════════════════════════════════════════════════════

import {
  registerCustomTemplates,
  registerOwnItemImage,
  templateByIndex,
  mintCondition,
  setItemFields,
} from './item/itemTemplates.js';
import {
  GEM_IDS,
  GEM_ROW_GRADES,
  GEM_GRADES,
  GEM_NAMES,
  gemId,
  gemTemplateOf,
  registerGemFind,
  SOURCE_MULT,
  luckMult,
  lootRarityOn,
  legendaryById,
  powerOf,
} from './loot/lootRarity.js';
import { GEM_GRADE_PRICE, gradedGemPrice, ALL_GEM_IDS } from './loot/gemGrades.js'; // GEM-GRADES: the grade's price ladder, one home
import { GEM_PICTURE_ARCHIVE, gemPictureRecord, imprintGemPictureRecord } from './loot/gemPicture.js';
import { UNKNOWN_GEM_TYPES } from '../net/gemVeins.js';
import { enemyGemShare } from '../net/enemyGemShare.js';
import { UNKNOWN_GEM_ROWS, UNKNOWN_GEM_TEMPLATE_BASE } from '../net/unknownGemLaw.js';
import { SPECIAL_GEM_ROWS, specialGemById } from '../net/specialGemLaw.js';
import { IMPRINT_GEM_ROW, IMPRINT_GEM_TEMPLATE } from './loot/imprintGem.js';
import { PROVENANCE_RE } from '../net/recipeLaw.js';

/** A graded row's price against its kind's DFU row - GEM-GRADES (CLOTH-GEMS): its one home is the leaf the jeweller's
 *  law reads too (systems/loot/gemGrades.js GEM_GRADE_PRICE, gradedGemPrice), re-exported here. Its rarity against the
 *  kind's: a Chipped stone two below, a Perfect one six above. */
export { GEM_GRADE_PRICE };
export const GEM_GRADE_RARITY = Object.freeze({ chipped: -2, flawed: -1, plain: 0, flawless: 3, perfect: 6 });
/** The thirty-two rows, in DFU's ItemTemplates.txt columns: the kind's weight, wear, points and art; the grade's name,
 *  price and rarity; an ingredient, as every DFU gem is (so a stack is one row's). */
export const GEM_GRADE_ROWS = Object.freeze(
  GEM_ROW_GRADES.flatMap((grade) =>
    GEM_IDS.map((kind, k) => {
      const dfu = /** @type {any} */ (templateByIndex(k));
      return Object.freeze({
        index: /** @type {number} */ (gemTemplateOf(gemId(kind, grade))),
        name: GEM_NAMES[gemId(kind, grade)],
        baseWeight: dfu.baseWeight,
        hitPoints: dfu.hitPoints,
        basePrice: gradedGemPrice(dfu.basePrice, grade),
        enchantmentPoints: dfu.enchantmentPoints,
        rarity: Math.max(1, Math.min(20, dfu.rarity + GEM_GRADE_RARITY[grade])),
        isIngredient: true,
        worldTextureArchive: dfu.worldTextureArchive,
        worldTextureRecord: dfu.worldTextureRecord,
      });
    }),
  ),
);
registerCustomTemplates(GEM_GRADE_ROWS);
registerCustomTemplates(UNKNOWN_GEM_ROWS);
registerCustomTemplates([IMPRINT_GEM_ROW]);
registerCustomTemplates(SPECIAL_GEM_ROWS);
for (const id of ALL_GEM_IDS) {
  const picture = Object.freeze({ archive: GEM_PICTURE_ARCHIVE, record: gemPictureRecord(id) });
  // each kind and grade its own picture in a list. A worn gem keeps DFU's place on the doll, and an artifact made on a
  // gem keeps its own art
  registerOwnItemImage(gemTemplateOf(id), (item, { forPaperDoll = false } = {}) =>
    forPaperDoll || item.artifact ? null : picture,
  );
}

// an imprint gem in the colour of the power it holds
registerOwnItemImage(IMPRINT_GEM_TEMPLATE, (item) => ({
  archive: GEM_PICTURE_ARCHIVE,
  record: imprintGemPictureRecord(item?.imprint),
}));

/** ONE GEM, minted on its row - DFU's own for a plain id, the port's for a graded one; null for no gem. */
export function mintGem(/** @type {string} */ id) {
  const t = gemTemplateOf(id);
  return t == null ? null : mintCondition(setItemFields({ group: 'Gems', templateIndex: t }));
}

/**
 * One Unknown Gem of `type`, carrying the service's record of it, or null for no type or no id.
 * @param {string} type @param {string} id the record's id, 16 hex digits
 */
export function mintUnknownGem(type, id) {
  const index = UNKNOWN_GEM_TYPES.indexOf(type);
  if (index < 0 || typeof id !== 'string' || !PROVENANCE_RE.test(id)) return null;
  const templateIndex = UNKNOWN_GEM_TEMPLATE_BASE + index;
  return mintCondition(setItemFields({ group: 'UselessItems2', templateIndex, provenance: id }));
}

/** A special gem as a picture draws it, with no record: never an item of anyone's list. @param {string} gemId */
export const specialGemSample = (gemId) =>
  setItemFields({ group: 'UselessItems2', templateIndex: specialGemById(gemId)?.templateIndex });

/**
 * One special gem, carrying the service's record of it, or null for no such gem or no id.
 * @param {string} gemId the gem's own id @param {string} record the record's id, 16 hex digits
 */
export function mintSpecialGem(gemId, record) {
  const gem = specialGemById(gemId);
  if (!gem || typeof record !== 'string' || !PROVENANCE_RE.test(record)) return null;
  return mintCondition(
    setItemFields({ group: 'UselessItems2', templateIndex: gem.templateIndex, provenance: record }),
  );
}

/**
 * One imprint gem of a Legendary's power, or null for a record with none.
 * @param {string} recordId the Legendary's record id
 * @param {{ bound?: boolean }} [marks] `bound` when it may never leave its owner
 */
export function mintImprintGem(recordId, { bound = false } = {}) {
  if (!legendaryById(recordId) || !powerOf(recordId)) return null;
  const item = setItemFields({ group: 'UselessItems2', templateIndex: IMPRINT_GEM_TEMPLATE, imprint: recordId });
  if (bound) item.bound = true;
  return mintCondition(item);
}

// ── where they are found ──────────────────────────────────────────────
/** The world's chance at a gem, per mille: `base` and `perTier` a tier of the source to `cap`, a pile 1.3 times and a
 *  boss 2.5 (the ladder's SOURCE_MULT), the finder's live Luck through the ladder's own multiplier (luckMult), and of
 *  all that the share an Admin leaves the enemies (net/enemyGemShare.js): veins are where gems come from. */
export const GEM_FIND = Object.freeze({ base: 10, perTier: 2, cap: 50 });
/** The grade a source's tier gives: from `tier` on, each grade's weight (GEM_GRADES' order - chipped, flawed, plain,
 *  flawless, perfect), never a Perfect one. A boss reads GEM_BOSS_TIERS deeper. */
export const GEM_GRADE_BANDS = Object.freeze([
  Object.freeze({ tier: 0, weights: Object.freeze([70, 30, 0, 0, 0]) }),
  Object.freeze({ tier: 5, weights: Object.freeze([40, 45, 15, 0, 0]) }),
  Object.freeze({ tier: 10, weights: Object.freeze([10, 40, 40, 10, 0]) }),
  Object.freeze({ tier: 15, weights: Object.freeze([0, 25, 45, 30, 0]) }),
  Object.freeze({ tier: 20, weights: Object.freeze([0, 0, 60, 40, 0]) }),
]);
export const GEM_BOSS_TIERS = 4;
/** Per mille that a source finds a gem. Nothing with the ladder off. */
export function gemFindChance({ kind = 'corpse', tier = 0, boss = false, luck = 50 } = {}) {
  if (!lootRarityOn()) return 0;
  const mult = boss ? SOURCE_MULT.boss : (SOURCE_MULT[kind] ?? 1);
  const whole = (GEM_FIND.base + GEM_FIND.perTier * Math.max(0, tier)) * mult * luckMult(luck);
  return Math.max(0, Math.min(GEM_FIND.cap, whole)) * enemyGemShare();
}
/** The band a source's tier reads (a boss GEM_BOSS_TIERS deeper). */
export function gemGradeBand({ tier = 0, boss = false } = {}) {
  const t = Math.max(0, tier | 0) + (boss ? GEM_BOSS_TIERS : 0);
  let band = GEM_GRADE_BANDS[0];
  for (const b of GEM_GRADE_BANDS) if (t >= b.tier) band = b;
  return band;
}
/** One gem by its grades' weights: the grade, then the kind evenly over the eight - two draws.
 *  @param {readonly number[]} weights in GEM_GRADES' order @param {() => number} rolls */
function gemByWeights(weights, rolls) {
  const total = weights.reduce((n, w) => n + w, 0);
  let r = rolls() * total,
    g = 0;
  while (g < weights.length - 1 && r >= weights[g]) {
    r -= weights[g];
    g++;
  }
  const kind = GEM_IDS[Math.min(GEM_IDS.length - 1, Math.floor(rolls() * GEM_IDS.length))];
  return mintGem(gemId(kind, GEM_GRADES[g]));
}
/** One gem at a source's grade (gemGradeBand) - two draws. */
export const rollGem = (source, rolls = Math.random) => gemByWeights(gemGradeBand(source).weights, rolls);
/** The world's gem find at one door: one draw for the chance, made whatever the share is so a seed's later draws never
 *  move, and two more when it lands (rollGem). Answers the items to add - most often none. */
export function rollGemFind(source, rolls = Math.random) {
  if (!lootRarityOn() || !(rolls() * 1000 < gemFindChance(source ?? {}))) return [];
  const gem = rollGem(source ?? {}, rolls);
  return gem ? [gem] : [];
}
registerGemFind(rollGemFind);

/** The world bosses' gems: how many each one's spoils carry. An Admin's share of the enemies' gems never touches them.
 *  The Old Coil's go to a ship that dealt (systems/serpent/serpentSpoils.js). */
export const BOSS_GEMS = Object.freeze({ gate: 1, serpent: 1, abyss: 2, dragon: 1 });
/** A world boss's grades, by weight in GEM_GRADES' order: Flawless, and one in seven or so Perfect. */
export const BOSS_GEM_WEIGHTS = Object.freeze([0, 0, 0, 85, 15]);
/** A boss's gems, each known (a gem is always known - it carries no enchantment) - two draws a gem. */
export function bossGems(/** @type {string} */ boss, rolls = Math.random) {
  if (!lootRarityOn()) return []; // with the ladder off no graded gem is found - a boss's last draws, so nothing before them moves
  const out = [];
  for (let i = 0; i < (BOSS_GEMS[boss] ?? 0); i++) {
    const g = gemByWeights(BOSS_GEM_WEIGHTS, rolls);
    if (g) out.push(g);
  }
  return out;
}

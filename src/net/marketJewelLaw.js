// @ts-check
// The Market's jewellery, gem and Socket Kit filters. The Market tab draws them and sends what a player picked, and the
// account service reads the same picks into its query, so a page of results holds only what matches. Pure: both ends read it.

import { EVERY_JEWEL_PIECE, JEWEL_METALS, JEWELCRAFTING_RECIPES, RETIRED_JEWEL_RECIPES } from './recipeLaw.js';
import { SOCKET_GEAR, SOCKET_KITS } from './socketLaw.js';
import { UNKNOWN_GEM_TYPES } from './gemVeins.js';
import { UNKNOWN_GEM_TEMPLATE_BASE } from './unknownGemLaw.js';
import { SPECIAL_GEMS, SPECIAL_GEM_RARITIES } from './specialGemLaw.js';
import { IMPRINT_GEM_TEMPLATE } from '../systems/loot/imprintGem.js';
import { allLegendaries, powerOf } from '../systems/loot/lootRarity.js';
import { GEM_GRADE_WORDS, GEM_IDS, GEM_ROW_GRADES, gemId, gemTemplateOf } from '../systems/loot/gemGrades.js';

/** The family a view files jewellery and loose gems under. */
export const JEWELLERY_FAMILY = 'jewellery';
/** The family the Materials view files ordinary gems under. */
export const GEM_FAMILY = 'gems';

/** The accessories the filter offers, each `[id, name]`, in the bench's order. */
export const JEWEL_PIECE_CHOICES = Object.freeze(
  EVERY_JEWEL_PIECE.map((piece) => Object.freeze(/** @type {[string, string]} */ ([piece.id, piece.word]))),
);
/** The metals the filter offers, each `[id, name]`, plainest first. */
export const JEWEL_METAL_CHOICES = Object.freeze(
  JEWEL_METALS.map((metal) => Object.freeze(/** @type {[string, string]} */ ([metal.id, metal.word]))),
);
/** The grades the Goods' gem filter offers, each `[id, name]`. Plain gems sell from the Stores, never from a pack. */
export const GEM_GRADE_CHOICES = Object.freeze(
  GEM_ROW_GRADES.map((grade) => Object.freeze(/** @type {[string, string]} */ ([grade, GEM_GRADE_WORDS[grade]]))),
);

/** An asked id when the list offers it, or null. */
const offered = (/** @type {unknown} */ id, /** @type {ReadonlyArray<string>} */ ids) =>
  typeof id === 'string' && ids.includes(id) ? id : null;
const idsOf = (/** @type {ReadonlyArray<ReadonlyArray<string>>} */ choices) => choices.map(([id]) => id);

/**
 * The accessories a read asks for: a piece, a metal or both. Null when it asks for neither.
 * @param {any} asked `{ piece?, metal? }` as the request carries it
 * @returns {{ piece: string|null, metal: string|null } | null}
 */
export function jewelFilterOf(asked) {
  const piece = offered(asked?.piece, idsOf(JEWEL_PIECE_CHOICES));
  const metal = offered(asked?.metal, idsOf(JEWEL_METAL_CHOICES));
  return piece || metal ? { piece, metal } : null;
}

/**
 * The recipe ids whose pieces a jewellery filter lets through.
 * @param {{ piece: string|null, metal: string|null }} filter {@link jewelFilterOf}'s answer
 * @returns {string[]}
 */
export function jewelFilterRecipes({ piece, metal }) {
  const metalKey = JEWEL_METALS.find((row) => row.id === metal)?.key ?? null;
  return [...JEWELCRAFTING_RECIPES, ...RETIRED_JEWEL_RECIPES]
    .filter((recipe) => (!piece || recipe.product === piece) && (!metalKey || recipe.metal === metalKey))
    .map((recipe) => recipe.id);
}

/** The sorts of gem the Goods tell apart: ordinary, Unknown, special and imprint gems. */
export const GEM_SORTS = Object.freeze(['plain', 'unknown', 'special', 'imprint']);
/** The Legendaries whose powers an imprint gem may hold, by record id. Read when asked, as some join after this file. */
export const imprintPowerIds = () =>
  allLegendaries()
    .map(({ id }) => id)
    .filter((id) => powerOf(id));

/** What a Goods read asks of its gems: the item group and the templates that match, and for an imprint gem the power it
 *  holds, or null for any. @typedef {{ group: string, templates: number[], power: string|null }} GemFilter */

/** The item group of the gems that are one of a kind, as they are minted (systems/gems.js). */
const RECORDED_GEM_GROUP = 'UselessItems2';

/** Ordinary gems, by kind and grade. @param {any} asked @returns {GemFilter} */
function plainGems(asked) {
  const kind = offered(asked.kind, GEM_IDS);
  const grade = offered(asked.grade, GEM_ROW_GRADES);
  const templates = (grade ? [grade] : GEM_ROW_GRADES).flatMap((eachGrade) =>
    (kind ? [kind] : GEM_IDS).map((eachKind) => /** @type {number} */ (gemTemplateOf(gemId(eachKind, eachGrade)))),
  );
  return { group: 'Gems', templates, power: null };
}

/** The gems of each sort that match what is asked of it. @type {Readonly<Record<string, (asked: any) => GemFilter>>} */
const GEMS_OF_SORT = Object.freeze({
  plain: plainGems,
  unknown: ({ type }) => ({
    group: RECORDED_GEM_GROUP,
    templates: UNKNOWN_GEM_TYPES.flatMap((one, index) =>
      !offered(type, UNKNOWN_GEM_TYPES) || one === type ? [UNKNOWN_GEM_TEMPLATE_BASE + index] : [],
    ),
    power: null,
  }),
  special: ({ stone, rarity }) => {
    const gems = SPECIAL_GEMS.some((gem) => gem.id === stone)
      ? SPECIAL_GEMS.filter((gem) => gem.id === stone)
      : SPECIAL_GEMS;
    const ofRarity = offered(rarity, SPECIAL_GEM_RARITIES) ? gems.filter((gem) => gem.rarity === rarity) : gems;
    return { group: RECORDED_GEM_GROUP, templates: ofRarity.map((gem) => gem.templateIndex), power: null };
  },
  imprint: ({ power }) => ({
    group: RECORDED_GEM_GROUP,
    templates: [IMPRINT_GEM_TEMPLATE],
    power: offered(power, imprintPowerIds()),
  }),
});

/**
 * The loose gems a Goods read asks for: a sort with what tells its gems apart, or an ordinary gem's kind and grade
 * alone. Null when it asks for none of them.
 * @param {any} asked `{ sort?, kind?, grade?, type?, stone?, rarity?, power? }` as the request carries it
 * @returns {GemFilter | null}
 */
export function gemFilterOf(asked) {
  const sort = offered(asked?.sort, GEM_SORTS);
  if (sort) return GEMS_OF_SORT[sort](asked);
  return offered(asked?.kind, GEM_IDS) || offered(asked?.grade, GEM_ROW_GRADES) ? plainGems(asked) : null;
}

/** The sockets the Socket Kits are for: a piece's first, second and third. */
export const KIT_SOCKETS = Object.freeze([...new Set(SOCKET_KITS.map((kit) => kit.nth))].sort());

/**
 * The Socket Kits a read asks for: by their gear, by the socket they are for, or both. Null when it asks for neither.
 * @param {any} asked `{ gear?, nth? }` as the request carries it
 * @returns {{ gear: string|null, nth: number|null } | null}
 */
export function kitFilterOf(asked) {
  const gear = offered(asked?.gear, SOCKET_GEAR);
  const nth = KIT_SOCKETS.includes(asked?.nth) ? asked.nth : null;
  return gear || nth ? { gear, nth } : null;
}

/** The recipe ids of the Socket Kits a kit filter lets through.
 *  @param {{ gear: string|null, nth: number|null }} filter {@link kitFilterOf}'s answer @returns {string[]} */
export const kitFilterRecipes = ({ gear, nth }) =>
  SOCKET_KITS.filter((kit) => (!gear || kit.gear === gear) && (!nth || kit.nth === nth)).map((kit) => kit.id);

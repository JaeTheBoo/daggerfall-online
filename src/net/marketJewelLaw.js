// @ts-check
// The Market's jewellery, gem and Socket Kit filters. The Market tab draws them and sends what a player picked, and the
// account service reads the same picks into its query, so a page of results holds only what matches. Pure: both ends read it.

import { EVERY_JEWEL_PIECE, JEWEL_METALS, JEWELCRAFTING_RECIPES, RETIRED_JEWEL_RECIPES } from './recipeLaw.js';
import { SOCKET_GEAR, SOCKET_KITS } from './socketLaw.js';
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
  return [...JEWELCRAFTING_RECIPES, ...RETIRED_JEWEL_RECIPES].filter(
    (recipe) => (!piece || recipe.product === piece) && (!metalKey || recipe.metal === metalKey),
  ).map((recipe) => recipe.id);
}

/**
 * The loose gems a Goods read asks for: a kind, a grade or both. Null when it asks for neither.
 * @param {any} asked `{ kind?, grade? }` as the request carries it
 * @returns {{ kind: string|null, grade: string|null } | null}
 */
export function gemFilterOf(asked) {
  const kind = offered(asked?.kind, GEM_IDS);
  const grade = offered(asked?.grade, GEM_ROW_GRADES);
  return kind || grade ? { kind, grade } : null;
}

/**
 * The item templates of the gems a gem filter lets through.
 * @param {{ kind: string|null, grade: string|null }} filter {@link gemFilterOf}'s answer
 * @returns {number[]}
 */
export function gemFilterTemplates({ kind, grade }) {
  const kinds = kind ? [kind] : GEM_IDS;
  const grades = grade ? [grade] : GEM_ROW_GRADES;
  return grades.flatMap((eachGrade) =>
    kinds.map((eachKind) => /** @type {number} */ (gemTemplateOf(gemId(eachKind, eachGrade)))),
  );
}

/**
 * The gear whose Socket Kits a read asks for, or null when it asks for none.
 * @param {any} asked `{ gear? }` as the request carries it
 * @returns {string|null}
 */
export const kitFilterOf = (asked) => offered(asked?.gear, SOCKET_GEAR);

/** The recipe ids of the Socket Kits made for a kind of gear. @param {string} gear @returns {string[]} */
export const kitFilterRecipes = (gear) => SOCKET_KITS.filter((kit) => kit.gear === gear).map((kit) => kit.id);

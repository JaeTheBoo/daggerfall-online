// @ts-check
// The home's word on a character's equipped gathering tool: what the tool of one slot gives at one second, signed with the
// spawns' key. A page asks it for a harvest, and the account service counts the tool's affixes from it alone, so a tool
// put away before the act gives nothing. An affix that only eases the act is the page's own and is no part of the word.
import { UNKNOWN_GEM_TYPES } from '../gemVeins.js';
import { isGatheringSlot } from '../../characters/gatheringSlots.js';
import { SPAWN_WORDS } from './spawnLaw.js';
import { sameSig, vaultSigned } from './vaultSigning.js';

/** @typedef {import('../toolGifts.js').ToolGifts} ToolGifts */

/** The letter of each affix a harvest reads. @type {Readonly<Record<string, string>>} */
const LETTERS = Object.freeze({
  toolYield: 'y',
  toolFinds: 'f',
  toolGatherer: 'g',
  toolSpawns: 's',
  oreYield: 'o',
  deepVeins: 'd',
  gemYield: 'e',
  gemQuality: 'q',
  unknownGemFind: 'u',
  regrowth: 'r',
  shoal: 'h',
  butchersCut: 'b',
  ...Object.fromEntries(UNKNOWN_GEM_TYPES.map((type, index) => [`gemTypeFind:${type}`, 'wtac'[index]])),
});
const ID_OF_LETTER = new Map(Object.entries(LETTERS).map(([id, letter]) => [letter, id]));

/** What a tool gives a harvest, in letters and numbers: `y12f20`. Empty where it gives none. @param {ToolGifts} gifts */
export const toolCode = (gifts) =>
  Object.keys(LETTERS)
    .filter((id) => gifts[id] > 0)
    .map((id) => `${LETTERS[id]}${gifts[id]}`)
    .join('');

/** A code's affixes. @param {string} code @returns {ToolGifts} */
const giftsOfCode = (code) =>
  Object.freeze(
    Object.fromEntries(
      [...code.matchAll(/([a-z])(\d+)/g)].map(([, letter, value]) => [ID_OF_LETTER.get(letter), Number(value)]),
    ),
  );

/** A word on the wire: the slot, the affixes, the second it was signed, and the signature. */
const WORD_RE = /^(\d{1,2})\.((?:[a-z]\d{1,3}){1,8})\.(\d{1,12})\.([0-9a-f]{64})$/;
/** The longest word a harvest carries. */
export const TOOL_WORD_MAX = 120;
/** @param {string} player @param {string} ci @param {number} slot @param {string} code @param {number} t */
const wordText = (player, ci, slot, code, t) => `tool:${player}:${ci}:${slot}:${code}:${t}`;

/**
 * The word on what the tool in `slot` of character `ci` gives at second `t`, or null where it gives a harvest nothing or
 * there is no vault key. @param {unknown} vault @param {string} player @param {string} ci @param {number} slot
 * @param {ToolGifts} gifts @param {number} t
 */
export async function toolWord(vault, player, ci, slot, gifts, t) {
  const code = toolCode(gifts);
  if (!code) return null;
  const sig = await vaultSigned(vault, SPAWN_WORDS, wordText(player, ci, slot, code, t));
  return sig ? `${slot}.${code}.${t}.${sig}` : null;
}

/**
 * What a word says when its signature is the home's for character `ci` of account `player`, else null.
 * @param {unknown} vault @param {string} player @param {string} ci @param {unknown} word
 * @returns {Promise<{ slot: number, gifts: ToolGifts, t: number } | null>}
 */
export async function toolWordTrue(vault, player, ci, word) {
  if (typeof word !== 'string' || word.length > TOOL_WORD_MAX) return null;
  const parts = WORD_RE.exec(word);
  if (!parts) return null;
  const [slot, code, t] = [Number(parts[1]), parts[2], Number(parts[3])];
  const want = await vaultSigned(vault, SPAWN_WORDS, wordText(player, ci, slot, code, t));
  return want && sameSig(want, parts[4]) ? { slot, gifts: giftsOfCode(code), t } : null;
}

/** Whether a word is of a tool that gives `code` (toolCode). @param {string} word @param {string} code */
export const wordGives = (word, code) => word.split('.')[1] === code;

/** Whether `m` is a page's ask for a word: a gathering slot and its own number `q`. @param {any} m */
export const toolAskOk = (m) => Number.isSafeInteger(m?.q) && isGatheringSlot(m.s);

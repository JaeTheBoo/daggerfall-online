// @ts-check
// The sheet a hello claims for the game server: the skills and attributes a melee blow reads on either side, and the
// weapon in hand. The server reads it only for a seat it holds no record for, and then only where it is weaker than
// the sheet the server would stand that seat on (game-server/src/sheet.js), so no claim makes a character stronger.
import { SKILLS, skillValue } from '../systems/skills.js';
import { liveStat, MAX_STAT_VALUE } from '../systems/statMods.js';
import { SKILL_HARD_CAP } from '../systems/skillSoftcap.js';
import { EQUIP_SLOTS } from '../systems/equip.js';
import { weaponSkillUsed } from '../characters/weapons.js';
import { isHandWraps } from '../characters/handWrapsIds.js';
import { WEAPON_MATERIAL_MODIFIER } from '../combat/formulas.js';
import { DUEL_TEMPLATE_MAX } from './wire.js';

/** The attributes a claim carries, in its order: the ones a blow reads. */
export const GS_SHEET_STATS = Object.freeze(/** @type {const} */ (['strength', 'agility', 'luck']));
/** How many skills a claim carries: the weapon in hand's own, HandToHand, CriticalStrike and Dodging. */
export const GS_SHEET_SKILLS = 4;
/** The highest material a claimed weapon may name: Daedric, the last the formula's table knows. */
export const GS_SHEET_MATERIAL_MAX = WEAPON_MATERIAL_MODIFIER.length - 1;

const whole = (/** @type {unknown} */ value, /** @type {number} */ most) => Number.isInteger(value) && /** @type {number} */ (value) >= 0 && /** @type {number} */ (value) <= most;
const wholes = (/** @type {unknown} */ list, /** @type {number} */ count, /** @type {number} */ most) => Array.isArray(list) && list.length === count && list.every((value) => whole(value, most));
const clamped = (/** @type {unknown} */ value, /** @type {number} */ most) => Math.max(0, Math.min(most, Math.round(Number(value) || 0)));

/**
 * The weapon in an entity's right hand, or null for a bare hand. Hand Wraps strike as a bare hand. The table is read
 * where it stands and never built, so a claim leaves the entity as it found it.
 */
function handWeapon(/** @type {any} */ entity) {
  const item = entity?.equip?.slots?.[EQUIP_SLOTS.RightHand] ?? null;
  return item?.group === 'Weapons' && !isHandWraps(item) && Number.isInteger(item.templateIndex) ? item : null;
}

/**
 * The claim a client sends for its own player: `sk` the four skills, `st` the three attributes, and `w` the weapon in
 * hand as [template, material], absent for a bare hand. Null when the entity cannot be read.
 * @param {any} entity
 */
export function gsSheetOf(entity) {
  try {
    const w = handWeapon(entity);
    const own = w ? (weaponSkillUsed(w.templateIndex) ?? SKILLS.HandToHand) : SKILLS.HandToHand;
    return {
      sk: [own, SKILLS.HandToHand, SKILLS.CriticalStrike, SKILLS.Dodging].map((id) => clamped(skillValue(entity, id), SKILL_HARD_CAP)),
      st: GS_SHEET_STATS.map((k) => clamped(liveStat(entity, k), MAX_STAT_VALUE)),
      ...(w ? { w: [w.templateIndex, clamped(w.material, GS_SHEET_MATERIAL_MAX)] } : {}),
    };
  } catch {
    return null;
  }
}

/**
 * The hello's `sheet` as the server reads it, or null for none or a malformed one. A malformed claim is no claim: the
 * hello still stands, as one from a client that sends none.
 * @param {unknown} raw @returns {{ sk: number[], st: number[], w: [number, number] | null } | null}
 */
export function readGsSheet(raw) {
  if (!raw || typeof raw !== 'object') return null;
  const claim = /** @type {any} */ (raw);
  if (!wholes(claim.sk, GS_SHEET_SKILLS, SKILL_HARD_CAP) || !wholes(claim.st, GS_SHEET_STATS.length, MAX_STAT_VALUE)) return null;
  const weapon = claim.w;
  if (weapon !== undefined && !(Array.isArray(weapon) && weapon.length === 2 && whole(weapon[0], DUEL_TEMPLATE_MAX) && whole(weapon[1], GS_SHEET_MATERIAL_MAX))) return null;
  return { sk: [...claim.sk], st: [...claim.st], w: weapon ? [weapon[0], weapon[1]] : null };
}

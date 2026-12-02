// @ts-check
// A pocket the character's home rolls where the server counts every skill and the game server rolls none of it: a
// person met where its socket is not open or the room is not its, or a foe of the page's own it does not hold. The
// page names its mark for the person or the foe and, for a foe, its level; the home rolls on the Pickpocket and the
// level of the save it holds, on its own dice, as PlayerActivate.Pickpocket rolls it, and pays the coin as the game
// server's pocket is paid: the page adds none of its own.
import { FOE_LEVEL_MAX } from '../wire.js';

/** The frame's mark, as a deed's (gsDeedLaw.js deedMarkOf). */
const MARK = /^[\w:.,|-]{1,96}$/;
/** DFU's 33 in a hundred for a pocket with nothing of value in it (Dice100.FailedRoll(33)). */
export const POCKET_NOTHING = 33;

/** Whether `m` asks a pocket rolled: `m` the page's mark, `lv` a foe's level or none for a person. @param {any} m */
export const pocketFrameOk = (m) =>
  !!m &&
  typeof m === 'object' &&
  typeof m.m === 'string' &&
  MARK.test(m.m) &&
  (m.lv === undefined || (Number.isSafeInteger(m.lv) && m.lv >= 1 && m.lv <= FOE_LEVEL_MAX));

/** FormulaHelper.CalculatePickpocketingChance: the skill, 5 a level over a foe's, held to 5..95. @param {number} pp @param {number} level @param {number | null} lv */
export const pocketChance = (pp, level, lv) => Math.max(5, Math.min(95, pp + (lv == null ? 0 : 5 * (level - lv))));

/**
 * A pocket rolled on `rolls` as PlayerActivate.Pickpocket rolls it: the chance, then 33 in a hundred for nothing of
 * value, else Random.Range(0, 6) + 1 gold. @param {number} pp @param {number} level @param {number | null} lv
 * @param {() => number} rolls @returns {{ ok: boolean, g: number }}
 */
export function pocketRolled(pp, level, lv, rolls) {
  if (Math.floor(rolls() * 100) >= pocketChance(pp, level, lv)) return { ok: false, g: 0 };
  if (Math.floor(rolls() * 100) < POCKET_NOTHING) return { ok: true, g: 0 };
  return { ok: true, g: Math.floor(rolls() * 6) + 1 };
}

/** The home's answer to a pocket: the roll, or a refusal. Null when it is none. @param {any} f */
export function readPocketAnswer(f) {
  if (!f || typeof f !== 'object' || f.t !== 'pocketed' || !Number.isSafeInteger(f.q)) return null;
  if (f.ok === true && typeof f.got === 'boolean' && Number.isSafeInteger(f.g) && f.g >= 0 && f.g <= 6)
    return { q: f.q, ok: true, got: f.got, g: f.g };
  return { q: f.q, ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
}

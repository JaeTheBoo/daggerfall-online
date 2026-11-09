// @ts-check
// A newborn realm character's makeup at its first save: what character creation makes, and nothing past it. After
// the first save the server keeps these fields (saveOwners.js), so this is the one time the page names them. A customs
// character brings the makeup it earned offline, and customs measures it instead (server-account/src/realm.js).
import { RACES } from '../../systems/races.js';

/** The reflex settings character creation offers: 0, very high, to 4, very low. */
const REFLEX_MAX = 4;
/** The biography's six modifiers. */
export const BIOGRAPHY_MODS = Object.freeze([
  'biographyResistDiseaseMod',
  'biographyResistMagicMod',
  'biographyAvoidHitMod',
  'biographyResistPoisonMod',
  'biographyFatigueMod',
  'biographyReactionMod',
]);
/** The range the game's biography files give a modifier: -10, -5, or none. */
export const BIOGRAPHY_MIN = -10;
export const BIOGRAPHY_MAX = 0;

const absent = (/** @type {unknown} */ v) => v == null;
const raceOk = (/** @type {unknown} */ race) => typeof race === 'string' && Object.hasOwn(RACES, race);

/**
 * Why a newborn's makeup is none character creation makes, or null: a mastery, a path (or a path's mirror in the
 * career, which a restore reads where the path's own field is left out), a prompt already asked, reflexes, a race or
 * a biography modifier out of creation's range, a held clock or a night slept. A field left out is creation's default.
 * @param {any} save
 */
export function birthMakeupRefusal(save) {
  // the home starts the held clock at the first checkout, and a newborn has slept no night it could take
  if (!absent(save.held)) return 'held';
  if (!absent(save.restNightAt)) return 'night';
  const m = save.masteredSkills;
  if (!absent(m) && !(Array.isArray(m) && m.length === 0)) return 'masteries';
  if (!absent(save.arcanePath) || !absent(save.martialPath)) return 'paths';
  if (save.career?.arcaneMirror?.path != null || save.career?.martialMirror?.path != null) return 'paths';
  if (save.pathPrompted === true || save.martialPrompted === true) return 'prompts';
  const r = save.reflexes;
  if (!absent(r) && !(Number.isInteger(r) && r >= 0 && r <= REFLEX_MAX)) return 'reflexes';
  if (!absent(save.race) && !raceOk(save.race)) return 'race';
  if (!absent(save.raceId) && !(raceOk(save.race) && save.raceId === RACES[save.race])) return 'race';
  for (const k of BIOGRAPHY_MODS) {
    const v = save[k];
    if (!absent(v) && !(Number.isInteger(v) && v >= BIOGRAPHY_MIN && v <= BIOGRAPHY_MAX)) return 'biography';
  }
  return null;
}

// @ts-check
// A Soul Trap on a foe the game server holds is rolled there as the foe falls, and where the character's home holds
// the rules the home fills the gem (server/src/homeServedPieces.js): the page fills none of its own for such a foe,
// lays the gem the home tells, and says the home's word. With no home, or one that holds no rules, the page fills its
// gem as it always did, by the roll the foe's record carries.
import { SOUL_TRAP_TEXT } from './mysticism.js';
import { hudText } from './notify.js';

let held = false;

/** Whether the home fills the gems: on while a session through a home that holds the rules plays. @param {boolean} on */
export function setSoulHome(on) {
  held = !!on;
}

/** Whether the home lays what the game server rolled or saw: a soul, a conjured piece. */
export const homeLaysServed = () => held;

/** Whether the page leaves the soul of a foe that fell to the home: a foe the game server holds (`served`), while the
 *  home holds the rules. @param {boolean} served */
export const soulLeftToHome = (served) => held && !!served;

/** The home's word on a soul it laid, or one the trap missed, said on the HUD. @param {any} f */
export function soulTold(f) {
  if (f?.w !== 'soul' || typeof f.a !== 'string' || !Object.hasOwn(SOUL_TRAP_TEXT, f.a)) return false;
  hudText(SOUL_TRAP_TEXT[f.a]);
  return true;
}

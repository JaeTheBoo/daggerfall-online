// A served room's calm foes on the page. The game server rolls a seat's language check (game-server/src/seatSenses.js)
// and a foe it talked down stands calm for everyone: its record says so (`pc`), and the puppet stands down with it
// until a record says otherwise. The seat that talked it down hears it on the HUD, as the page's own check says it.
import { t, getLocalizedEnemyName } from '../systems/textManager.js';
import { enemyDisplayName } from '../characters/enemy/enemyBasics.js';
import { SKILL_NAMES } from '../systems/skills.js';

/** The HUD line for a foe of kind `mobileType` talked down with language skill `lang`. */
export function calmLine(/** @type {number} */ mobileType, /** @type {number} */ lang) {
  const foe = getLocalizedEnemyName(mobileType, enemyDisplayName(mobileType) ?? t('gs.calm.foe', 'The enemy'));
  return t('gs.calm.line', '{foe} is pacified by your {skill} skill.', { foe, skill: SKILL_NAMES[lang] ?? '' });
}

/**
 * Each layout foe of a server `foes` frame on the page's dungeon context `ctx`: a record that says calm stands its
 * puppet down, and one that no longer says so turns the puppet it stood down hostile again.
 * @param {any} ctx @param {any} data
 */
export function calmPuppets(ctx, data) {
  for (const record of Array.isArray(data?.f) ? data.f : []) {
    const foe = Number.isInteger(record?.i) ? ctx?.foes?.[record.i] : null;
    if (!foe?.ai || foe.dead) continue;
    if (record.pc === 1) {
      foe.ai.isHostile = false;
      foe.gsCalm = true;
    } else if (foe.gsCalm) {
      foe.ai.isHostile = true;
      foe.gsCalm = false;
    }
  }
}

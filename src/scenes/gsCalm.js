// A served room's calm foes on the page. The game server rolls a seat's language check (game-server/src/seatSenses.js)
// and a foe it talked down stands calm for everyone: its record says so (`pc`), and the puppet stands down with it
// until a record says otherwise. The seat that talked it down hears it on the HUD, as the page's own check says it.
import { t, getLocalizedEnemyName } from '../systems/textManager.js';
import { enemyDisplayName } from '../characters/enemy/enemyBasics.js';
import { SKILL_NAMES } from '../systems/skills.js';
import { GS_FOE_OWNER } from '../net/gsWire.js';

/** The HUD line for a foe of kind `mobileType` talked down with language skill `lang`. */
export function calmLine(/** @type {number} */ mobileType, /** @type {number} */ lang) {
  const foe = getLocalizedEnemyName(mobileType, enemyDisplayName(mobileType) ?? t('gs.calm.foe', 'The enemy'));
  return t('gs.calm.line', '{foe} is pacified by your {skill} skill.', { foe, skill: SKILL_NAMES[lang] ?? '' });
}

/**
 * A record that the dungeon accepted from the lane `from`, on the puppet `foe` it lands on: a layout foe's, a surplus
 * foe's or a rest encounter's. On the game server's lane, a record that says calm stands the puppet down, and one
 * that no longer says so turns back only a puppet it stood down. The dungeon calls this where every accepted record
 * lands (dungeonContext.js applyFoeRecord), so a stale frame and another dungeon's frame calm nothing.
 * @param {any} foe @param {any} record a record validFoeRecord passed @param {string|null} from
 */
export function calmPuppet(foe, record, from) {
  if (from !== GS_FOE_OWNER || !foe?.ai || foe.dead) return;
  if (record.pc === 1) {
    foe.ai.isHostile = false;
    foe.gsCalm = true;
  } else if (foe.gsCalm) {
    foe.ai.isHostile = true;
    foe.gsCalm = false;
  }
}

/**
 * The dungeon taking back its foe `foe` from the lane `from`. A game server rolled the language check where its foe met
 * the seat, so the first-meeting edge the puppet's own senses raised is spent here: the page rolls it again for none.
 * @param {any} foe @param {string|null} from
 */
export function handBackCalm(foe, from) {
  if (from === GS_FOE_OWNER && foe?.ai) foe.ai.justEncountered = false;
}

// @ts-check
// Whether a blow on a body that the relay runs comes from the striker's own smoke (the Smokescreen technique,
// src/systems/specialGems/zones.js), so that it counts as one from behind. The page says so (`sm`,
// src/net/bossBlowLaw.js). The record must hold a piece with that technique, and the smoke stands for its time and then
// rests for its cooldown, on the character's own clock.
import { techniqueById } from '../../src/combat/technique/techniqueRoster.js';
import { techniqueCooldown } from '../../src/systems/loot/attackSpeed.js';
import { techniqueOf } from '../../src/systems/loot/lootRarity.js';
import { SHOT_CLOCK_SLACK_MS } from './shots.js';

/** The technique's id in the roster. */
const SMOKESCREEN = 'smokescreen';

/** Whether the record's pack holds a piece with the technique: its hand may be older than the page's. @param {any} sheet */
const carriesSmoke = (sheet) =>
  (Array.isArray(sheet?.items) ? sheet.items : []).some(
    (/** @type {any} */ item) => techniqueOf(item)?.param === SMOKESCREEN,
  );

/**
 * Whether the character struck this blow from smoke that its record allows. The first such blow after the cooldown is
 * the one that opens the smoke.
 * @param {any} sheet @param {{ sm?: 1, at: number }} blow
 * @param {{ smoke?: { until: number, readyAt: number } }} clocks the character's own
 */
export function isFromSmoke(sheet, blow, clocks) {
  if (blow.sm !== 1) return false;
  const { until, readyAt } = clocks.smoke ?? { until: -Infinity, readyAt: -Infinity };
  if (blow.at < until) return true;
  if (blow.at < readyAt || !carriesSmoke(sheet)) return false;
  const tech = techniqueById(SMOKESCREEN);
  const endsAt = blow.at + tech.seconds * 1000;
  const restsUntil = blow.at + techniqueCooldown(sheet, tech) * 1000 - SHOT_CLOCK_SLACK_MS;
  clocks.smoke = { until: endsAt, readyAt: restsUntil };
  return true;
}

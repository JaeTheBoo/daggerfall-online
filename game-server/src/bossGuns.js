// @ts-check
// A ship's guns on the sea serpent, rolled by the sea's own law (src/systems/naval/seaFight.js seaShot): each volley
// from a battery of a ship the record holds, no more balls than her guns on that side, a new volley no sooner than
// its reload at the men aboard, each ball's harm her bore's on a hull as her refit and the captain's stars weigh it,
// held to the sea's bounds. The serpent's hide is all hull, and it burns not.
import { yardShipOf, yardRecOf, yardCrewOf, hullCrew } from '../../src/systems/yardActs.js';
import { refitOf } from '../../src/systems/fleet.js';
import { GUNS, batteryOf, playerBatteryWeight } from '../../src/systems/naval/navalShips.js';
import { shotDamage } from '../../src/systems/naval/navalDamage.js';
import { reloadSeconds, loadOf } from '../../src/systems/naval/navalGunnery.js';
import { SHOT_ORDER, shotGun } from '../../src/systems/naval/shotKinds.js';
import { RELOAD_LEAST, captainShot } from '../../src/systems/naval/captainTree.js';
import { FIGHT_SIDES, HARM_MOST, HARM_LEAST, RELOAD_SLACK_MS, seaStarHeld } from '../../src/systems/naval/seaFight.js';

/**
 * A gun blow (`gn` its volleys, `gp` the page's stars: bossBlowLaw.js readBossGuns) from the record `sheet` at the
 * room's clock `blow.at`, each battery's clock in `clocks.guns`: `{ d, why?, stale? }`. A volley the law refuses lands
 * nothing and the rest land; a ship the record lacks may be one bought since the save, so its home is asked again.
 * @param {any} sheet @param {any} blow @param {any} clocks @param {() => number} rolls
 */
export function gunsOn(sheet, blow, clocks, rolls) {
  const at = blow.at;
  const [harm, grape, chain, heated] = blow.gp;
  const stats = { grape: seaStarHeld('grape', grape), chain: seaStarHeld('chain', chain), heated: seaStarHeld('heated', heated) };
  const bore = Math.min(HARM_MOST, Math.max(HARM_LEAST, Number(harm) || 1));
  /** @type {Map<string, { ready: number, v: number, n: number }>} */
  const kept = (clocks.guns ??= new Map());
  let d = 0;
  /** @type {string | null} */
  let why = null;
  for (const [u, s, l, v, n] of blow.gn) {
    const ship = yardShipOf(sheet, u);
    if (!ship) return { d, why: 'a ball from a ship its record does not hold', stale: true };
    const side = FIGHT_SIDES[s];
    const bat = batteryOf(ship.h, side);
    if (!bat || n > bat.muzzles.length || l >= SHOT_ORDER.length) {
      why ??= 'a volley from guns her side does not carry';
      continue;
    }
    const barrel = bat.gun === 'barrel';
    const load = barrel ? null : loadOf(bat.gun, SHOT_ORDER[l]);
    const key = `${u}:${s}`;
    const c = kept.get(key);
    if (c && c.v === v) {
      if (c.n + n > bat.muzzles.length) {
        why ??= 'more balls in a volley than her guns';
        continue;
      }
      c.n += n;
    } else {
      if (c && at < c.ready - RELOAD_SLACK_MS) {
        why ??= 'a volley before her guns are loaded';
        continue;
      }
      const crew = hullCrew(ship.h);
      const reload = reloadSeconds(bat.gun, crew > 0 ? yardCrewOf(ship) / crew : 1, crew > 0, load) * (barrel ? 1 : RELOAD_LEAST);
      kept.set(key, { ready: Math.max(c?.ready ?? 0, at - RELOAD_SLACK_MS) + Math.round(reload * 1000), v, n });
    }
    const gun = barrel ? GUNS.barrel : captainShot(bat.gun, shotGun(bat.gun, GUNS[bat.gun], load), load, stats);
    const k = barrel ? 1 : refitOf(yardRecOf(ship)).guns * bore;
    const weight = barrel ? 1 : playerBatteryWeight(ship.h, side);
    for (let b = 0; b < n; b++) d += shotDamage(gun, 'hull', { roll: rolls(), weight }).hull * k;
  }
  return why ? { d, why } : { d };
}

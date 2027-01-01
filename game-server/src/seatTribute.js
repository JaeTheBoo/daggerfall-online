// @ts-check
// A Tribute's gold on a kill the server credits a seat with (src/systems/loot/lootPowers.js lootKill): each worn
// power of the kind pays its gold a level of the felled foe, as the page counts it, and the city watch and the
// players' own allies pay nothing. The home pays what this says (server/src/homeSpoils.js).
import { wornPowers } from '../../src/systems/loot/lootPowers.js';
import { KNIGHT_CITY_WATCH } from '../../src/characters/mobile/mobileTypes.js';
import { packPayOf, sharedReward } from '../../src/systems/packGrowth.js';
import { asOnlinePage } from './lootRolls.js';

/**
 * The gold a level the Tributes `sheet` wears now pay. They are read afresh at each kill, as the page reads its own,
 * since a worn set is laid on the same sheet while its seat plays (seatWear.js).
 * @param {any} sheet
 */
export function tributeOf(sheet) {
  // read as the online page reads its own: its loot's powers are on there
  const powers = asOnlinePage(() => wornPowers(sheet));
  return powers.reduce((sum, worn) => sum + (worn.power.kind === 'tribute' ? Number(worn.power.gold) || 0 : 0), 0);
}

/** What seat `seat`'s kill of foe `f` at level `l` pays by its Tributes, 0 for none: a foe of a grown pack pays its share.
 *  @param {any} seat @param {any} f @param {number} l */
export function tributeOnKill(seat, f, l) {
  if (f?.t === KNIGHT_CITY_WATCH || f?.entity?.team === 'PlayerAlly' || f?.entity?.mobileTeam === 'PlayerAlly') return 0;
  const g = Math.floor(sharedReward(tributeOf(seat?.sheet) * Math.max(1, l), packPayOf(f?.entity?.packPay)));
  return Number.isSafeInteger(g) && g > 0 ? g : 0;
}

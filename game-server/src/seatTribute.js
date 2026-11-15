// @ts-check
// A Tribute's gold on a kill the server credits a seat with (src/systems/loot/lootPowers.js lootKill): each worn
// power of the kind pays its gold a level of the felled foe, as the page counts it, and the city watch and the
// players' own allies pay nothing. The home pays what this says (server/src/homeSpoils.js).
import { wornPowers } from '../../src/systems/loot/lootPowers.js';
import { KNIGHT_CITY_WATCH } from '../../src/characters/mobile/mobileTypes.js';
import { KILL_TRIBUTE_MOST } from '../../src/net/realm/ownedFields.js';
import { asOnlinePage } from './lootRolls.js';

/** Each sheet's Tribute a level, worked out once a sheet. @type {WeakMap<object, number>} */
const perLevel = new WeakMap();

/** The gold a level the record's worn Tributes pay. @param {any} sheet */
export function tributeOf(sheet) {
  if (!sheet || typeof sheet !== 'object') return 0;
  let n = perLevel.get(sheet);
  if (n === undefined) {
    // read as the online page reads its own: its loot's powers are on there
    const powers = asOnlinePage(() => wornPowers(sheet));
    n = powers.reduce((sum, p) => sum + (p.power.kind === 'tribute' ? Number(p.power.gold) || 0 : 0), 0);
    perLevel.set(sheet, n);
  }
  return n;
}

/** What seat `seat`'s kill of foe `f` at level `l` pays by its Tributes, 0 for none. @param {any} seat @param {any} f @param {number} l */
export function tributeOnKill(seat, f, l) {
  if (f?.t === KNIGHT_CITY_WATCH || f?.entity?.team === 'PlayerAlly' || f?.entity?.mobileTeam === 'PlayerAlly') return 0;
  const g = Math.floor(tributeOf(seat?.sheet) * Math.max(1, l));
  return Number.isSafeInteger(g) && g > 0 ? Math.min(g, KILL_TRIBUTE_MOST) : 0;
}

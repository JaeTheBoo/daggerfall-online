// @ts-check
// A site's spoils rolled on a judge's thread (server/src/homeSites.js asks): a hideout's chest or a fallen resident's
// remains (src/systems/livingWorld/siteLoot.js) on the seed the character's home drew, at the home's level, on the
// terms the page named.
import { chestList, remainsList } from '../../src/systems/livingWorld/siteLoot.js';
import { SITE_POOLS, siteTermsOk } from '../../src/net/realm/siteTerms.js';
import { SPOIL_ROLL_KIND, SPOIL_LEVEL_MOST, SPOIL_SLOTS_MAX } from '../../src/net/realm/spoilBook.js';
import { asOnlinePage } from './lootRolls.js';

const whole = (/** @type {unknown} */ v, /** @type {number} */ lo, /** @type {number} */ hi) => Number.isInteger(v) && /** @type {number} */ (v) >= lo && /** @type {number} */ (v) <= hi;
const no = (/** @type {number} */ status, /** @type {string} */ why) => ({ status, body: { ok: false, why }, k: SPOIL_ROLL_KIND, id: '-' });

/** The answer to a site's roll: its spoils as a list. @param {any} m */
export function siteRolledBody(m) {
  if (!SITE_POOLS.includes(m?.p) || !whole(m.c, 0, 0xffffffff) || !whole(m.lv, 1, SPOIL_LEVEL_MOST) || !siteTermsOk(m.p, m.t)) return no(400, 'shape');
  try {
    const ls = asOnlinePage(() => (m.p === 'hideout' ? chestList(m.c >>> 0, m.t.rb) : remainsList(m.c >>> 0, m.t, m.lv)));
    if (!ls) return no(400, 'shape');
    return { status: 200, body: { ok: true, ls: JSON.parse(JSON.stringify(ls.slice(0, SPOIL_SLOTS_MAX))) }, k: SPOIL_ROLL_KIND, id: '-' };
  } catch (e) {
    return { status: 500, body: { ok: false, why: 'error' }, k: SPOIL_ROLL_KIND, id: '-', note: /** @type {any} */ (e)?.name ?? 'Error' };
  }
}

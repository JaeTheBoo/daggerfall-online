// @ts-check
// A sworn one's errand haul rolled on a judge's thread (server/src/homeErrand.js asks): the page's own law
// (revenantErrands.js errandHaul) on the seed the character's home drew at set-out, the sky it set out under and the
// home's level. The first roll reads the sworn one's rank, kit and loyalty off the record the home's save holds and
// answers the rank and odds it read, which the home keeps, so a roll asked again is the same roll.
import { errandHaul, errandOdds, errandPlace, isVenture } from '../../src/systems/revenant/revenantErrands.js';
import { rvnErrandSkyOf } from '../../src/systems/revenant/revenantStars.js';
import { haulAsList } from '../../src/systems/revenant/errandList.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { SPOIL_ROLL_KIND, SPOIL_LEVEL_MOST, SPOIL_SLOTS_MAX } from '../../src/net/realm/spoilBook.js';
import { asOnlinePage } from './lootRolls.js';

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const whole = (/** @type {unknown} */ v, /** @type {number} */ lo, /** @type {number} */ hi) => Number.isInteger(v) && /** @type {number} */ (v) >= lo && /** @type {number} */ (v) <= hi;
const no = (/** @type {number} */ status, /** @type {string} */ why) => ({ status, body: { ok: false, why }, k: SPOIL_ROLL_KIND, id: '-' });

/** Whether `m` asks an errand's haul: its seed, the level, its place, venture, sworn one and sky, and either the record
 *  or the rank and odds a first roll read. @param {any} m */
function askOk(m) {
  const t = m?.t;
  if (!record(t) || !whole(m.c, 0, 0xffffffff) || !whole(m.lv, 1, SPOIL_LEVEL_MOST)) return false;
  if (!errandPlace(t.pl) || !isVenture(t.v) || typeof t.rid !== 'string' || !t.rid || t.rid.length > 64 || !record(t.sky)) return false;
  if (record(t.rec)) return true;
  return whole(t.rk, 1, 5) && typeof t.od === 'number' && t.od >= 0 && t.od <= 1;
}

/** A haul's material as a stack of the piece the Materials Bag mints of it; told alone where it has no piece. @param {any} p */
const asPiece = (p) => {
  const it = p.kind === 'unit' ? mintMaterialItem(p.m) : null;
  return it ? { kind: 'item', m: p.m, item: { ...it, stackCount: p.n } } : p;
};

/** The answer to an errand's roll: the haul as a list, and the rank and odds it was rolled at. @param {any} m */
export function errandRolledBody(m) {
  if (!askOk(m)) return no(400, 'shape');
  try {
    const t = m.t;
    const e = { place: t.pl, venture: t.v, seed: m.c >>> 0, sky: rvnErrandSkyOf(t.sky) ?? undefined };
    const rec = record(t.rec) ? t.rec : null;
    // the record as the home's save holds it: its rank, its kit and its loyalty are all the odds read of it
    const r = rec ? { id: t.rid, rank: rec.rank, companion: { loyalty: rec.companion?.loyalty, gear: rec.companion?.gear } } : { id: t.rid, rank: t.rk };
    const rk = Math.max(1, Math.min(5, Number(r.rank) | 0));
    const od = rec ? errandOdds(r, errandPlace(t.pl), e) : t.od;
    const haul = asOnlinePage(() => errandHaul({ id: t.rid, rank: rk }, e, { level: m.lv, rarity: true, odds: od }));
    // each material as the piece the bag mints of it, so its arrival is proved by the roll as any stack's is
    const ls = JSON.parse(JSON.stringify(asOnlinePage(() => haulAsList(haul).map(asPiece)).slice(0, SPOIL_SLOTS_MAX)));
    return { status: 200, body: { ok: true, ls, rk, od }, k: SPOIL_ROLL_KIND, id: '-' };
  } catch (e) {
    return { status: 500, body: { ok: false, why: 'error' }, k: SPOIL_ROLL_KIND, id: '-', note: /** @type {any} */ (e)?.name ?? 'Error' };
  }
}

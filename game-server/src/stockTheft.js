// @ts-check
// A theft the stock judges (src/net/realm/theftLaw.js), on the character's own copy of each list it keeps (stock.js).
// A counter's basket must still stand on the copy: the stock rolls the shoplift (theft.js shopliftAttempt) and, when
// the character is not caught, gives the pieces up for nothing, as DaggerfallTradeWindow.DoSteal moves them into the
// pack. A stranger's cupboard gives its pieces up as they are taken: the theft is the pieces the copy no longer holds
// and no theft judged yet, and the stock rolls whether the character was seen (theft.js privatePropertyTheft). The
// load is the pieces as the stock rolled them, the quality the shop's on the stock's day, the skill the home's.
import { stockTake } from '../../src/net/realm/stockBook.js';
import { countOf } from '../../src/net/realm/pieceBook.js';
import { theftFrameOk, theftListOk } from '../../src/net/realm/theftLaw.js';
import { shopliftAttempt, privatePropertyTheft } from '../../src/systems/theft.js';

const SHAPE = Object.freeze({ status: 400, body: Object.freeze({ ok: false, why: 'shape' }) });
/** No list of the character's holds the theft: nothing is rolled, and nothing earned. */
const UNTAKEN = Object.freeze({ status: 200, body: Object.freeze({ ok: true, no: 'untaken' }) });
const answer = (/** @type {boolean} */ caught) => ({ status: 200, body: { ok: true, caught } });

/** The character's copies at `seat` of the lists a theft of kind `k` takes from, newest first, the list `at` names first. */
function copiesOf(/** @type {Map<string, any>} */ lists, /** @type {string} */ id, /** @type {'shop' | 'house'} */ k, /** @type {string} */ seat, /** @type {unknown} */ at) {
  const mine = [...lists.entries()].filter(([key, l]) => l.entry && !l.shared && l.owner === id && theftListOk(k, key)).sort((a, b) => b[1].day - a[1].day);
  if (typeof at !== 'string') return mine;
  const first = `${at.replace(':', `|${seat}|`)}|`;
  return [...mine.filter(([key]) => key.startsWith(first)), ...mine.filter(([key]) => !key.startsWith(first))];
}

/** The pieces of list `e` an ask names, as a basket weighs them: the one piece, or `n` of a stack kind. */
function piecesOf(/** @type {any} */ e, /** @type {any} */ t) {
  const i = typeof t.p === 'string' ? e.prints.indexOf(t.p) : e.kinds.indexOf(t.s);
  if (i < 0) return [];
  return [typeof t.p === 'string' ? e.items[i] : { ...e.items[i], stackCount: t.n }];
}

/** How many of what `t` names the character took off the copy `l` and no theft was judged of yet. */
function takenOf(/** @type {any} */ l, /** @type {any} */ t) {
  const e = l.entry;
  const name = t.p ?? t.s;
  let n = 0;
  for (const [i, it] of e.items.entries()) {
    if (e.endless[i] || (typeof t.p === 'string' ? e.prints[i] !== t.p : e.kinds[i] !== t.s)) continue;
    n += typeof t.p === 'string' ? (e.left[i] === 0 ? 1 : 0) : countOf(it) - e.left[i];
  }
  return n - (l.judged?.[name] ?? 0);
}

/**
 * The theft `m` judged on `lists`, the seat's lists today: `{ seat, id, theft, take, pp }`, the kind, the pieces as
 * asks and the Pickpocket the home holds. Answers `caught`, or `no` when no copy of the character's holds the theft.
 * `put(l, key)` keeps a list that gave pieces up.
 * @param {any} m @param {Map<string, any>} lists
 * @param {{ quality: number, rolls?: () => number, put?: (l: any, key: string) => void }} o
 */
export function judgeTheft(m, lists, { quality, rolls = Math.random, put = () => {} }) {
  if (!theftFrameOk({ k: m?.theft, ps: m?.take }) || !Number.isSafeInteger(m.pp) || m.pp < 0 || m.pp > 200) return SHAPE;
  const id = typeof m.id === 'string' ? m.id : '';
  /** @type {{ key: string, l: any, t: any }[]} */
  const found = [];
  if (m.theft === 'shop') {
    // every piece must stand on a copy: tried on scratch counts, so nothing is taken unless all of it is there
    const trial = new Map();
    for (const t of m.take) {
      const hit = copiesOf(lists, id, 'shop', m.seat, t.at).find(([key, l]) => {
        const e = trial.get(key) ?? { ...l.entry, left: [...l.entry.left] };
        if (!stockTake(e, t)) return false;
        trial.set(key, e);
        return true;
      });
      if (!hit) return UNTAKEN;
      found.push({ key: hit[0], l: hit[1], t });
    }
    const out = shopliftAttempt({ basket: found.flatMap(({ l, t }) => piecesOf(l.entry, t)), pickpocketSkill: m.pp, shopQuality: quality, rolls });
    if (out.caught) return answer(true);
    for (const { key, l, t } of found) {
      stockTake(l.entry, t);
      put(l, key);
    }
    return answer(false);
  }
  // a cupboard's theft is what the character took off it: each piece judged once
  /** @type {Map<any, Record<string, number>>} */
  const using = new Map();
  for (const t of m.take) {
    const name = t.p ?? t.s;
    const need = t.p ? 1 : t.n;
    const hit = copiesOf(lists, id, 'house', m.seat, t.at).find(([, l]) => takenOf(l, t) - (using.get(l)?.[name] ?? 0) >= need);
    if (!hit) return UNTAKEN;
    using.set(hit[1], { ...using.get(hit[1]), [name]: (using.get(hit[1])?.[name] ?? 0) + need });
    found.push({ key: hit[0], l: hit[1], t });
  }
  for (const [l, by] of using) {
    l.judged ??= {};
    for (const [name, n] of Object.entries(by)) l.judged[name] = (l.judged[name] ?? 0) + n;
  }
  // kept, so a restart does not judge the same pieces again
  for (const { key, l } of new Map(found.map((f) => [f.l, f])).values()) put(l, key);
  const out = privatePropertyTheft({ basket: found.flatMap(({ l, t }) => piecesOf(l.entry, t)), pickpocketSkill: m.pp, shopQuality: quality, rolls });
  return answer(!!out?.detected);
}

// @ts-check
// A home's rewards the game server's kills earn (src/net/realm/spoilBook.js SPOIL_EARNED): a board's bounty and a
// hunter's mark. No relay signs them, so the home keeps the kills the game server told it, and the judge decides
// from the board's own law what the reward the page names is worth and whether one of those kills earned it. Rolled
// once by its id, its kills spent, and its pieces and gold paid as a receipt's are (homeSpoils.js). A reward asked
// before its kill reached the home is kept, and answered when the kill comes.
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { flagsWith, keyOf } from '../../src/net/realm/claimBook.js';
import { spoilFrameOk, spoilSlotsOf, spoilOpen, spoilDone, spoilTaken, spoilShown, spoilsTidied, spoilKillsHeard, spoilKillsSpent } from '../../src/net/realm/spoilBook.js';
import { judgeOn } from './homeActs.js';
import { spoilBookHeld, spoilBookSet, spoilJudged } from './homeSpoils.js';
import { spoilRolled } from './homeSpoils.js';
import { lawContracted } from './homeLegal.js';

const saidHello = (/** @type {any} */ ws) => Boolean(ws?.deserializeAttachment?.()?.hello);
/** The refusals the judge answers that no later ask changes. */
const JUDGED = ['shape', 'lapsed', 'level', 'terms'];

/**
 * The asks each home keeps for a kill not told yet, by the reward they name: the newest ask of each, so a page that
 * asked again is the one answered. Memory only: a home that stops forgets them, and the page's own ask again, when
 * no answer came, keeps them. A page holds four bounties and a mark, so a home keeps no more than PARKED_MOST, and
 * the oldest left out is asked again by its page.
 * @type {WeakMap<object, Map<string, { ws: any, m: any }>>}
 */
const parked = new WeakMap();
const PARKED_MOST = 16;

/**
 * The kill events of a batch the game server told the home of held character `h`, kept for the rewards they earn.
 * Under `log` a kill's Tribute is kept beside them for the page's claim (homeSpoils.js spoilsClaimed); under `on` the
 * home paid it on the kill. Each reward asked before its kill is asked again, after this batch.
 * @param {any} home the Character @param {any} h @param {any[]} kills @param {string} mode the home's claims
 */
export function spoilKillsTold(home, h, kills, mode) {
  if (!kills.length) return;
  spoilBookSet(h, spoilKillsHeard(spoilBookHeld(h), kills, Math.floor(Date.now() / 1000), mode === 'log'));
  const asks = parked.get(home);
  if (!asks?.size) return;
  for (const [key, { ws, m }] of asks) void earnedJudged(home, ws, m, mode, key);
}

/** A seed for the character's roll of reward `r` of `pool`: its own, so no other character's roll is its. @param {string} ci @param {string} pool @param {string} r */
const seedOf = (ci, pool, r) => parseInt(keyOf('earned', `${ci}\n${pool}\n${r}`).slice(0, 6), 36) >>> 0;

/** The key an ask is kept by: the reward it names. @param {any} m */
const parkKey = (m) => `${m.p}\n${m.r}`;

/**
 * A page's ask for an earned reward: `r` the id the page names, `w` what it says of it. Answers `spoiled` with the list
 * the page shows, or a refusal: `spent`, the judge's `lapsed`, `level` or `terms`, or `judge`; under `log` a refusal
 * is `off`, and counted. A reward no kill told earned yet is kept under `on` and answered when its kill is told;
 * under `log` it is refused, and the page pays its own. A reward asked again answers what is left of its roll.
 * @param {any} home the Character @param {any} ws @param {any} m @param {string} mode the home's claims
 */
export function earnedAsked(home, ws, m, mode) {
  return earnedJudged(home, ws, m, mode, null);
}

/**
 * An ask judged: a page's (`kept` null) or one the home kept, asked again as its kill came (`kept` its key, answered
 * only while it is still the newest ask of its reward).
 * @param {any} home @param {any} ws @param {any} m @param {string} mode @param {string | null} kept
 */
function earnedJudged(home, ws, m, mode, kept) {
  return home._serial(async () => {
    const asks = parked.get(home);
    if (kept !== null && asks?.get(kept)?.m !== m) return;
    await home._ready();
    const h = home.held;
    const q = Number.isSafeInteger(m?.q) ? m.q : null;
    const no = (/** @type {string} */ why) => {
      if (kept !== null) asks?.delete(kept);
      home._tellOne(ws, { t: 'spoiled', q, ok: false, why });
    };
    if (!h?.owned || !saidHello(ws)) return no('hello');
    if (mode === 'off') return no('off');
    if (!spoilFrameOk(m)) return no('shape');
    if (h.dead || h.going || typeof h.save !== 'string') return no('held');
    if (kept === null && !home.gains.take()) return no('busy');
    // a relay with no judge rolls no rewards: the page pays its own, as before
    if (!judgeOn(home.env)) return no('off');
    const nowS = Math.floor(Date.now() / 1000);
    let book = spoilsTidied(spoilBookHeld(h), nowS);
    const lv = home._fieldsOf(h).level;
    const level = Number.isSafeInteger(lv) && lv >= 1 ? lv : 1;
    const out = await spoilJudged(home.env, { p: m.p, c: seedOf(h.id, m.p, m.r), lv: level, t: { r: m.r, ...(m.w ? { w: m.w } : {}), k: book?.k ?? [], now: nowS } });
    if (home.held !== h) return;
    if (!out || (!out.ok && !JUDGED.includes(out.why)) || (out.ok && !Array.isArray(out.ls))) return no('judge');
    // under `log` a refusal is only counted, and the page pays its own as before
    const refused = (/** @type {string} */ why) => {
      h.flags = flagsWith(h.flags, mode === 'log' ? `log-${m.p}-${why}` : `${m.p}-${why}`);
      console.log(`spoils: ${h.id} ${mode} ${m.p} ${m.r} refused: ${why}`);
      return no(mode === 'log' ? 'off' : why);
    };
    if (!out.ok) return refused(out.why);
    const id = keyOf('spoil', `${m.p}\n${out.s}`);
    if (!spoilOpen(book, id)) {
      if (spoilDone(book, id)) return refused('spent');
      if (!out.sp.length) {
        if (mode === 'log') return refused('earned');
        // under `on` the ask is answered when a kill that earns it is told (spoilKillsTold)
        const into = asks ?? new Map();
        into.delete(parkKey(m));
        into.set(parkKey(m), { ws, m });
        for (const k of into.keys()) if (into.size > PARKED_MOST) into.delete(k);
        parked.set(home, into);
        return;
      }
      book = spoilTaken(spoilKillsSpent(book, out.sp), { id, until: out.e, level, slots: spoilSlotsOf(out.ls) }, nowS);
      spoilBookSet(h, book);
      h.dirty = true;
      h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      await home._keepLight();
      await home._arm();
      console.log(`spoils: ${h.id} ${mode} ${m.p} ${m.r} rolled at level ${level}: ${out.ls.length} things, ${out.sp.length} kill rows`);
      // a bounty's contract betters its board's region's law, once, where the home holds the standing (homeLegal.js)
      await lawContracted(home, h, m.p, out.rg);
    }
    // what arrives off the roll is laid as it rolled, a restart between too (homeSpoils.js spoilRolled)
    await spoilRolled(home, h, id, out.ls);
    asks?.delete(parkKey(m));
    const entry = spoilOpen(book, id);
    home._tellOne(ws, { t: 'spoiled', q, ok: true, s: id, ls: entry ? spoilShown(out.ls, entry) : [] });
  });
}

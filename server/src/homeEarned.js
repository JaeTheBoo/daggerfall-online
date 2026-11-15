// @ts-check
// A home's rewards the game server's kills earn (src/net/realm/spoilBook.js SPOIL_EARNED): a board's bounty and a
// hunter's mark. No relay signs them, so the home keeps the kills the game server told it, and the judge decides
// from the board's own law what the reward the page names is worth and whether one of those kills earned it. Rolled
// once by its id, its kills spent, and its pieces and gold paid as a receipt's are (homeSpoils.js).
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { flagsWith, keyOf } from '../../src/net/realm/claimBook.js';
import { SPOIL_TRIES, spoilFrameOk, spoilSlotsOf, spoilOpen, spoilDone, spoilTaken, spoilShown, spoilsTidied, spoilKillsHeard, spoilKillsSpent } from '../../src/net/realm/spoilBook.js';
import { judgeOn } from './homeActs.js';
import { spoilBookHeld, spoilBookSet, spoilJudged } from './homeSpoils.js';

const saidHello = (/** @type {any} */ ws) => Boolean(ws?.deserializeAttachment?.()?.hello);
/** The refusals the judge answers that no later ask changes. */
const JUDGED = ['shape', 'lapsed', 'level', 'terms'];

/** The kill events of a batch the game server told the home of held character `h`, kept for the rewards they earn. @param {any} h @param {any[]} kills */
export function spoilKillsTold(h, kills) {
  if (!kills.length) return;
  spoilBookSet(h, spoilKillsHeard(spoilBookHeld(h), kills, Math.floor(Date.now() / 1000)));
}

/** A seed for the character's roll of reward `r` of `pool`: its own, so no other character's roll is its. @param {string} ci @param {string} pool @param {string} r */
const seedOf = (ci, pool, r) => parseInt(keyOf('earned', `${ci}\n${pool}\n${r}`).slice(0, 6), 36) >>> 0;

/**
 * A page's ask for an earned reward: `r` the id the page names, `w` what it says of it. Answers `spoiled` with the list
 * the page shows, or a refusal: `wait` (no kill told yet, and the page asks again), `earned` (none told by its last
 * try), `spent`, the judge's `lapsed`, `level` or `terms`,
 * or `judge`; under `log` a refusal is `off`, and counted. A reward asked again answers what is left of its roll.
 * @param {any} home the Character @param {any} ws @param {any} m @param {string} mode the home's claims
 */
export function earnedAsked(home, ws, m, mode) {
  return home._serial(async () => {
    await home._ready();
    const h = home.held;
    const q = Number.isSafeInteger(m?.q) ? m.q : null;
    const no = (/** @type {string} */ why) => home._tellOne(ws, { t: 'spoiled', q, ok: false, why });
    if (!h?.owned || !saidHello(ws)) return no('hello');
    if (mode === 'off') return no('off');
    if (!spoilFrameOk(m)) return no('shape');
    if (h.dead || h.going || typeof h.save !== 'string') return no('held');
    if (!home.gains.take()) return no('busy');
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
      // a kill told after the page asked: the page asks again, and only its last try is refused
      if (!out.sp.length) return Number.isSafeInteger(m.n) && m.n < SPOIL_TRIES - 1 ? no('wait') : refused('earned');
      book = spoilTaken(spoilKillsSpent(book, out.sp), { id, until: out.e, level, slots: spoilSlotsOf(out.ls) }, nowS);
      spoilBookSet(h, book);
      h.dirty = true;
      h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      await home._keepLight();
      await home._arm();
      console.log(`spoils: ${h.id} ${mode} ${m.p} ${m.r} rolled at level ${level}: ${out.ls.length} things, ${out.sp.length} kills`);
    }
    const entry = spoilOpen(book, id);
    home._tellOne(ws, { t: 'spoiled', q, ok: true, s: id, ls: entry ? spoilShown(out.ls, entry) : [] });
  });
}

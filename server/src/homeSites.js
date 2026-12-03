// @ts-check
// A site of the living world whose spoils the character's home rolls: a hideout's chest, a fallen resident's remains
// (src/net/realm/siteTerms.js). No server holds the trips, so where the site lies is the page's word: watched, each
// first ask counted and logged by its own name (claimBook.js CLAIM_WATCHED) with the key and terms the page named.
// What it holds is the server's: the home draws the seed, the game server rolls it (game-server/src/siteRolls.js), and
// its gold and pieces are paid and proved by the roll's slots as any receipt's (homeSpoils.js). A site is rolled once a
// character: asked again it shows what is left, and once spent nothing.
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { flagsWith, keyOf, watchedAs } from '../../src/net/realm/claimBook.js';
import { spoilFrameOk, spoilSlotsOf, spoilOpen, spoilDone, spoilTaken, spoilShown, spoilsTidied } from '../../src/net/realm/spoilBook.js';
import { spoilBookOf } from '../../src/net/realm/spoilBookShape.js';
import { judgeOn } from './homeActs.js';
import { spoilBookHeld, spoilBookSet, spoilJudged, spoilRolled } from './homeSpoils.js';

const saidHello = (/** @type {any} */ ws) => Boolean(ws?.deserializeAttachment?.()?.hello);
/** How long a site's roll stays open, and then is remembered spent (epoch seconds): a year. */
export const SITE_OPEN_S = 365 * 86_400;
/** A site's receipt id, by its pool and the key the page named. @param {string} pool @param {string} key */
export const siteSpoilId = (pool, key) => keyOf('spoil', `${pool}\n${key}`);

/** The home's book written back, to be kept. @param {any} home @param {any} h @param {any} book */
async function kept(home, h, book) {
  spoilBookSet(h, book);
  h.dirty = true;
  h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
  await home._keepLight();
  await home._arm();
}

/**
 * A page's ask for a site's spoils (a spoil frame of a site's pool, `r` the site's key, `tm` its terms). Answers
 * `spoiled` with what is left of its roll, or a refusal: `spent` (its roll all taken), `none` (the pool held strict),
 * `shape`; under `log` a strict pool's ask is `off`, counted, and the page lays its own.
 * @param {any} home the Character @param {any} ws @param {any} m @param {string} mode the home's claims
 */
export function siteAsked(home, ws, m, mode) {
  return home._serial(async () => {
    await home._ready();
    const h = home.held;
    const q = Number.isSafeInteger(m?.q) ? m.q : null;
    const no = (/** @type {string} */ why) => home._tellOne(ws, { t: 'spoiled', q, ok: false, why });
    if (!h?.owned || !saidHello(ws)) return no('hello');
    if (mode === 'off') return no('off');
    if (!spoilFrameOk(m) || m.tm === undefined) return no('shape');
    if (h.dead || h.going || typeof h.save !== 'string') return no('held');
    if (!home.gains.take()) return no('busy');
    if (!judgeOn(home.env)) return no('off');
    const name = watchedAs(m.p);
    if (!name) {
      h.flags = flagsWith(h.flags, mode === 'log' ? `log-${m.p}-site` : `${m.p}-site`);
      return no(mode === 'log' ? 'off' : 'none');
    }
    const nowS = Math.floor(Date.now() / 1000);
    let book = spoilsTidied(spoilBookHeld(h), nowS);
    const id = siteSpoilId(m.p, m.r);
    if (spoilDone(book, id)) return no('spent');
    const open = spoilOpen(book, id);
    const row = (book?.st ?? []).find((e) => e[0] === id);
    if (open && row) {
      // asked again: the one roll, on its seed, terms and level
      const out = await spoilJudged(home.env, { p: row[2], c: row[1], lv: open[2], t: row[3] });
      if (home.held !== h) return;
      if (!out?.ok || !Array.isArray(out.ls)) return no('judge');
      await spoilRolled(home, h, id, out.ls);
      return home._tellOne(ws, { t: 'spoiled', q, ok: true, s: id, ls: spoilShown(out.ls, open) });
    }
    const lv = home._fieldsOf(h).level;
    const level = Number.isSafeInteger(lv) && lv >= 1 ? lv : 1;
    const seed = crypto.getRandomValues(new Uint32Array(1))[0];
    const out = await spoilJudged(home.env, { p: m.p, c: seed, lv: level, t: m.tm });
    if (home.held !== h) return;
    if (!out?.ok || !Array.isArray(out.ls)) return out?.why === 'shape' ? no('shape') : no('judge');
    book = spoilTaken(book, { id, until: nowS + SITE_OPEN_S, level, slots: spoilSlotsOf(out.ls) }, nowS);
    book = spoilBookOf({ ...(book ?? {}), st: [...(book?.st ?? []), [id, seed, m.p, m.tm]] });
    h.flags = flagsWith(h.flags, name);
    const gold = out.ls.reduce((n, p) => n + (p?.kind === 'gold' ? p.gold : 0), 0);
    console.log(`${name}: ${h.id} ${mode} ${m.p} ${JSON.stringify(m.r)} at ${(h.owned.rooms ?? []).at(-1) ?? 'no room'}: ${out.ls.length} things, ${gold} gold, terms ${JSON.stringify(m.tm).slice(0, 200)}`);
    await kept(home, h, book);
    // what arrives off the roll is laid as it rolled, a restart between too (homeSpoils.js spoilRolled)
    await spoilRolled(home, h, id, out.ls);
    const entry = spoilOpen(spoilBookHeld(h), id);
    home._tellOne(ws, { t: 'spoiled', q, ok: true, s: id, ls: entry ? spoilShown(out.ls, entry) : [] });
  });
}

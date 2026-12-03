// @ts-check
// A sworn one's errand held by its character's home (src/net/realm/errandBook.js). The page sends it abroad on its own
// word, and the home books it: it draws the seed of its haul, stamps the world's minute it is due back off the road the
// record its save holds sets out on, and keeps both. At the return the page asks the haul as a spoil of pool `errand`;
// the home has the game server roll it (game-server/src/errandRolls.js) once it is due, and pays its gold and proves its
// pieces as any roll's (homeSpoils.js). Asked before it is due, the ask is kept and answered at the due minute.
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { flagsWith } from '../../src/net/realm/claimBook.js';
import { SPOIL_TOLD, spoilFrameOk, spoilSlotsOf, spoilOpen, spoilDone, spoilTaken, spoilShown, spoilsTidied } from '../../src/net/realm/spoilBook.js';
import {
  errandIdOf, errandSpoilId, errandRowOf, errandAbroad, errandsAbroadOf, errandRecalled, errandSkyRow, errandSkyOf,
  errandsTidied, errandBooked, errandCalled, errandRolled,
} from '../../src/net/realm/errandBook.js';
import { ERRAND_MAX, isErrandPlace, isErrandVenture, errandRoadMinutes } from '../../src/systems/revenant/errandRoad.js';
import { rvnErrandSky } from '../../src/systems/revenant/revenantStars.js';
import { sharedClassicMinutes, ONLINE_MINUTES_PER_MS } from '../../src/net/wire.js';
import { judgeOn } from './homeActs.js';
import { spoilBookHeld, spoilBookSet, spoilJudged } from './homeSpoils.js';
import { spoilRolled } from './homeSpoils.js';

const saidHello = (/** @type {any} */ ws) => Boolean(ws?.deserializeAttachment?.()?.hello);
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
/** The world's minute now, the clock an errand's `due` is on (every page's shared clock). */
export const errandWorldNow = () => Math.floor(sharedClassicMinutes(Date.now()));
/** How long a rolled haul stays open for its gold and pieces to be taken (epoch seconds): a week, as a receipt's. */
export const ERRAND_OPEN_S = 7 * 86_400;
/** The refusals the judge answers that no later ask changes. */
const JUDGED = ['shape'];

/** A sworn one `rid` as the home's save holds it, or null. @param {any} h @param {string} rid */
function swornInSave(h, rid) {
  let save = null;
  try {
    save = JSON.parse(h.save);
  } catch {
    return null;
  }
  const list = save?.modData?.Revenant?.list;
  const r = Array.isArray(list) ? list.find((x) => record(x) && x.id === rid && x.gone !== true) : null;
  return r && r.sworn === true ? r : null;
}

/** The home's book written back, to be kept. @param {any} home @param {any} h @param {any} book */
async function kept(home, h, book) {
  spoilBookSet(h, book);
  h.dirty = true;
  h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
  await home._keepLight();
  await home._arm();
}

/**
 * The page's word that a sworn one sets out (`a: 'go'`, its place `pl` and venture `v`) or is called back (`a: 'call'`).
 * A setting-out is booked if the save holds the sworn one, sworn, not abroad, and fewer than ERRAND_MAX are: answered
 * with the errand's id and the world's minute it is due (`s`, `due`). One already abroad answers its own booking, so
 * a page that lost it takes it up again. Refusals: `none` (not in the save, sworn), `most`, `shape`, `off`.
 * @param {any} home the Character @param {any} ws @param {any} m @param {string} mode the home's claims
 */
export function errandSent(home, ws, m, mode) {
  return home._serial(async () => {
    await home._ready();
    const h = home.held;
    const q = Number.isSafeInteger(m?.q) ? m.q : null;
    const no = (/** @type {string} */ why) => home._tellOne(ws, { t: 'errand', q, ok: false, why });
    if (!h?.owned || !saidHello(ws)) return no('hello');
    if (mode === 'off') return no('off');
    if (typeof m?.r !== 'string' || !m.r || m.r.length > 64 || /[\n\r]/.test(m.r) || (m.a !== 'go' && m.a !== 'call')) return no('shape');
    if (h.dead || h.going || typeof h.save !== 'string') return no('held');
    if (!home.gains.take()) return no('busy');
    let book = errandsTidied(spoilsTidied(spoilBookHeld(h), Math.floor(Date.now() / 1000)));
    if (m.a === 'call') {
      const called = errandCalled(book, m.r);
      if (called.ok) await kept(home, h, called.book);
      return home._tellOne(ws, { t: 'errand', q, ok: called.ok });
    }
    const was = errandAbroad(book, m.r);
    if (was) return home._tellOne(ws, { t: 'errand', q, ok: true, s: was[0], due: was[5], pl: was[2], v: was[3] });
    if (!isErrandPlace(m.pl) || !isErrandVenture(m.v)) return no('shape');
    const rec = swornInSave(h, m.r);
    if (!rec) return no('none');
    if (errandsAbroadOf(book) >= ERRAND_MAX) return no('most');
    const sky = rvnErrandSky(rec);
    const seed = errandRecalled(book, m.r) ?? crypto.getRandomValues(new Uint32Array(1))[0];
    const due = errandWorldNow() + errandRoadMinutes(m.pl, sky);
    const s = errandIdOf(h.id, m.r, seed, due);
    book = errandBooked(book, [s, m.r, m.pl, m.v, seed, due, errandSkyRow(sky), 0]);
    await kept(home, h, book);
    console.log(`errands: ${h.id} ${mode} ${m.r} booked to ${m.pl} (${m.v}), due at ${due}`);
    home._tellOne(ws, { t: 'errand', q, ok: true, s, due, pl: m.pl, v: m.v });
  });
}

/**
 * The asks each home keeps for an errand not due yet: the newest of each, answered at its minute. Memory only: a
 * home that stops forgets them, and the page's own ask again keeps them.
 * @type {WeakMap<object, Map<string, { m: any, timer: any }>>}
 */
const parked = new WeakMap();

/** Ask `m` kept until world minute `due`, then judged again. @param {any} home @param {any} ws @param {any} m @param {string} mode @param {number} due */
function park(home, ws, m, mode, due) {
  const asks = parked.get(home) ?? new Map();
  const had = asks.get(m.r);
  if (had) clearTimeout(had.timer);
  const ms = Math.max(0, (due - sharedClassicMinutes(Date.now())) / ONLINE_MINUTES_PER_MS) + 50;
  const timer = setTimeout(() => {
    if (asks.get(m.r)?.m === m) {
      asks.delete(m.r);
      void errandAsked(home, ws, m, mode);
    }
  }, Math.min(ms, 0x7fffffff));
  timer?.unref?.();
  asks.set(m.r, { m, timer });
  parked.set(home, asks);
}

/**
 * A page's ask for an errand's haul (a spoil frame, pool `errand`, `r` the errand's id). Answers `spoiled` with the list
 * the page lays, or a refusal: `none` (no such errand, or its sworn one gone from the save), `spent`, `judge`; under
 * `log` each is `off`, counted, and the page draws its own. Asked before it is due: under `on` kept and answered then.
 * @param {any} home the Character @param {any} ws @param {any} m @param {string} mode the home's claims
 */
export function errandAsked(home, ws, m, mode) {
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
    if (!judgeOn(home.env)) return no('off');
    const refused = (/** @type {string} */ why) => {
      h.flags = flagsWith(h.flags, mode === 'log' ? `log-errand-${why}` : `errand-${why}`);
      console.log(`errands: ${h.id} ${mode} ${m.r} refused: ${why}`);
      return no(mode === 'log' ? 'off' : why);
    };
    const nowS = Math.floor(Date.now() / 1000);
    let book = spoilsTidied(spoilBookHeld(h), nowS);
    const id = errandSpoilId(m.r);
    if (spoilDone(book, id)) return refused('spent');
    const row = errandRowOf(book, m.r);
    if (!row) return refused('none');
    const open = spoilOpen(book, id);
    const terms = { pl: row[2], v: row[3], rid: row[1], sky: errandSkyOf(row) };
    if (!open) {
      if (errandWorldNow() < row[5]) {
        if (mode === 'log') return refused('early');
        return park(home, ws, m, mode, row[5]);
      }
      const rec = swornInSave(h, row[1]);
      if (!rec) return refused('none');
      const lv = home._fieldsOf(h).level;
      const level = Number.isSafeInteger(lv) && lv >= 1 ? lv : 1;
      const out = await spoilJudged(home.env, { p: 'errand', c: row[4], lv: level, t: { ...terms, rec } });
      if (home.held !== h) return;
      if (!out?.ok || !Array.isArray(out.ls)) return out && JUDGED.includes(out.why) ? refused(out.why) : no('judge');
      book = spoilTaken(book, { id, until: nowS + ERRAND_OPEN_S, level, slots: spoilSlotsOf(out.ls) }, nowS);
      await kept(home, h, errandRolled(book, row[0], out.rk, out.od));
      // what arrives off the roll is laid as it rolled, a restart between too (homeSpoils.js spoilRolled)
      await spoilRolled(home, h, id, out.ls);
      console.log(`errands: ${h.id} ${mode} ${m.r} rolled at level ${level}: ${out.ls.length} things`);
      // a roll with nothing to pay is spent at once: its fate and materials are told all the same
      const entry = spoilOpen(spoilBookHeld(h), id);
      return home._tellOne(ws, { t: 'spoiled', q, ok: true, s: id, ls: entry ? spoilShown(out.ls, entry) : out.ls.filter((p) => SPOIL_TOLD.includes(p?.kind)) });
    }
    if (row[7] === 0) return no('judge');
    const out = await spoilJudged(home.env, { p: 'errand', c: row[4], lv: open[2], t: { ...terms, rk: row[7][0], od: row[7][1] } });
    if (home.held !== h) return;
    if (!out?.ok || !Array.isArray(out.ls)) return no('judge');
    await spoilRolled(home, h, id, out.ls);
    home._tellOne(ws, { t: 'spoiled', q, ok: true, s: id, ls: spoilShown(out.ls, open) });
  });
}

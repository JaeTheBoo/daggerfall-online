// @ts-check
// A delivery its page handed over before the seat stood by its port (src/systems/naval/seaActs.js jobDone) is kept in
// the record, and the home pays it the moment the character sits down by that port: the judge asked the same act at
// the new seat, its answer written as an act's is (characterHome.js _do), and the gold told as a numbered change. The
// record's new row reaches the page with its next checkpoint's answer. A judge that keeps it still leaves it kept.
import { actArgs, askJudge } from './homeActs.js';
import { serverFieldsOf, summaryOwned } from '../../src/net/realm/saveOwners.js';
import { HOME_FLUSH_SOON_MS } from '../../src/net/realm/charHome.js';
import { printOf } from './characterHome.js';

/** A money act's id the home draws for the act it asks (actKinds.js ACT_ID_RE). */
const jobId = () => Array.from(crypto.getRandomValues(new Uint8Array(8)), (b) => b.toString(16).padStart(2, '0')).join('');

/** The deliveries held character `h`'s record keeps asked early. @param {any} home @param {any} h */
const keptJobs = (home, h) => {
  const rows = home._fieldsOf(h)?.yardJobs;
  return Array.isArray(rows) ? rows.filter((c) => Array.isArray(c) && c[3] === 1) : [];
};

/** Whether held character `h`'s record keeps a delivery asked early. @param {any} home @param {any} h */
export const seaJobsKept = (home, h) => !!h && typeof h.save === 'string' && keptJobs(home, h).length > 0;

/**
 * Each delivery kept on held character `h`, asked of the judge at seat `room`, and paid where the judge pays it.
 * Answers how many were paid. @param {any} home @param {any} h @param {string} room
 */
export async function seaJobsDue(home, h, room) {
  let n = 0;
  for (const row of keptJobs(home, h)) {
    if (home.held !== h || h.lent || h.dead || h.going || typeof h.save !== 'string') return n;
    await home._foldKept(h);
    const a = await actArgs(home.env, h.id, 'jobDone', { o: row[0], i: jobId() }, { ts: 0, at: room });
    const r = await askJudge(home.env, h.id, 'jobDone', a, h.save);
    const set = r.ok && 'set' in r ? /** @type {any} */ (r.set) : null;
    const paid = Array.isArray(set?.yardJobs) && set.yardJobs.some((/** @type {any} */ c) => c[0] === row[0] && c[3] === 2);
    if (home.held !== h || !paid || !r.ok) continue;
    home._fold(h);
    const save = JSON.parse(h.save);
    const { next, own } = home._actWrite(h, save, null, r.set, 'own' in r ? r.own ?? null : null);
    h.save = JSON.stringify(next);
    home.fields = { text: h.save, fields: serverFieldsOf(next) };
    home._sheetSet(h.save, next);
    h.summary = summaryOwned(h.summary, next);
    h.print = printOf(next, h.summary);
    const due = Date.now() + HOME_FLUSH_SOON_MS;
    h.due = h.dirty && h.due != null ? Math.min(h.due, due) : due;
    h.dirty = true;
    await home._keep(true);
    if (own) await home._keepOwn();
    console.log(`sea: ${h.id} delivery ${row[0]} kept and paid at ${room}`);
    if (own) home._tell({ t: 'own', ...own });
    await home._arm();
    n += 1;
  }
  return n;
}

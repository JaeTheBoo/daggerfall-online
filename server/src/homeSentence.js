// @ts-check
// A trial the home opened (homeLaw.js) is the server's until it is answered. A page that leaves the trial's place
// before its plea does not end it: the home passes sentence itself, as the court passes it on a plea of guilty, on the
// judge (courtActs.js courtPlea) with the home's own book, seed and save: the fine from the held purse, the days on
// the held clock, the standing as the verdict moves it, the release's refill. The page is told the record (`sentenced`)
// and the gold as a numbered change, which a page that was away hears again at its next hello.
import { lawOf, lawHeld, lawKept } from './homeLaw.js';
import { lawTrialLeaves } from '../../src/net/realm/lawBook.js';
import { actArgs, askJudge } from './homeActs.js';
import { serverFieldsOf, summaryOwned } from '../../src/net/realm/saveOwners.js';
import { HOME_FLUSH_SOON_MS } from '../../src/net/realm/charHome.js';
import { printOf } from './characterHome.js';
import { metricsSentenced } from './homeMetrics.js';

/** A plea of guilty (courtActs.js PLEAS.guilty): the court's own answer to a trial its prisoner did not plead. */
const GUILTY = 0;

/** Whether a seat told at `room` leaves the place of the trial open on held character `h`. @param {any} h @param {string} room @param {boolean} on */
export const lawSentenceDue = (h, room, on) => on && lawHeld() && !!h && lawTrialLeaves(lawOf(h), room);

/** A money act's id the home draws for the sentence it asks (actKinds.js ACT_ID_RE). */
const sentenceId = () => Array.from(crypto.getRandomValues(new Uint8Array(8)), (b) => b.toString(16).padStart(2, '0')).join('');

/**
 * The sentence home `home` passes on the trial open on held character `h`, once: the judge asked a plea of guilty at the
 * trial's own seat, its answer written as a plea's is (characterHome.js _act), and the page told. A trial answered
 * meanwhile, or a character let go, is left as it stands; a judge that refuses leaves the trial open for the next
 * seat out of its place. Answers whether a sentence was passed. @param {any} home @param {any} h
 */
export async function lawSentenced(home, h) {
  const t = lawOf(h)?.t;
  if (!t || home.held !== h || h.lent || h.dead || h.going || typeof h.save !== 'string') return false;
  await home._foldKept(h);
  const a = await actArgs(home.env, h.id, 'plea', { p: GUILTY, i: sentenceId() }, { ts: 0, at: t.s, law: lawOf(h) });
  const r = await askJudge(home.env, h.id, 'plea', a, h.save);
  if (home.held !== h || lawOf(h)?.t?.n !== t.n) return false;
  if (!r.ok || !('cr' in r) || !r.cr) {
    console.log(`law: ${h.id} sentence on trial ${t.n} refused: ${r.ok ? 'no record' : r.why}`);
    return false;
  }
  home._fold(h);
  const save = JSON.parse(h.save);
  const { next, set, own } = home._actWrite(h, save, null, r.set, r.own ?? null);
  next.held = lawKept(h, 'plea', r.cr, r.tr);
  // the guilty plea takes the stolen goods, as the court's does (characterHome.js _seized)
  const seized = home._seized(h, next, r.cr);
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
  console.log(`law: ${h.id} sentenced on trial ${t.n} in absence: ${r.cr.o}, fine ${r.cr.f}, ${r.cr.d} day(s)`);
  metricsSentenced(home, h, r.cr, r.own);
  // the trial's crime and the standing it was charged on with the record, so the page gives back the People's half
  // the court's exit gives
  home._tell({ t: 'sentenced', cr: { ...r.cr, c: t.c, fr: t.fr }, set });
  if (own) home._tell({ t: 'own', ...own });
  for (const ch of seized) home._tell({ t: 'own', ...ch });
  await home._arm();
  return true;
}

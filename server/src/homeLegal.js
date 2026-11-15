// @ts-check
// The legal standing's movers outside the court where the home holds it (`law:server`): each is a cause the server
// knows, and the judge moves the standing by the page's own rule on the save the home holds (game-server/src/
// legalStood.js). A quest script's `legal repute` line, for a take the home holds, as often as the script says it, a
// gain once the take's steps are held; a bounty contract's two points, on the posting the game server's kills earned,
// once; a raid's cleanse the relay's town cell credited, once; a loan's default the boot settled. The page's own move
// of the standing stands where the page holds it, and is dropped where the home does.
import { LEGAL_KIND } from '../../src/net/realm/actKinds.js';
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { withServerSet } from '../../src/net/realm/saveOwners.js';
import { questStepsDone, questTakeByScript } from '../../src/net/realm/questBook.js';
import { questLegalGiven, questLegalCounted, questLegalKept, questLegalDue } from '../../src/net/realm/questLegal.js';
import { askJudge } from './homeActs.js';
import { lawHeld } from './homeLaw.js';
import { seatFor } from './homeSeats.js';
import { questBookHeld, clockQuested } from './homeQuests.js';

/** The raids a home remembers giving the legal standing of; the town cell tells a cleanse once. */
const RAIDS_GIVEN = 16;
/** @type {WeakMap<object, string[]>} the raids each home gave the standing of */
const raidsGiven = new WeakMap();

/**
 * The save `text` with the legal standing cause `a` moves on the judge, or null with the judge's reason where it moved
 * none. @param {any} env @param {string} id @param {string} text @param {Record<string, unknown>} a
 * @returns {Promise<{ text: string | null, why: string | null }>}
 */
export async function legalMoved(env, id, text, a) {
  const r = await askJudge(env, id, LEGAL_KIND, a, text);
  if (!r.ok) return { text: null, why: r.why };
  const rep = /** @type {any} */ (r.set)?.legalRep;
  if (!rep) return { text: null, why: 'legal' };
  return { text: JSON.stringify(withServerSet(JSON.parse(text), { legalRep: rep })), why: null };
}

/** Save `text` made held character `h`'s, to be kept. @param {any} home @param {any} h @param {string} text */
async function keptSave(home, h, text) {
  h.save = text;
  h.dirty = true;
  h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
  await home._keepLight();
  await home._arm();
}

/**
 * A raid's cleanse of key `key` in region `region` the relay credited held character `h` with (raidRegard.js): its
 * legal +5, once a raid. Answers false only where the judge could not be asked. @param {any} home @param {any} h
 * @param {string} key @param {number} region
 */
export async function lawRaided(home, h, key, region) {
  const done = raidsGiven.get(home) ?? [];
  if (!lawHeld() || done.includes(key)) return true;
  const r = await legalMoved(home.env, h.id, h.save, { rd: region });
  if (home.held !== h) return false;
  if (!r.text && r.why !== 'legal') {
    console.warn(`law: ${h.id} raid ${key} standing not given: ${r.why}`);
    return false;
  }
  raidsGiven.set(home, [...done, key].slice(-RAIDS_GIVEN));
  if (r.text) await keptSave(home, h, r.text);
  return true;
}

/**
 * A board's bounty the game server's kills earned, rolled once (homeEarned.js): the contract's two points in the region
 * of its board's town (`rg`, the judge's read of the posting). @param {any} home @param {any} h @param {string} pool
 * @param {unknown} rg
 */
export async function lawContracted(home, h, pool, rg) {
  if (!lawHeld() || pool !== 'bounty' || !Number.isInteger(rg)) return;
  const r = await legalMoved(home.env, h.id, h.save, { ct: rg });
  if (home.held !== h) return;
  if (r.text) await keptSave(home, h, r.text);
  else if (r.why !== 'legal') console.warn(`law: ${h.id} contract standing not given: ${r.why}`);
}

/**
 * A script's `legal repute` line the page says ran (questBook.js `law`), on the book `book` the home holds. Where the
 * page holds the standing its own move stands. A take of the script must be the home's; a penalty is charged at the
 * newest seat's region, and a gain too once the take's steps are held, else kept for them. Answers the book after
 * and a refusal (`take`, `seat`, the judge's `legal`), or null where the character was let go meanwhile.
 * @param {any} home @param {any} h @param {any} book @param {{ s: string, v: number }} m
 * @returns {Promise<{ book: any, why: string | null } | null>}
 */
export async function questLawAsked(home, h, book, m) {
  if (!lawHeld()) return { book, why: null };
  const take = questTakeByScript(book, m.s);
  if (!take) return { book, why: 'take' };
  const rooms = h.owned?.rooms ?? [];
  const at = seatFor(rooms, 'any');
  if (!at) return { book, why: 'seat' };
  if (m.v > 0 && !questStepsDone(take, '*', rooms)) return { book: questLegalKept(book, take, m.v, at), why: null };
  const r = await legalMoved(home.env, h.id, h.save, { q: { s: m.s, v: m.v, c: questLegalGiven(take, m.v) }, at });
  if (home.held !== h) return null;
  if (!r.text) return { book, why: r.why ?? 'legal' };
  h.save = r.text;
  return { book: questLegalCounted(book, take, m.v), why: null };
}

/** The gains kept on held character `h`'s takes whose steps the server now holds, given (questLegal.js). Answers how
 *  many were given. @param {any} home @param {any} h */
export async function questLawDue(home, h) {
  if (!lawHeld() || !h?.owned || h.dead || typeof h.save !== 'string') return 0;
  const { book, due } = questLegalDue(questBookHeld(h), h.owned.rooms ?? []);
  if (!due.length) return 0;
  h.heldClock = clockQuested(h.heldClock, book);
  let text = h.save;
  let n = 0;
  for (const d of due) {
    const r = await legalMoved(home.env, h.id, text, { q: { s: d.s, v: d.v, c: d.c }, at: d.at });
    if (home.held !== h) return n;
    if (r.text) {
      text = r.text;
      n++;
    } else console.log(`law: ${h.id} quest ${d.s} line ${d.v} kept and refused: ${r.why}`);
  }
  await keptSave(home, h, text);
  return n;
}

/**
 * A boot's save `after`, in place, with each loan the boot defaulted charged on the legal standing where the home holds
 * it: a branch whose default mark rose from `before` to `after` (banking.js settleOverdueLoan sets it once). Answers
 * whether it was charged. @param {any} env @param {string} id @param {any} before @param {any} after
 */
export async function lawDefaulted(env, id, before, after) {
  const was = Array.isArray(before?.bankAccounts) ? before.bankAccounts : [];
  const now = Array.isArray(after?.bankAccounts) ? after.bankAccounts : [];
  const df = now.flatMap((a, r) => (a?.hasDefaulted === true && was[r]?.hasDefaulted !== true ? [r] : []));
  if (!lawHeld() || !df.length) return false;
  const r = await legalMoved(env, id, JSON.stringify(after), { df });
  if (!r.text) {
    console.warn(`law: ${id} loan default in ${df.join(', ')} not charged: ${r.why}`);
    return false;
  }
  console.log(`law: ${id} loan default charged in ${df.join(', ')}`);
  after.legalRep = JSON.parse(r.text).legalRep;
  return true;
}

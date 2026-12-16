// @ts-check
// Aurum given to an account from the staff page (staff/app/charactersTab.js): one keyed line in the Aurum ledger, kind
// `staff`, written in the batch with its audit row. Without `confirm` the door only shows the gift: the account, the
// amount and the balance before and after. The line is keyed by the member and the page's one-time click id, so a
// press sent twice gives once. An Admin's alone: no staff position holds `give-aurum` (src/net/staffGrants.js).
import { displayName } from './accounts.js';
import { findAccount } from './sanctions.js';
import { CLICK_RE } from './safety.js';
import { aurumRow, balanceOfRow } from './aurum.js';
import { NOTE_MAX } from './review.js';
import { AURUM_MAX } from '../../src/net/aurumLaw.js';
import { utcDay } from '../../src/net/marksLaw.js';

export const AURUM_GIVE_ROUTES = Object.freeze(['/v1/staff/aurum/give']);
/** The Aurum ledger's kind for a staff gift (aurum.js reads every kind into the balance). */
export const AURUM_STAFF_KIND = 'staff';
/** The most Aurum one gift gives: far past any pack, so a slip of the keyboard is caught. */
export const AURUM_GIVE_MOST = 50_000;

const noteOf = (/** @type {unknown} */ value) => (typeof value === 'string' && value.trim() ? value.trim().slice(0, NOTE_MAX) : null);

/**
 * `POST /v1/staff/aurum/give { target, amount, note?, click?, confirm? }`: the gift shown, or given with `confirm`.
 * Answers the route's body, or `{ error }` (staff.js STAFF_STATUS its status). A refused gift is written in the audit
 * log only when it was confirmed: a preview changes nothing.
 * @param {any} ctx @param {any} _env @param {string} path @param {any} body
 * @param {{ player: any, role: string }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
export async function staffAurum(ctx, _env, path, body, who, audit) {
  const { db, nowS } = ctx;
  if (who.role !== 'admin') {
    await audit('refused', null, { path, need: 'admin' }, { outcome: 'denied' }).run();
    return { error: 'staff-admin' };
  }
  const confirm = body.confirm === true;
  const amount = body.amount;
  const note = noteOf(body.note);
  const refused = async (/** @type {string|null} */ target, /** @type {string} */ error) => {
    if (confirm) await audit('aurum-give', target, { amount: Number.isSafeInteger(amount) ? amount : null, note, error }, { outcome: 'failed' }).run();
    return { error };
  };
  const account = await findAccount(db, { target: body.target });
  if ('error' in account) return refused(null, account.error);
  if (!account.handle) return refused(account.id, 'aurum-guest');
  if (!Number.isSafeInteger(amount) || amount < 1) return refused(account.id, 'bad-amount');
  const balance = balanceOfRow(await aurumRow(db, account.id));
  if (amount > AURUM_GIVE_MOST || balance + amount > AURUM_MAX) return refused(account.id, 'aurum-most');
  if (!confirm) {
    return { preview: true, account: { id: account.id, name: displayName(account) }, amount, balance, after: balance + amount, most: AURUM_GIVE_MOST };
  }
  if (!note) return refused(account.id, 'staff-note');
  if (!(typeof body.click === 'string' && CLICK_RE.test(body.click))) return refused(account.id, 'bad-click');
  const ref = `${who.player.id}:${body.click}`;
  const unwritten = { sql: 'NOT EXISTS (SELECT 1 FROM aurum_ledger WHERE account = ? AND kind = ? AND ref = ?)', args: [account.id, AURUM_STAFF_KIND, ref] };
  const [, written] = await db.batch([
    audit('aurum-give', account.id, { amount, note, click: body.click, was: balance }, { okIf: unwritten }),
    db
      .prepare('INSERT OR IGNORE INTO aurum_ledger (account, kind, ref, amount, day, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)')
      .bind(account.id, AURUM_STAFF_KIND, ref, amount, utcDay(nowS), nowS),
  ]);
  // a press sent again finds its line written: nothing more is given, and the page says so
  const given = written?.meta?.changes ? amount : 0;
  return { ok: true, given, again: given === 0, balance: balanceOfRow(await aurumRow(db, account.id)) };
}

// @ts-check
// A fall's snapshot: the coin and the letters of credit a character held when its home learned of its fall in the open
// zone. The home that holds the character files it at the vault. A killer's seizure of that fall reads the last
// committed record, which can be a commit behind what the character held when it fell, so the seizure takes the last
// roll's tenth from the lesser of the snapshot and the record, and never more than the record holds.
import { WILD_FALL_GRACE_S, WILD_RECEIPT_TTL_S } from '../../src/net/wild/wildReceipt.js';
import { REALM_LETTER_TEMPLATE } from '../../src/net/realm/realmGoldLaw.js';
import { takeWildLastRoll, wildCanLose } from '../../src/systems/wild/wildDropLaw.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';

// realm.js's lease shape. This module stays out of realm.js's graph, so the service's route list can name its door.
const LEASE_RE = /^[0-9a-f]{32}$/;

/** The vault's door for a fall's snapshot, beside its checkout, commit, release and peek. */
export const VAULT_FALL_PATH = '/v1/vault/fall';
/** How far a snapshot's time may lie from the fall's own and still cover it: the grace in which the fallen's own tab
 *  carries its fall first, so the home has the same time to hear of it. */
export const FALL_SNAP_WINDOW_S = WILD_FALL_GRACE_S;
/** How far ahead of the vault's clock a snapshot's time may run. The relay and the vault keep separate clocks. */
const FALL_SNAP_SKEW_S = 60;

/** A letter of credit the last roll may take a share of. The roll's own test (wildDropLaw.js), restated over the
 *  pieces it exports: the Worker reads no private name. @param {any} it */
const shareLetter = (it) =>
  !!it &&
  it.group === 'MiscItems' &&
  it.templateIndex === REALM_LETTER_TEMPLATE &&
  !it.questItem &&
  typeof it.uid === 'string' &&
  !!it.uid &&
  Number.isSafeInteger(it.value) &&
  it.value > 0 &&
  wildCanLose(it);

/** What a save holds for the last roll: `c` its coin, `p` the worth of the letters in its pack the roll may share. The
 *  home measures the save it holds with this when it hears of a fall. @param {any} save */
export const fallTotalsOf = (save) => ({
  c: Math.max(0, Math.floor(Number(save?.goldPieces) || 0)),
  p: (Array.isArray(save?.items) ? save.items : []).filter(shareLetter).reduce((s, it) => s + it.value, 0),
});

const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;

/**
 * A FALL'S SNAPSHOT FILED by the home that holds the character: `{ id, lease, epoch, at, c, p }` - its checkout, the
 * fall's time, and fallTotalsOf the save it held then. Kept once a character and fall: a second filing at the same time
 * keeps the first. Answers `{ ok, kept }` (`kept` false for that second filing), or `{ error }`: 'body', or 'stale' once
 * the checkout no longer stands. The character's snapshots past a receipt's life go as a new one lands.
 * @param {any} ctx `{ db, nowS }` @param {any} body
 */
export async function vaultFall({ db, nowS }, body) {
  const { id, lease, epoch, at, c, p } = body ?? {};
  if (typeof id !== 'string' || !REALM_CHARACTER_RE.test(id) || typeof lease !== 'string' || !LEASE_RE.test(lease))
    return { error: 'body' };
  if (!count(epoch) || !count(c) || !count(p) || !Number.isSafeInteger(at)) return { error: 'body' };
  if (at < nowS - WILD_RECEIPT_TTL_S || at > nowS + FALL_SNAP_SKEW_S) return { error: 'body' };
  const [, kept] = await db.batch([
    db.prepare('DELETE FROM fall_snaps WHERE char_id = ?1 AND at < ?2').bind(id, nowS - WILD_RECEIPT_TTL_S),
    db
      .prepare(
        `INSERT OR IGNORE INTO fall_snaps (char_id, at, coin, paper, epoch, filed_at) SELECT ?1, ?2, ?3, ?4, ?5, ?6
      WHERE EXISTS (SELECT 1 FROM realm_characters WHERE id = ?1 AND lease = ?7 AND lease_epoch = ?5 AND lease_home = 1 AND dead_at IS NULL)`,
      )
      .bind(id, at, c, p, epoch, nowS, lease),
  ]);
  if (kept?.meta?.changes) return { ok: true, kept: true };
  const stands = await db
    .prepare('SELECT 1 AS x FROM realm_characters WHERE id = ?1 AND lease = ?2 AND lease_epoch = ?3 AND lease_home = 1')
    .bind(id, lease, epoch)
    .first();
  return stands ? { ok: true, kept: false } : { error: 'stale' };
}

/** The snapshot that covers a fall of `charId` at `fallAt` - the nearest within FALL_SNAP_WINDOW_S - as `{ c, p }`, or
 *  null. @param {any} db @param {string} charId @param {number} fallAt */
export async function fallSnapOf(db, charId, fallAt) {
  const row = await db
    .prepare(
      'SELECT coin, paper FROM fall_snaps WHERE char_id = ?1 AND at >= ?2 AND at <= ?3 ORDER BY ABS(at - ?4), at LIMIT 1',
    )
    .bind(charId, fallAt - FALL_SNAP_WINDOW_S, fallAt + FALL_SNAP_WINDOW_S, fallAt)
    .first();
  return row ? { c: Number(row.coin), p: Number(row.paper) } : null;
}

/**
 * THE LAST ROLL, held to a snapshot: takeWildLastRoll over the record, but its coin and its letters each counted at the
 * lesser of the record's and the snapshot's. The letters are counted in bag order up to the snapshot's worth. Each part
 * the roll takes comes off the record, so it never takes more than the record holds. With no snapshot it is the roll
 * itself. Answers the roll's `{ pile, gold }`.
 * @param {any} save the record, in place @param {(item: any) => boolean} keep @param {{ letters?: boolean }} o
 * @param {{ c: number, p: number } | null} snap
 */
export function lastRollOf(save, keep, { letters = false } = {}, snap = null) {
  if (!snap) return takeWildLastRoll(save, keep, { letters });
  const coin = Math.max(0, Math.floor(save?.goldPieces ?? 0));
  let paper = Math.max(0, snap.p);
  /** @type {[any, any, number][]} each letter counted: the record's, the roll's copy, and the copy's worth */
  const counted = [];
  const items = (Array.isArray(save?.items) ? save.items : []).map((/** @type {any} */ it) => {
    if (!letters || !shareLetter(it) || keep(it)) return it;
    const worth = Math.min(it.value, paper);
    paper -= worth;
    const copy = { ...it, value: worth };
    counted.push([it, copy, worth]);
    return copy;
  });
  const out = takeWildLastRoll({ goldPieces: Math.min(coin, Math.max(0, snap.c)), items }, keep, { letters });
  if (out.gold.purse > 0) save.goldPieces = coin - out.gold.purse;
  for (const [it, copy, worth] of counted) it.value -= worth - copy.value;
  return out;
}

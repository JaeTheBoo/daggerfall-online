// @ts-check
// The vault: the account service's side of a character that lives in a relay's character home
// (server/src/characterHome.js). A home checks a character out with its player's identity token, keeps it in memory,
// and commits it here under the lease and epoch its checkout gave. A commit is a checkpoint (realm.js planCheckpoint):
// the same judge, the same ledger and budget, the same guards. Many homes' commits come in one request and land in one
// batch. The relay alone reaches these routes, by VAULT_KEY; a service without the key answers 404.
import { verifyToken, importPublicKeyB64, MAX_TTL_S, ID_RE } from '../../src/net/identityToken.js';
import {
  VAULT_KEY_HEADER,
  VAULT_CHECKOUT_PATH,
  VAULT_COMMIT_PATH,
  VAULT_RELEASE_PATH,
  VAULT_PEEK_PATH,
  VAULT_GROUP_MAX,
  VAULT_GROUP_BYTES_MAX,
} from '../../src/net/realm/vaultWire.js';
import { REALM_TEXT_MAX_BYTES } from '../../src/net/realm/realmSaveCodec.js';
import { overRate } from './accounts.js';
import { timingSafeEqual } from './password.js';
import { firmSwitchOf, firmamentOpenFor } from './firmament.js';
import { budgetKept, budgetRead, budgetFrom } from './budget.js';
import {
  joinRealm,
  realmSaveTextOf,
  checkpointAtOk,
  checkpointReads,
  planCheckpoint,
  settleCheckpoint,
  REALM_ID_RE,
  LEASE_RE,
} from './realm.js';

/** Checkouts an account may make a minute. A home checks out once a play, and again only after it let go. */
export const VAULT_CHECKOUTS_MAX = 30;

/** The status each refusal answers with. */
export const VAULT_STATUS = Object.freeze({
  'not-found': 404,
  method: 405,
  body: 400,
  'too-large': 413,
  'no-identity-key': 503,
  'no-storage': 503,
  token: 401,
  rate: 429,
  'no-realm-character': 404,
  'no-data': 404,
  dead: 409,
  stale: 409,
});

const enc = new TextEncoder();
let keyFor = { raw: '', key: /** @type {any} */ (null) };

/** Whether `got` is the service's VAULT_KEY. No key set: nothing is. */
export function vaultKeyOk(/** @type {any} */ env, /** @type {string | null} */ got) {
  const want = String(env?.VAULT_KEY ?? '');
  return want.length > 0 && typeof got === 'string' && timingSafeEqual(enc.encode(got), enc.encode(want));
}

/**
 * The door: `read()` reads the request's body within VAULT_BODY_MAX (null past it), once the key has been asked.
 * Answers `{ status, body }`.
 * @param {any} ctx the request's (db, subtle, rand, nowS) with the realm's bucket @param {any} env
 * @param {string} path @param {Request} request @param {() => Promise<ArrayBuffer | null>} read
 */
export async function vaultDoor(ctx, env, path, request, read) {
  const refuse = (/** @type {keyof typeof VAULT_STATUS} */ why) => ({ status: VAULT_STATUS[why], body: { error: why } });
  if (!vaultKeyOk(env, request.headers.get(VAULT_KEY_HEADER))) return refuse('not-found');
  if (request.method !== 'POST') return refuse('method');
  const bytes = await read();
  if (!bytes) return refuse('too-large');
  let body = null;
  try {
    body = JSON.parse(new TextDecoder().decode(bytes));
  } catch {
    body = null;
  }
  if (!body || typeof body !== 'object' || Array.isArray(body)) return refuse('body');
  if (!ctx.bucket) return refuse('no-storage');
  const r =
    path === VAULT_CHECKOUT_PATH
      ? await vaultCheckout(ctx, env, body)
      : path === VAULT_COMMIT_PATH
        ? await vaultCommit(ctx, env, body.entries)
        : path === VAULT_RELEASE_PATH
          ? await vaultRelease(ctx, body)
          : path === VAULT_PEEK_PATH
            ? await vaultPeek(ctx, body)
            : { error: 'not-found' };
  return 'error' in r ? refuse(/** @type {any} */ (r.error)) : { status: 200, body: r };
}

/**
 * A CHECKOUT: the character the player's identity token names, taken as a join takes it (realm.js joinRealm: a new lease,
 * the next epoch, the account's other characters let go) and handed over with its save. Answers `{ id, player, lease,
 * epoch, seq, save, summary }` - `save` null for a character whose first save never landed - or `{ error }`.
 * @param {any} ctx @param {any} env @param {any} body `{ tok, id }`, `id` the home's own character
 */
export async function vaultCheckout(ctx, env, body) {
  const raw = String(env.IDENTITY_PUBLIC_KEY ?? '');
  if (!raw) return { error: 'no-identity-key' };
  if (keyFor.raw !== raw) keyFor = { raw, key: await importPublicKeyB64(raw, { subtle: ctx.subtle }) };
  if (!keyFor.key || typeof body.tok !== 'string' || typeof body.id !== 'string') return { error: 'body' };
  const r = await verifyToken(body.tok, keyFor.key, { subtle: ctx.subtle, nowS: ctx.nowS, maxTtlS: MAX_TTL_S });
  if (!r.ok) return { error: 'token' };
  const { s, rc, ci } = r.claims;
  // the token must name the very character the home is for: a home never checks out another
  if (rc !== 1 || ci !== body.id || !REALM_ID_RE.test(ci)) return { error: 'no-realm-character' };
  if (await overRate(ctx, `vault:${s}`, VAULT_CHECKOUTS_MAX, 60)) return { error: 'rate' };
  const joined = await joinRealm(ctx, s, ci, { home: true });
  if ('error' in joined) return joined;
  // read under the lease just minted: a join that came between answers nothing, and the home tries again
  const row = await ctx.db
    .prepare('SELECT lease_epoch, seq, obj, summary FROM realm_characters WHERE id = ?1 AND player = ?2 AND lease = ?3')
    .bind(ci, s, joined.lease)
    .first();
  if (!row) return { error: 'stale' };
  const record = await recordOf(ctx, row);
  if ('error' in record) return record;
  return { id: ci, player: s, lease: joined.lease, epoch: row.lease_epoch, seq: row.seq, ...record };
}

/** A row's save text and summary: `save` null for a character whose first save never landed. */
async function recordOf(/** @type {any} */ { bucket }, /** @type {any} */ row) {
  let save = null;
  if (row.obj) {
    save = await realmSaveTextOf(await bucket.get(row.obj));
    if (save == null) return { error: 'no-data' };
  }
  let summary = null;
  try {
    summary = JSON.parse(row.summary ?? 'null');
  } catch {
    summary = null;
  }
  return { save, summary };
}

/** A home's checkout as a release or a peek names it, checked - or null. */
function checkoutOf(/** @type {any} */ body) {
  const { player, id, lease, epoch } = body;
  if (typeof player !== 'string' || !ID_RE.test(player)) return null;
  if (typeof id !== 'string' || !REALM_ID_RE.test(id) || typeof lease !== 'string' || !LEASE_RE.test(lease)) return null;
  if (!Number.isSafeInteger(epoch) || epoch < 0) return null;
  return { player, id, lease, epoch };
}

/** A commit's entry as the home sends it, checked - or null. */
export function commitEntryOf(/** @type {any} */ e) {
  if (!e || typeof e !== 'object') return null;
  const { player, id, lease, epoch, seq, save, summary = null } = e;
  if (typeof player !== 'string' || !ID_RE.test(player)) return null;
  if (!checkpointAtOk({ id, lease, seq }) || !Number.isSafeInteger(epoch) || epoch < 0) return null;
  if (typeof save !== 'string' || !save) return null;
  return { player, id, lease, epoch, seq, save, summary, bytes: enc.encode(save).byteLength };
}

/**
 * A GROUP COMMIT: each entry a checkpoint of one character under the lease and epoch its home holds, at `seq` (the
 * vault's sequence plus one). Every entry's reads go in one batch, and every entry's writes in one more: one
 * transaction for the group. When the group's batch fails, one entry's guard refused it, so each entry lands alone.
 * Answers `{ results }`, one a valid entry in order: `{ id, ok, seq, tradeHeld, locked }` or `{ id, error }`, where
 * 'stale' means the checkout is no longer the current one and 'seq' carries the vault's own `seq`.
 * @param {any} ctx @param {any} env @param {unknown} list
 */
export async function vaultCommit(ctx, env, list) {
  if (!Array.isArray(list) || !list.length || list.length > VAULT_GROUP_MAX) return { error: 'body' };
  const entries = list.map(commitEntryOf);
  if (entries.some((e) => !e) || new Set(entries.map((e) => e?.id)).size !== entries.length) return { error: 'body' };
  const group = /** @type {NonNullable<ReturnType<typeof commitEntryOf>>[]} */ (entries);
  const total = group.reduce((n, e) => n + e.bytes, 0);
  if (group.some((e) => e.bytes > REALM_TEXT_MAX_BYTES) || (group.length > 1 && total > VAULT_GROUP_BYTES_MAX))
    return { error: 'too-large' };
  const { db } = ctx;
  const keptConfig = budgetKept(db);
  const reads = await db.batch([
    ...group.flatMap((e) => checkpointReads(db, e.player, e.id, null)),
    ...(keptConfig ? [] : [budgetRead(db)]),
  ]);
  const config = keptConfig ?? budgetFrom(db, reads[group.length * 3]?.results?.[0] ?? null);
  const firmOpen = await firmOpenOf(db, env, [...new Set(group.map((e) => e.player))]);
  const plans = await Promise.all(
    group.map((e, i) =>
      planCheckpoint(
        { ...ctx, firmOpen: firmOpen(e.player) },
        e.player,
        e,
        e.save,
        e.bytes,
        { row: reads[i * 3]?.results?.[0] ?? null, mine: reads[i * 3 + 1], dupes: reads[i * 3 + 2], config },
        e.epoch,
      ),
    ),
  );
  /** @type {any[]} */
  const results = plans.map((p) => ('error' in p ? p : null));
  const landing = plans.flatMap((p, i) => ('error' in p ? [] : [{ i, plan: p }]));
  /** @type {any[] | null} */
  let out = null;
  if (landing.length) {
    try {
      out = await db.batch(landing.flatMap(({ plan }) => plan.steps));
    } catch {
      out = null;
    }
  }
  let at = 0;
  for (const { i, plan } of landing) {
    let mine = out ? out.slice(at, at + plan.steps.length) : null;
    at += plan.steps.length;
    if (!out) {
      try {
        mine = await db.batch(plan.steps);
      } catch {
        mine = null;
      }
    }
    results[i] = await settleCheckpoint(ctx, group[i].player, plan, mine);
  }
  return {
    results: results.map((r, i) => {
      const id = group[i].id;
      if (!r.error) return { id, ...r };
      return r.error === 'lease' ? { id, error: 'stale' } : { id, ...r };
    }),
  };
}

/** The sky's switch for each player of a group (firmament.js firmamentOpenFor): read off their rows only when the
 *  switch opens it to developers alone. */
async function firmOpenOf(/** @type {any} */ db, /** @type {any} */ env, /** @type {string[]} */ players) {
  const s = firmSwitchOf(env?.FIRMAMENT_OPEN);
  if (s !== 'dev') return () => s === 'on';
  const rows = await db.batch(players.map((p) => db.prepare('SELECT * FROM players WHERE id = ?').bind(p)));
  const open = new Map(players.map((p, i) => [p, firmamentOpenFor(rows[i]?.results?.[0] ?? null, env)]));
  return (/** @type {string} */ p) => open.get(p) ?? false;
}

/**
 * A RELEASE: the lease given up, if the home's checkout is still the current one. Answers `{ ok, released }`.
 * @param {any} ctx @param {any} body `{ player, id, lease, epoch }`
 */
export async function vaultRelease({ db }, body) {
  const at = checkoutOf(body);
  if (!at) return { error: 'body' };
  const { player, id, lease, epoch } = at;
  const r = await db
    .prepare('UPDATE realm_characters SET lease = NULL WHERE id = ?1 AND player = ?2 AND lease = ?3 AND lease_epoch = ?4')
    .bind(id, player, lease, epoch)
    .run();
  return { ok: true, released: r.meta.changes > 0 };
}

/**
 * A PEEK: the record as it stands under the home's checkout, read again after an act the home lent its lease to.
 * Answers `{ id, seq, save, summary }`, or `{ id, seq, dead: true }` for a death held for a Resurrect under that
 * lease (legacy.js keeps it as `rez_lease`), or `{ error }`: 'stale' once the checkout no longer stands.
 * @param {any} ctx @param {any} body `{ player, id, lease, epoch }`
 */
export async function vaultPeek(ctx, body) {
  const at = checkoutOf(body);
  if (!at) return { error: 'body' };
  // no join since the checkout, or the epoch would have moved
  const row = await ctx.db
    .prepare(
      'SELECT lease, rez_lease, dead_at, seq, obj, summary FROM realm_characters WHERE id = ?1 AND player = ?2 AND lease_epoch = ?3',
    )
    .bind(at.id, at.player, at.epoch)
    .first();
  if (!row) return { error: 'stale' };
  if (row.dead_at != null) return row.rez_lease === at.lease ? { id: at.id, seq: row.seq, dead: true } : { error: 'dead' };
  if (row.lease !== at.lease) return { error: 'stale' };
  const record = await recordOf(ctx, row);
  return 'error' in record ? record : { id: at.id, seq: row.seq, ...record };
}

export const _resetVaultKey = () => {
  keyFor = { raw: '', key: null };
};

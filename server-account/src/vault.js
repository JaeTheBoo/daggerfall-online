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
  VAULT_RENOWN_PATH,
  VAULT_ROLL_PATH,
  homeCharacterOf,
  VAULT_GROUP_MAX,
  VAULT_GROUP_BYTES_MAX,
} from '../../src/net/realm/vaultWire.js';
import { REALM_TEXT_MAX_BYTES } from '../../src/net/realm/realmSaveCodec.js';
import { flagsOf } from '../../src/net/realm/claimBook.js';
import { overRate } from './accounts.js';
import { timingSafeEqual } from './password.js';
import { firmSwitchOf, firmamentOpenFor } from './firmament.js';
import { budgetKept, budgetRead, budgetFrom } from './budget.js';
import { countedDb } from './metrics.js';
import { gsGrantsOn } from './gsGrants.js';
import { vaultFall, VAULT_FALL_PATH } from './fallSnap.js';
import { vaultRenown } from './renownServed.js';
import { vaultRoll } from './rollServed.js';
import { vaultLost } from './lostSpoils.js';
import { VAULT_LOST_PATH } from '../../src/net/realm/vaultWire.js';
import { VAULT_ENCHANT_PATH } from '../../src/net/realm/vaultWire.js';
import { vaultEnchant } from './enchantServed.js';
import { VAULT_EG_PATH } from '../../src/net/realm/vaultWire.js';
import { vaultEg } from './egServed.js';
import { VAULT_ESTATE_PATH } from '../../src/net/realm/vaultWire.js';
import { vaultEstate } from './estateServed.js';
import { VAULT_PANOPLY_PATH } from '../../src/net/realm/vaultWire.js';
import { vaultPanoply } from './panoplyServed.js';
import { VAULT_METRICS_PATH } from '../../src/net/gsMetricsLaw.js';
import { takeHomeMetrics } from './staffMetrics.js';
import {
  joinRealm,
  realmSaveTextOf,
  checkpointAtOk,
  checkpointReads,
  checkpointReadCount,
  planCheckpoint,
  settleCheckpoint,
  dropObjects,
  REALM_ID_RE,
  LEASE_RE,
} from './realm.js';

/** Checkouts an account may make a minute. A home checks out once a play, and again only after it let go. */
export const VAULT_CHECKOUTS_MAX = 30;
/** The D1 statements one commit request runs, counted as the cron counts them. D1 answers one invocation a thousand
 *  queries; the room above this is for the last wave's plans and the answers' reads. A plan starts only under it, and
 *  an entry run again alone only within it. The entries past it answer `busy`. */
export const VAULT_STATEMENTS_MAX = 600;
/** The save bytes planned at once: each plan holds its save several times over (the text, the bytes, the parsed
 *  record). A save past it plans alone. */
export const VAULT_WAVE_BYTES = 4 * 1024 * 1024;
/** The plans run at once, so the budget is asked often enough to hold. */
export const VAULT_WAVE_MAX = 8;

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
  others: 409,
  'metrics-shape': 400,
});

const enc = new TextEncoder();
let keyFor = { raw: '', key: /** @type {any} */ (null) };

/** Whether `got` is the service's VAULT_KEY. No key set: nothing is. */
export function vaultKeyOk(/** @type {any} */ env, /** @type {string | null} */ got) {
  const want = String(env?.VAULT_KEY ?? '');
  return want.length > 0 && typeof got === 'string' && timingSafeEqual(enc.encode(got), enc.encode(want));
}

/** The homes' door where homes run (VAULT_KEY set): `refuse`, unless HOME_DOOR says `measure` (vaultWire.js
 *  HOME_DOOR_MODES). Null where no home runs, so nothing is logged or refused there. */
export const homeDoorOf = (/** @type {any} */ env) =>
  String(env?.VAULT_KEY ?? '') ? (env?.HOME_DOOR === 'measure' ? 'measure' : 'refuse') : null;

/**
 * The door: `read()` reads the request's body within VAULT_BODY_MAX (null past it), once the key has been asked.
 * Answers `{ status, body }`.
 * @param {any} ctx the request's (db, subtle, rand, nowS) with the realm's bucket @param {any} env
 * @param {string} path @param {Request} request @param {() => Promise<ArrayBuffer | null>} read
 */
export async function vaultDoor(ctx, env, path, request, read) {
  const refuse = (/** @type {keyof typeof VAULT_STATUS} */ why, /** @type {any} */ also = {}) => ({
    status: VAULT_STATUS[why],
    body: { error: why, ...also },
  });
  if (!vaultKeyOk(env, request.headers.get(VAULT_KEY_HEADER))) return refuse('not-found');
  if (request.method !== 'POST') return refuse('method');
  /** @type {ArrayBuffer | null} */
  let bytes = await read();
  if (!bytes) return refuse('too-large');
  let body = null;
  try {
    body = JSON.parse(new TextDecoder().decode(bytes));
  } catch {
    body = null;
  }
  bytes = null; // the parsed body holds the saves now: the raw bytes go before any plan holds its own copies
  if (!body || typeof body !== 'object' || Array.isArray(body)) return refuse('body');
  // the homes' part of the staff's measure (staffMetrics.js) keeps nothing in storage, so it is answered above that check
  if (path === VAULT_METRICS_PATH) {
    const k = await takeHomeMetrics(ctx, body);
    return 'error' in k ? refuse(/** @type {any} */ (k.error)) : { status: 200, body: k };
  }
  if (!ctx.bucket) return refuse('no-storage');
  // a floor's leftovers a home proved: the post's own answer, refusals and all (lostSpoils.js)
  if (path === VAULT_LOST_PATH) return { status: 200, body: await vaultLost(ctx, body) };
  // and an Elite Breach claim's rows, which a home rolls its spoils by (egServed.js)
  if (path === VAULT_EG_PATH) return { status: 200, body: await vaultEg(ctx, body) };
  // the kills a home tells while a character's Renown is the server's (renownServed.js)
  if (path === VAULT_RENOWN_PATH) {
    const k = await vaultRenown(ctx, env, body);
    return 'error' in k ? refuse(/** @type {any} */ (k.error)) : { status: 200, body: k };
  }
  // and the guilds' regard its commits hold while the home holds the standing (rollServed.js)
  if (path === VAULT_ROLL_PATH) {
    const k = await vaultRoll(ctx, env, body);
    return 'error' in k ? refuse(/** @type {any} */ (k.error)) : { status: 200, body: k };
  }
  // and the guild share an enchant at that home is priced with (enchantServed.js)
  if (path === VAULT_ENCHANT_PATH) {
    const k = await vaultEnchant(ctx, env, body);
    return 'error' in k ? refuse(/** @type {any} */ (k.error)) : { status: 200, body: k };
  }
  // and an heir's estate as its line's record holds it (estateServed.js)
  if (path === VAULT_ESTATE_PATH) {
    const k = await vaultEstate(ctx, env, body);
    return 'error' in k ? refuse(/** @type {any} */ (k.error)) : { status: 200, body: k };
  }
  // and the Broker's weekly Panoply piece, claimed by the character it is proved into (panoplyServed.js)
  if (path === VAULT_PANOPLY_PATH) {
    const k = await vaultPanoply(ctx, env, body);
    return 'error' in k ? refuse(/** @type {any} */ (k.error)) : { status: 200, body: k };
  }
  const r =
    path === VAULT_CHECKOUT_PATH
      ? await vaultCheckout(ctx, env, body)
      : path === VAULT_COMMIT_PATH
        ? await vaultCommit(ctx, env, body.entries)
        : path === VAULT_RELEASE_PATH
          ? await vaultRelease(ctx, body)
          : path === VAULT_PEEK_PATH
            ? await vaultPeek(ctx, body, env)
            : path === VAULT_FALL_PATH
              ? await vaultFall(ctx, body)
              : { error: 'not-found' };
  if (!('error' in r)) return { status: 200, body: r };
  return refuse(/** @type {any} */ (r.error), 'others' in r ? { others: r.others } : {});
}

/**
 * A CHECKOUT: the character the player's identity token names, taken as a join takes it (realm.js joinRealm: a new lease,
 * the next epoch, the account's other characters let go) and handed over with its save. Answers `{ id, player, lease,
 * epoch, svc, seq, door, save, summary }` - `svc` the service's last move, `door` homeDoorOf's, `save` null before a
 * first save - or `{ error }`. While another of the account's characters is in a home, it answers `{ error: 'others',
 * others }` and joins nothing: that home holds saves it confirmed, so it commits and lets go first. `force` overrides.
 * @param {any} ctx @param {any} env @param {any} body `{ tok, id, force? }`, `id` the home's own character
 */
export async function vaultCheckout(ctx, env, body) {
  const raw = String(env.IDENTITY_PUBLIC_KEY ?? '');
  if (!raw) return { error: 'no-identity-key' };
  if (keyFor.raw !== raw) keyFor = { raw, key: await importPublicKeyB64(raw, { subtle: ctx.subtle }) };
  if (!keyFor.key || typeof body.tok !== 'string' || typeof body.id !== 'string') return { error: 'body' };
  // the home hands on the token its page said hello with, the home's own (identityToken.js TOKEN_AUDIENCES)
  const r = await verifyToken(body.tok, keyFor.key, { subtle: ctx.subtle, nowS: ctx.nowS, maxTtlS: MAX_TTL_S, aud: 'home' });
  if (!r.ok) return { error: 'token' };
  const { s } = r.claims;
  const ci = homeCharacterOf(r.claims);
  // the token must name the very character the home is for: a home never checks out another
  if (ci == null || ci !== body.id || !REALM_ID_RE.test(ci)) return { error: 'no-realm-character' };
  if (await overRate(ctx, `vault:${s}`, VAULT_CHECKOUTS_MAX, 60)) return { error: 'rate' };
  if (body.force !== true) {
    const held = await ctx.db
      .prepare(
        'SELECT id FROM realm_characters WHERE player = ?1 AND id != ?2 AND lease IS NOT NULL AND lease_home = 1 AND dead_at IS NULL',
      )
      .bind(s, ci)
      .all();
    const others = (held?.results ?? []).map((/** @type {any} */ r) => r.id);
    if (others.length) return { error: 'others', others };
  }
  const joined = await joinRealm(ctx, s, ci, { home: true });
  if ('error' in joined) return joined;
  // read under the lease just minted: a join that came between answers nothing, and the home tries again
  const row = await ctx.db
    .prepare('SELECT lease_epoch, seq, svc_seq, obj, summary FROM realm_characters WHERE id = ?1 AND player = ?2 AND lease = ?3')
    .bind(ci, s, joined.lease)
    .first();
  if (!row) return { error: 'stale' };
  const record = await recordOf(ctx, row);
  if ('error' in record) return record;
  const firm = await firmOf(ctx, env, s, ci);
  return { id: ci, player: s, lease: joined.lease, epoch: row.lease_epoch, svc: row.svc_seq ?? null, seq: row.seq, door: homeDoorOf(env), ...record, ...firm };
}

/**
 * A character's sky as the service keeps it (firmament.js), for its home: `{ firm }`, the tree packed, or nothing
 * while the sky is shut to the player or the character chose no sign. The home hands it to the judge of its pace, and
 * the game server's seat read (gsSeat.js) to the seat's sheet.
 * @param {any} ctx @param {any} env @param {string} player @param {string} id
 */
export async function firmOf({ db }, env, player, id) {
  if (!(await firmOpenOf(db, env, [player]))(player)) return {};
  const row = await db.prepare('SELECT tree FROM firmament WHERE player = ?1 AND char_id = ?2').bind(player, id).first();
  return typeof row?.tree === 'string' && row.tree ? { firm: row.tree } : {};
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
  return { player, id, lease, epoch, seq, save, summary, flags: flagsOf(e.flags), bytes: enc.encode(save).byteLength };
}

/**
 * A GROUP COMMIT: each entry a checkpoint of one character under its home's lease and epoch, at the vault's `seq` plus
 * one. Every entry's reads go in one batch and every entry's writes in one more: one transaction for the group. When
 * the group's batch fails, one entry's guard refused it, so each entry lands alone. Answers `{ results }`, one an entry
 * in order: `{ id, ok, seq, tradeHeld, locked }` or `{ id, error }`. 'stale': the checkout is no longer the current one;
 * 'seq' carries the vault's own; 'body' and 'too-large' refuse that entry alone; 'busy' and 'server' ask a later try.
 * @param {any} ctx @param {any} env @param {unknown} list
 */
export async function vaultCommit(ctx, env, list) {
  if (!Array.isArray(list) || !list.length || list.length > VAULT_GROUP_MAX) return { error: 'body' };
  const ids = list.map((/** @type {any} */ x) => (typeof x?.id === 'string' ? x.id : null));
  // a character twice is neither: the home reads its answer by the id
  const twice = new Set(ids.filter((id, i) => id != null && ids.indexOf(id) !== i));
  /** @type {any[]} */
  const results = list.map(() => null);
  /** @type {{ i: number, e: NonNullable<ReturnType<typeof commitEntryOf>> }[]} */
  const live = [];
  let total = 0;
  list.forEach((x, i) => {
    const e = commitEntryOf(x);
    if (!e || twice.has(e.id)) results[i] = { error: 'body' };
    else if (e.bytes > REALM_TEXT_MAX_BYTES) results[i] = { error: 'too-large' };
    // the first always fits, being one save
    else if (live.length && total + e.bytes > VAULT_GROUP_BYTES_MAX) results[i] = { error: 'busy' };
    else {
      live.push({ i, e });
      total += e.bytes;
    }
  });
  if (live.length) await commitLive(ctx, env, live, results);
  return {
    results: results.map((r, i) => ({ id: ids[i], ...(r.error === 'lease' ? { error: 'stale' } : r) })),
  };
}

/**
 * The entries a commit takes: read in one batch, planned in waves within the statement budget, written in one batch,
 * and each settled on its own. Fills `results` at each entry's place.
 * @param {any} ctx @param {any} env @param {{ i: number, e: NonNullable<ReturnType<typeof commitEntryOf>> }[]} live
 * @param {any[]} results
 */
async function commitLive(ctx, env, live, results) {
  const tally = { n: 0 };
  const db = countedDb(ctx.db, tally);
  const c = { ...ctx, db };
  const grantsOn = gsGrantsOn(env);
  const keptConfig = budgetKept(db);
  const reads = await db.batch([
    ...live.flatMap(({ e }) => checkpointReads(db, e.player, e.id, null, grantsOn)),
    ...(keptConfig ? [] : [budgetRead(db)]),
  ]);
  const per = checkpointReadCount(grantsOn);
  const config = keptConfig ?? budgetFrom(db, reads[live.length * per]?.results?.[0] ?? null);
  const firmOpen = await firmOpenOf(db, env, [...new Set(live.map(({ e }) => e.player))]);
  /** @type {{ i: number, player: string, plan: any }[]} */
  const landing = [];
  let next = 0;
  while (next < live.length && tally.n < VAULT_STATEMENTS_MAX) {
    /** @type {number[]} */
    const wave = [];
    let bytes = 0;
    while (next < live.length && wave.length < VAULT_WAVE_MAX) {
      if (wave.length && bytes + live[next].e.bytes > VAULT_WAVE_BYTES) break;
      bytes += live[next].e.bytes;
      wave.push(next++);
    }
    const plans = await Promise.all(
      wave.map((k) =>
        plannedOf(
          { ...c, firmOpen: firmOpen(live[k].e.player) },
          live[k].e,
          {
            row: reads[k * per]?.results?.[0] ?? null,
            mine: reads[k * per + 1],
            dupes: reads[k * per + 2],
            grants: grantsOn ? reads[k * per + 3] : null,
            config,
          },
        ),
      ),
    );
    plans.forEach((p, j) => {
      const { i, e } = live[wave[j]];
      if ('error' in p) results[i] = p;
      else landing.push({ i, player: e.player, plan: p });
    });
  }
  for (; next < live.length; next++) results[live[next].i] = { error: 'busy' };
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
  for (const { i, player, plan } of landing) {
    let mine = out ? out.slice(at, at + plan.steps.length) : null;
    at += plan.steps.length;
    // a group of one ran its own batch already; any other runs again alone only within the budget
    if (!out && (landing.length === 1 || tally.n + plan.steps.length > VAULT_STATEMENTS_MAX)) {
      results[i] = await settledOf(c, player, plan, null, landing.length === 1 ? 'server' : 'busy');
      continue;
    }
    if (!out) {
      try {
        mine = await db.batch(plan.steps);
      } catch {
        mine = null;
      }
      tally.n += plan.steps.length; // made once and counted then, but run twice
    }
    results[i] = await settledOf(c, player, plan, mine, 'server');
  }
}

/**
 * One entry's plan, on its own: a plan that threw answers 'server', and the object it put, which no row names, goes.
 * @param {any} ctx @param {NonNullable<ReturnType<typeof commitEntryOf>>} e @param {any} read
 */
async function plannedOf(ctx, e, read) {
  const put = { key: /** @type {string | null} */ (null) };
  try {
    return await planCheckpoint(
      { ...ctx, onKey: (/** @type {string} */ key) => (put.key = key) },
      e.player,
      e,
      e.save,
      e.bytes,
      read,
      e.epoch,
    );
  } catch {
    await dropObjects(ctx.bucket, [put.key]);
    return { error: 'server' };
  }
}

/**
 * One entry settled on its own, so a throw cannot cost the entries after it theirs. `unmoved` is the answer when the
 * write failed and the record stands where it was: a try later may land it.
 * @param {any} ctx @param {string} player @param {any} plan @param {any[] | null} out @param {string} unmoved
 */
async function settledOf(ctx, player, plan, out, unmoved) {
  try {
    return await settleCheckpoint(ctx, player, plan, out, unmoved);
  } catch {
    return { error: 'server' };
  }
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
 * Answers `{ id, seq, svc, save, summary }` (`svc` as the checkout's), or `{ id, seq, dead: true }` for a death held
 * for a Resurrect under that lease (legacy.js keeps it as `rez_lease`), or `{ error }`: 'stale' once the checkout no
 * longer stands. Each carries the character's sky (`firm`, firmOf). With `firm: true` in the body the save is not
 * read and the answer is `{ id, seq, firm }` alone: a home asks so while a room judges its character's steps.
 * @param {any} ctx @param {any} body `{ player, id, lease, epoch, firm? }` @param {any} [env]
 */
export async function vaultPeek(ctx, body, env = null) {
  const at = checkoutOf(body);
  if (!at) return { error: 'body' };
  // no join since the checkout, or the epoch would have moved
  const row = await ctx.db
    .prepare(
      'SELECT lease, rez_lease, dead_at, seq, svc_seq, obj, summary FROM realm_characters WHERE id = ?1 AND player = ?2 AND lease_epoch = ?3',
    )
    .bind(at.id, at.player, at.epoch)
    .first();
  if (!row) return { error: 'stale' };
  if (row.dead_at != null) return row.rez_lease === at.lease ? { id: at.id, seq: row.seq, dead: true } : { error: 'dead' };
  if (row.lease !== at.lease) return { error: 'stale' };
  const firm = await firmOf(ctx, env, at.player, at.id);
  if (body.firm === true) return { id: at.id, seq: row.seq, ...firm };
  const record = await recordOf(ctx, row);
  return 'error' in record ? record : { id: at.id, seq: row.seq, svc: row.svc_seq ?? null, ...record, ...firm };
}

export const _resetVaultKey = () => {
  keyFor = { raw: '', key: null };
};

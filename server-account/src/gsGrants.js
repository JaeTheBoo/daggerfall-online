// @ts-check
// The game server's grants, kept and judged. The game server posts what it gave each seat, signed with its own key
// (src/net/gsGrantLaw.js); each grant is written once, by its uid, owed to its realm character. A checkpoint that
// brings an owed piece as it was granted counts its worth witnessed, and the item ledger takes the piece as the
// grantee's whoever showed its uid first. Granted gold is credited at the next checkpoint. Another character showing
// an owed piece's uid, or the piece rolled again, is a law finding.
import { openGsGrants, grantPrintOf, printsAgree } from '../../src/net/gsGrantLaw.js';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';
import { ITEM_UID_RE } from '../../src/systems/item/itemLaw.js';
import { possessedItemLists, groundItemLists, ledgerKeyOf, ledgerPrintOf, pieceWealth } from './judge.js';
import { DUPE_GRACE_S } from './ledger.js';

/** The status each refusal answers with. A service with no key answers 503, so the game server keeps its grants. */
export const GS_GRANT_STATUS = Object.freeze({ 'gs-closed': 503, 'gs-shape': 400, 'gs-signature': 401, 'gs-stale': 400 });
/** A grant's `credited`: owed; witnessed in its character's save; let go unseen; refused (the piece rolled again). */
export const GRANT_OWED = 0;
export const GRANT_CREDITED = 1;
export const GRANT_LET_GO = 2;
export const GRANT_REFUSED = 3;
/** An owed piece no checkpoint of its character shows this long after it was written is let go: the ledger's grace,
 *  two checkpoints and half of one in flight. A piece handed on before its taker's checkpoint then finds nothing. */
export const GRANT_LET_GO_S = DUPE_GRACE_S;
/** The most owed grants one checkpoint reads, and the most of a save's own pieces it asks another's grants about. */
export const GRANT_READ_MAX = 256;
export const GRANT_OTHERS_MAX = 98;
/** How long a grant's row is kept. Only a batch sent twice in a few minutes needs it to write nothing new. */
export const GRANT_KEEP_S = 30 * 24 * 3600;
/** The hourly sweep's statement (cron.js). */
export const GRANT_SWEEP_SQL = 'DELETE FROM gs_grants WHERE uid IN (SELECT uid FROM gs_grants WHERE got_at < ?1 LIMIT ?2)';
/** A law finding's codes. Another's uid can come by a peer's hands before its taker saves, so it is no strike. */
export const GRANT_OTHER = 'grant-other';
export const GRANT_PRINT = 'grant-print';

const INSERT_ROWS = 8; // twelve binds a row and the shared time, under D1's hundred
const MARK_CHUNK = 96; // three shared binds and the uids, under D1's hundred
const chunks = (/** @type {any[]} */ list, /** @type {number} */ size) =>
  Array.from({ length: Math.ceil(list.length / size) }, (_, i) => list.slice(i * size, (i + 1) * size));
const marks = (/** @type {number} */ count, /** @type {number} */ from) =>
  Array.from({ length: count }, (_, i) => `?${from + i}`).join(', ');

let keyFor = { raw: '', key: /** @type {CryptoKey|null} */ (null) };
/** The game server's public half, GS_GRANT_PUBLIC_KEY (base64url raw), imported once per value. */
async function grantKeyOf(/** @type {any} */ env, /** @type {SubtleCrypto} */ subtle) {
  const raw = String(env.GS_GRANT_PUBLIC_KEY ?? '');
  if (!raw) return null;
  if (keyFor.raw !== raw) keyFor = { raw, key: await importPublicKeyB64(raw, { subtle }) };
  return keyFor.key;
}

/**
 * A POSTED BATCH: each grant whose account owns its character written once. Answers `{ ok, written, known, refused }`
 * (`known` already written, `refused` a character the account does not own) or `{ error }` (GS_GRANT_STATUS).
 * One read for the batch's characters and one insert for every eight grants.
 * @param {{ db: any, nowS: number, subtle: SubtleCrypto }} ctx @param {any} env @param {Uint8Array} bytes @param {unknown} sig
 */
export async function takeGsGrants({ db, nowS, subtle }, env, bytes, sig) {
  const opened = await openGsGrants(bytes, sig, await grantKeyOf(env, subtle), { subtle, nowMs: nowS * 1000 });
  if ('error' in opened) return opened;
  const grants = opened.batch.grants;
  const chars = [...new Set(grants.map((/** @type {any} */ grant) => grant.ci))];
  const rows = await db
    .prepare(`SELECT id, player FROM realm_characters WHERE id IN (${marks(chars.length, 1)})`)
    .bind(...chars)
    .all();
  const ownerOf = new Map((rows?.results ?? []).map((/** @type {any} */ row) => [row.id, row.player]));
  const owned = grants.filter((/** @type {any} */ grant) => ownerOf.get(grant.ci) === grant.account);
  const prints = await Promise.all(owned.map((/** @type {any} */ grant) => grantPrintOf(grant.item, { subtle })));
  const values = owned.map((/** @type {any} */ grant, /** @type {number} */ i) => [
    grant.uid,
    grant.account,
    grant.ci,
    grant.room,
    grant.canon,
    grant.g,
    String(grant.p),
    grant.bonus ? 1 : 0,
    grant.worth,
    grant.gold,
    prints[i],
    grant.at,
  ]);
  const steps = chunks(values, INSERT_ROWS).map((part) =>
    db
      .prepare(
        'INSERT OR IGNORE INTO gs_grants (uid, player, char_id, room, canon, gen, place, bonus, worth, gold, fp, at, got_at)' +
          ` VALUES ${part.map((_, i) => `(${marks(12, 2 + 12 * i)}, ?1)`).join(', ')}`,
      )
      .bind(nowS, ...part.flat()),
  );
  const out = steps.length ? await db.batch(steps) : [];
  const written = out.reduce((/** @type {number} */ n, /** @type {any} */ answer) => n + (answer?.meta?.changes ?? 0), 0);
  return { ok: true, written, known: owned.length - written, refused: grants.length - owned.length };
}

/**
 * THE SAVE'S PIECES BY UID, one pass: `held` what the character holds (the first of each), `twice` a uid it holds
 * more than once, `ground` what it laid on the ground, and `asked` its valuable pieces keyed by their uid.
 * @param {any} save
 */
export function grantShown(save) {
  /** @type {Map<string, any>} */ const held = new Map();
  /** @type {Map<string, any>} */ const ground = new Map();
  /** @type {Set<string>} */ const twice = new Set();
  /** @type {string[]} */ const asked = [];
  const uidOf = (/** @type {any} */ it) => (typeof it?.uid === 'string' && ITEM_UID_RE.test(it.uid) ? it.uid : null);
  if (!save || typeof save !== 'object' || Array.isArray(save)) return { held, ground, twice, asked };
  for (const list of possessedItemLists(save))
    for (const it of list) {
      const uid = uidOf(it);
      if (!uid) continue;
      if (held.has(uid)) twice.add(uid);
      else {
        held.set(uid, it);
        if (ledgerKeyOf(it) === uid) asked.push(uid);
      }
    }
  for (const list of groundItemLists(save))
    for (const it of list) {
      const uid = uidOf(it);
      if (uid && !held.has(uid) && !ground.has(uid)) ground.set(uid, it);
    }
  return { held, ground, twice, asked };
}

const GRANT_COLUMNS = 'uid, char_id, fp, gold, worth, got_at FROM gs_grants';

/** The character's owed grants: a statement for the batch that opens its checkpoint, beside the ledger's reads. */
export const grantReads = (/** @type {any} */ db, /** @type {string} */ char) =>
  db.prepare(`SELECT ${GRANT_COLUMNS} WHERE char_id = ?1 AND credited = 0 LIMIT ${GRANT_READ_MAX}`).bind(char);

/**
 * Another character's owed grant among the save's valuable pieces that this character's ledger rows (`mine`) do not
 * hold, or null with none to ask. A piece its ledger rows hold was asked when it first came in, so a save asks only
 * when a piece is new to it.
 * @param {any} db @param {string} char @param {ReturnType<typeof grantShown>} shown @param {any} mine
 */
export function grantOthersRead(db, char, shown, mine) {
  const known = new Set((mine?.results ?? []).map((/** @type {any} */ row) => row.uid));
  const asked = shown.asked.filter((uid) => !known.has(uid)).slice(0, GRANT_OTHERS_MAX);
  if (!asked.length) return null;
  return db
    .prepare(`SELECT ${GRANT_COLUMNS} WHERE uid IN (${marks(asked.length, 2)}) AND char_id != ?1 AND credited = 0`)
    .bind(char, ...asked);
}

/** A grant's state moved, only where the checkpoint's verdict landed: its write moves `judged_seq` to this save's. */
const markSteps = (
  /** @type {any} */ db,
  /** @type {string} */ char,
  /** @type {number} */ seq,
  /** @type {string[]} */ uids,
  /** @type {number} */ state,
) =>
  chunks(uids, MARK_CHUNK).map((part) =>
    db
      .prepare(
        `UPDATE gs_grants SET credited = ?3 WHERE char_id = ?1 AND credited = 0 AND uid IN (${marks(part.length, 4)})` +
          ' AND EXISTS (SELECT 1 FROM realm_characters WHERE id = ?1 AND judged_seq = ?2)',
      )
      .bind(char, seq, state, ...part),
  );

/**
 * THE GRANTS' STEP of one checkpoint, over the rows of both reads. Answers `{ worth, findings, vouched, steps }`: the worth
 * witnessed (each owed piece shown as granted, at its granted worth or what the save's piece is worth, the lower, and
 * each owed purse at its worth), the law's findings, the pieces the ledger takes as this character's (`{ key, fp }`,
 * held once), and the statements that move each grant's state.
 * @param {any} db @param {{ char: string, seq: number, nowS: number }} at @param {ReturnType<typeof grantShown>} shown
 * @param {any[]} rows @param {{ subtle?: SubtleCrypto }} [env]
 */
export async function grantStep(db, { char, seq, nowS }, shown, rows, { subtle = globalThis.crypto.subtle } = {}) {
  let worth = 0;
  /** @type {{ code: string, at: string, t: number | null }[]} */ const findings = [];
  /** @type {{ key: string, fp: string }[]} */ const vouched = [];
  /** @type {string[]} */ const credit = [];
  /** @type {string[]} */ const refuse = [];
  /** @type {string[]} */ const letGo = [];
  const templateOf = (/** @type {any} */ it) => (Number.isSafeInteger(it?.templateIndex) ? it.templateIndex : null);
  for (const row of rows) {
    const it = shown.held.get(row.uid) ?? (row.char_id === char ? shown.ground.get(row.uid) : undefined);
    if (row.char_id !== char) {
      if (it) findings.push({ code: GRANT_OTHER, at: row.uid, t: templateOf(it) });
    } else if (row.fp == null) {
      worth += Math.max(0, Number(row.worth) || 0);
      credit.push(row.uid);
    } else if (!it) {
      if (nowS - Number(row.got_at) >= GRANT_LET_GO_S) letGo.push(row.uid);
    } else if (!printsAgree(row.fp, await grantPrintOf(it, { subtle }))) {
      findings.push({ code: GRANT_PRINT, at: row.uid, t: templateOf(it) });
      refuse.push(row.uid);
    } else {
      worth += Math.max(0, Math.min(Number(row.worth) || 0, pieceWealth(it)));
      credit.push(row.uid);
      if (shown.held.has(row.uid) && !shown.twice.has(row.uid) && ledgerKeyOf(it) === row.uid)
        vouched.push({ key: row.uid, fp: ledgerPrintOf(it) });
    }
  }
  const steps = [
    ...markSteps(db, char, seq, credit, GRANT_CREDITED),
    ...markSteps(db, char, seq, refuse, GRANT_REFUSED),
    ...markSteps(db, char, seq, letGo, GRANT_LET_GO),
  ];
  return { worth, findings, vouched, steps };
}

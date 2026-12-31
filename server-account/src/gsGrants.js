// @ts-check
// The game server's grants, kept and judged. The game server posts what it gave each seat, signed with its own key
// (src/net/gsGrantLaw.js); each grant is written once, by its uid, owed to its realm character. A checkpoint that
// brings an owed piece as it was granted counts its worth witnessed, and the item ledger takes the piece as the
// grantee's whoever showed its uid first. Granted gold, and a granted stack (it merges into one held and loses its
// uid), is credited by its worth at the next checkpoint: first as that checkpoint's own rise, and what is left pays
// back what the checkpoints since its take charged the bucket (lateGrants). A piece whose core changed is not
// witnessed; another character showing an owed piece's uid is found for staff and holds nothing.
import { openGsGrants, gsGrantValid, gsGrantAudienceOf } from '../../src/net/gsGrantLaw.js';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';
import { ITEM_UID_RE } from '../../src/systems/item/itemLaw.js';
import { isStackable } from '../../src/systems/inventory.js';
import { rehomedPrint } from '../../src/systems/loot/lootRarity.js';
import { PROVENANCE_RE } from '../../src/net/recipeLaw.js';
import { unknownGemTypeOf } from '../../src/net/unknownGemLaw.js';
import { possessedItemLists, groundItemLists, ledgerKeyOf, ledgerPrintOf, pieceWealth } from './judge.js';
import { DUPE_GRACE_S } from './ledger.js';

/** The status each refusal answers with. A service with no key answers 503, so the game server keeps its grants; a
 *  stale batch 409, with the service's time, so the game server signs it again. */
export const GS_GRANT_STATUS = Object.freeze({ 'gs-closed': 503, 'gs-shape': 400, 'gs-signature': 401, 'gs-stale': 409 });
export const GRANT_CREDITED = 1;
export const GRANT_LET_GO = 2;
export const GRANT_REFUSED = 3;
/** An owed piece no checkpoint of its character shows this long after it was written is let go: the ledger's grace,
 *  two checkpoints and half of one in flight. A piece handed on before its taker's checkpoint then finds nothing. */
export const GRANT_LET_GO_S = DUPE_GRACE_S;
/** The most owed grants one checkpoint reads, oldest first. The rest wait for the checkpoints after it. */
export const GRANT_READ_MAX = 256;
/** How long a grant's row is kept. Only a batch sent twice in a few minutes needs it to write nothing new. */
export const GRANT_KEEP_S = 30 * 24 * 3600;
/** The hourly sweep's statement (cron.js). */
export const GRANT_SWEEP_SQL = 'DELETE FROM gs_grants WHERE uid IN (SELECT uid FROM gs_grants WHERE got_at < ?1 LIMIT ?2)';
/** The codes of what a grant's step finds: another's grant shown here (no hold), and a granted piece changed. */
export const GRANT_OTHER = 'grant-other';
export const GRANT_PRINT = 'grant-print';
/** The charges a character's row keeps (`charges`), the newest last, for a purse or stack whose grant comes late. */
export const CHARGES_KEPT = 8;
/** How long before a take a checkpoint may stand and still count as after it: the two machines' clocks. */
export const GRANT_SKEW_S = 60;

const INSERT_ROWS = 8; // twelve binds a row and the shared time, under D1's hundred
const MARK_CHUNK = 96; // three shared binds and the uids, under D1's hundred
const chunks = (/** @type {any[]} */ list, /** @type {number} */ size) =>
  Array.from({ length: Math.ceil(list.length / size) }, (_, i) => list.slice(i * size, (i + 1) * size));
const marks = (/** @type {number} */ count, /** @type {number} */ from) =>
  Array.from({ length: count }, (_, i) => `?${from + i}`).join(', ');

/** Whether this service checks the game server's grants: it holds GS_GRANT_PUBLIC_KEY. With none, no save reads one. */
export const gsGrantsOn = (/** @type {any} */ env) => String(env?.GS_GRANT_PUBLIC_KEY ?? '') !== '';

let keyFor = { raw: '', key: /** @type {CryptoKey|null} */ (null) };
/** The game server's public half, GS_GRANT_PUBLIC_KEY (base64url raw), imported once per value. */
export async function grantKeyOf(/** @type {any} */ env, /** @type {SubtleCrypto} */ subtle) {
  const raw = String(env.GS_GRANT_PUBLIC_KEY ?? '');
  if (!raw) return null;
  if (keyFor.raw !== raw) keyFor = { raw, key: await importPublicKeyB64(raw, { subtle }) };
  return keyFor.key;
}

/** The tiers an Imbue climbs (src/systems/reforge.js imbueTarget): a plain piece to Magic, a Magic one to Rare. */
const IMBUE_LADDER = ['-', 'magic', 'rare'];
const nameOf = (/** @type {unknown} */ value) =>
  typeof value === 'string' ? value.slice(0, 64) : Number.isSafeInteger(value) ? value : null;

/**
 * A GRANTED PIECE'S PRINT, as JSON: its core, which no honest act changes - its template, its material, its tier
 * (an Exalted's marked) and its kind (the Legendary, Aetheric or Gilded record it was minted as, or an artifact). The
 * roll is left out: a gem, a curse lifted, the Item Maker and the smith all move lines, and a cheat writes any lines
 * it likes. The budget is the guard: a grant credits its worth or the piece's, the lower. Null for no item.
 * @param {any} item
 */
export function grantPrintOf(item) {
  if (!item || typeof item !== 'object' || Array.isArray(item)) return null;
  const tier = typeof item.rarity === 'string' ? `${item.rarity.slice(0, 32)}${item.exalted === true ? '+' : ''}` : '-';
  return JSON.stringify([
    Number.isSafeInteger(item.templateIndex) ? item.templateIndex : null,
    Number.isSafeInteger(item.material) ? item.material : null,
    tier,
    nameOf(item.legendary),
    nameOf(item.aetheric),
    nameOf(item.gilded),
    item.artifact === true,
  ]);
}

const printParts = (/** @type {unknown} */ text) => {
  try {
    const parts = typeof text === 'string' ? JSON.parse(text) : null;
    return Array.isArray(parts) && parts.length === 7 ? parts : null;
  } catch {
    return null;
  }
};

/**
 * Whether a save's piece is the granted one: the same material and kind; the same template, or the one a load's
 * repair moves it to (lootRarity.js rehomedPrint); and the same tier, or one an Imbue raised it to. Pure.
 * @param {string|null|undefined} granted @param {string|null|undefined} shown
 */
export function printsAgree(granted, shown) {
  const was = printParts(granted);
  const now = printParts(shown);
  if (!was || !now) return false;
  const [template, material, tier, ...kind] = was;
  const [templateNow, materialNow, tierNow, ...kindNow] = now;
  if (material !== materialNow || JSON.stringify(kind) !== JSON.stringify(kindNow)) return false;
  if (template !== templateNow && !rehomedPrint(`${template}:${material}`, `${templateNow}:${materialNow}`)) return false;
  const step = IMBUE_LADDER.indexOf(tier);
  return tier === tierNow || (step >= 0 && IMBUE_LADDER.indexOf(tierNow) > step);
}

/** A granted item's print, or null where it is credited by worth: a purse, or a stack, which merges into one held. */
const takenPrintOf = (/** @type {any} */ item) => {
  if (item == null) return null;
  let stack = false;
  try {
    stack = isStackable(item);
  } catch {
    stack = false;
  }
  return stack ? null : grantPrintOf(item);
};

/** The record of an Unknown Gem a fallen elite or champion held, written with its grant. A gem a chest or a body was
 *  given back (its place is a stored piece's id) has its record already. @param {any} db @param {any} grant */
function gemRecordStep(db, { item, p, account, ci, room, at }) {
  const type = unknownGemTypeOf(item);
  if (type === null || !Number.isInteger(p) || !PROVENANCE_RE.test(String(item.provenance))) return [];
  return [
    db
      .prepare(
        `INSERT OR IGNORE INTO gem_records (id, kind, type, source, player, char_id, found_at)
        VALUES (?1, 'unknown', ?2, ?3, ?4, ?5, ?6)`,
      )
      .bind(item.provenance, type, `body:${room}`, account, ci, Math.floor(at / 1000)),
  ];
}

/**
 * A POSTED BATCH: each grant that is one, whose account owns its character, written once. Answers `{ ok, written,
 * known, clash, refused, bad }` - `known` the same grant written already, `clash` a uid written already for another
 * character or another piece (logged, never written), `refused` a character the account does not own, `bad` a grant
 * the law refuses - or `{ error }` (GS_GRANT_STATUS), a stale batch with the service's `now`, ms. One batch reads
 * the characters and the uids, and one insert writes every eight grants.
 * @param {{ db: any, nowS: number, subtle: SubtleCrypto }} ctx @param {any} env @param {Uint8Array} bytes @param {unknown} sig
 */
export async function takeGsGrants({ db, nowS, subtle }, env, bytes, sig) {
  const opened = await openGsGrants(bytes, sig, await grantKeyOf(env, subtle), {
    subtle,
    nowMs: nowS * 1000,
    audience: gsGrantAudienceOf(env),
  });
  if ('error' in opened) return opened.error === 'gs-stale' ? { error: opened.error, now: nowS * 1000 } : opened;
  const grants = opened.batch.grants.filter(gsGrantValid);
  const bad = opened.batch.grants.length - grants.length;
  if (!grants.length) return { ok: true, written: 0, known: 0, clash: 0, refused: 0, bad };
  const chars = [...new Set(grants.map((/** @type {any} */ grant) => grant.ci))];
  const uids = [...new Set(grants.map((/** @type {any} */ grant) => grant.uid))];
  const [owners, had] = await db.batch([
    db.prepare(`SELECT id, player FROM realm_characters WHERE id IN (${marks(chars.length, 1)})`).bind(...chars),
    db.prepare(`SELECT uid, char_id, fp FROM gs_grants WHERE uid IN (${marks(uids.length, 1)})`).bind(...uids),
  ]);
  const ownerOf = new Map((owners?.results ?? []).map((/** @type {any} */ row) => [row.id, row.player]));
  const owned = grants.filter((/** @type {any} */ grant) => ownerOf.get(grant.ci) === grant.account);
  /** @type {Map<string, { char: string, fp: string | null }>} */
  const seen = new Map((had?.results ?? []).map((/** @type {any} */ row) => [row.uid, { char: row.char_id, fp: row.fp ?? null }]));
  let known = 0;
  let clash = 0;
  /** @type {any[][]} */
  const values = [];
  for (const grant of owned) {
    const print = takenPrintOf(grant.item);
    const was = seen.get(grant.uid);
    if (!was) {
      seen.set(grant.uid, { char: grant.ci, fp: print });
      values.push([grant.uid, grant.account, grant.ci, grant.room, grant.canon, grant.g, String(grant.p), grant.bonus ? 1 : 0, grant.worth, grant.gold, print, grant.at]);
    } else if (was.char === grant.ci && was.fp === print) known++;
    else {
      clash++;
      console.warn(`[gs-grant] clash: uid ${grant.uid} is written for ${was.char}, posted again for ${grant.ci}`);
    }
  }
  const steps = chunks(values, INSERT_ROWS).map((part) =>
    db
      .prepare(
        'INSERT OR IGNORE INTO gs_grants (uid, player, char_id, room, canon, gen, place, bonus, worth, gold, fp, at, got_at)' +
          ` VALUES ${part.map((_, i) => `(${marks(12, 2 + 12 * i)}, ?1)`).join(', ')}`,
      )
      .bind(nowS, ...part.flat()),
  );
  const gems = owned.flatMap((/** @type {any} */ grant) => gemRecordStep(db, grant));
  const out = steps.length ? await db.batch([...steps, ...gems]) : [];
  const written = out.slice(0, steps.length).reduce((/** @type {number} */ n, /** @type {any} */ answer) => n + (answer?.meta?.changes ?? 0), 0);
  // a row another post wrote between the read and the insert is the same grant sent twice
  return { ok: true, written, known: known + values.length - written, clash, refused: grants.length - owned.length, bad };
}

/**
 * THE SAVE'S PIECES BY UID, one pass: `held` what the character holds (the first of each), `twice` a uid it holds
 * more than once, and `ground` what it laid on the ground.
 * @param {any} save
 */
export function grantShown(save) {
  /** @type {Map<string, any>} */ const held = new Map();
  /** @type {Map<string, any>} */ const ground = new Map();
  /** @type {Set<string>} */ const twice = new Set();
  const uidOf = (/** @type {any} */ it) => (typeof it?.uid === 'string' && ITEM_UID_RE.test(it.uid) ? it.uid : null);
  if (!save || typeof save !== 'object' || Array.isArray(save)) return { held, ground, twice };
  for (const list of possessedItemLists(save))
    for (const it of list) {
      const uid = uidOf(it);
      if (!uid) continue;
      if (held.has(uid)) twice.add(uid);
      else held.set(uid, it);
    }
  for (const list of groundItemLists(save))
    for (const it of list) {
      const uid = uidOf(it);
      if (uid && !held.has(uid) && !ground.has(uid)) ground.set(uid, it);
    }
  return { held, ground, twice };
}

const GRANT_COLUMNS = 'uid, char_id, fp, gold, worth, at, got_at FROM gs_grants';

/** The character's owed grants, oldest first: a statement for the batch that opens its checkpoint. */
export const grantReads = (/** @type {any} */ db, /** @type {string} */ char) =>
  db.prepare(`SELECT ${GRANT_COLUMNS} WHERE char_id = ?1 AND credited = 0 ORDER BY at LIMIT ${GRANT_READ_MAX}`).bind(char);

/**
 * Another character's owed grants among `keys`, the save's pieces its ledger rows do not hold, or null with none to
 * ask. The ledger asks the same keys of its own table (ledger.js ledgerStep), and this rides in that batch.
 * @param {any} db @param {string} char @param {string[]} keys
 */
export function grantOthersRead(db, char, keys) {
  const asked = keys.filter((key) => ITEM_UID_RE.test(key));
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
 * THE GRANTS' STEP of one checkpoint, over both reads' rows: `{ worth, loose, refill, findings, others, vouched,
 * steps }`. `worth` is witnessed: a piece shown as granted, at its worth or the piece's, the lower. `loose` each purse
 * or stack credited, `{ worth, at }` (lateGrants). `refill` a shown piece's worth the character's ledger rows (`own`)
 * held, charged before its grant came. `findings` a piece changed, `others` another's grant shown here, `vouched` what
 * the ledger takes as this character's (`{ key, fp }`, held once), `steps` each grant's state moved.
 * @param {any} db @param {{ char: string, seq: number, nowS: number }} at @param {ReturnType<typeof grantShown>} shown @param {any[]} rows @param {Set<string>} [own]
 */
export function grantStep(db, { char, seq, nowS }, shown, rows, own = new Set()) {
  let worth = 0;
  let refill = 0;
  /** @type {{ worth: number, at: number }[]} */ const loose = [];
  /** @type {{ code: string, at: string, t: number | null }[]} */ const findings = [];
  /** @type {{ code: string, at: string, t: number | null }[]} */ const others = [];
  /** @type {{ key: string, fp: string }[]} */ const vouched = [];
  /** @type {string[]} */ const credit = [];
  /** @type {string[]} */ const refuse = [];
  /** @type {string[]} */ const letGo = [];
  const templateOf = (/** @type {any} */ it) => (Number.isSafeInteger(it?.templateIndex) ? it.templateIndex : null);
  for (const row of rows) {
    const it = shown.held.get(row.uid) ?? (row.char_id === char ? shown.ground.get(row.uid) : undefined);
    if (row.char_id !== char) {
      if (it) others.push({ code: GRANT_OTHER, at: row.uid, t: templateOf(it) });
    } else if (row.fp == null) {
      loose.push({ worth: Math.max(0, Math.trunc(Number(row.worth)) || 0), at: Number(row.at) || 0 });
      credit.push(row.uid);
    } else if (!it) {
      if (nowS - Number(row.got_at) >= GRANT_LET_GO_S) letGo.push(row.uid);
    } else if (!printsAgree(row.fp, grantPrintOf(it))) {
      findings.push({ code: GRANT_PRINT, at: row.uid, t: templateOf(it) });
      refuse.push(row.uid);
    } else {
      const due = Math.max(0, Math.min(Number(row.worth) || 0, pieceWealth(it)));
      if (own.has(row.uid)) refill += due;
      else worth += due;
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
  return { worth, loose, refill, findings, others, vouched, steps };
}

/** A row's charges (`[[s, gold], ...]`, the newest last), or none for a row with none or a malformed one. */
export function chargesOf(/** @type {unknown} */ text) {
  let list = null;
  try {
    list = typeof text === 'string' ? JSON.parse(text) : null;
  } catch {
    list = null;
  }
  if (!Array.isArray(list)) return [];
  const ok = (/** @type {any} */ c) => Array.isArray(c) && c.length === 2 && Number.isSafeInteger(c[0]) && Number.isSafeInteger(c[1]) && c[1] > 0;
  return list.filter(ok).slice(-CHARGES_KEPT);
}

/**
 * A PURSE OR A STACK WHOSE GRANT CAME AFTER ITS SAVE. Each one this checkpoint credits (`loose`, oldest first) explains
 * this checkpoint's own rise (`gain`) first. What is left of it pays back the charges a checkpoint since its take
 * made to the bucket (`charges`), oldest first: never more than its worth, nor more than a charge holds, and a charge
 * paid back is gone. Answers `{ absorbed, refill, charges }`, the charges left. Pure.
 * @param {{ worth: number, at: number }[]} loose @param {number} gain @param {[number, number][]} charges
 */
export function lateGrants(loose, gain, charges) {
  let room = Math.max(0, gain);
  let absorbed = 0;
  let refill = 0;
  const left = charges.map(([s, gold]) => [s, gold]);
  for (const grant of loose) {
    const here = Math.min(grant.worth, room);
    room -= here;
    absorbed += here;
    let owed = grant.worth - here;
    const since = Math.floor(grant.at / 1000) - GRANT_SKEW_S;
    for (const charge of left) {
      if (owed <= 0) break;
      if (charge[0] < since) continue;
      const back = Math.min(owed, charge[1]);
      charge[1] -= back;
      owed -= back;
      refill += back;
    }
  }
  return { absorbed, refill, charges: /** @type {[number, number][]} */ (left.filter((c) => c[1] > 0)) };
}

/** The charges a checkpoint leaves on its row: what is left of the ones before, then its own `spent` at `nowS`. Null for none. */
export function chargesAfter(/** @type {[number, number][]} */ left, /** @type {number} */ nowS, /** @type {number} */ spent) {
  const gold = Math.max(0, Math.trunc(spent) || 0);
  const list = gold > 0 ? [...left, [Math.floor(nowS), gold]] : left;
  return list.length ? JSON.stringify(list.slice(-CHARGES_KEPT)) : null;
}

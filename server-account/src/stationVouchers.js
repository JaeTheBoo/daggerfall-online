// @ts-check
// A crafting station's work for a realm character (src/net/stationLaw.js). Where a home holds the character, its page
// pays the fee through the home and the work carries the home's voucher, or names the room whose station is free. The
// voucher is claimed in the work's own batch, so one voucher makes one work, and its fee is that work's whole fee. A
// voucher the work did not spend is burnt and answered with the service's signed refusal (`rs`), and the home gives the
// fee back once on it. A held character's fee-bearing work that carries neither word comes from a page older than the
// home's law: it is answered `reload`.
import { REALM_ID_RE } from './realm.js';
import { mintId } from './accounts.js';
import {
  OWN_STATION_FEE,
  WORK_ID_RE,
  decorStationOf,
  feesOf,
  freeRoomOk,
  refusalSig,
  stationFeeOf,
  voucherTrue,
  workStation,
} from '../../src/net/stationLaw.js';

/**
 * @typedef {{ ci: string, player: string, w: string, f: string, g: number }} Claim
 * A voucher the home signed for character `ci`'s work `w` at station `f`, fee `g`, asked by account `player`.
 */

/** A work's nonce as the routes mint it (accounts.js mintId): written into the claim's guard as it stands. */
const NONCE_RE = /^[A-Za-z0-9_-]{8,64}$/;

/**
 * Whether station `f` in room `[m, b]` is free to character `ci` of account `player` by the service's own records: the
 * account's home, a hall of the character's guild, or the palace its guild holds, with a piece made that station.
 * @param {any} db @param {string} player @param {string} ci @param {[number, number]} room @param {string} f
 */
async function freeAt(db, player, ci, [m, b], f) {
  const row = await db
    .prepare(
      `SELECT EXISTS (SELECT 1 FROM homes h WHERE h.map_id = ?1 AND h.building_key = ?2
          AND ((h.guild_id IS NULL AND h.player = ?3) OR (h.guild_id IS NOT NULL AND EXISTS (SELECT 1 FROM guild_members g
            WHERE g.guild_id = h.guild_id AND g.player = ?3 AND g.char_id = ?4)))
          AND EXISTS (SELECT 1 FROM home_decor d WHERE d.map_id = ?1 AND d.building_key = ?2 AND json_extract(d.place, '$.station') = ?5))
        OR EXISTS (SELECT 1 FROM town_seat_holds t WHERE t.key = ?1 AND t.tier = 'palace'
          AND EXISTS (SELECT 1 FROM guild_members g WHERE g.guild_id = t.guild_id AND g.player = ?3 AND g.char_id = ?4)
          AND EXISTS (SELECT 1 FROM seat_hall_decor d WHERE d.map_id = ?1 AND json_extract(d.place, '$.station') = ?5)) AS free`,
    )
    .bind(m, b, player, ci, decorStationOf(f))
    .first();
  return Number(row?.free) === 1;
}

/** Whether voucher `p` pays for work `kind` with body `b`: its station's, and its whole fee, or none at a free one.
 *  @param {{ f: string, g: number }} p @param {string} kind @param {any} b */
const voucherFits = (p, kind, b) =>
  workStation(kind, b) === p.f && (p.g === OWN_STATION_FEE || p.g === stationFeeOf(p.f, feesOf(kind, b)));

/**
 * The station word work `kind` with body `b` carries: `{ claim }` (null with no voucher) or `{ error }`. A voucher
 * whose signature is not the home's is refused (`voucher`). A held character's fee-bearing work is free only in a room
 * the service's records make free (`free: [m, b]`), else refused `voucher`; one with no word, or a page's `free: 1`
 * from before the room, is refused `reload`.
 * @param {{ db: any }} ctx @param {{ id: string }} player @param {any} env @param {string} kind @param {any} b
 * @returns {Promise<{ claim: (Claim & { fits: boolean }) | null } | { error: string }>}
 */
export async function stationAsk({ db }, player, env, kind, b) {
  const ci = b?.character;
  if (typeof ci !== 'string' || !REALM_ID_RE.test(ci)) return { claim: null };
  if (b?.v !== undefined) {
    const p = await voucherTrue(env?.VAULT_KEY, ci, b.v);
    if (!p) return { error: 'voucher' };
    return { claim: { ci, player: player.id, w: p.w, f: p.f, g: p.g, fits: voucherFits(p, kind, b) } };
  }
  const f = workStation(kind, b);
  if (!f) return { claim: null };
  const row = await db
    .prepare('SELECT lease IS NOT NULL AND lease_home = 1 AS held FROM realm_characters WHERE id = ?1 AND player = ?2')
    .bind(ci, player.id)
    .first();
  if (Number(row?.held) !== 1) return { claim: null };
  if (!freeRoomOk(b?.free)) return { error: 'reload' };
  return (await freeAt(db, player.id, ci, b.free, f)) ? { claim: null } : { error: 'voucher' };
}

/**
 * Claim `claim`'s part of a work's batch, the work's own row in `table` keyed by `rid` and nonce `n`: `first` takes
 * the voucher for this ask before the decision, `held` is the decision's own condition that it did, and `last` marks it
 * spent once the decision's row stands. With no claim each is empty.
 * @param {any} db @param {Claim | null} claim @param {{ rid: string, n: string, table: string, at: number }} work
 */
export function claimBatch(db, claim, { rid, n, table, at }) {
  if (!claim) return { first: [], held: '', last: [] };
  if (!REALM_ID_RE.test(claim.ci) || !WORK_ID_RE.test(claim.w) || !NONCE_RE.test(n)) throw new Error('a voucher claim outside its shape');
  return {
    first: [
      db
        .prepare('INSERT OR IGNORE INTO station_vouchers (char_id, w, player, f, g, rid, n, made, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8)')
        .bind(claim.ci, claim.w, claim.player, claim.f, claim.g, rid, n, at),
    ],
    held: ` AND EXISTS (SELECT 1 FROM station_vouchers WHERE char_id = '${claim.ci}' AND w = '${claim.w}' AND n = '${n}')`,
    last: [
      db
        .prepare(`UPDATE station_vouchers SET made = 1 WHERE char_id = ?1 AND w = ?2 AND n = ?3
          AND EXISTS (SELECT 1 FROM ${table} WHERE player = ?4 AND rid = ?5 AND n = ?3)`)
        .bind(claim.ci, claim.w, n, claim.player, rid),
    ],
  };
}

/** Whether an ask has claimed or burnt voucher `claim` already; no with no voucher. @param {any} db @param {Claim | null} claim */
export const voucherClaimed = async (db, claim) =>
  !!claim &&
  !!(await db
    .prepare('SELECT 1 FROM station_vouchers WHERE char_id = ?1 AND w = ?2')
    .bind(claim.ci, claim.w)
    .first());

/**
 * A voucher a work did not spend: burnt, so no later ask spends it, then answered with the service's signed refusal
 * (`rs`). One another ask claimed answers `voucher-used`, with the refusal while no work was made on it; one spent on
 * this work (a repeat) answers nothing more.
 * @param {{ db: any, nowS: number, rand: any }} ctx @param {any} env @param {Claim} claim @param {string} rid
 * @returns {Promise<{ rs?: string, error?: string }>}
 */
async function unspent({ db, nowS, rand }, env, claim, rid) {
  await db
    .prepare('INSERT OR IGNORE INTO station_vouchers (char_id, w, player, f, g, rid, n, made, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8)')
    .bind(claim.ci, claim.w, claim.player, claim.f, claim.g, rid, mintId(rand), nowS)
    .run();
  const row = await db.prepare('SELECT made, rid FROM station_vouchers WHERE char_id = ?1 AND w = ?2').bind(claim.ci, claim.w).first();
  const other = row?.rid !== rid ? { error: 'voucher-used' } : {};
  if (Number(row?.made) === 1) return other;
  const rs = await refusalSig(env?.VAULT_KEY, claim.ci, claim.w);
  return { ...other, ...(rs ? { rs } : {}) };
}

/**
 * Work `kind` with body `b`, run by `work` with its claim (null with none), the voucher checked first and its end
 * answered after: a work refused, or answered from an earlier ask, leaves its voucher unspent and says so.
 * @param {{ db: any, nowS: number, rand: any }} ctx @param {{ id: string }} player @param {any} env @param {string} kind
 * @param {any} b @param {(claim: Claim | null) => Promise<any>} work
 */
export async function stationWork(ctx, player, env, kind, b, work) {
  const ask = await stationAsk(ctx, player, env, kind, b);
  if ('error' in ask) return ask;
  const claim = ask.claim;
  const rid = String(b?.rid ?? '');
  // a voucher for another station, or for another number of pieces, pays for no work here, and is given back
  if (claim && !claim.fits) return { error: 'voucher', ...(await unspent(ctx, env, claim, rid)) };
  const r = await work(claim);
  if (!claim || !(r?.error || r?.repeat)) return r;
  const end = await unspent(ctx, env, claim, rid);
  // a refused work says what its voucher was; a work answered from before keeps its answer
  if (end.error && !r?.error) return r;
  return { ...r, ...end };
}

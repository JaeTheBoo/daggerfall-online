// @ts-check
// Disenchanting, as the service decides it: a player's crafted pieces into Arcane Essence, one piece or a whole lot in
// one request. A lot is decided in one batch, all of it or none: each piece's row, the pieces out of the character's
// record and out of `products`, the Essence into the Stores and the experience on the track. A lot with a piece that
// cannot go is refused, and names each such piece, so its fee comes back whole and the page asks again with the rest.
import { DISENCHANTER, disenchantXp, essenceOf, piecePoints } from '../../src/net/alchemyLaw.js';
import { scaleXp, xpPct } from '../../src/net/firmament/firmamentLaw.js';
import { pieceListable } from '../../src/net/marketLaw.js';
import {
  ARCANE_ESSENCE,
  PROF_OPS_MAX,
  PROF_OPS_WINDOW_S,
  STORES_MAX,
  trackRankOfXp,
} from '../../src/net/professionLaw.js';
import { takeTradeGoods, tradeableRecord } from '../../src/net/realm/realmTradeLaw.js';
import { PROVENANCE_RE, recipeById } from '../../src/net/recipeLaw.js';
import { DISENCHANT_MOST } from '../../src/net/stationLaw.js';
import { mintId, overRate } from './accounts.js';
import { tracksOf } from './alchemy.js';
import { originOfPiece } from './craftedPiece.js';
import { firmStatsOf } from './firmament.js';
import { moveOf, piecesMeant } from './heldPieces.js';
import { asks, craftCapSql, shut, storeOf, trackRow, trackView } from './professions.js';
import {
  craftHoldsOf,
  dropIfUnnamed,
  dropObjects,
  mustChange,
  prepareRealmRecord,
  realmActFirst,
  recordMovedOf,
} from './realm.js';
import { claimBatch, voucherClaimed } from './stationVouchers.js';

/** The most bytes a request holds: DISENCHANT_MOST ids, each with its quotes and comma, and the words around them. */
export const DISENCHANT_BODY_MAX = 12 * 1024;
/** The track it raises. */
const ENCHANTING = 'enchanting';

/** A piece that cannot go, and why. @typedef {{ provenance: string, error: string, why?: string, held?: string }} Refusal */
/** A piece as its row is to stand. `essenceBefore` and `xpBefore` are what the pieces before it in the lot give.
 *  @typedef {{ rid: string, provenance: string, recipe: string, points: number, essence: number, origin: string,
 *    xp: number, essenceBefore: number, xpBefore: number }} Valued */

/** A piece's row id in its lot: the first has the request's own, and a page's id never holds a dot.
 *  @param {string} rid @param {number} place */
const rowId = (rid, place) => (place === 0 ? rid : `${rid}.${String(place).padStart(3, '0')}`);
/** A lot's rows by its request, in SQL: the range is '.' to the character after it. @param {string} player @param {string} rid */
const lotSql = (player, rid) => `player = ${player} AND (rid = ${rid} OR (rid > ${rid} || '.' AND rid < ${rid} || '/'))`;
/** Whether piece `pv` of account `player` may go, in SQL: on no listing, on no road and in no home.
 *  @param {string} pv @param {string} player */
const freeSql = (pv, player) => `EXISTS (SELECT 1 FROM products WHERE provenance = ${pv} AND owner = ${player} AND listed = 0)
        AND NOT EXISTS (SELECT 1 FROM market_deliveries WHERE provenance = ${pv} AND collected = 0)
        AND NOT EXISTS (SELECT 1 FROM home_decor WHERE json_extract(item, '$.pv') = ${pv})`;

/** @param {any} result a statement's answer @returns {any[]} */
const rowsOf = (result) => result?.results ?? [];
/** @param {any} db @param {string} player @param {string} rid */
const readLot = async (db, player, rid) =>
  rowsOf(
    await db
      .prepare(`SELECT * FROM prof_disenchants WHERE ${lotSql('?1', '?2')} ORDER BY rid`)
      .bind(player, rid)
      .all(),
  );

/** A lot's answer, read back from its rows: what all of it gave. `pieces` are its rows, for a page that asked of one.
 *  @param {any} db @param {string} player @param {any[]} rows @param {number} nowS @param {object} [extra] */
async function lotAnswer(db, player, rows, nowS, extra = {}) {
  const sum = (/** @type {string} */ column) => rows.reduce((total, row) => total + Number(row[column]), 0);
  const character = rows[0].char_id;
  return {
    ok: true,
    ...extra,
    rows,
    essence: sum('essence'),
    kept: sum('kept'),
    xp: sum('xp'),
    track: trackView(await trackRow(db, player, character, ENCHANTING), ENCHANTING, nowS),
    store: await storeOf(db, player, character, ARCANE_ESSENCE.key),
  };
}

/** A lot refused for some of its pieces. The first one's words are the answer's own. @param {Refusal[]} refused */
const refusedLot = (refused) => {
  const [{ error, why, held }] = refused;
  return { error, ...(why ? { why } : {}), ...(held ? { held } : {}), refused };
};

/** Each piece's row in `products`, by its provenance. @param {any} db @param {readonly string[]} provenances */
async function productsOf(db, provenances) {
  const found = await db
    .prepare('SELECT * FROM products WHERE provenance IN (SELECT value FROM json_each(?1))')
    .bind(JSON.stringify(provenances))
    .all();
  return new Map(rowsOf(found).map((row) => [row.provenance, row]));
}

/**
 * The pieces of a lot that are not the account's to take apart, or give no Essence. One that a disenchant of this
 * account took already says so (`why`), and a save that kept it past a lost answer lets it go. The maker's hold is asked
 * only where no record is named, since a record proves the piece its character's.
 * @param {any} db @param {string} player @param {readonly string[]} provenances @param {Map<string, any>} products
 * @param {boolean} hasRecord @returns {Promise<Refusal[]>}
 */
async function notToTake(db, player, provenances, products, hasRecord) {
  const missing = provenances.filter((provenance) => !products.has(provenance));
  const taken = missing.length
    ? await db
        .prepare(
          'SELECT provenance FROM prof_disenchants WHERE player = ?1 AND provenance IN (SELECT value FROM json_each(?2))',
        )
        .bind(player, JSON.stringify(missing))
        .all()
    : null;
  const apart = new Set(rowsOf(taken).map((row) => row.provenance));
  const holds = hasRecord ? new Map() : await craftHoldsOf(db, player, provenances);
  return provenances.flatMap((provenance) => {
    const piece = products.get(provenance);
    if (!piece)
      return [{ provenance, error: 'prof-no-piece', ...(apart.has(provenance) ? { why: 'disenchanted' } : {}) }];
    if (piece.owner !== player) return [{ provenance, error: 'prof-not-yours' }];
    const held = holds.get(provenance);
    if (held) return [{ provenance, error: 'trade-held', held }];
    return pieceListable(piece.recipe) && essenceOf(pointsOf(piece)) >= 1
      ? []
      : [{ provenance, error: 'prof-no-essence' }];
  });
}

/** The enchantment points a piece carried, by the service's record of it. @param {any} piece its row in `products` */
const pointsOf = (piece) => piecePoints(recipeById(piece.recipe), piece.hand == null ? null : Number(piece.hand));

/**
 * What each piece of a lot gives, in the lot's order. A piece's experience is the rank's as it stands after the pieces
 * before it, so a lot pays exactly what its pieces pay one at a time.
 * @param {any[]} pieces rows of `products` @param {string} character @param {string} rid
 * @param {{ xp: number, isDoubled: boolean, percent: number }} track the experience it starts from @returns {Valued[]}
 */
function valued(pieces, character, rid, { xp: startXp, isDoubled, percent }) {
  let essenceBefore = 0;
  let xpBefore = 0;
  return pieces.map((piece, place) => {
    const points = pointsOf(piece);
    const rank = trackRankOfXp(ENCHANTING, startXp + xpBefore);
    const essence = essenceOf(points, isDoubled);
    const xp = scaleXp(
      disenchantXp(recipeById(piece.recipe), rank, essenceOf(points), piece.bought_with == null),
      percent,
    );
    const { provenance, recipe } = piece;
    const origin = originOfPiece(piece, character);
    const row = { rid: rowId(rid, place), provenance, recipe, points, essence, origin, xp, essenceBefore, xpBefore };
    essenceBefore += essence;
    xpBefore += xp;
    return row;
  });
}

/**
 * The lot out of the character's record, each piece loose in its pack. Answers prepareRealmRecord's own, or a refusal that
 * names the pieces the record does not hold so, or may not give.
 * @param {any} ctx @param {string} player @param {{ id: string, lease: string, seq: number }} at
 * @param {readonly string[]} provenances
 */
async function outOfRecord(ctx, player, at, provenances) {
  /** @type {Refusal[]} */
  let gone = [];
  let move = moveOf({}, []);
  const prep = await prepareRealmRecord(
    ctx,
    player,
    at,
    (save) => {
      const items = Array.isArray(save.items) ? save.items : [];
      /** @type {Map<string, number>} */
      const places = new Map();
      for (const [place, item] of items.entries())
        if (item?.provenance && !places.has(item.provenance)) places.set(item.provenance, place);
      const isLoose = (/** @type {string} */ provenance) => tradeableRecord(items[places.get(provenance) ?? -1]);
      gone = provenances.filter((one) => !isLoose(one)).map((provenance) => ({ provenance, error: 'prof-piece-gone' }));
      if (gone.length) return 'prof-piece-gone';
      const picks = provenances.map((provenance) => places.get(provenance) ?? -1);
      move = moveOf(
        save,
        picks.map((place) => items[place]),
      );
      return takeTradeGoods(save, { items: move.items, gold: 0 }, picks) ? null : 'prof-piece-gone';
    },
    { outbound: true }, // the Essence goes to the Stores, which the market sells from
  );
  if (gone.length) return refusedLot(gone);
  const error = prep.error;
  const meant = error ? await piecesMeant(ctx.db, at.id, error, move) : [];
  return meant.length ? refusedLot(meant.map(({ provenance }) => ({ provenance, error }))) : prep;
}

/**
 * A lot's own batch. The one INSERT decides it: every piece still free, the Essence the Stores' room keeps with every
 * origin counted, and the experience the track takes under the crafter's limit. Full Stores refuse nothing: the rest of
 * the Essence is lost and the experience comes whole, since disenchanting is Enchanting's only experience.
 * @param {any} db @param {{ player: string, character: string, rid: string, nonce: string, nowS: number }} act
 * @param {Valued[]} pieces @param {{ first: any[], held: string, last: any[] }} voucher the fee's part @param {any[]} recordSteps
 */
function lotBatch(db, { player, character, rid, nonce, nowS }, pieces, voucher, recordSteps) {
  const cap = craftCapSql('?1', '?2', ENCHANTING);
  const part = (/** @type {string} */ name) => `json_extract(one.value, '$.${name}')`;
  const ofLot = `${lotSql('?1', '?2')} AND n = ?3`;
  return [
    ...recordSteps,
    ...voucher.first,
    db
      .prepare(
        `INSERT OR IGNORE INTO prof_disenchants (player, rid, char_id, provenance, recipe, points, essence, kept, origin, xp, at, n)
      SELECT ?1, ${part('rid')}, ?2, ${part('provenance')}, ${part('recipe')}, ${part('points')}, ${part('essence')},
        MAX(0, MIN(${part('essence')}, ?6 - ${part('essenceBefore')} - COALESCE((SELECT SUM(qty) FROM prof_stores WHERE player = ?1 AND char_id = ?2 AND material = ?5), 0))),
        ${part('origin')},
        MAX(0, MIN(${part('xp')}, ${cap} - ${part('xpBefore')} - COALESCE((SELECT xp FROM prof_tracks WHERE player = ?1 AND char_id = ?2 AND profession = '${ENCHANTING}'), 0))),
        ?4, ?7
      FROM json_each(?3) one
      WHERE ${freeSql(part('provenance'), '?1')}${voucher.held}`,
      )
      .bind(player, character, JSON.stringify(pieces), nowS, ARCANE_ESSENCE.key, STORES_MAX, nonce),
    mustChange(db, pieces.length), // one piece that may not go, and nothing of the lot goes
    db
      .prepare(`DELETE FROM products WHERE provenance IN (SELECT provenance FROM prof_disenchants WHERE ${ofLot})`)
      .bind(player, rid, nonce),
    db
      .prepare(
        `INSERT INTO prof_stores (player, char_id, material, origin, qty)
      SELECT player, char_id, ?4, origin, SUM(kept) FROM prof_disenchants WHERE ${ofLot} AND kept > 0 GROUP BY player, char_id, origin
      ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = prof_stores.qty + excluded.qty`,
      )
      .bind(player, rid, nonce, ARCANE_ESSENCE.key),
    db
      .prepare(
        `INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at)
      SELECT ?1, ?2, '${ENCHANTING}', MIN(${cap}, SUM(xp)), ?5 FROM prof_disenchants WHERE ${lotSql('?1', '?3')} AND n = ?4 HAVING COUNT(*) > 0
      ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = MAX(prof_tracks.xp, MIN(${cap}, prof_tracks.xp + excluded.xp)), updated_at = excluded.updated_at`,
      )
      .bind(player, character, rid, nonce, nowS),
    ...voucher.last,
  ];
}

/**
 * Why a lot whose batch did not land was refused, or null for a fault of the database's own: the pieces taken, sold,
 * listed, sent or placed since it was read, or a voucher an earlier ask burnt.
 * @param {any} db @param {string} player @param {readonly string[]} provenances @param {boolean} hasRecord
 * @param {any} claim the fee's voucher
 */
async function notLanded(db, player, provenances, hasRecord, claim) {
  const gone = await notToTake(db, player, provenances, await productsOf(db, provenances), hasRecord);
  if (gone.length) return refusedLot(gone);
  const busy = await db
    .prepare(`SELECT one.value AS provenance FROM json_each(?2) one WHERE NOT (${freeSql('one.value', '?1')})`)
    .bind(player, JSON.stringify(provenances))
    .all();
  const refused = rowsOf(busy).map(({ provenance }) => ({ provenance, error: 'prof-piece-busy' }));
  if (refused.length) return refusedLot(refused);
  return (await voucherClaimed(db, claim)) ? { error: 'voucher-used' } : null;
}

/** Whether a request names a lot: whole ids, each once, no more than one request takes. @param {unknown} provenances */
const isLot = (provenances) =>
  Array.isArray(provenances) &&
  provenances.length >= 1 &&
  provenances.length <= DISENCHANT_MOST &&
  new Set(provenances).size === provenances.length &&
  provenances.every((one) => typeof one === 'string' && PROVENANCE_RE.test(one));

/**
 * A lot taken apart. A realm character's pieces leave its record in the same batch: a record that holds one of them no
 * more, or holds it worn or bound, refuses it, since the maker's row in `products` never says where a piece is.
 * @param {any} ctx @param {any} player @param {any} env
 * @param {{ character?: any, provenances: unknown[], rid?: any, realm?: any }} asked @param {any} claim the fee's voucher
 * @returns {Promise<any>}
 */
async function takeApart(ctx, player, env, { character, provenances: asked, rid, realm = null }, claim) {
  const { db, nowS, rand, bucket } = ctx;
  const refused = asks(player, { character, rid });
  if (refused) return refused;
  const side = await realmActFirst(db, player.id, character, realm);
  if (side.error) return side;
  const prior = await readLot(db, player.id, rid);
  if (prior.length) return lotAnswer(db, player.id, prior, nowS, { repeat: true });
  const closed = shut(player, env);
  if (closed) return closed;
  if (!isLot(asked)) return { error: 'bad-piece' };
  const provenances = /** @type {string[]} */ (asked);
  if (await overRate(ctx, `prof:${player.id}`, PROF_OPS_MAX, PROF_OPS_WINDOW_S)) return { error: 'prof-rate' };

  const products = await productsOf(db, provenances);
  const barred = await notToTake(db, player.id, provenances, products, !!side.at);
  if (barred.length) return refusedLot(barred);
  const { xp, specs } = await tracksOf(db, player.id, character, ENCHANTING, nowS);
  const pieces = valued(
    provenances.map((provenance) => products.get(provenance)),
    character,
    rid,
    {
      xp,
      isDoubled: specs[50] === DISENCHANTER,
      percent: xpPct(await firmStatsOf(db, player, env, character), ENCHANTING),
    },
  );
  const prep = side.at ? await outOfRecord(ctx, player.id, side.at, provenances) : null;
  if (prep?.error) return prep;

  const nonce = mintId(rand);
  const act = { player: player.id, character, rid, nonce, nowS };
  const voucher = claimBatch(db, claim, { rid, n: nonce, table: 'prof_disenchants', at: nowS });
  /** @type {unknown} */
  let fault = null;
  try {
    await db.batch(lotBatch(db, act, pieces, voucher, prep?.steps ?? []));
    if (prep) await dropObjects(bucket, [prep.prev]);
  } catch (error) {
    fault = error;
    if (prep) {
      await dropIfUnnamed(db, bucket, player.id, side.at.id, prep.key); // a batch that landed keeps its save
      const moved = await recordMovedOf(db, player.id, side.at);
      if (moved && !(moved.error === 'seq' && moved.seq === prep.seq)) return moved;
    }
  }
  const made = await readLot(db, player.id, rid);
  if (!made.length) {
    const why = await notLanded(db, player.id, provenances, !!side.at, claim);
    if (why) return why;
    throw fault; // the route says so with the voucher unspent, and the page's next ask of this same lot may land
  }
  const isMine = made[0].n === nonce;
  return lotAnswer(
    db,
    player.id,
    made,
    nowS,
    isMine ? (prep ? { realm: { seq: prep.seq } } : {}) : { repeat: true },
  );
}

/**
 * Disenchanting: `{ character, rid, realm?, provenances }`, the ids of the pieces, all taken apart or none. The answer
 * says what they gave together, or names in `refused` each piece that cannot go. A page from before lots names one
 * `provenance` and hears of that piece alone. Essence is one per 100 enchantment points and a Disenchanter's twice, and
 * its origin is the piece's (craftedPiece.js originOfPiece). Full Stores keep what fits (`kept`).
 * @param {any} ctx @param {any} player @param {any} env @param {any} [body] @param {any} [claim] the fee's voucher
 * @returns {Promise<any>}
 */
export async function disenchant(ctx, player, env, body = {}, claim = null) {
  const isOne = !Array.isArray(body.provenances);
  const provenances = isOne ? [body.provenance] : body.provenances;
  const { rows, refused, ...answer } = await takeApart(ctx, player, env, { ...body, provenances }, claim);
  if (!isOne) return { ...answer, ...(rows ? { count: rows.length } : {}), ...(refused ? { refused } : {}) };
  if (!rows) return answer;
  const { provenance, recipe, points, origin } = rows[0];
  return { ...answer, provenance, recipe, points: Number(points), origin };
}

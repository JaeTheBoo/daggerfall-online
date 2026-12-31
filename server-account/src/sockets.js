// @ts-check
// A try for a socket, as the service decides it (src/net/socketLaw.js has the odds and what each try uses). A jeweler
// tries by hand and the goods leave the Stores. Anyone tries with a Socket Kit, which leaves the character's record and
// is used up. The service cannot see the piece: the page names its kind of gear, the socket, the failed tries on it and
// whether it is hard to work. The answer carries those with the result, signed (madeWords.js), and the character's home
// lays it on its own copy of the piece only where they match, so a false word wastes its maker's goods and no more.
import { mintId, overRate } from './accounts.js';
import { PROF_OPS_MAX, PROF_OPS_WINDOW_S, STORES_MAX } from '../../src/net/professionLaw.js';
import { LAPIDARY, PROVENANCE_RE } from '../../src/net/recipeLaw.js';
import { gemBackOf } from '../../src/net/productRecord.js';
import { socketFailsMost, socketGoods, socketKitById, socketOdds, socketTryOf } from '../../src/net/socketLaw.js';
import { scaleXp, xpPct } from '../../src/net/firmament/firmamentLaw.js';
import { tracksOf } from './alchemy.js';
import { originOfPiece, prepareCraftedPiece } from './craftedPiece.js';
import { firmStatsOf } from './firmament.js';
import { socketsOpen } from './gemHarvest.js';
import {
  craftCapSql,
  profAsks,
  profShut,
  storeOf,
  trackRow,
  trackView,
  workHeld,
  workableSql,
  workStatements,
} from './professions.js';
import { dropIfUnnamed, dropObjects, mustChange, realmActFirst, recordMovedOf } from './realm.js';
import { dice } from './unitRoll.js';

/** The track a socket raises. */
const JEWELCRAFTING = 'jewelcrafting';
/** The odds are said in percent. */
const PERCENT = 100;

/** @typedef {{ character: string, gear: string, nth: number, fails: number, hard: boolean, gem: string|null, ore: string|null, kit: string|null, rid: string, realm: any }} SocketAsk */
/** @typedef {import('../../src/net/socketLaw.js').SocketTry} SocketTry */

/** The Stores' keys a try's answer reads back: all it used by hand, or the gem a kit gave back. @param {any} row */
function touchedKeys(row) {
  const attempt = /** @type {SocketTry} */ (socketTryOf(row.gear, Number(row.nth)));
  if (row.kit) return row.kept ? [`gem:${row.kept}`] : [];
  return (socketGoods(attempt, row.gem, row.ore) ?? []).map(({ key }) => key);
}

/** A try's answer, read back from its row. @param {any} db @param {any} player @param {any} row @param {number} nowS @param {object} [extra] */
async function socketAnswer(db, player, row, nowS, extra = {}) {
  return {
    ok: true,
    ...extra,
    gear: row.gear,
    nth: Number(row.nth),
    fails: Number(row.fails),
    hard: Number(row.hard) === 1,
    opened: Number(row.opened) === 1,
    kit: row.kit ?? null,
    kept: row.kept ?? null,
    xp: Number(row.xp),
    track: trackView(await trackRow(db, player.id, row.char_id, JEWELCRAFTING), JEWELCRAFTING, nowS),
    stores: await Promise.all(touchedKeys(row).map((key) => storeOf(db, player.id, row.char_id, key))),
  };
}

/**
 * A try by hand: what it asks of the jeweler, or `{ error }`. The goods are held in full whatever the result, so a
 * refusal never tells it. A Lapidary's failed try spends all but the gem.
 * @param {any} ctx @param {any} player @param {any} env @param {SocketAsk} asked @param {SocketTry} attempt @param {boolean} opened
 */
async function planByHand(ctx, player, env, { character, gem, ore }, attempt, opened) {
  const goods = socketGoods(attempt, gem, ore);
  if (!goods) return { error: 'prof-gems' };
  const { rank, specs } = await tracksOf(ctx.db, player.id, character, JEWELCRAFTING, ctx.nowS);
  if (rank < attempt.rank) return { error: 'prof-rank' };
  const kept = !opened && specs[100] === LAPIDARY ? gem : null;
  return {
    goods,
    spent: kept ? goods.filter(({ key }) => key !== `gem:${kept}`) : goods,
    kept,
    xp: scaleXp(attempt.xp, xpPct(await firmStatsOf(ctx.db, player, env, character), JEWELCRAFTING)),
  };
}

/**
 * A kit's try: the kit read by its own row and taken out of the character's record, which proves who holds it, or
 * `{ error }`.
 * @param {any} ctx @param {any} player @param {SocketAsk} asked @param {any} at where the record stands
 */
async function planWithKit(ctx, player, { character, gear, nth, gem, ore, kit }, at) {
  const { db } = ctx;
  if (gem !== null || ore !== null) return { error: 'prof-gems' };
  if (typeof kit !== 'string' || !PROVENANCE_RE.test(kit)) return { error: 'bad-piece' };
  const piece = await db.prepare('SELECT * FROM products WHERE provenance = ?1').bind(kit).first();
  if (!piece) return { error: 'prof-no-piece' };
  const made = socketKitById(piece.recipe);
  if (!made || made.gear !== gear || made.nth !== nth) return { error: 'prof-socket-kit' };
  const prep = await prepareCraftedPiece(ctx, player.id, at, kit, false);
  if (prep.error) return prep.error === 'market-piece-gone' ? { error: 'prof-piece-gone' } : prep;
  return { prep, gemBack: gemBackOf(piece.record), origin: originOfPiece(piece, character) };
}

/**
 * A try for a socket: `{ character, gear, nth, fails, hard, gem, ore, rid }` by hand, or `{ …, kit, realm }` with the
 * Socket Kit whose record id is `kit`. Refused where the piece can have no such socket, the switch is closed, the goods
 * or the rank fall short, or the kit is for another socket, not the character's own, or on a listing, the road or a home.
 * A try by hand pays its experience whether it works or fails. A kit's pays none: its maker was paid. Neither is
 * asked a station fee.
 * @param {any} ctx @param {any} player @param {any} env @param {Partial<SocketAsk>} [body]
 */
export async function trySocket(ctx, player, env, body = {}) {
  const { character, gear, nth, fails = 0, hard = false, gem = null, ore = null, kit = null, rid, realm = null } = body;
  const { db, nowS, rand } = ctx;
  const refused = profAsks(player, { character, rid });
  if (refused) return refused;
  const side = kit === null ? { at: null } : await realmActFirst(db, player.id, String(character), realm);
  if (side.error) return side;
  if (kit !== null && !side.at) return { error: 'realm-needed' };
  const readTry = () =>
    db.prepare('SELECT * FROM prof_sockets WHERE player = ?1 AND rid = ?2').bind(player.id, rid).first();
  const prior = await readTry();
  if (prior) return socketAnswer(db, player, prior, nowS, { repeat: true });
  const closed = profShut(player, env);
  if (closed) return closed;
  if (!(await socketsOpen(ctx, player, env))) return { error: 'prof-sockets-closed' };
  const attempt = socketTryOf(gear, nth);
  if (
    !attempt ||
    typeof hard !== 'boolean' ||
    !Number.isSafeInteger(fails) ||
    fails < 0 ||
    fails > socketFailsMost(attempt, hard)
  )
    return { error: 'prof-socket' };
  if (await overRate(ctx, `prof:${player.id}`, PROF_OPS_MAX, PROF_OPS_WINDOW_S)) return { error: 'prof-rate' };
  const opened = dice(rand) * PERCENT < socketOdds(attempt, fails, hard);
  const asked = /** @type {SocketAsk} */ ({ character, gear, nth, fails, hard, gem, ore, kit, rid, realm });
  const row = { ...asked, opened, n: mintId(rand) };
  return kit === null
    ? tryByHand(ctx, player, row, readTry, await planByHand(ctx, player, env, asked, attempt, opened))
    : tryWithKit(ctx, player, row, readTry, await planWithKit(ctx, player, asked, side.at), side.at);
}

/** The row of a try, written where `whereSql` holds over the binds from ?16 on. @param {any} db @param {any} player @param {any} row
 *  @param {{ xpSql: string, xp: number, keptSql: string, kept: string|null, whereSql: string, binds?: unknown[] }} how @param {number} nowS */
const decide = (db, player, row, { xpSql, xp, keptSql, kept, whereSql, binds = [] }, nowS) =>
  db
    .prepare(
      `INSERT OR IGNORE INTO prof_sockets (player, char_id, rid, gear, nth, fails, hard, opened, gem, ore, kit, kept, xp, at, n)
      SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ${keptSql}, ${xpSql}, ?14, ?15 WHERE ${whereSql}`,
    )
    .bind(
      player.id,
      row.character,
      row.rid,
      row.gear,
      row.nth,
      row.fails,
      row.hard ? 1 : 0,
      row.opened ? 1 : 0,
      row.gem,
      row.ore,
      row.kit,
      kept,
      xp,
      nowS,
      row.n,
      ...binds,
    );

/** A decided try by hand: its goods out of the Stores, and its experience under the crafter's limit. */
async function tryByHand(
  /** @type {any} */ { db, nowS },
  /** @type {any} */ player,
  /** @type {any} */ row,
  /** @type {() => Promise<any>} */ readTry,
  /** @type {any} */ plan,
) {
  if (plan.error) return plan;
  const { goods, spent, kept, xp } = plan;
  const cap = craftCapSql('?1', '?2', JEWELCRAFTING);
  const trackXp = `COALESCE((SELECT xp FROM prof_tracks WHERE player = ?1 AND char_id = ?2 AND profession = '${JEWELCRAFTING}'), 0)`;
  const decided = 'EXISTS (SELECT 1 FROM prof_sockets WHERE player = ?1 AND rid = ?5 AND n = ?6)';
  await db.batch([
    decide(
      db,
      player,
      row,
      {
        xp,
        xpSql: `MAX(0, MIN(?13, ${cap} - ${trackXp}))`,
        kept,
        keptSql: '?12',
        whereSql: goods
          .map(
            (/** @type {any} */ _, /** @type {number} */ i) =>
              `${workableSql('?1', '?2', `?${16 + 2 * i}`)} >= ?${17 + 2 * i}`,
          )
          .join(' AND '),
        binds: goods.flatMap((/** @type {any} */ good) => [good.key, good.n]),
      },
      nowS,
    ),
    ...spent.flatMap((/** @type {any} */ good) =>
      workStatements(db, {
        player: player.id,
        character: row.character,
        materialSql: '?3',
        qtySql: '?4',
        guard: decided,
        binds: [good.key, good.n, row.rid, row.n],
      }),
    ),
    db
      .prepare(
        `INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at)
        SELECT ?1, ?2, '${JEWELCRAFTING}', MIN(${cap}, xp), ?3 FROM prof_sockets WHERE player = ?1 AND rid = ?4 AND n = ?5
        ON CONFLICT (player, char_id, profession) DO UPDATE SET
          xp = MAX(prof_tracks.xp, MIN(${cap}, prof_tracks.xp + excluded.xp)), updated_at = excluded.updated_at`,
      )
      .bind(player.id, row.character, nowS, row.rid, row.n),
  ]);
  const made = await readTry();
  if (made) return socketAnswer(db, player, made, nowS, made.n === row.n ? {} : { repeat: true });
  for (const good of goods) {
    const store = await storeOf(db, player.id, row.character, good.key);
    if (workHeld(store) < good.n) return { error: 'stores-short', material: good.key };
  }
  return { error: 'stores-short' };
}

/** A decided try with a kit: the kit gone from the record and from the service's own, and a Lapidary's gem into the
 *  Stores where the try failed, of the kit's own origin and where there is room for it. */
async function tryWithKit(
  /** @type {any} */ ctx,
  /** @type {any} */ player,
  /** @type {any} */ row,
  /** @type {() => Promise<any>} */ readTry,
  /** @type {any} */ plan,
  /** @type {any} */ at,
) {
  if (plan.error) return plan;
  const { db, nowS, bucket } = ctx;
  const { prep, gemBack, origin } = plan;
  const kept = row.opened ? null : gemBack;
  const decided = 'EXISTS (SELECT 1 FROM prof_sockets WHERE player = ?1 AND rid = ?2 AND n = ?3)';
  const batch = [
    ...prep.steps,
    decide(
      db,
      player,
      row,
      {
        xp: 0,
        xpSql: '?13',
        kept,
        keptSql: `CASE WHEN COALESCE((SELECT SUM(qty) FROM prof_stores WHERE player = ?1 AND char_id = ?2 AND material = 'gem:' || ?12), 0) < ${STORES_MAX} THEN ?12 END`,
        whereSql: `EXISTS (SELECT 1 FROM products WHERE provenance = ?11 AND listed = 0)
        AND NOT EXISTS (SELECT 1 FROM market_deliveries WHERE provenance = ?11 AND collected = 0)
        AND NOT EXISTS (SELECT 1 FROM home_decor WHERE json_extract(item, '$.pv') = ?11)`,
      },
      nowS,
    ),
    mustChange(db), // no try, no kit out of the record
    db.prepare(`DELETE FROM products WHERE provenance = ?4 AND ${decided}`).bind(player.id, row.rid, row.n, row.kit),
    db
      .prepare(
        `INSERT INTO prof_stores (player, char_id, material, origin, qty)
        SELECT player, char_id, 'gem:' || kept, ?4, 1 FROM prof_sockets WHERE player = ?1 AND rid = ?2 AND n = ?3 AND kept IS NOT NULL
        ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = prof_stores.qty + excluded.qty`,
      )
      .bind(player.id, row.rid, row.n, origin),
  ];
  try {
    await db.batch(batch);
    await dropObjects(bucket, [prep.prev]);
  } catch {
    await dropIfUnnamed(db, bucket, player.id, at.id, prep.key); // a batch that landed keeps its save
    const moved = await recordMovedOf(db, player.id, at);
    if (moved && !(moved.error === 'seq' && moved.seq === prep.seq)) return moved;
  }
  const made = await readTry();
  if (made?.n === row.n) return socketAnswer(db, player, made, nowS, { realm: { seq: prep.seq } });
  if (made) return socketAnswer(db, player, made, nowS, { repeat: true });
  const left = await db.prepare('SELECT 1 FROM products WHERE provenance = ?1').bind(row.kit).first();
  return { error: left ? 'prof-piece-busy' : 'prof-no-piece' };
}

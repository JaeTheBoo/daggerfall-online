// @ts-check
// Homes on moved ground, given back whole. A countryside home past the Bay claimed on an older land names a place that
// is not there now (src/net/landRefundLaw.js). The minute clock takes a few at a time. Each goes in one batch: the house
// and its pieces go; what was paid for them goes back to the character that bought it (its bank, else a letter of credit
// in its pack), or by mail where that character is gone, or to the guild for a hall; everything kept in it goes to the
// account's mailbox, a piece each, beside a letter; and its trader's listings close, to come back at the market.
import { LAND_LAW } from '../../src/world/tamriel/landLaw.js';
import { LAND_MOVED_SQL, landRefundBatch, takeHomeScenes } from '../../src/net/landRefundLaw.js';
import { POST_SENDER } from '../../src/net/postLaw.js';
import { accountOfSave, creditSave, realmLetterOfCredit } from '../../src/net/realm/realmGoldLaw.js';
import { GUILD_RANK_MASTER, GUILD_TREASURY_MAX } from '../../src/net/guild/guildLaw.js';
import { dropIfUnnamed, dropObjects, mustChange, seizeRealmRecord } from './realm.js';
import { faucetStatement } from './budget.js';

/** The homes one firing gives back at most. */
export const LAND_REFUNDS_A_FIRING = 4;
/** How long a home held back waits before the clock tries it again. */
export const LAND_HELD_RETRY_S = 24 * 3600;
/** How long this isolate rests once it finds no home owed. */
export const LAND_QUIET_S = 3600;
/** A save that keeps nothing of the home: no record moves for it. */
const UNTOUCHED = 'land-untouched';
/** The answers that mean the record moved under the read: tried again next minute, never held. */
const MOVED = new Set(['seq', 'lease', 'reload']);

/** The words of a refund's mail: `{home}` the home or the hall, `{gold}` the gold paid back. */
export const LAND_REFUND_POST = Object.freeze({
  subject: 'Your home past the Bay',
  gone: 'The land past the Bay has changed, and the countryside place {home} stood in is gone.',
  paid: 'The realm has taken it back and paid {gold} gold for it: what was paid for the house and its furnishings.',
  where: Object.freeze({
    bank: 'The gold is in your bank account.',
    pack: 'The gold is a letter of credit at the front of your pack.',
    mail: 'The gold is a letter of credit in your mailbox.',
    hall: "The gold is in your guild's treasury.",
  }),
  goods: 'Everything kept in it is in your mailbox, one thing to a piece.',
  trader: 'What its trader had for sale comes back to you at the market.',
  goodSubject: 'From your home past the Bay',
  goodBody: 'Your home past the Bay no longer stands. This was in it.',
});

/**
 * A refund's letter, its lines joined: what happened, what was paid and where it went, and where the goods are.
 * @param {{ hall?: boolean, gold: number, where: 'bank' | 'pack' | 'mail' | 'hall', goods: number, trader: boolean }} refund
 */
export function landRefundLetter({ hall = false, gold, where, goods, trader }) {
  const P = LAND_REFUND_POST;
  return [
    P.gone.replace('{home}', hall ? "your guild's hall" : 'your home'),
    P.paid.replace('{gold}', String(gold)),
    ...(gold > 0 ? [P.where[where]] : []),
    ...(goods > 0 ? [P.goods] : []),
    ...(trader ? [P.trader] : []),
  ].join('\n\n');
}

let quietUntil = 0;
/** Tests stand fresh isolates. */
export const _resetLandRefundsForTests = () => {
  quietUntil = 0;
};

const whole = (/** @type {unknown} */ v) => Math.max(0, Math.trunc(Number(v) || 0));
const isRecord = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** The homes owed a refund, oldest first, skipping any held back within the day. ?1 the held cutoff, ?2 the page. */
const DUE_SQL = `SELECT h.* FROM homes h WHERE ${LAND_MOVED_SQL}
  AND NOT EXISTS (SELECT 1 FROM land_refunds r WHERE r.map_id = h.map_id AND r.building_key = h.building_key
    AND r.state = 'held' AND r.at > ?1)
  ORDER BY h.bought_at, h.map_id, h.building_key LIMIT ?2`;

/**
 * What a home holds on the service's side: the gold its pieces cost, its shared chests' goods, its trader's open
 * listings. @param {any} db @param {any} home
 */
async function serviceSideOf(db, home) {
  const at = [home.map_id, home.building_key];
  const [pieces, bin, trader] = await db.batch([
    db
      .prepare(
        'SELECT COUNT(*) AS n, COALESCE(SUM(paid), 0) AS paid FROM home_decor WHERE map_id = ? AND building_key = ?',
      )
      .bind(...at),
    db.prepare('SELECT item FROM decor_bin WHERE map_id = ? AND building_key = ? ORDER BY piece_id, uid').bind(...at),
    db
      .prepare(
        `SELECT COUNT(*) AS n FROM market_listings l JOIN home_decor d ON d.map_id = l.vendor_map AND d.id = l.vendor_id
        WHERE l.state = 'open' AND d.map_id = ? AND d.building_key = ?`,
      )
      .bind(...at),
  ]);
  const decor = pieces?.results?.[0] ?? {};
  const binRows = bin?.results ?? [];
  const goods = [];
  for (const row of binRows) {
    try {
      const item = JSON.parse(row.item);
      if (isRecord(item)) goods.push(item);
    } catch {
      /* a row that is no item is no good */
    }
  }
  return {
    pieces: whole(decor.n),
    piecesPaid: whole(decor.paid),
    binCount: binRows.length,
    binGoods: goods,
    trader: whole(trader?.results?.[0]?.n) > 0,
  };
}

/**
 * The records of a home's account that keep something of it, seized and emptied of it; the buyer's credited with the
 * gold. Answers `{ seized, goods, where }`, or `{ error, seized }` with what was written so far.
 * @param {any} ctx @param {any} home @param {number} gold
 */
async function seizeKeepers(ctx, home, gold) {
  const { db } = ctx;
  const live =
    (
      await db
        .prepare('SELECT id FROM realm_characters WHERE player = ? AND dead_at IS NULL ORDER BY id')
        .bind(home.player)
        .all()
    )?.results ?? [];
  /** @type {{ id: string, key: string, prev: string | null, steps: any[] }[]} */
  const seized = [];
  const goods = [];
  /** @type {'bank' | 'pack' | 'mail'} */
  let where = 'mail';
  for (const { id } of live) {
    const buyer = id === home.char_id && gold > 0;
    /** @type {any[] | null} */
    let taken = null;
    let paidHere = /** @type {'bank' | 'pack' | null} */ (null);
    const prep = await seizeRealmRecord(ctx, home.player, id, (save) => {
      taken = takeHomeScenes(save, home.map_id, home.building_key);
      if (!taken && !buyer) return UNTOUCHED;
      if (buyer) {
        paidHere = accountOfSave(save, home.region) ? 'bank' : 'pack';
        if (!creditSave(save, gold, { bank: home.region, letter: true })) return 'no-data';
      }
      return null;
    });
    if (prep.error === UNTOUCHED) continue;
    if (prep.error) return { error: prep.error, seized };
    seized.push({ id, key: prep.key, prev: prep.prev, steps: prep.steps });
    goods.push(...(taken ?? []));
    if (paidHere) where = paidHere;
  }
  return { seized, goods, where };
}

/** The mail a refund sends, as statements: every good a piece of its own, the letter, and the gold where it goes by
 *  mail. @param {any} db @param {any} home @param {{ to: string, goods: any[], letter: string, mailedGold: number, nowS: number }} mail */
function mailSteps(db, home, { to, goods, letter, mailedGold, nowS }) {
  const P = LAND_REFUND_POST;
  const batch = (/** @type {string} */ part) => landRefundBatch(home, part);
  // never OR IGNORE: a batch name taken already fails the refund, so no good is dropped in silence
  const insert = `INSERT INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at)`;
  const steps = [
    db
      .prepare(`${insert} VALUES (lower(hex(randomblob(12))), ?1, ?2, ?3, ?4, ?5, NULL, ?6)`)
      .bind(to, batch('letter'), POST_SENDER, P.subject, letter, nowS),
  ];
  if (goods.length)
    steps.push(
      db
        .prepare(`${insert} SELECT lower(hex(randomblob(12))), ?1, ?2 || key, ?3, ?4, ?5, value, ?6 FROM json_each(?7)`)
        .bind(to, batch(''), POST_SENDER, P.goodSubject, P.goodBody, nowS, JSON.stringify(goods)),
    );
  if (mailedGold > 0)
    steps.push(
      db
        .prepare(`${insert} VALUES (lower(hex(randomblob(12))), ?1, ?2, ?3, ?4, ?5, ?6, ?7)`)
        .bind(
          to,
          batch('gold'),
          POST_SENDER,
          P.subject,
          P.goodBody,
          JSON.stringify(realmLetterOfCredit(mailedGold)),
          nowS,
        ),
    );
  return steps;
}

/**
 * The home's rows gone, as read: the house only while its pieces, chest goods and rent are what the refund counted,
 * so a piece placed meanwhile fails the batch and the home is tried again. Its trader's listings close first.
 * @param {any} db @param {any} home @param {{ pieces: number, piecesPaid: number, binCount: number }} side @param {number} nowS
 */
function goneSteps(db, home, side, nowS) {
  const at = [home.map_id, home.building_key];
  return [
    db
      .prepare(
        `UPDATE market_listings SET state = 'removed', closed_at = ?3 WHERE state = 'open' AND vendor_map = ?1
        AND vendor_id IN (SELECT id FROM home_decor WHERE map_id = ?1 AND building_key = ?2)`,
      )
      .bind(...at, nowS),
    db
      .prepare(
        `DELETE FROM homes WHERE map_id = ?1 AND building_key = ?2 AND player = ?3 AND paid = ?4 AND rent_due = ?5
        AND land < ${LAND_LAW}
        AND (SELECT COUNT(*) FROM home_decor WHERE map_id = ?1 AND building_key = ?2) = ?6
        AND (SELECT COALESCE(SUM(paid), 0) FROM home_decor WHERE map_id = ?1 AND building_key = ?2) = ?7
        AND (SELECT COUNT(*) FROM decor_bin WHERE map_id = ?1 AND building_key = ?2) = ?8`,
      )
      .bind(...at, home.player, home.paid, home.rent_due ?? 0, side.pieces, side.piecesPaid, side.binCount),
    mustChange(db),
    ...['decor_bin', 'decor_access', 'decor_hold'].map((table) =>
      db.prepare(`DELETE FROM ${table} WHERE map_id = ? AND building_key = ?`).bind(...at),
    ),
    db.prepare(`DELETE FROM home_offers WHERE map_id = ? AND building_key = ? AND state = 'open'`).bind(...at),
  ];
}

/** The refund's own row. @param {any} db @param {any} home @param {Record<string, any>} row */
const refundRow = (db, home, row) =>
  db
    .prepare(
      `INSERT INTO land_refunds (map_id, building_key, player, guild_id, char_id, region, state, why, gold, goods, at)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`,
    )
    .bind(
      home.map_id,
      home.building_key,
      home.player,
      home.guild_id ?? null,
      row.charId ?? null,
      whole(home.region),
      row.state,
      row.why ?? null,
      whole(row.gold),
      whole(row.goods),
      row.nowS,
    );

/**
 * One home given back. Answers 'done', 'held' (a record would not move: the clock tries it a day later) or 'later'
 * (something moved under the read: next minute).
 * @param {{ db: any, bucket: any, rand?: any, nowS: number }} ctx @param {any} home
 */
export async function refundHome(ctx, home) {
  const { db, bucket, nowS } = ctx;
  const hall = home.guild_id != null;
  const side = await serviceSideOf(db, home);
  const gold = whole(home.paid) + side.piecesPaid + whole(home.rent_due);
  let to = home.player;
  if (hall) {
    const master = await db
      .prepare('SELECT player FROM guild_members WHERE guild_id = ? AND rank = ? ORDER BY joined_at LIMIT 1')
      .bind(home.guild_id, GUILD_RANK_MASTER)
      .first();
    if (master?.player) to = master.player;
  }
  const kept = hall
    ? { seized: [], goods: [], where: /** @type {const} */ ('hall') }
    : await seizeKeepers(ctx, home, gold);
  const seized = kept.seized;
  const drop = () =>
    dropObjects(
      bucket,
      seized.map((s) => s.key),
    );
  if ('error' in kept) {
    await drop();
    if (MOVED.has(/** @type {string} */ (kept.error))) return 'later';
    await refundRow(db, home, { state: 'held', why: String(kept.error).slice(0, 40), nowS }).run();
    return 'held';
  }
  const where = kept.where;
  const goods = [...kept.goods, ...side.binGoods];
  const letter = landRefundLetter({ hall, gold, where, goods: goods.length, trader: side.trader });
  const buyerPaid = where === 'bank' || where === 'pack';
  const steps = [
    ...seized.flatMap((s) => s.steps),
    ...(hall && gold > 0
      ? [
          db
            .prepare(
              `UPDATE guilds SET treasury = treasury + ?1, realm_gold = realm_gold + ?1, moved_by = ?2, moved_at = ?3,
              moved_kind = 'hall-sale' WHERE id = ?4 AND treasury + ?1 <= ?5`,
            )
            .bind(gold, POST_SENDER, nowS, home.guild_id, GUILD_TREASURY_MAX),
          mustChange(db),
        ]
      : []),
    ...mailSteps(db, home, { to, goods, letter, mailedGold: !hall && !buyerPaid ? gold : 0, nowS }),
    ...goneSteps(db, home, side, nowS),
    refundRow(db, home, { state: 'done', charId: buyerPaid ? home.char_id : null, gold, goods: goods.length, nowS }),
    ...(gold > 0 ? [faucetStatement(db, 'land', Math.floor(nowS / 3600), gold)] : []),
  ];
  try {
    await db.batch(steps);
  } catch {
    for (const s of seized) await dropIfUnnamed(db, bucket, home.player, s.id, s.key);
    return 'later';
  }
  await dropObjects(
    bucket,
    seized.map((s) => s.prev),
  );
  return 'done';
}

/**
 * THE CLOCK'S JOB: a few homes owed a refund given back, while the firing's share lasts. Answers how many were done.
 * Once none is owed this isolate rests an hour, so the job costs nothing after the last.
 * @param {{ db: any, bucket: any, rand?: any, nowS: number, budget?: () => boolean }} ctx
 */
export async function refundMovedHomes(ctx) {
  if (!ctx.bucket || ctx.nowS < quietUntil) return 0;
  const due =
    (
      await ctx.db
        .prepare(DUE_SQL)
        .bind(ctx.nowS - LAND_HELD_RETRY_S, LAND_REFUNDS_A_FIRING)
        .all()
    )?.results ?? [];
  if (!due.length) {
    quietUntil = ctx.nowS + LAND_QUIET_S;
    return 0;
  }
  let done = 0;
  for (const home of due) {
    if ((await refundHome(ctx, home)) === 'done') done++;
    if (ctx.budget && !ctx.budget()) break;
  }
  return done;
}

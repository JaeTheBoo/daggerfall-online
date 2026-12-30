// @ts-check
// Transfer on the staff page: one realm character moved from its account to another, with everything that is its own.
// The rows that keep the character's state, goods and history name its account beside it, and each one moves in the
// batch that moves the character's row. Its saves are copied into the new account's folder first, because deleting an
// account walks that folder. What an account spent or earned for a day, a week or a season stays with that account, and
// so does its silver. Every table that names a character is listed once below, and a test holds the migrations to it.
import { displayName } from './accounts.js';
import { findAccount, isBanned } from './sanctions.js';
import {
  REALM_ID_RE,
  REALM_CHARACTERS_MAX,
  REALM_PLAYING_S,
  REALM_MARKET_OPEN_SQL,
  HOME_VENDOR_STOCK_SQL,
  realmPrefix,
  objectBytesOf,
  dropObjects,
  dropCharacterObjects,
  mustChange,
} from './realm.js';
import { staffFinding, NOTE_MAX } from './review.js';
import { tellServiceMove } from './liveMove.js';
import { REALM_TRADE_TTL_S } from '../../src/net/realm/realmTradeLaw.js';

/** The door: without `confirm: true` it shows what the transfer would do and why it would be refused. */
export const CHARACTER_TRANSFER_PATH = '/v1/staff/character/transfer';
export const CHARACTER_TRANSFER_ROUTES = Object.freeze([CHARACTER_TRANSFER_PATH]);
/** A preview of one transfer is written in the audit log once in this, as the tab's reads are. */
const READ_ROW_S = 10 * 60;

/**
 * The rows that move: `[table, the account's column, the character's column]`. A row moves when its account column
 * names the old account and its character column names the character. A table names a pair twice where the character
 * can stand on either side of it: a trade, a union, a kill at sea.
 */
export const TRANSFER_MOVES = Object.freeze(
  /** @type {const} */ ([
    ['board_notes', 'author', 'char_id'],
    ['card_stakes', 'player', 'char_id'],
    ['claim_flags', 'player', 'char_id'],
    ['commissions', 'poster', 'poster_char'],
    ['commissions', 'crafter', 'filled_char'],
    ['decor_hold', 'player', 'char_id'],
    ['dragon_mounts', 'account', 'char_id'],
    ['exp_errands', 'player_id', 'char_id'],
    ['fest_offerings', 'player', 'char_id'],
    ['firmament', 'player', 'char_id'],
    ['firmament_sets', 'player', 'char_id'],
    ['gem_records', 'player', 'char_id'],
    ['gem_vein_misses', 'player', 'char_id'],
    ['gs_grants', 'player', 'char_id'],
    ['guild_contracts', 'poster', 'poster_char'],
    ['guild_members', 'player', 'char_id'],
    ['guild_notes', 'author', 'char_id'],
    ['guild_prof_stores', 'dep_player', 'dep_char'],
    ['guild_requests', 'player', 'char_id'],
    ['guild_store_ledger', 'dep_player', 'dep_char'],
    ['guild_store_moves', 'player', 'char_id'],
    ['guild_vault', 'dep_player', 'dep_char'],
    ['guild_writ_fills', 'filler', 'char_id'],
    ['guild_writs', 'poster', 'poster_char'],
    ['home_moves', 'player', 'char_id'],
    ['home_offers', 'seller', 'seller_char'],
    ['home_rooms', 'tenant', 'tenant_char'],
    ['homes', 'player', 'char_id'],
    ['hunt_clears', 'player', 'char_id'],
    ['item_census', 'player', 'char_id'],
    ['item_uids', 'player', 'char_id'],
    ['market_auctions', 'seller', 'char_id'],
    ['market_bids', 'bidder', 'char_id'],
    ['market_deliveries', 'player', 'char_id'],
    ['market_fills', 'filler', 'char_id'],
    ['market_gold', 'player', 'char_id'],
    ['market_listings', 'seller', 'char_id'],
    ['market_orders', 'poster', 'char_id'],
    ['market_patron_sales', 'seller', 'char_id'],
    ['market_sales', 'buyer', 'char_id'],
    ['node_harvests', 'player', 'char_id'],
    ['npc_chapter_seats', 'account', 'char_id'],
    ['npc_receipt_credits', 'player', 'char_id'],
    ['npc_rep_events', 'player', 'char_id'],
    ['npc_roll', 'player', 'char_id'],
    ['npc_roll_given', 'player', 'char_id'],
    ['npc_roll_heads', 'player', 'char_id'],
    ['pda_boards', 'player_id', 'char_id'],
    ['piece_escrow', 'player', 'char_id'],
    ['prof_brews', 'player', 'char_id'],
    ['prof_carried', 'player', 'char_id'],
    ['prof_choices', 'player', 'char_id'],
    ['prof_crafts', 'player', 'char_id'],
    ['prof_deposits', 'player', 'char_id'],
    ['prof_disenchants', 'player', 'char_id'],
    ['prof_masters', 'player', 'char_id'],
    ['prof_mix_found', 'player', 'char_id'],
    ['prof_mixes', 'player', 'char_id'],
    ['prof_places', 'player', 'char_id'],
    ['prof_refines', 'player', 'char_id'],
    ['prof_reforges', 'player', 'char_id'],
    ['prof_scroll_reads', 'player', 'char_id'],
    ['prof_silver_cloth', 'player', 'char_id'],
    ['prof_smelts', 'player', 'char_id'],
    ['prof_sockets', 'player', 'char_id'],
    ['prof_stock', 'player', 'char_id'],
    ['prof_stores', 'player', 'char_id'],
    ['prof_tempers', 'player', 'char_id'],
    ['prof_tracks', 'player', 'char_id'],
    ['prof_unbruised', 'player', 'char_id'],
    ['prof_withdrawals', 'player', 'char_id'],
    ['realm_findings', 'player', 'char_id'],
    ['realm_repairs', 'player', 'char_id'],
    ['realm_trades', 'a_player', 'a_char'],
    ['realm_trades', 'b_player', 'b_char'],
    ['realm_unions', 'a_player', 'a_char'],
    ['realm_unions', 'b_player', 'b_char'],
    ['realm_wealth_hours', 'player', 'char_id'],
    ['realm_wed_halves', 'player', 'char_id'],
    ['realm_wed_halves', 'partner', 'partner_char'],
    ['renown_tracks', 'player', 'char_id'],
    ['sea_bounties', 'poster', 'poster_char'],
    ['sea_bounty_owed', 'killer', 'killer_char'],
    ['sea_captains', 'player_id', 'char_id'],
    ['sea_kills', 'killer', 'killer_char'],
    ['sea_kills', 'victim', 'victim_char'],
    ['sea_prizes', 'killer', 'killer_char'],
    ['sea_prizes', 'victim', 'victim_char'],
    ['sea_season', 'player', 'char_id'],
    ['sea_wrecks', 'killer', 'killer_char'],
    ['sea_wrecks', 'victim', 'victim_char'],
    ['staff_evidence', 'player', 'char_id'],
    ['station_vouchers', 'player', 'char_id'],
    ['wild_escrow', 'player', 'char_id'],
    ['wild_falls', 'player', 'char_id'],
    ['wild_insurance', 'player', 'char_id'],
  ]),
);

/**
 * The columns beside a moved row that show its account's name (staffPlayers.js NAME_COPIES): `[table, the name's
 * column, the account's column, the character's column, a further condition]`. They take the new account's name. A
 * guild hall shows its guild's name, so it keeps it.
 */
export const TRANSFER_NAMES = Object.freeze(
  /** @type {const} */ ([
    ['homes', 'owner_name', 'player', 'char_id', 'guild_id IS NULL'],
    ['home_rooms', 'tenant_name', 'tenant', 'tenant_char', null],
    ['board_notes', 'author_name', 'author', 'char_id', null],
    ['guild_members', 'name', 'player', 'char_id', null],
    ['guild_requests', 'name', 'player', 'char_id', null],
    ['guild_notes', 'author_name', 'author', 'char_id', null],
    ['guild_vault', 'dep_name', 'dep_player', 'dep_char', null],
  ]),
);

const ACCOUNT_RECORD = "the account's own record: a limit it spent, or what it earned, for a day, a week or a season";
const OFFLINE = "the account's offline characters, which are never realm characters";
const CHARACTER_KEYED = 'kept by the character alone, so it needs no change';
const OWN_STEP = 'changed by a step of its own in the transfer';

/**
 * The tables that name a character and do not move by TRANSFER_MOVES, and why. Each account record is read by its
 * account and is unique to it for its day, week or season, so moving one could break that rule for the new account.
 */
export const TRANSFER_STAYS = Object.freeze({
  arena_renown: ACCOUNT_RECORD,
  craft_writs: ACCOUNT_RECORD,
  dragon_kills: ACCOUNT_RECORD,
  eg_sink: ACCOUNT_RECORD,
  guild_contract_pays: ACCOUNT_RECORD,
  guild_deed_marks: ACCOUNT_RECORD,
  motherlode_strikes: ACCOUNT_RECORD,
  npc_chapter_backing: ACCOUNT_RECORD,
  npc_chapter_merit: ACCOUNT_RECORD,
  raid_cleanses: ACCOUNT_RECORD,
  serpent_kills: ACCOUNT_RECORD,
  stars_held: ACCOUNT_RECORD,
  town_seat_binds: ACCOUNT_RECORD,
  town_seat_gifts: ACCOUNT_RECORD,
  town_seat_honours: ACCOUNT_RECORD,
  town_seat_influence: ACCOUNT_RECORD,
  town_seat_renown: ACCOUNT_RECORD,
  town_seat_rosters: ACCOUNT_RECORD,
  writs: ACCOUNT_RECORD,
  realm_census: OFFLINE,
  saves: OFFLINE,
  fall_snaps: CHARACTER_KEYED,
  item_dupes: CHARACTER_KEYED,
  land_refunds: 'the account of a home the service gave back, read by the home alone',
  npc_chapter_history: CHARACTER_KEYED,
  sea_log: CHARACTER_KEYED,
  realm_characters: OWN_STEP,
  products: OWN_STEP,
  discord_links: OWN_STEP,
});

/** The words a transfer is refused with. The preview lists every one that holds. */
export const TRANSFER_REFUSALS = Object.freeze([
  'transfer-same',
  'transfer-guest',
  'transfer-banned',
  'too-many-characters',
  'dead',
  'transfer-lineage',
  'no-data',
  'transfer-origin',
  'transfer-union',
  'trade-open',
  'realm-market-open',
  'home-vendor-stocked',
  'home-offer-open',
  'cards-held',
]);

const noteOf = (/** @type {unknown} */ value) => (typeof value === 'string' && value.trim() ? value.trim().slice(0, NOTE_MAX) : null);
const countOf = (/** @type {any} */ row) => Number(row?.n ?? 0);

/**
 * Every reason this character cannot move to `target` now, in TRANSFER_REFUSALS' order, or none. Open market business
 * and card stakes wait, as they wait for a delete: silver held for them comes back to the account that paid it.
 * @param {any} db @param {any} character its realm_characters row @param {any} target the account's players row
 * @param {number} nowS
 */
export async function transferRefusals(db, character, target, nowS) {
  const from = character.player;
  const id = character.id;
  const [living, sameOrigin, union, trade, market, vendorStock, offer, stakes] = await Promise.all([
    db.prepare('SELECT COUNT(*) AS n FROM realm_characters WHERE player = ?1 AND dead_at IS NULL').bind(target.id).first(),
    character.origin_id
      ? db.prepare('SELECT 1 AS n FROM realm_characters WHERE player = ?1 AND origin_id = ?2').bind(target.id, character.origin_id).first()
      : null,
    // a union inside one account has no second account to stand on
    db
      .prepare(
        `SELECT 1 AS n FROM realm_unions WHERE (a_char = ?1 AND b_player = ?2) OR (b_char = ?1 AND a_player = ?2)
        UNION ALL SELECT 1 FROM realm_wed_halves WHERE char_id = ?1 AND partner = ?2 LIMIT 1`,
      )
      .bind(id, target.id)
      .first(),
    db
      .prepare("SELECT 1 AS n FROM realm_trades WHERE state = 'waiting' AND (a_char = ?1 OR b_char = ?1) AND created_at > ?2 LIMIT 1")
      .bind(id, nowS - REALM_TRADE_TTL_S)
      .first(),
    db.prepare(REALM_MARKET_OPEN_SQL).bind(from, id).first(),
    db.prepare(HOME_VENDOR_STOCK_SQL).bind(from, id).first(),
    db
      .prepare("SELECT 1 AS n FROM home_offers WHERE seller = ?1 AND seller_char = ?2 AND state = 'open' AND until > ?3 LIMIT 1")
      .bind(from, id, nowS)
      .first(),
    db.prepare("SELECT 1 AS n FROM card_stakes WHERE player = ?1 AND char_id = ?2 AND status = 'held' LIMIT 1").bind(from, id).first(),
  ]);
  /** @type {Record<string, boolean>} */
  const holds = {
    'transfer-same': target.id === from,
    'transfer-guest': !target.handle,
    'transfer-banned': isBanned(target, nowS),
    'too-many-characters': countOf(living) >= REALM_CHARACTERS_MAX,
    dead: character.dead_at != null,
    'transfer-lineage': character.lineage_id != null,
    'no-data': !character.obj,
    'transfer-origin': !!sameOrigin,
    'transfer-union': !!union,
    'trade-open': !!trade,
    'realm-market-open': countOf(market) > 0,
    'home-vendor-stocked': countOf(vendorStock) > 0,
    'home-offer-open': !!offer,
    'cards-held': !!stakes,
  };
  return TRANSFER_REFUSALS.filter((word) => holds[word]);
}

/** One statement that counts the rows each pair of TRANSFER_MOVES would move: `?1` the account, `?2` the character. */
const MOVES_COUNT_SQL = TRANSFER_MOVES.map(
  ([table, accountColumn, characterColumn], index) =>
    `SELECT ${index} AS pair, COUNT(*) AS n FROM ${table} WHERE ${accountColumn} = ?1 AND ${characterColumn} = ?2`,
).join(' UNION ALL ');

/** The rows that would move, by table, only those with any. @param {any} db @param {string} from @param {string} id */
async function rowsToMove(db, from, id) {
  const found = await db.prepare(MOVES_COUNT_SQL).bind(from, id).all();
  /** @type {Record<string, number>} */
  const byTable = {};
  for (const row of found?.results ?? []) {
    const count = Number(row.n);
    if (count > 0) byTable[TRANSFER_MOVES[row.pair][0]] = (byTable[TRANSFER_MOVES[row.pair][0]] ?? 0) + count;
  }
  return byTable;
}

/** A save's key in the new account's folder: the same character and the same last part. */
const keyUnder = (/** @type {string} */ playerId, /** @type {string} */ id, /** @type {string} */ key) =>
  `${realmPrefix(playerId)}${id}/${key.slice(key.lastIndexOf('/') + 1)}`;

/**
 * The character's saves copied into `to`'s folder: `{ keys }`, each old key to its copy (null for one storage no longer
 * holds), or `{ error }` where the current save is gone. A copy a failed step leaves is dropped by the caller.
 * @param {any} bucket @param {any} character @param {string} to
 */
async function copySaves(bucket, character, to) {
  /** @type {Map<string, string | null>} */
  const keys = new Map();
  try {
    for (const key of [character.obj, character.prev, character.clean_obj]) {
      if (!key || keys.has(key)) continue;
      const object = await bucket.get(key);
      if (!object) {
        if (key === character.obj) {
          await dropObjects(bucket, [...keys.values()]);
          return { error: 'no-data' };
        }
        keys.set(key, null);
        continue;
      }
      const copy = keyUnder(to, character.id, key);
      keys.set(key, copy);
      await bucket.put(copy, await objectBytesOf(object));
    }
  } catch (failure) {
    await dropObjects(bucket, [...keys.values()]);
    throw failure;
  }
  return { keys };
}

/**
 * The statements that move the character: its row, guarded on the record staff looked at and the new account's room,
 * then every pair, then the pieces it carries, the names shown beside its rows, and the old account's Discord card. A
 * trigger on `homes` brings each vendor board up to date.
 * @param {any} db @param {any} character @param {any} target @param {Map<string, string | null>} keys @param {number} nowS
 */
function moveSteps(db, character, target, keys, nowS) {
  const from = character.player;
  const to = target.id;
  const id = character.id;
  const copyOf = (/** @type {string | null} */ key) => (key ? (keys.get(key) ?? null) : null);
  const clean = copyOf(character.clean_obj);
  return [
    db
      .prepare(
        `UPDATE realm_characters SET player = ?1, obj = ?2, prev = ?3, clean_obj = ?4, clean_seq = ?5, lease = NULL, updated_at = ?6
        WHERE id = ?7 AND player = ?8 AND seq = ?9 AND obj = ?10 AND dead_at IS NULL AND lineage_id IS NULL
        AND (SELECT COUNT(*) FROM realm_characters WHERE player = ?1 AND dead_at IS NULL) < ?11`,
      )
      .bind(to, copyOf(character.obj), copyOf(character.prev), clean, clean ? character.clean_seq : null, nowS, id, from, character.seq, character.obj, REALM_CHARACTERS_MAX),
    mustChange(db),
    ...TRANSFER_MOVES.map(([table, accountColumn, characterColumn]) =>
      db.prepare(`UPDATE ${table} SET ${accountColumn} = ?1 WHERE ${accountColumn} = ?2 AND ${characterColumn} = ?3`).bind(to, from, id),
    ),
    // a crafted piece the character carries is listed, set down and taken apart by its owner, so it goes with it
    db
      .prepare(
        `UPDATE products SET owner = CASE WHEN owner = ?2 THEN ?1 ELSE owner END,
        handed_to = CASE WHEN handed_to = ?2 THEN (CASE WHEN owner = ?2 THEN NULL ELSE ?1 END) ELSE handed_to END
        WHERE provenance IN (SELECT uid FROM item_uids WHERE char_id = ?3 AND state = 'held') AND (owner = ?2 OR handed_to = ?2)`,
      )
      .bind(to, from, id),
    ...TRANSFER_NAMES.map(([table, nameColumn, accountColumn, characterColumn, condition]) =>
      db
        .prepare(`UPDATE ${table} SET ${nameColumn} = ?1 WHERE ${accountColumn} = ?2 AND ${characterColumn} = ?3${condition ? ` AND ${condition}` : ''}`)
        .bind(displayName(target), to, id),
    ),
    db.prepare('UPDATE discord_links SET char_id = NULL WHERE player_id = ?1 AND char_id = ?2').bind(from, id),
  ];
}

/**
 * The account staff named: by its id first, then by its name. Every handle is also an id's shape, so a name passed as
 * both would only ever be looked up as an id. @param {any} db @param {unknown} said
 */
async function accountNamed(db, said) {
  if (typeof said !== 'string' || !said.trim()) return { error: 'no-player' };
  const byId = await findAccount(db, { target: said.trim() });
  return 'error' in byId ? findAccount(db, { name: said }) : byId;
}

/** The table a batch's failure names when a row would break a unique rule, or null. @param {unknown} failure */
const conflictTableOf = (failure) => /UNIQUE constraint failed: (\w+)\./.exec(String(/** @type {any} */ (failure)?.message ?? failure))?.[1] ?? null;

/**
 * THE TRANSFER DOOR - an Admin's alone. `{ id, to, seq, note, confirm }`: `to` the account's name or id, `seq` the
 * record staff looked at. Answers the preview, the transfer's result, or `{ error }` (staff.js STAFF_STATUS its status).
 * @param {any} ctx @param {any} env @param {string} path @param {any} body
 * @param {{ player: any, role: string }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
export async function staffCharacterTransfer(ctx, env, path, body, who, audit) {
  const { db, nowS } = ctx;
  if (who.role !== 'admin') {
    await audit('refused', null, { path, need: 'admin' }, { outcome: 'denied' }).run();
    return { error: 'staff-admin' };
  }
  if (path !== CHARACTER_TRANSFER_PATH) return { error: 'not-found' };
  const bucket = env?.SAVES ?? ctx.bucket ?? null;
  const character =
    typeof body.id === 'string' && REALM_ID_RE.test(body.id)
      ? await db.prepare('SELECT * FROM realm_characters WHERE id = ?1').bind(body.id).first()
      : null;
  if (!character) return typeof body.id === 'string' ? { error: 'no-realm-character' } : { error: 'body' };
  const target = await accountNamed(db, body.to);
  if ('error' in target) return target;
  const fromAccount = await db.prepare('SELECT * FROM players WHERE id = ?1').bind(character.player).first();
  const playing = !!character.lease && nowS - Number(character.lease_at ?? 0) < REALM_PLAYING_S;
  const named = { char: character.id, name: character.name, from: character.player, to: target.id };
  const refusals = await transferRefusals(db, character, target, nowS);

  if (body.confirm !== true) {
    const [moves, living] = await Promise.all([
      rowsToMove(db, character.player, character.id),
      db.prepare('SELECT COUNT(*) AS n FROM realm_characters WHERE player = ?1 AND dead_at IS NULL').bind(target.id).first(),
    ]);
    await audit('character-transfer-read', character.player, named, { onceIn: READ_ROW_S }).run();
    return {
      preview: true,
      character: { id: character.id, name: character.name, seq: character.seq, playing },
      from: { id: character.player, name: fromAccount ? displayName(fromAccount) : null },
      to: { id: target.id, name: displayName(target), characters: countOf(living), most: REALM_CHARACTERS_MAX },
      refusals,
      moves,
      total: Object.values(moves).reduce((sum, count) => sum + count, 0),
    };
  }

  const note = noteOf(body.note);
  const detail = { ...named, toName: displayName(target), note };
  /** A refusal's audit row, written 'failed' with its word, and the refusal handed back. */
  const refused = async (/** @type {string} */ error, /** @type {object} */ more = {}) => {
    await audit('character-transfer', character.player, { ...detail, error, ...more }, { outcome: 'failed' }).run();
    return { error, ...more };
  };
  if (!note) return refused('staff-note');
  if (refusals.length) return refused(refusals[0]);
  // the record staff looked at: a save landed since would move a character they did not see
  if (body.seq !== character.seq) return refused('seq');
  if (!bucket) return refused('no-storage');
  const copied = await copySaves(bucket, character, target.id);
  if ('error' in copied) return refused(copied.error);
  const copies = [...copied.keys.values()].filter((key) => key != null);
  let results;
  try {
    results = await db.batch([
      ...moveSteps(db, character, target, copied.keys, nowS),
      staffFinding(db, { ...character, player: target.id }, nowS, { act: 'transfer', by: who.player.handle, note, from: character.player, to: target.id }),
      // the act's audit row commits with it, so no transfer stands unwritten
      audit('character-transfer', character.player, detail),
    ]);
  } catch (failure) {
    // a batch can land and lose its answer: the row names the copy then, and the transfer stands
    const now = await db.prepare('SELECT player, obj, seq FROM realm_characters WHERE id = ?1').bind(character.id).first();
    if (now?.player !== target.id || now?.obj !== copied.keys.get(character.obj)) {
      await dropObjects(bucket, copies);
      const table = conflictTableOf(failure);
      if (table) return refused('transfer-conflict', { table });
      if (now?.player !== character.player || now?.obj !== character.obj || now?.seq !== character.seq) return refused('seq');
      // the row's own guard failed on something that changed since the refusals were read
      const late = (await transferRefusals(db, character, target, nowS))[0];
      if (late) return refused(late);
      throw failure;
    }
  }
  // the old saves, and any a lost write left in the old folder
  await dropCharacterObjects(bucket, character.player, character.id, [character.obj, character.prev, character.clean_obj]);
  /** @type {Record<string, number>} */
  const moved = {};
  results?.slice(2, 2 + TRANSFER_MOVES.length).forEach((result, index) => {
    const count = Number(result?.meta?.changes ?? 0);
    if (count > 0) moved[TRANSFER_MOVES[index][0]] = (moved[TRANSFER_MOVES[index][0]] ?? 0) + count;
  });
  // a home holding the old account's checkout can never commit it, so it lets the character go now
  const live = character.lease ? await tellServiceMove(ctx, env, character, character.seq + 1) : false;
  return { ok: true, character: character.id, from: character.player, to: target.id, toName: displayName(target), moved, playing, live };
}

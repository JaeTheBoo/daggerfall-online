// @ts-check
// A rerolling dungeon past the Bay stands for a UTC day on one roll, drawn here the first time anyone asks for it that
// day and kept, so every page and the game server lay the same dungeon from it. A roll holds only numbers
// (src/world/dungeon/dungeonDayRoll.js), so this service draws and checks it with no game files. The odds it is drawn
// by are staff's, a realm setting on the Settings tab (staffConfig.js), else the Bay's own mix.
import {
  DEFAULT_DAY_ODDS,
  dayOddsOf,
  dungeonDayOf,
  isLairDayRoll,
  isSpawnDayRoll,
  rollLairDay,
  rollSpawnDay,
} from '../../src/world/dungeon/dungeonDayRoll.js';
import { isSpawnWorldId, lairCellOfId } from '../../src/net/madeDungeonIds.js';
import { overRate } from './accounts.js';
import { DB_ROOT } from './service.js';

/** The door a page asks a day's rolls through. */
export const DUNGEON_DAY_ROUTES = Object.freeze(['/v1/dungeons/days']);

/** The most dungeons one ask names: with the day beside them, under the hundred values D1 binds to a statement. */
export const DUNGEON_DAYS_ASK_MAX = 64;

/** The days a roll is kept and can be read again. A quest or a save keeps its own roll, so an older row is unused. */
export const DUNGEON_DAYS_KEEP = 30;

/** The asks an account may make in an hour that draw new rolls: a walk across a province asks a few dozen. */
export const DUNGEON_ROLL_ASKS_MAX = 120;
/** The window DUNGEON_ROLL_ASKS_MAX is counted over. */
export const DUNGEON_ROLL_WINDOW_S = 60 * 60;

/** The key the odds are kept under in realm_config. */
const ODDS_KEY = 'dungeons';

/** How long an isolate keeps the odds it read: a change staff make is read within a minute everywhere. */
const ODDS_KEEP_MS = 60_000;
/** @type {WeakMap<object, { at: number, odds: import('../../src/world/dungeon/dungeonDayRoll.js').DayOdds }>} */
const keptOdds = new WeakMap();
/** The binding behind a request's counted database, which the odds are kept by. @param {any} db */
const keepKeyOf = (db) => (db && typeof db === 'object' ? (db[DB_ROOT] ?? db) : null);

/**
 * The odds in force: the ones staff saved, else the Bay's own mix. Kept by the isolate for a minute.
 * @param {any} db
 * @returns {Promise<import('../../src/world/dungeon/dungeonDayRoll.js').DayOdds>}
 */
export async function dungeonOdds(db) {
  const keepKey = keepKeyOf(db);
  const kept = keepKey ? keptOdds.get(keepKey) : null;
  if (kept && Date.now() - kept.at < ODDS_KEEP_MS) return kept.odds;
  const row = await db.prepare('SELECT value FROM realm_config WHERE key = ?').bind(ODDS_KEY).first();
  let saved = null;
  try {
    saved = dayOddsOf(JSON.parse(row?.value ?? 'null'));
  } catch {
    saved = null;
  }
  const odds = saved ?? DEFAULT_DAY_ODDS;
  if (keepKey) keptOdds.set(keepKey, { at: Date.now(), odds });
  return odds;
}

/**
 * Staff's odds saved: checked by dayOddsOf, kept under `by` (a handle) and read again at once here. Answers the odds
 * kept and the value they replaced (`was`, null when none stood), or null for odds no roll could be drawn by.
 * @param {any} db @param {unknown} value @param {number} nowS @param {string|null} by
 */
export async function setDungeonOdds(db, value, nowS, by) {
  const odds = dayOddsOf(value);
  if (!odds) return null;
  const was = await db.prepare('SELECT value FROM realm_config WHERE key = ?').bind(ODDS_KEY).first();
  await db
    .prepare(
      'INSERT INTO realm_config (key, value, at, by) VALUES (?, ?, ?, ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value, at = excluded.at, by = excluded.by',
    )
    .bind(ODDS_KEY, JSON.stringify(odds), nowS, by)
    .run();
  const keepKey = keepKeyOf(db);
  if (keepKey) keptOdds.delete(keepKey);
  return { config: odds, was: was?.value ?? null };
}

/** Whether a map id is a dungeon that rerolls: a lair past the Bay, or a spawned dungeon there. @param {number} id */
const isRerollingId = (id) => lairCellOfId(id) !== null || isSpawnWorldId(id);

/**
 * The ids an ask names, each once, or null for a body that names none, too many, or one that does not reroll.
 * @param {unknown} ids
 * @returns {?number[]}
 */
function askedIdsOf(ids) {
  if (!Array.isArray(ids) || ids.length === 0 || ids.length > DUNGEON_DAYS_ASK_MAX) return null;
  return ids.every((id) => typeof id === 'number' && isRerollingId(id)) ? [...new Set(ids)] : null;
}

/**
 * A draw in [0, 1) from the request's own random bytes.
 * @param {(bytes: Uint32Array) => unknown} fillRandom
 * @returns {() => number}
 */
const drawsFrom = (fillRandom) => () => {
  const word = new Uint32Array(1);
  fillRandom(word);
  return word[0] / 2 ** 32;
};

/**
 * A fresh roll for a dungeon by the odds: a lair's or a spawned dungeon's, as its id says.
 * @param {number} id @param {import('../../src/world/dungeon/dungeonDayRoll.js').DayOdds} odds @param {() => number} random
 */
const rollFor = (id, odds, random) => (lairCellOfId(id) !== null ? rollLairDay(odds, random) : rollSpawnDay(odds, random));

/**
 * A stored roll read back, or null for one its kind's check refuses.
 * @param {number} id @param {string} text
 */
function storedRollOf(id, text) {
  let roll = null;
  try {
    roll = JSON.parse(text);
  } catch {
    return null;
  }
  const isRoll = lairCellOfId(id) !== null ? isLairDayRoll(roll) : isSpawnDayRoll(roll);
  return isRoll ? roll : null;
}

/**
 * The statement that reads a day's rolls for the ids, the day first among its values.
 * @param {any} db @param {number} day @param {readonly number[]} ids
 */
const rowsStatement = (db, day, ids) =>
  db
    .prepare(`SELECT map_id, roll FROM dungeon_days WHERE day = ? AND map_id IN (${ids.map(() => '?').join(', ')})`)
    .bind(day, ...ids);

/**
 * Adds each row's roll the kind's check reads to `rolls`, by map id.
 * @param {Map<number, object>} rolls @param {any[] | undefined} rows
 */
function addRows(rolls, rows) {
  for (const row of rows ?? []) {
    const roll = storedRollOf(Number(row.map_id), String(row.roll));
    if (roll) rolls.set(Number(row.map_id), roll);
  }
}

/**
 * A day's rolls for the dungeons a page names in `ids`. Today's are drawn where none stands yet, and the first draw
 * kept is everyone's: two asks at once both read the one that was kept. An earlier day (`day`, within
 * DUNGEON_DAYS_KEEP) is only read. Answers `{ day, rolls }`, rolls keyed by map id, or `{ error }`: 'body' for ids or a
 * day it will not read, 'rate' past the account's draws for the hour.
 * @param {{ db: any, nowS: number, rand: (bytes: Uint32Array) => unknown }} ctx
 * @param {{ id: string }} player @param {any} body
 */
export async function dungeonDays(ctx, player, body) {
  const ids = askedIdsOf(body?.ids);
  const today = dungeonDayOf(ctx.nowS * 1000);
  const day = body?.day ?? today;
  if (!ids || !Number.isInteger(day) || day > today || day < today - DUNGEON_DAYS_KEEP) return { error: 'body' };
  /** @type {Map<number, object>} */
  const rolls = new Map();
  addRows(rolls, (await rowsStatement(ctx.db, day, ids).all())?.results);
  const missing = day === today ? ids.filter((id) => !rolls.has(id)) : [];
  if (missing.length) {
    if (await overRate(ctx, `dungeon-days:${player.id}`, DUNGEON_ROLL_ASKS_MAX, DUNGEON_ROLL_WINDOW_S))
      return { error: 'rate' };
    const odds = await dungeonOdds(ctx.db);
    const random = drawsFrom(ctx.rand);
    const inserts = missing.flatMap((id) => {
      const roll = rollFor(id, odds, random);
      if (!roll) return [];
      const insert = 'INSERT OR IGNORE INTO dungeon_days (map_id, day, roll, rolled_at) VALUES (?, ?, ?, ?)';
      return [ctx.db.prepare(insert).bind(id, day, JSON.stringify(roll), ctx.nowS)];
    });
    const answers = await ctx.db.batch([...inserts, rowsStatement(ctx.db, day, missing)]);
    addRows(rolls, answers.at(-1)?.results);
  }
  return { day, rolls: Object.fromEntries(rolls) };
}

/**
 * The hourly clock's sweep of the days past their keeping: its statement and the first day kept.
 * @param {number} nowS
 * @returns {[string, number]}
 */
export const dungeonDaysSweep = (nowS) => [
  'DELETE FROM dungeon_days WHERE rowid IN (SELECT rowid FROM dungeon_days WHERE day < ?1 LIMIT ?2)',
  dungeonDayOf(nowS * 1000) - DUNGEON_DAYS_KEEP,
];

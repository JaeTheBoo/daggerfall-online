// @ts-check
// The dungeons past the Bay that reroll stand for a UTC day on that day's rolls, the same for every page and the game
// server. The day's first ask keeps one row: a random secret and the odds in force. A dungeon's roll is drawn from a
// keyed hash of its map id under that secret, so the whole world's day is one row, and a roll told gives away no
// other's. A roll holds only numbers (src/world/dungeon/dungeonDayRoll.js), so no game files are needed here. The odds
// are staff's, a realm setting on the Settings tab (staffConfig.js), else the Bay's own mix.
import {
  DAY_ROLLS_ASK_MAX,
  DEFAULT_DAY_ODDS,
  dayOddsOf,
  dungeonDayOf,
  rollDayFor,
} from '../../src/world/dungeon/dungeonDayRoll.js';
import { isRerollingId } from '../../src/net/madeDungeonIds.js';
import { openGsDayRoll } from '../../src/net/gsDayRollLaw.js';
import { gsGrantAudienceOf } from '../../src/net/gsGrantLaw.js';
import { overAccountRate } from './accounts.js';
import { grantKeyOf } from './gsGrants.js';
import { DB_ROOT } from './service.js';

/** @typedef {import('../../src/world/dungeon/dungeonDayRoll.js').DayOdds} DayOdds */
/** @typedef {{ key: CryptoKey, odds: DayOdds }} DrawnDay what a day's rolls are worked out from */

/** The door a page asks a day's rolls through. */
export const DUNGEON_DAY_ROUTES = Object.freeze(['/v1/dungeons/days']);

/** The asks an account may make in an hour. The fastest journey crosses about 650 cells in one, an ask each. */
export const DUNGEON_DAY_ASKS_MAX = 1200;
/** The window DUNGEON_DAY_ASKS_MAX is counted over. */
export const DUNGEON_DAY_ASKS_WINDOW_S = 60 * 60;

/** The key the odds are kept under in realm_config. */
const ODDS_KEY = 'dungeons';

/** The bytes of a day's secret. */
const SECRET_BYTES = 32;
/** The numbers one dungeon's roll may take, one for each 32-bit word of its hash. A lair's takes six. */
const DRAWS_MAX = 8;
/** The span of a 32-bit word. */
const WORD_SPAN = 2 ** 32;

/** The days an isolate keeps ready: today's, and those that quests still hold. */
const READY_DAYS_MAX = 64;
/** @type {WeakMap<object, Map<number, DrawnDay>>} the days read so far, oldest first, by the database they came from */
const readyDays = new WeakMap();

const encoder = new TextEncoder();

/**
 * A JSON text's odds, or null for one no roll could be drawn by.
 * @param {unknown} text
 * @returns {?DayOdds}
 */
function oddsOfText(text) {
  try {
    return dayOddsOf(JSON.parse(String(text)));
  } catch {
    return null;
  }
}

/**
 * The odds the next day is drawn by: the ones staff saved, else the Bay's own mix.
 * @param {any} db
 * @returns {Promise<DayOdds>}
 */
export async function dungeonOdds(db) {
  const row = await db.prepare('SELECT value FROM realm_config WHERE key = ?').bind(ODDS_KEY).first();
  return oddsOfText(row?.value ?? 'null') ?? DEFAULT_DAY_ODDS;
}

/**
 * Staff's odds saved: checked by dayOddsOf and kept under `by` (a handle). A day already drawn keeps its own. Answers
 * the odds kept and the value they replaced (`was`, null when none stood), or null for odds no roll could be drawn by.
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
  return { config: odds, was: was?.value ?? null };
}

/**
 * The days this isolate keeps ready for a database. A request's counted database stands on its binding, which is the
 * same from one request to the next.
 * @param {any} db
 * @returns {Map<number, DrawnDay>}
 */
function readyDaysOf(db) {
  const root = db[DB_ROOT] ?? db;
  const days = readyDays.get(root) ?? new Map();
  readyDays.set(root, days);
  return days;
}

/** The statement that reads a day's row. @param {any} db @param {number} day */
const dayStatement = (db, day) => db.prepare('SELECT secret, odds FROM dungeon_days WHERE day = ?').bind(day);

/**
 * A day's row made ready to draw from, and kept ready: a row never changes. Null for no row, or odds this build cannot
 * draw by.
 * @param {{ db: any, subtle: SubtleCrypto }} ctx @param {number} day @param {{ secret: string, odds: string } | null | undefined} row
 * @returns {Promise<?DrawnDay>}
 */
async function readyDay(ctx, day, row) {
  const odds = row ? oddsOfText(row.odds) : null;
  if (!row || !odds) return null;
  const hmac = { name: 'HMAC', hash: 'SHA-256' };
  const key = await ctx.subtle.importKey('raw', encoder.encode(row.secret), hmac, false, ['sign']);
  const drawn = { key, odds };
  const days = readyDaysOf(ctx.db);
  days.set(day, drawn);
  while (days.size > READY_DAYS_MAX) days.delete(days.keys().next().value ?? day);
  return drawn;
}

/**
 * A day already drawn, or null.
 * @param {{ db: any, subtle: SubtleCrypto }} ctx @param {number} day
 * @returns {Promise<?DrawnDay>}
 */
async function drawnDay(ctx, day) {
  return readyDaysOf(ctx.db).get(day) ?? readyDay(ctx, day, await dayStatement(ctx.db, day).first());
}

/**
 * A day, drawn now if no ask has drawn it yet. Two asks at once both read the row that was kept.
 * @param {{ db: any, subtle: SubtleCrypto, nowS: number, rand: (bytes: Uint8Array) => unknown }} ctx @param {number} day
 * @returns {Promise<?DrawnDay>}
 */
async function drawDay(ctx, day) {
  const drawn = await drawnDay(ctx, day);
  if (drawn) return drawn;
  const bytes = new Uint8Array(SECRET_BYTES);
  ctx.rand(bytes);
  const secret = Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
  const insert = 'INSERT OR IGNORE INTO dungeon_days (day, secret, odds, drawn_at) VALUES (?, ?, ?, ?)';
  const odds = JSON.stringify(await dungeonOdds(ctx.db));
  const answers = await ctx.db.batch([
    ctx.db.prepare(insert).bind(day, secret, odds, ctx.nowS),
    dayStatement(ctx.db, day),
  ]);
  return readyDay(ctx, day, answers.at(-1)?.results?.[0]);
}

/**
 * A dungeon's roll on a drawn day. A past day's rooms are laid from it again, so a day kept must always draw the same:
 * a change to what a roll draws, or in what order, needs a way of its own beside this one.
 * @param {SubtleCrypto} subtle @param {DrawnDay} drawn @param {number} id
 */
async function rollOn(subtle, { key, odds }, id) {
  const words = new DataView(await subtle.sign('HMAC', key, encoder.encode(`dungeon:${id}`)));
  let taken = 0;
  return rollDayFor(id, odds, () => {
    if (taken === DRAWS_MAX) throw new RangeError(`a roll takes ${DRAWS_MAX} numbers at most`);
    const word = words.getUint32(taken * Uint32Array.BYTES_PER_ELEMENT);
    taken += 1;
    return word / WORD_SPAN;
  });
}

/**
 * The ids an ask names, each once, or null for a body that names none, too many, or one that does not reroll.
 * @param {unknown} ids
 * @returns {?number[]}
 */
function askedIdsOf(ids) {
  if (!Array.isArray(ids) || ids.length === 0 || ids.length > DAY_ROLLS_ASK_MAX) return null;
  return ids.every((id) => typeof id === 'number' && isRerollingId(id)) ? [...new Set(ids)] : null;
}

/**
 * Today's rolls for the dungeons a page names in `ids`. Answers `{ day, rolls }`, rolls keyed by map id, or `{ error }`:
 * 'body' for ids it will not read, 'rate' past the account's asks for the hour.
 * @param {{ db: any, subtle: SubtleCrypto, nowS: number, rand: (bytes: Uint8Array) => unknown }} ctx
 * @param {{ id: string }} player @param {any} body
 */
export async function dungeonDays(ctx, player, body) {
  const ids = askedIdsOf(body?.ids);
  if (!ids) return { error: 'body' };
  if (overAccountRate(`dungeon-days:${player.id}`, ctx.nowS, DUNGEON_DAY_ASKS_MAX, DUNGEON_DAY_ASKS_WINDOW_S))
    return { error: 'rate' };
  const day = dungeonDayOf(ctx.nowS * 1000);
  const drawn = await drawDay(ctx, day);
  if (!drawn) return { day, rolls: {} };
  const rolls = await Promise.all(ids.map((id) => rollOn(ctx.subtle, drawn, id)));
  return { day, rolls: Object.fromEntries(ids.map((id, index) => [id, rolls[index]])) };
}

/**
 * The game server's read of one dungeon's roll for a day (src/net/gsDayRollLaw.js), proven by its signature with its
 * grant key, never a session. It draws no day. Answers `{ day, roll }`, roll null for a day no page has asked about, or
 * `{ error }` (gsGrants.js GS_GRANT_STATUS).
 * @param {{ db: any, nowS: number, subtle: SubtleCrypto }} ctx @param {any} env @param {Uint8Array} bytes @param {unknown} sig
 */
export async function gsDungeonDay(ctx, env, bytes, sig) {
  const opened = await openGsDayRoll(bytes, sig, await grantKeyOf(env, ctx.subtle), {
    subtle: ctx.subtle,
    nowMs: ctx.nowS * 1000,
    audience: gsGrantAudienceOf(env),
  });
  if ('error' in opened) return opened;
  const drawn = await drawnDay(ctx, opened.day);
  return { day: opened.day, roll: drawn ? await rollOn(ctx.subtle, drawn, opened.id) : null };
}

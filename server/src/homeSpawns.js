// @ts-check
// A character's own gathering nodes, as its home keeps them (src/net/realm/spawnLaw.js). The road tells the home
// each map pixel the character stands in (homeSeats.js). The home rolls the pixels in reach and tells its page each
// roll in sight, with its seed. A page about to harvest asks a voucher for a roll it still sees, and the account
// service checks it. The ledger is kept in the home's storage as well as its memory, because the relay lets a quiet
// home sleep and wakes a new instance with empty memory. A woken home without it would refuse a voucher for every roll
// its page still shows.
import { spawnSharesOk, spawnSharesOf } from '../../src/net/toolGifts.js';
import { toolAskOk, toolWord } from '../../src/net/realm/toolWord.js';
import { homeToolGifts } from './homeTools.js';
import {
  newSpawnLedger, standSpawns, shownSpawns, shownRoll, spawnSeed, spawnVoucher, vouchAskOk,
  spawnPixelKey, spawnPixelOk, spawnWindowOk, SPAWN_ROLLS_MOST,
} from '../../src/net/realm/spawnLaw.js';

/** The least milliseconds between two log lines of one home's spent budget. */
const SPENT_LOG_MS = 60_000;
/** The home's storage key for its ledger. */
export const SPAWNS_KEY = 'home:spawns';

/**
 * What a home keeps of its spawns: the ledger, the seeds it worked out by roll, the list it last told its page, the
 * newest stand (so an older stand's slower seeds tell nothing), and when it last logged a spent budget.
 * @typedef {{ ledger: import('../../src/net/realm/spawnLaw.js').SpawnLedger, seeds: Map<string, number>, told: string, stand: number, spentLogged: number }} HomeSpawns
 */
/** Each home instance's spawns, as a promise: two asks at a wake read the storage once. @type {WeakMap<object, Promise<HomeSpawns>>} */
const kept = new WeakMap();

/**
 * The ledger a stored record holds, or null for a record out of shape. A roll out of shape is left out.
 * @param {any} record @returns {import('../../src/net/realm/spawnLaw.js').SpawnLedger | null}
 */
export function ledgerFromRecord(record) {
  if (!record || typeof record !== 'object' || !Array.isArray(record.rolls)) return null;
  const { at, budget, filled } = record;
  const budgetOk = Number.isSafeInteger(budget) && budget >= 0 && budget <= SPAWN_ROLLS_MOST;
  if ((at !== null && !spawnPixelOk(at)) || !budgetOk || !Number.isFinite(filled)) return null;
  /** @type {Map<string, import('../../src/net/realm/spawnLaw.js').SpawnRoll>} */
  const rolls = new Map();
  for (const roll of record.rolls) {
    if (!spawnPixelOk([roll?.x, roll?.y]) || !spawnWindowOk(roll.d, roll.w) || !Number.isFinite(roll.made)) continue;
    const shares = spawnSharesOk(roll.s) ? { s: [...roll.s] } : {};
    rolls.set(spawnPixelKey(roll.x, roll.y), { x: roll.x, y: roll.y, d: roll.d, w: roll.w, made: roll.made, ...shares });
  }
  return { at: at === null ? null : [at[0], at[1]], budget, filled, rolls };
}

/**
 * The ledger as the home's storage keeps it: its rolls as a list.
 * @param {import('../../src/net/realm/spawnLaw.js').SpawnLedger} ledger
 */
export const ledgerRecord = ({ at, budget, filled, rolls }) => ({ at, budget, filled, rolls: [...rolls.values()] });

/**
 * The spawns home `home` keeps: read from its storage at the first ask after a wake, else a new ledger.
 * @param {any} home @returns {Promise<HomeSpawns>}
 */
function spawnsOf(home) {
  let spawns = kept.get(home);
  if (!spawns) kept.set(home, (spawns = readSpawns(home)));
  return spawns;
}

/** The spawns read from home `home`'s storage. A failed read starts a new ledger. @param {any} home @returns {Promise<HomeSpawns>} */
async function readSpawns(home) {
  let ledger = null;
  try {
    ledger = ledgerFromRecord(await home.state.storage.get(SPAWNS_KEY));
  } catch (e) {
    console.log(`spawns: ${home.held?.id ?? '?'} ledger unread: ${e}`);
  }
  return { ledger: ledger ?? newSpawnLedger(Date.now()), seeds: new Map(), told: '', stand: 0, spentLogged: -Infinity };
}

/**
 * Write the ledger of `spawns` to home `home`'s storage. A failed write is logged: the memory still holds it.
 * @param {any} home @param {HomeSpawns} spawns
 */
async function keepLedger(home, spawns) {
  try {
    await home.state.storage.put(SPAWNS_KEY, ledgerRecord(spawns.ledger));
  } catch (e) {
    console.log(`spawns: ${home.held?.id ?? '?'} ledger unwritten: ${e}`);
  }
}

/** A roll's key among the seeds. @param {{ x: number, y: number, d: number, w: number }} roll */
const rollKey = ({ x, y, d, w }) => `${x},${y},${d},${w}`;
/** Whether socket `ws` said hello. @param {any} ws */
const saidHello = (ws) => Boolean(ws?.deserializeAttachment?.()?.hello);

/** What the equipped tools give a roll made now of Rare spawns (toolGifts.js spawnSharesOf). @param {any} home */
const sharesNow = (home) => spawnSharesOf((slot) => homeToolGifts(home, slot));

/**
 * The `spawns` frame for the rolls in sight: where the character stands and each roll as `[x, y, d, w, seed]`, with its
 * three Rare spawns after them where it has any. Null when a seed cannot be worked out, with no vault key.
 * @param {any} home @param {HomeSpawns} spawns
 */
async function spawnsFrame(home, spawns) {
  const ci = home.held?.id;
  if (typeof ci !== 'string') return null;
  /** @type {number[][]} */
  const rolls = [];
  for (const roll of shownSpawns(spawns.ledger)) {
    const key = rollKey(roll);
    let seed = spawns.seeds.get(key);
    if (seed === undefined) {
      const worked = await spawnSeed(home.env?.VAULT_KEY, ci, roll.x, roll.y, roll.d, roll.w);
      if (worked === null) return null;
      spawns.seeds.set(key, (seed = worked));
    }
    rolls.push([roll.x, roll.y, roll.d, roll.w, seed, ...(roll.s ?? [])]);
  }
  for (const key of spawns.seeds.keys()) {
    const [x, y, d, w] = key.split(',').map(Number);
    if (!shownRoll(spawns.ledger, x, y, d, w)) spawns.seeds.delete(key);
  }
  return { t: 'spawns', at: spawns.ledger.at, r: rolls };
}

/**
 * The road's word that the character stands in map pixel `at`: the rolls it brings into reach are made, and the
 * page hears the rolls in sight when they changed. A budget spent leaves pixels unrolled, logged at most once a minute.
 * Answers `{ ok, made }`, or `{ ok: true, held: false }` with no character held.
 * @param {any} home the Character @param {[number, number]} at
 */
export async function spawnStood(home, at) {
  // a home the road's ask woke has not read its held character yet
  await home._ready();
  if (!home.held?.id) return { ok: true, held: false };
  const spawns = await spawnsOf(home);
  const now = Date.now();
  const { ledger, made } = standSpawns(spawns.ledger, at, now, sharesNow(home));
  spawns.ledger = ledger;
  const stand = ++spawns.stand;
  await keepLedger(home, spawns);
  if (ledger.budget < 1 && now - spawns.spentLogged >= SPENT_LOG_MS) {
    spawns.spentLogged = now;
    console.log(`spawns: ${home.held.id} rolls spent at ${at[0]},${at[1]}`);
  }
  const frame = await spawnsFrame(home, spawns);
  if (!frame || stand !== spawns.stand) return { ok: true, made: made.length };
  const told = JSON.stringify(frame.r);
  if (told !== spawns.told) {
    spawns.told = told;
    home._tell(frame);
  }
  return { ok: true, made: made.length };
}

/**
 * A page's ask for its rolls in sight: at a boot, after a drop and at the day's turn. The home stands the character
 * again where it last heard it, so a lapsed day rolls anew, and answers this socket alone.
 * @param {any} home @param {any} ws
 */
export async function spawnsAsked(home, ws) {
  if (!saidHello(ws) || !home.held?.id) return;
  const spawns = await spawnsOf(home);
  const now = Date.now();
  const at = spawns.ledger.at;
  if (at) {
    spawns.ledger = standSpawns(spawns.ledger, at, now, sharesNow(home)).ledger;
    await keepLedger(home, spawns);
  }
  const frame = await spawnsFrame(home, spawns);
  if (frame) home._tellOne(ws, frame);
}

/**
 * A page's ask for a voucher of the roll `m` names (`q` its own number): `vouched { q, v }` while the page still sees
 * that roll, else `vouched { q, why }`: `hello`, `shape`, `gone` (no such roll in sight) or `key` (no vault key).
 * @param {any} home @param {any} ws @param {any} m
 */
export async function vouchAsked(home, ws, m) {
  const q = Number.isSafeInteger(m?.q) ? m.q : null;
  const no = (/** @type {string} */ why) => home._tellOne(ws, { t: 'vouched', q, why });
  const h = home.held;
  if (!saidHello(ws) || typeof h?.id !== 'string' || typeof h.player !== 'string') return no('hello');
  if (!vouchAskOk(m)) return no('shape');
  const { ledger } = await spawnsOf(home);
  const roll = shownRoll(ledger, m.x, m.y, m.d, m.w);
  if (!roll) {
    const standing = ledger.at ? ledger.at.join(',') : 'nowhere';
    console.log(`spawns: ${h.id} voucher refused (gone) for ${m.x},${m.y} half hour ${m.w}, standing at ${standing}`);
    return no('gone');
  }
  const v = await spawnVoucher(home.env?.VAULT_KEY, h.player, h.id, roll, Math.floor(Date.now() / 1000));
  if (!v) return no('key');
  home._tellOne(ws, { t: 'vouched', q, v });
}

/**
 * A page's ask for the home's word on the equipped tool of slot `m.s` (`q` its own number), for a harvest: `tooled { q, v }`,
 * or `tooled { q, why }`: `hello`, `shape`, `none` (no tool there gives a harvest anything) or `key` (no vault key).
 * @param {any} home @param {any} ws @param {any} m
 */
export async function toolAsked(home, ws, m) {
  const q = Number.isSafeInteger(m?.q) ? m.q : null;
  const no = (/** @type {string} */ why) => home._tellOne(ws, { t: 'tooled', q, why });
  const h = home.held;
  if (!saidHello(ws) || typeof h?.id !== 'string' || typeof h.player !== 'string') return no('hello');
  if (!toolAskOk(m)) return no('shape');
  if (!home.env?.VAULT_KEY) return no('key');
  const v = await toolWord(home.env.VAULT_KEY, h.player, h.id, m.s, homeToolGifts(home, m.s), Math.floor(Date.now() / 1000));
  return v ? home._tellOne(ws, { t: 'tooled', q, v }) : no('none');
}

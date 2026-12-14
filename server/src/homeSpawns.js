// @ts-check
// A character's own gathering nodes, as its home keeps them (src/net/realm/spawnLaw.js). The road tells the home
// each map pixel the character stands in (homeSeats.js). The home rolls the pixels in reach and tells its page each
// roll in sight, with its seed. A page about to harvest asks a voucher for a roll it still sees, and the account
// service checks it. The ledger lives in the home's memory: a home that forgot it rolls the same seeds again inside
// the half hour, so a restart or a new sign-in gains a character no early roll.
import {
  newSpawnLedger, standSpawns, shownSpawns, shownRoll, spawnSeed, spawnVoucher, vouchAskOk,
} from '../../src/net/realm/spawnLaw.js';

/** The least milliseconds between two log lines of one home's spent budget. */
const SPENT_LOG_MS = 60_000;

/**
 * What a home keeps of its spawns: the ledger, the seeds it worked out by roll, the list it last told its page, the
 * newest stand (so an older stand's slower seeds tell nothing), and when it last logged a spent budget.
 * @typedef {{ ledger: import('../../src/net/realm/spawnLaw.js').SpawnLedger, seeds: Map<string, number>, told: string, stand: number, spentLogged: number }} HomeSpawns
 */
/** @type {WeakMap<object, HomeSpawns>} */
const kept = new WeakMap();

/** The spawns home `home` keeps, made at first ask. @param {object} home @param {number} now @returns {HomeSpawns} */
function spawnsOf(home, now) {
  let spawns = kept.get(home);
  if (!spawns) kept.set(home, (spawns = { ledger: newSpawnLedger(now), seeds: new Map(), told: '', stand: 0, spentLogged: -Infinity }));
  return spawns;
}

/** A roll's key among the seeds. @param {{ x: number, y: number, d: number, w: number }} roll */
const rollKey = ({ x, y, d, w }) => `${x},${y},${d},${w}`;
/** Whether socket `ws` said hello. @param {any} ws */
const saidHello = (ws) => Boolean(ws?.deserializeAttachment?.()?.hello);

/**
 * The `spawns` frame for the rolls in sight: where the character stands and each roll as `[x, y, d, w, seed]`. Null
 * when a seed cannot be worked out, with no vault key.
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
    rolls.push([roll.x, roll.y, roll.d, roll.w, seed]);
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
  if (!home.held?.id) return { ok: true, held: false };
  const now = Date.now();
  const spawns = spawnsOf(home, now);
  const { ledger, made } = standSpawns(spawns.ledger, at, now);
  spawns.ledger = ledger;
  const stand = ++spawns.stand;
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
  const now = Date.now();
  const spawns = spawnsOf(home, now);
  const at = spawns.ledger.at;
  if (at) spawns.ledger = standSpawns(spawns.ledger, at, now).ledger;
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
  const spawns = kept.get(home);
  const roll = spawns ? shownRoll(spawns.ledger, m.x, m.y, m.d, m.w) : null;
  if (!roll) return no('gone');
  const v = await spawnVoucher(home.env?.VAULT_KEY, h.player, h.id, roll, Math.floor(Date.now() / 1000));
  if (!v) return no('key');
  home._tellOne(ws, { t: 'vouched', q, v });
}

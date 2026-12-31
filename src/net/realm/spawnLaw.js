// @ts-check
// The law of a character's own gathering nodes. Its home hears the map pixel the character stands in and keeps a
// ledger of rolls: each pixel within SPAWN_REACH_PX holds one, made on a UTC day in one of its half hours. A pixel
// back in reach rolls again only once its last roll is a half hour old, so stepping out and back never rerolls, and
// standing still never refills. The page sees each roll within SPAWN_SHOWN_PX. A roll's seed is a signature, so no
// page knows a roll's nodes before its home makes it. A budget that fills at a rider's pace bounds new rolls, so poses
// that leap the map roll no faster. Pure, but for the signatures.
import { worldPixelOk } from '../wire.js';
import { spawnSharesOk } from '../toolGifts.js';
import { sameSig, vaultSigned, vaultSignedBytes } from './vaultSigning.js';

/** How many pixels from the character's own a pixel rolls nodes: its own and the 8 around it. */
export const SPAWN_REACH_PX = 1;
/** How many pixels from the character's own a roll is still shown. One pixel of slack, so a body that crosses a
 *  border back and forth loses no node. */
export const SPAWN_SHOWN_PX = 2;
/** A half hour in milliseconds: the wait before a pixel rolls again, and the window a seed is keyed by. Being one
 *  length, a pixel's new roll always falls in a later window than its last, so it has a new seed. */
export const SPAWN_HALF_HOUR_MS = 1_800_000;
/** A UTC day in milliseconds. */
const DAY_MS = 86_400_000;
/** The half hours of a day. */
export const SPAWN_WINDOWS = DAY_MS / SPAWN_HALF_HOUR_MS;
/** The most rolls the budget holds: five landings' worth of 3 x 3 pixels, for a journey, a portal or a boot. */
export const SPAWN_ROLLS_MOST = 45;
/** Milliseconds for one roll to come back into the budget. A wing's 60 m/s crosses an 819 m pixel in about 14 s,
 *  and each crossing brings up to 5 new pixels into reach. */
export const SPAWN_ROLL_MS = 3_000;
/** How many seconds before a harvest's time its voucher may have been signed, and after it for clock skew. */
export const SPAWN_VOUCH_LIFE_S = 300;
export const SPAWN_VOUCH_SKEW_S = 60;
/** The words that keep the spawns' key apart from every other use of the vault's key. */
export const SPAWN_WORDS = 'dfo node spawns';

/** One roll: pixel `x`, `y`, made on UTC day `d` in its half hour `w`, at `made` milliseconds. `s` is what the tools
 *  equipped then gave it of Rare spawns (toolGifts.js spawnSharesOf), and is left out where they gave none.
 *  @typedef {{ x: number, y: number, d: number, w: number, made: number, s?: number[] }} SpawnRoll */
/** A home's ledger: where the character last stood (`at`), its budget of rolls as at `filled`, its rolls by pixel.
 *  @typedef {{ at: [number, number] | null, budget: number, filled: number, rolls: Map<string, SpawnRoll> }} SpawnLedger */

/** The ledger a home starts with: nothing rolled, a full budget. @param {number} now @returns {SpawnLedger} */
export const newSpawnLedger = (now) => ({ at: null, budget: SPAWN_ROLLS_MOST, filled: now, rolls: new Map() });

/** The UTC day and its half hour at `ms`. @param {number} ms */
export function spawnWindowOf(ms) {
  const d = Math.floor(ms / DAY_MS);
  return { d, w: Math.floor((ms - d * DAY_MS) / SPAWN_HALF_HOUR_MS) };
}

/** A pixel's key in the ledger. @param {number} x @param {number} y */
export const spawnPixelKey = (x, y) => `${x},${y}`;

/** How many pixels apart two pixels are, counting a diagonal step as one. @param {ArrayLike<number>} a @param {ArrayLike<number>} b */
export const spawnApart = (a, b) => Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]));

/** Whether `v` is a map pixel as a pair. @param {unknown} v @returns {v is [number, number]} */
export const spawnPixelOk = (v) => Array.isArray(v) && v.length === 2 && worldPixelOk(v[0]) && worldPixelOk(v[1]);

/** The pixels in reach of `at`, its own first, then the nearer ones. @param {[number, number]} at */
function reachOf(at) {
  /** @type {[number, number][]} */
  const out = [];
  for (let dy = -SPAWN_REACH_PX; dy <= SPAWN_REACH_PX; dy++)
    for (let dx = -SPAWN_REACH_PX; dx <= SPAWN_REACH_PX; dx++) out.push([at[0] + dx, at[1] + dy]);
  return out.sort((a, b) => Math.hypot(a[0] - at[0], a[1] - at[1]) - Math.hypot(b[0] - at[0], b[1] - at[1]));
}

/** The budget of `ledger` at `now`, filled for the time since it was counted. @param {SpawnLedger} ledger @param {number} now */
function budgetAt(ledger, now) {
  const back = Math.max(0, Math.floor((now - ledger.filled) / SPAWN_ROLL_MS));
  const budget = Math.min(SPAWN_ROLLS_MOST, ledger.budget + back);
  return { budget, filled: budget === SPAWN_ROLLS_MOST ? now : ledger.filled + back * SPAWN_ROLL_MS };
}

/**
 * The ledger once the character stands in pixel `at` at `now`, and the rolls made for it. A roll of an earlier day has
 * lapsed. A roll out of sight and a half hour old is forgotten: its pixel rolls again when it comes back into reach.
 * A pixel in reach keeps its roll when it was in reach at the last stand too, or when the roll is under a half hour
 * old; else it rolls, while the budget holds one. @param {SpawnLedger} ledger @param {[number, number]} at @param {number} now
 * @param {number[] | null} [shares] what the equipped tools give a new roll of Rare spawns
 * @returns {{ ledger: SpawnLedger, made: SpawnRoll[] }}
 */
export function standSpawns(ledger, at, now, shares = null) {
  const { d, w } = spawnWindowOf(now);
  let { budget, filled } = budgetAt(ledger, now);
  /** @type {Map<string, SpawnRoll>} */
  const rolls = new Map();
  for (const [key, roll] of ledger.rolls) {
    const young = now - roll.made < SPAWN_HALF_HOUR_MS;
    if (roll.d === d && (young || spawnApart([roll.x, roll.y], at) <= SPAWN_SHOWN_PX)) rolls.set(key, roll);
  }
  /** @type {SpawnRoll[]} */
  const made = [];
  for (const [x, y] of reachOf(at)) {
    if (!worldPixelOk(x) || !worldPixelOk(y)) continue;
    const key = spawnPixelKey(x, y);
    const roll = rolls.get(key);
    const stayed = ledger.at !== null && spawnApart([x, y], ledger.at) <= SPAWN_REACH_PX;
    if (roll && (stayed || now - roll.made < SPAWN_HALF_HOUR_MS)) continue;
    if (budget < 1) continue;
    budget -= 1;
    const fresh = { x, y, d, w, made: now, ...(shares ? { s: shares } : {}) };
    rolls.set(key, fresh);
    made.push(fresh);
  }
  return { ledger: { at: [at[0], at[1]], budget, filled, rolls }, made };
}

/** The rolls of `ledger` the page sees: those within SPAWN_SHOWN_PX of where the character stands, in a fixed order.
 *  @param {SpawnLedger} ledger @returns {SpawnRoll[]} */
export function shownSpawns(ledger) {
  const at = ledger.at;
  if (!at) return [];
  return [...ledger.rolls.values()]
    .filter((roll) => spawnApart([roll.x, roll.y], at) <= SPAWN_SHOWN_PX)
    .sort((a, b) => a.y - b.y || a.x - b.x);
}

/** The roll of pixel `x`, `y` made on day `d` in half hour `w`, when the page still sees it, else null.
 *  @param {SpawnLedger} ledger @param {number} x @param {number} y @param {number} d @param {number} w */
export function shownRoll(ledger, x, y, d, w) {
  const roll = ledger.rolls.get(spawnPixelKey(x, y));
  if (!roll || roll.d !== d || roll.w !== w || !ledger.at) return null;
  return spawnApart([x, y], ledger.at) <= SPAWN_SHOWN_PX ? roll : null;
}

/** Whether `d` and `w` name a day and one of its half hours. @param {unknown} d @param {unknown} w */
export const spawnWindowOk = (d, w) =>
  Number.isSafeInteger(d) &&
  /** @type {number} */ (d) >= 0 &&
  Number.isSafeInteger(w) &&
  /** @type {number} */ (w) >= 0 &&
  /** @type {number} */ (w) < SPAWN_WINDOWS;

/**
 * The seed of a roll: the first four bytes of the spawns' signature of character `ci`, the pixel, the day and the half
 * hour, as a whole number in [0, 2^32). Null with no vault key.
 * @param {unknown} vault @param {string} ci @param {number} x @param {number} y @param {number} d @param {number} w
 */
export async function spawnSeed(vault, ci, x, y, d, w) {
  const bytes = await vaultSignedBytes(vault, SPAWN_WORDS, `seed:${ci}:${x}:${y}:${d}:${w}`);
  return bytes ? ((bytes[0] << 24) | (bytes[1] << 16) | (bytes[2] << 8) | bytes[3]) >>> 0 : null;
}

/** A roll's Rare spawns as a voucher writes them: `10-0-5`, or nothing. @param {number[] | undefined} shares @param {string} before */
const sharesText = (shares, before) => (shares ? `${before}${shares.join('-')}` : '');
/** A voucher's text as it is signed. @param {string} player @param {string} ci
 *  @param {{ x: number, y: number, d: number, w: number, s?: number[] }} roll @param {number} t */
const vouchText = (player, ci, { x, y, d, w, s }, t) =>
  `vouch:${player}:${ci}:${x}:${y}:${d}:${w}:${t}${sharesText(s, ':')}`;
/** A voucher on the wire: the pixel, the day, the half hour, the second it was signed, the roll's Rare spawns where it
 *  has any, and the signature. */
const VOUCHER_RE =
  /^(-?\d{1,5})\.(-?\d{1,5})\.(\d{1,6})\.(\d{1,2})\.(\d{1,12})(?:\.(\d{1,2}-\d{1,2}-\d{1,2}))?\.([0-9a-f]{64})$/;
/** The longest voucher a harvest carries. */
export const SPAWN_VOUCHER_MAX = 120;

/**
 * The home's voucher that character `ci` of account `player` stood near the roll `roll` at second `t`, or null with no
 * vault key. @param {unknown} vault @param {string} player @param {string} ci
 * @param {{ x: number, y: number, d: number, w: number, s?: number[] }} roll @param {number} t
 */
export async function spawnVoucher(vault, player, ci, roll, t) {
  const sig = await vaultSigned(vault, SPAWN_WORDS, vouchText(player, ci, roll, t));
  return sig ? `${roll.x}.${roll.y}.${roll.d}.${roll.w}.${t}${sharesText(roll.s, '.')}.${sig}` : null;
}

/**
 * Voucher `v`'s roll and second when its signature is the home's for character `ci` of account `player`, else null.
 * @param {unknown} vault @param {string} player @param {string} ci @param {unknown} v
 * @returns {Promise<{ x: number, y: number, d: number, w: number, t: number, s?: number[] } | null>}
 */
export async function spawnVoucherTrue(vault, player, ci, v) {
  if (typeof v !== 'string' || v.length > SPAWN_VOUCHER_MAX) return null;
  const m = VOUCHER_RE.exec(v);
  if (!m) return null;
  const [x, y, d, w, t] = [1, 2, 3, 4, 5].map((i) => Number(m[i]));
  const s = m[6]?.split('-').map(Number);
  if (!worldPixelOk(x) || !worldPixelOk(y) || !spawnWindowOk(d, w) || (s && !spawnSharesOk(s))) return null;
  const roll = { x, y, d, w, ...(s ? { s } : {}) };
  const want = await vaultSigned(vault, SPAWN_WORDS, vouchText(player, ci, roll, t));
  return want && sameSig(want, m[7]) ? { ...roll, t } : null;
}

/** Whether a voucher signed at second `t` stands for a harvest made at second `at`. @param {number} t @param {number} at */
export const spawnVoucherFresh = (t, at) => t >= at - SPAWN_VOUCH_LIFE_S && t <= at + SPAWN_VOUCH_SKEW_S;

/** Whether `m` is a page's ask for a voucher: its pixel, day, half hour and its own number `q`. @param {any} m */
export const vouchAskOk = (m) =>
  Number.isSafeInteger(m?.q) && worldPixelOk(m.x) && worldPixelOk(m.y) && spawnWindowOk(m.d, m.w);

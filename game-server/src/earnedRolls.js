// @ts-check
// A reward the game server's own kills earned, judged and rolled on a judge's thread: a board's bounty and a hunter's
// mark (src/net/realm/spoilBook.js SPOIL_EARNED). The home hands the id the page names, what the page says of it, and
// the kills the game server told it and no reward spent. The board's own law decides what the id is worth and which
// beast it names, the kills decide whether it was earned, and the board's own mint makes the piece. Answers the list
// the page shows and the home pays, the id it is spent once by, and which kills it spent.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { parseBountyId, bountyPosting, bountyGold, bountySlotKey, dungeonSlotsFor } from '../../src/systems/bounty/bountyBoard.js';
import { bountyLandWild } from '../../src/systems/bounty/bountyQuarry.js';
import { faunaBandAt } from '../../src/systems/tamrielFauna.js';
import { mintBountyItem } from '../../src/systems/bounty/bountyReward.js';
import { huntGameDayAt, huntWeekAt, parseHuntMarkId, huntMarkOf, huntMarkGold, HUNT_MARK_NAMES, HUNT_LEVEL_AHEAD } from '../../src/net/huntLaw.js';
import { seatWeekStartMs } from '../../src/net/townSeatLaw.js';
import { mintTrophy } from '../../src/systems/hunt/trophies.js';
import { SPOIL_ROLL_KIND, SPOIL_EARNED, SPOIL_LEVEL_MOST, SPOIL_KILL_ROWS_MAX, SPOIL_KILL_MARK } from '../../src/net/realm/spoilBook.js';
import { EARNED_DAYS_BACK, EARNED_DAYS_AHEAD, killDayAt } from '../../src/net/realm/spoilKills.js';
import { tamrielReady } from './serverTamriel.js';
import { asOnlinePage } from './lootRolls.js';

const SHAPE = Object.freeze({ ok: false, why: 'shape' });
const FAILED = Object.freeze({ ok: false, why: 'error' });
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const whole = (/** @type {unknown} */ v, /** @type {number} */ lo, /** @type {number} */ hi) => Number.isInteger(v) && /** @type {number} */ (v) >= lo && /** @type {number} */ (v) <= hi;

/** How many game days back a bounty's posting may stand: its own day, a day held, a mate's share a day older. */
export const BOUNTY_DAYS_BACK = EARNED_DAYS_BACK;
/** How long a reward's roll stays open to be taken, seconds. */
export const EARNED_OPEN_S = 86_400;

/** A stream of [0, 1) off a 32-bit seed (mulberry32). @param {number} seed */
function rollsOf(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/**
 * The land's own wild about a town (bountyQuarry.js), as the page's board reads it off its composed maps: unset where
 * the thread has no maps, and the board's ladder answers, as on a page with none.
 * @type {((px: number, py: number) => Array<[number, number]> | null) | null}
 */
let wildAt = null;
/** @type {{ arena2: string, climate: (x: number, y: number) => number, region: (x: number, y: number) => number } | null} */
let ground = null;
/** The region a board's town pixel stands in, as the page's board reads it (world.js regionAt), or unset with no maps.
 *  @type {((px: number, py: number) => number) | null} */
let regionAt = null;
/**
 * The thread's maps for a board's beasts, handed over before they are composed: read composed later, as the page
 * reads them, and their own climate and regions kept for the continent's fit and provinces (serverTamriel.js).
 * @param {{ maps: any }} files @param {string} arena2
 */
export function earnedGround(files, arena2) {
  ground = { arena2, climate: files.maps.getClimateIndex.bind(files.maps), region: files.maps.getRegionIndexAt.bind(files.maps) };
  regionAt = (x, y) => files.maps.getRegionIndexAt(x, y);
  wildAt = bountyLandWild({ getClimateIndex: (x, y) => files.maps.getClimateIndex(x, y), getFaunaBand: faunaBandAt });
}
/** The continent past the Bay installed for this thread, so a board there names the page's beasts. */
export async function earnedGroundReady() {
  const g = ground;
  if (!g) return false;
  return tamrielReady({ maps: { getClimateIndex: g.climate, getRegionIndexAt: g.region }, bytes: (name) => new Uint8Array(readFileSync(join(g.arena2, name))) });
}

/**
 * The kills of `rows` that `fits` answers, spent up to `n` in their order: `[row, count]` pairs, none where no kill
 * fits. @param {any[]} rows @param {(k: any) => boolean} fits @param {number} n
 */
function spendOf(rows, fits, n) {
  /** @type {[number, number][]} */
  const out = [];
  let need = Math.max(1, n);
  for (const [i, k] of rows.entries()) {
    if (need <= 0 || !fits(k)) continue;
    const take = Math.min(k[3], need);
    out.push([i, take]);
    need -= take;
  }
  return out;
}

/**
 * A board's bounty: its posting rebuilt from the id at the board's own law over the land's own wild, the open
 * ground's and, for a slot that may lie underground, a dungeon's. The page names which (`u`), its pack's size (`n`)
 * and its purse (`g`); the size must be the one the id gives, and the purse is paid no higher than the posting's at
 * its strongest beast. Earned by kills of the posting's own beast, not stood as a mark, from the day before the
 * posting's on: at least one, as many as the pack spent. @param {any} m
 */
function bountyEarned(m) {
  const b = parseBountyId(m.t.r);
  if (!b) return SHAPE;
  const today = huntGameDayAt(m.t.now * 1000);
  if (b.day > today + 1 || b.day < today - BOUNTY_DAYS_BACK) return { ok: false, why: 'lapsed' };
  if (b.level > m.lv) return { ok: false, why: 'level' };
  const w = m.t.w ?? {};
  const under = w.u === 1;
  const here = { day: b.day, px: b.px, py: b.py, slot: b.slot, level: b.level };
  const wild = wildAt?.(b.px, b.py) ?? null;
  const posting = under
    ? dungeonSlotsFor(2).includes(b.slot) ? bountyPosting({ ...here, sites: [], dungeons: [{ px: b.px, py: b.py, name: '' }, { px: b.px, py: b.py, name: '' }], wild }) : null
    : bountyPosting({ ...here, sites: [[b.px, b.py]], wild });
  if (!posting || (w.n !== undefined && w.n !== posting.count)) return { ok: false, why: 'terms' };
  const most = bountyGold(b.level, posting.count, 0, under, [0]);
  const gold = Math.min(most, whole(w.g, 1, most) ? w.g : most);
  const beast = posting.mobileType;
  const spent = spendOf(m.t.k, (k) => k[0] === beast && (k[1] & SPOIL_KILL_MARK) === 0 && k[2] >= b.day - EARNED_DAYS_AHEAD, posting.count);
  const item = mintBountyItem(b.level, { rolls: rollsOf(m.c) });
  return {
    ok: true,
    s: `b.${bountySlotKey(b.day, b.px, b.py, b.slot)}`,
    // the board's region, whose law a contract finished betters (standing.js rewardContract)
    ...(regionAt ? { rg: regionAt(b.px, b.py) } : {}),
    e: m.t.now + EARNED_OPEN_S,
    sp: spent,
    ls: [{ kind: 'gold', gold }, ...(item ? [{ kind: 'item', item }] : [])],
  };
}

/**
 * The week's named beast: the mark the id names at its week and level, its purse and its mounted trophy. Earned by a
 * kill of that beast stood as a mark since its week began. One a week a character. @param {any} m
 */
function markEarned(m) {
  const k = parseHuntMarkId(m.t.r);
  if (!k) return SHAPE;
  const week = huntWeekAt(m.t.now * 1000);
  if (k.week !== week && k.week !== week - 1) return { ok: false, why: 'lapsed' };
  if (k.level > m.lv + HUNT_LEVEL_AHEAD) return { ok: false, why: 'level' };
  const { foe, name } = huntMarkOf(k.week, k.level);
  const trophy = mintTrophy(foe, { nameIndex: HUNT_MARK_NAMES.indexOf(name) });
  const from = killDayAt(seatWeekStartMs(k.week));
  const spent = spendOf(m.t.k, (x) => x[0] === foe && (x[1] & SPOIL_KILL_MARK) !== 0 && x[2] >= from, 1);
  return {
    ok: true,
    s: `m.${k.week}`,
    e: m.t.now + 8 * EARNED_OPEN_S,
    sp: spent,
    ls: [{ kind: 'gold', gold: huntMarkGold(k.level) }, ...(trophy ? [{ kind: 'item', item: trophy }] : [])],
  };
}

const EARNED = Object.freeze({ bounty: bountyEarned, mark: markEarned });

const killOk = (/** @type {unknown} */ k) => Array.isArray(k) && k.length === 4 && k.every((v) => whole(v, 0, Number.MAX_SAFE_INTEGER));
/** Whether `m` asks an earned reward: the pool, a seed, the home's level, the id, the page's word and the kills. @param {any} m */
const askOk = (m) =>
  record(m) &&
  SPOIL_EARNED.includes(m.p) &&
  whole(m.c, 0, 0xffffffff) &&
  whole(m.lv, 1, SPOIL_LEVEL_MOST) &&
  record(m.t) &&
  typeof m.t.r === 'string' &&
  m.t.r.length <= 64 &&
  whole(m.t.now, 0, 2 ** 40) &&
  (m.t.w === undefined || record(m.t.w)) &&
  Array.isArray(m.t.k) &&
  m.t.k.length <= SPOIL_KILL_ROWS_MAX &&
  m.t.k.every(killOk);

/**
 * The answer to an earned reward's body, as the judge answers an act: the list, its id and what it spent where the id
 * stands, with `sp` empty where no kill earned it; else a refusal. @param {any} m
 */
export function earnedRolledBody(m) {
  if (!askOk(m)) return { status: 400, body: SHAPE, k: SPOIL_ROLL_KIND, id: '-' };
  try {
    const out = asOnlinePage(() => /** @type {any} */ (EARNED)[m.p](m));
    const body = out.ok ? { ...out, sp: out.sp, ls: JSON.parse(JSON.stringify(out.ls)) } : out;
    return { status: 200, body, k: SPOIL_ROLL_KIND, id: '-' };
  } catch (e) {
    return { status: 500, body: FAILED, k: SPOIL_ROLL_KIND, id: '-', note: /** @type {any} */ (e)?.name ?? 'Error' };
  }
}

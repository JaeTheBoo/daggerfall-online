// @ts-check
// FRONTS (bible/03-World/World-Wide.md FRONTS): the Bay stands its events every game day. Past it, two of the nine
// provinces stir each game day, and only they stand a gate, raids, stars and a new Abyss Dungeon. Each province stirs
// twice a nine-day cycle, four or five days apart, in an order the cycle's number shuffles, never two days running, so a
// province's turn moves round the real clock and every machine knows the days ahead with no data. Fewer provinces at once
// keep the events from being overdone while players can still plan routes to them.
// Imports nothing: the relay's and the account service's graphs stay flat. Not a DFU member - DFU has no shared events.

/** The provinces that take turns (net/wire.js SITE_EVENT_LANES less the Bay's - pinned equal); no other lane is a front. */
export const FRONT_PROVINCES = Object.freeze([1, 2, 3, 4, 5, 6, 7, 8, 9]);
/** The provinces stirred a game day. */
export const FRONT_PER_DAY = 2;
/** How many times each province stirs in a cycle. */
export const FRONT_TURNS = 2;
/** The days in which every province stirs FRONT_TURNS times. */
export const FRONT_CYCLE_DAYS = (FRONT_PROVINCES.length * FRONT_TURNS) / FRONT_PER_DAY;
/** How many slots of the cycle's order on a day's second province stands: a slot's province stirs on the slot's own day
 *  and this many days before it, round the cycle - four or five days apart, never two running. */
export const FRONT_PARTNER = 4;
/** Classic minutes in a game day (gameDate.js MINUTES_PER_DAY - pinned equal). The front's day is the shared clock's. */
export const FRONT_DAY_MINUTES = 1440;
/** The one salt every machine shuffles a cycle with. Changing it moves every province's turn. */
export const FRONT_SALT = 0x46524f4e;

/** mulberry32 (systems/wind/wind.js seededRng's), off a cycle's number and the salt. */
function cycleRandom(c) {
  let a = (Math.imul(c, 0x9e3779b1) ^ FRONT_SALT) >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
/** A cycle's shuffle as drawn, before the turn law: Fisher-Yates over FRONT_PROVINCES. */
function drawnOrder(c) {
  const out = [...FRONT_PROVINCES],
    random = cycleRandom(c);
  for (let i = out.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1));
    [out[i], out[j]] = [out[j], out[i]];
  }
  return out;
}
/** The slots of a cycle's order that day `d` of it stands: its own and its partner's. */
const daySlots = (d) => [d, (d + FRONT_PARTNER) % FRONT_PROVINCES.length];
/** A cycle's order of slots. A province on the cycle before's last day is swapped out of the first day's slots for one
 *  that stands neither the first day nor the last, so none stirs two days running; the last day's slots are never
 *  moved, so this reads the cycle before's draw alone. */
function cycleOrder(c) {
  const out = drawnOrder(c);
  if (c <= 0) return out;
  const before = drawnOrder(c - 1),
    lastDay = FRONT_CYCLE_DAYS - 1,
    last = daySlots(lastDay).map((slot) => before[slot]);
  const fixed = new Set([...daySlots(0), ...daySlots(lastDay)]);
  for (const slot of daySlots(0)) {
    if (!last.includes(out[slot])) continue;
    const swap = out.findIndex((province, other) => !fixed.has(other) && !last.includes(province));
    [out[slot], out[swap]] = [out[swap], out[slot]];
  }
  return out;
}
/** The cycles' orders made once - a frame asks for a day's fronts many times. */
const _orders = new Map();
const ORDERS_KEPT = 8;
function orderOf(c) {
  let o = _orders.get(c);
  if (o) return o;
  o = Object.freeze(cycleOrder(c));
  if (_orders.size >= ORDERS_KEPT) _orders.delete(_orders.keys().next().value);
  _orders.set(c, o);
  return o;
}

/**
 * THE DAY'S FRONTS: the provinces (lanes) stirred on game day `day`, ascending - none for a day that is no whole day.
 * @param {number} day the shared clock's game day @returns {ReadonlyArray<number>}
 */
export function frontLanes(day) {
  if (!Number.isSafeInteger(day) || day < 0) return Object.freeze([]);
  const order = orderOf(Math.floor(day / FRONT_CYCLE_DAYS));
  return Object.freeze(
    daySlots(day % FRONT_CYCLE_DAYS)
      .map((slot) => order[slot])
      .sort((a, b) => a - b),
  );
}
/** Does lane `lane` stand its events on game day `day`? Every lane outside the fronts does; a province on its turn. */
export const frontStands = (day, lane) => !FRONT_PROVINCES.includes(lane) || frontLanes(day).includes(lane);
/** The game day a classic minute of the shared clock stands in. @param {number} minute */
export const frontDayOfMinute = (minute) => Math.floor(minute / FRONT_DAY_MINUTES);
/** The first game day from `day` on that lane `lane` stands its events (`day` itself for a lane outside the fronts). A
 *  province's turn is at most two cycles away. @param {number} day @param {number} lane */
export function frontNextDay(day, lane) {
  if (!Number.isSafeInteger(day) || day < 0) return day;
  for (let d = day; d < day + 2 * FRONT_CYCLE_DAYS; d++) if (frontStands(d, lane)) return d;
  return day;
}

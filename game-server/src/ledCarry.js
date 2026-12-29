// A seat's led foes and their bodies, carried to the next room the character stands in. A cell of the open world is
// a room of its own, so a player who walks over a cell's edge leaves one room and joins the next. Its foes went with
// the room: the one at its heels was built again whole, and the body behind it lost its list. Here they ride the
// character's carries (seatEvents.js), which the room table keeps between seats and the pool hands from thread to
// thread: each as plain data, stood again when its page asks for it by the number it asked with.
import { bodyBurns } from './downBody.js';
import { carriedHealthLost } from './unprovedKills.js';

/** The most foes and bodies a character carries; the newest are kept. */
export const LED_CARRY_MAX = 24;
/** A foe that fell no longer than this before its seat left may be dead without its page's knowing: the frame
 *  that tells a death goes at the room's next turn, and the socket may close under it. */
export const LED_UNHEARD_MS = 2000;
/** Whether a death `ago` milliseconds before its seat left may be one its page never heard of. */
const unheardAt = (/** @type {number} */ ago) => ago >= 0 && ago <= LED_UNHEARD_MS;
/** How long a carried body is kept for its page to ask for, on the wall clock. A standing foe is kept until asked. */
export const LED_CARRY_MS = 10 * 60_000;

/**
 * Whether a body lies on in the room its asker leaves while another seat is still there: only one that another
 * seat fought for, by the fighters its box was minted for. A body its asker alone fought, or one that is its
 * asker's alone to take from (a quest's, a watchman's), goes with its asker, or it would lie shut a step away.
 * @param {any} room the room's foes @param {any} f
 */
export function bodyStays(room, f) {
  const box = room?.loot?.boxes?.get(`enc:${f.i}`);
  return !!box && box.only == null && (box.terms?.n ?? 1) > 1;
}

/** One led foe as plain data: what it was built from, the health it has, and its body's box when it lies dead. */
function carriedOf(/** @type {any} */ room, /** @type {any} */ f, /** @type {number} */ wallMs) {
  return {
    n: f.askN,
    rec: f.rec,
    level: f.builtLevel,
    health: f.entity.health,
    maxHealth: f.entity.maxHealth,
    // the group its health was raised for (groupStand.js)
    ...(f.entity.groupSize > 1 ? { group: f.entity.groupSize } : {}),
    dead: f.dead === true,
    feet: [f.ai.feet[0], f.ai.feet[1], f.ai.feet[2]],
    yaw: f.ai.yaw ?? 0,
    quest: f.quest === true,
    // a body that may yet get up pays its kill when it burns, wherever that is (killPay.js)
    ...(bodyBurns(f) ? { down: true } : {}),
    // a revenant's last stands, its phase two and whether it is down go with it
    ...(f.rev ? { rev: { ...f.rev } } : {}),
    // and what took its health, or a cell's edge would clear it
    ...carriedHealthLost(f),
    box: f.dead ? room.loot.carryOut(`enc:${f.i}`) : null,
    at: wallMs,
  };
}

/**
 * The seat is leaving `room` (the room's foes): the led foes it asked for go into its character's carries. A foe
 * that stands always goes. A body goes when `alone`, and with another seat in the room unless that seat fought
 * for it (bodyStays): then it stays where it lies, and its asker finds it there again. What the character still carried from the room before, and
 * never asked for here, is kept while it is young enough. Answers how many it carries now.
 * @param {any} room the room's foes @param {any} seat @param {boolean} alone @param {number} wallMs
 */
export function parkLed(room, seat, alone, wallMs) {
  const carry = seat?.events?.carry;
  if (!carry || !room?.rest) return 0;
  const who = seat.account ?? seat;
  const out = [];
  for (const f of room.rest.byId.values()) {
    if (!f.led || f.asker !== who || !f.rec || (f.dead && !alone && bodyStays(room, f))) continue;
    // a body with no box left (taken down, or shed) has nothing to carry
    const entry = carriedOf(room, f, wallMs);
    // a foe felled as its seat left: its page may never have heard, and whose blow it was goes with the body
    if (entry.dead) Object.assign(entry, { unheard: unheardAt(room.nowMs - f.killedMs), mine: (f.killedBy?.account ?? f.killedBy ?? null) === who });
    if (!entry.dead || entry.box) out.push(entry);
  }
  const named = new Set(out.map((e) => e.n));
  for (const e of carry.foes ?? []) if (!named.has(e.n) && wallMs - e.at < LED_CARRY_MS) out.push(e);
  // a foe that stands is kept until its page asks for it or newer ones push it out: it lives on its page that long,
  // however long its player stays in a building, and its grant was judged where it first stood
  for (const e of carry.foes ?? []) if (!named.has(e.n) && !e.dead && wallMs - e.at >= LED_CARRY_MS) out.push(e);
  carry.foes = out.slice(0, LED_CARRY_MAX);
  return carry.foes.length;
}

/** The foe or body the seat's character carries under ask number `n`, taken out of its carries, or null. */
export function takeCarried(/** @type {any} */ seat, /** @type {number} */ n, /** @type {number} */ wallMs) {
  const carry = seat?.events?.carry;
  const at = carry?.foes ? carry.foes.findIndex((/** @type {any} */ e) => e.n === n) : -1;
  if (at < 0) return null;
  const [entry] = carry.foes.splice(at, 1);
  if (!entry.dead) return entry;
  return wallMs - entry.at < LED_CARRY_MS ? entry : null;
}

/** A carried foe put back, for an ask the room could not honour yet: the next ask for it finds it. */
export function putCarried(/** @type {any} */ seat, /** @type {any} */ entry) {
  const carry = seat?.events?.carry;
  if (carry) carry.foes = [entry, ...(carry.foes ?? [])].slice(0, LED_CARRY_MAX);
}

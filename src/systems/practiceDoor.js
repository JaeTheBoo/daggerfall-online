// @ts-check
// The page's door for the skills the server holds (net/realm/practicePace.js). While a realm character plays through
// its home, each use the page tallies of one is counted in its `practice`, a count that never falls, and the home takes
// the rise at a checkpoint as far as the skill's pace allows. In a room the game server runs, the server counts
// Running, Swimming, Jumping and Stealth itself and its changes bring them, so there the page tallies none of them,
// save the motion of a batch the page sends free, which the server never steps. A Stealth check by a foe the page
// runs there, as a quest's, goes to the server, which counts it in the minute its own foes count. With a checkpoint, a
// training and a lesson the page names the relay room it stands in, so the home asks it whether a mentor stands by.
import { PACED, SERVED_COUNTS, FREE_COUNTS } from '../net/realm/practicePace.js';
import { streamsFoes } from '../net/wire.js';
import { skillsAllHeld } from '../net/realm/saveOwners.js';

/** The skill slots a practice counts (skills.js SKILLS). */
const PRACTICE_SLOTS = 35;
const practiceSlot = (/** @type {number} */ id) => Number.isSafeInteger(id) && id >= 0 && id < PRACTICE_SLOTS;

/** Whether a realm character plays through its home (realmHomeHost.js). */
let homed = false;
/** @type {() => boolean} whether the game server runs the room the page stands in (gsFoesHost.js) */
let served = () => false;
/** @type {() => void} tells the game server of a Stealth check by a foe the page runs (gsFoesHost.js) */
let sneak = () => {};
/** @type {() => boolean} whether the page's motion now goes in a batch the game server does not step (gsShadowHost.js) */
let free = () => false;
/** @type {() => any} the online session, whose room the page names to its home (gsShadowHost.js) */
let online = () => null;

/** The realm host's door: a home's session plays the character, or none does. @param {boolean} on */
export function setPracticeHome(on) {
  homed = on === true;
}
/**
 * The game server's door: whether it runs the room the page stands in, or null for none, and what tells it of a
 * Stealth check. @param {(() => boolean) | null} fn @param {(() => void) | null} [tell]
 */
export function setPracticeServed(fn, tell = null) {
  served = typeof fn === 'function' ? fn : () => false;
  sneak = typeof tell === 'function' ? tell : () => {};
}

/** The shadow's door: whether the motion now goes free, or null for never. @param {(() => boolean) | null} fn */
export function setPracticeFree(fn) {
  free = typeof fn === 'function' ? fn : () => false;
}

/** The world's door: the online session, read each call, or null for none. @param {(() => any) | null} fn */
export function setPracticeRoom(fn) {
  online = typeof fn === 'function' ? fn : () => null;
}

/**
 * The relay room the page stands in, as a checkpoint, a training and a lesson name it to the home: `{ wr, ly }`, a cell
 * or a place and its layer. Nothing while no home plays the character, or with no open socket to such a room.
 */
export function practiceRoom() {
  const s = homed ? online() : null;
  const wr = s?.room;
  if (s?.status !== 'open' || !streamsFoes(wr)) return {};
  return { wr, ...(Number.isSafeInteger(s.layer) && s.layer > 0 ? { ly: s.layer } : {}) };
}

/**
 * The page's place said to the relay now, ahead of an act the home judges by the road's cell (a journey, its fare
 * back): the relay tells the home the cell of the pose it hears. Nothing while no home plays the character.
 */
export function sayWhere() {
  const session = homed === true ? online() : null;
  if (typeof session?.sayWhere === 'function') session.sayWhere();
}

/**
 * The page's map pixel for an act the road's cell may seat (actKinds.js cellSeated): `{ o: [x, y] }` while it stands
 * in a cell's room, the pixel the relay reads that cell from, else nothing. The judge reads the place under it.
 */
export function wherePixelArgs() {
  const session = homed === true ? online() : null;
  const pixel = typeof session?.wherePixel === 'function' ? session.wherePixel() : null;
  return Array.isArray(pixel) ? { o: [pixel[0], pixel[1]] } : {};
}

/** Whether the game server counts skill `id` where the page stands, so the page tallies none of it. @param {number} id */
export const servedCounts = (id) =>
  homed && SERVED_COUNTS.includes(id) && served() === true && !(FREE_COUNTS.includes(id) && free() === true);

/**
 * Whether the home holds every skill slot and `id` is not one the page practises for it: the game server's uses,
 * the referees' credits and the judged acts are then the skill's only count, told to the page as changes, so the page
 * tallies none of it anywhere. @param {number} id
 */
export const serverCounts = (id) => homed && skillsAllHeld() && !PACED.includes(id);

/**
 * A use of skill `id` the server counts where the page stands. The server replays the motion itself, so only a
 * Stealth check goes to it. @param {number} id
 */
export function servedUse(id) {
  if (!FREE_COUNTS.includes(id)) sneak();
}

/**
 * `n` uses the page tallied of skill `id`, counted in the character's practice while it plays through its home: the
 * home takes a paced skill's (practicePace.js) and measures every other skill's (skillPace.js).
 * @param {any} entity @param {number} id @param {number} n
 */
export function notePractice(entity, id, n) {
  if (!homed || !(n > 0) || !practiceSlot(id)) return;
  const held = entity.practice;
  const p = held && typeof held === 'object' && !Array.isArray(held) ? held : (entity.practice = {});
  p[id] = (Number.isSafeInteger(p[id]) && p[id] >= 0 ? p[id] : 0) + n;
}

/** A practice as a save keeps it: the whole counts of every slot. @param {unknown} v */
export function practiceSaved(v) {
  /** @type {Record<string, number>} */
  const out = {};
  if (!v || typeof v !== 'object' || Array.isArray(v)) return out;
  for (const [slot, n] of Object.entries(v)) if (practiceSlot(Number(slot)) && Number.isSafeInteger(n) && n >= 0) out[slot] = n;
  return out;
}

/** The most lessons a save keeps owed. */
export const LESSONS_MAX = 8;
/** A quest's lessons the home has not taken yet, as a save keeps them: skill slots (trainAct.js). @param {unknown} v
 *  @returns {number[]} */
export const lessonsSaved = (v) =>
  Array.isArray(v) ? v.filter((k) => Number.isSafeInteger(k) && k >= 0 && k < 35).slice(0, LESSONS_MAX) : [];

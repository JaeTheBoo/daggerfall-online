// @ts-check
// A character's own gathering nodes as its home tells them (server/src/homeSpawns.js): each roll in sight, by its map
// pixel, with its seed. Once the home has told its rolls, the gathering host stands a pixel's nodes from its roll and
// none where there is no roll. A page with no home, or a home that tells no rolls, stands the day's nodes as before. A
// harvest of a roll's node carries the home's voucher for that roll, asked once and kept a while for its other nodes.
import { spawnPixelKey, spawnWindowOk, SPAWN_VOUCH_LIFE_S } from '../net/realm/spawnLaw.js';
import { toolCode, wordGives } from '../net/realm/toolWord.js';
import { toolGiftsOf, spawnSharesOk } from '../net/toolGifts.js';

/** The seconds of a voucher's life the page leaves unused: room for an act begun on it to end and its harvest to land. */
const VOUCHER_ACT_ROOM_S = 60;
/** How long a voucher is kept for a roll's next harvest, in milliseconds. */
export const VOUCHER_KEEP_MS = (SPAWN_VOUCH_LIFE_S - VOUCHER_ACT_ROOM_S) * 1000;

/**
 * One roll as the home tells it: its pixel, its UTC day, its half hour, its seed, and what the tools equipped when it was
 * made gave it of Rare spawns (toolGifts.js spawnSharesOf), where they gave any.
 * @typedef {{ x: number, y: number, d: number, w: number, seed: number, shares?: number[] }} PageRoll
 */
/** @type {{ askSpawns: () => void, vouch: (roll: { x: number, y: number, d: number, w: number }) => Promise<any>, toolWord?: (slot: number) => Promise<any> } | null} the home's session */
let home = null;
/** Whether the home has told its rolls since its session began. */
let told = false;
/** @type {Map<string, PageRoll>} the rolls in sight, by pixel */
let rolls = new Map();
/** @type {Set<(pixels: string[]) => void>} what hears the pixels whose roll changed */
const listeners = new Set();
/** @type {Map<string, { v: string, at: number } | Promise<string | null>>} each roll's voucher, or the ask for it */
const vouchers = new Map();
/** @type {Map<number, { of: string, at: number, word: Promise<string | null> }>} the home's word on the tool of each slot, and which tool it is on */
const toolWords = new Map();

/** A roll's key among the vouchers. @param {{ x: number, y: number, d: number, w: number }} roll */
const rollKey = ({ x, y, d, w }) => `${x},${y},${d},${w}`;

/** `v` as a roll the home told, or null. @param {unknown} v @returns {PageRoll | null} */
function rollOf(v) {
  if (!Array.isArray(v) || !v.every(Number.isSafeInteger)) return null;
  const [x, y, d, w, seed, ...told] = v;
  if (!spawnWindowOk(d, w) || !(seed >= 0 && seed < 2 ** 32)) return null;
  if (!told.length) return { x, y, d, w, seed };
  return spawnSharesOk(told) ? { x, y, d, w, seed, shares: told } : null;
}

/** Tell each listener the pixels whose roll changed. @param {string[]} pixels */
function changed(pixels) {
  if (!pixels.length) return;
  for (const hear of listeners) {
    try {
      hear(pixels);
    } catch (e) {
      console.warn('[spawns] a listener failed', e);
    }
  }
}

/**
 * The home's `spawns` frame: the rolls in sight replace those held, and the pixels whose roll came, went or changed
 * are told. @param {any} frame
 */
export function spawnsHeard(frame) {
  if (!Array.isArray(frame?.r)) return;
  /** @type {Map<string, PageRoll>} */
  const next = new Map();
  for (const v of frame.r) {
    const roll = rollOf(v);
    if (roll) next.set(spawnPixelKey(roll.x, roll.y), roll);
  }
  const pixels = [];
  for (const [key, roll] of next) {
    const was = rolls.get(key);
    if (!was || rollKey(was) !== rollKey(roll) || was.seed !== roll.seed) pixels.push(key);
  }
  for (const key of rolls.keys()) if (!next.has(key)) pixels.push(key);
  for (const key of [...vouchers.keys()]) {
    const [x, y] = key.split(',');
    const roll = next.get(`${x},${y}`);
    if (!roll || rollKey(roll) !== key) vouchers.delete(key);
  }
  rolls = next;
  const first = !told;
  told = true;
  changed(first ? ['*'] : pixels);
}

/** The home's session the rolls are heard and asked through, or null for none: its rolls are asked at once.
 *  @param {any} session */
export function setSpawnHome(session) {
  home = session && typeof session.askSpawns === 'function' && typeof session.vouch === 'function' ? session : null;
  const had = told || rolls.size > 0;
  told = false;
  rolls = new Map();
  vouchers.clear();
  toolWords.clear();
  if (had) changed(['*']);
  if (!home) return;
  session.onSpawns = spawnsHeard;
  home.askSpawns();
}

/** `session` has left: no roll is heard or asked through it, and the day's nodes stand again. @param {any} session */
export function spawnLeft(session) {
  if (home === session) setSpawnHome(null);
}

/** Whether the home has told its rolls: then a pixel with no roll stands no nodes. */
export const spawnsTold = () => told;

/** The roll the home told for map pixel `px`, `py`, or null. @param {number} px @param {number} py */
export const spawnRollAt = (px, py) => rolls.get(spawnPixelKey(px, py)) ?? null;

/** Ask the home for its rolls again: at the day's turn, when the rolls of the old day lapse. */
export function askSpawnsAgain() {
  home?.askSpawns();
}

/**
 * Hear the pixels whose roll changed, `*` for every pixel; answers the function that stops it.
 * @param {(pixels: string[]) => void} hear
 */
export function onSpawnsChanged(hear) {
  listeners.add(hear);
  return () => listeners.delete(hear);
}

/**
 * The home's voucher for roll `roll`, kept VOUCHER_KEEP_MS for the roll's other nodes, or null when the home gave none.
 * Two asks at once share one answer. @param {PageRoll} roll @param {number} now the shared clock's milliseconds
 * @returns {Promise<string | null>}
 */
export async function spawnVoucherFor(roll, now) {
  const key = rollKey(roll);
  const held = vouchers.get(key);
  if (held instanceof Promise) return held;
  if (held && now - held.at < VOUCHER_KEEP_MS) return held.v;
  const session = home;
  if (!session) return null;
  const asked = session
    .vouch({ x: roll.x, y: roll.y, d: roll.d, w: roll.w })
    .then((answer) => {
      const v = answer?.ok === true && typeof answer.v === 'string' ? answer.v : null;
      if (vouchers.get(key) === asked) {
        if (v) vouchers.set(key, { v, at: now });
        else vouchers.delete(key);
      }
      return v;
    })
    .catch(() => {
      if (vouchers.get(key) === asked) vouchers.delete(key);
      return null;
    });
  vouchers.set(key, asked);
  return asked;
}

/**
 * The home's word on `tool`, equipped in `slot`, kept VOUCHER_KEEP_MS for the next harvests with it. Null where the tool
 * gives a harvest nothing, and where the home gave no word or one on another tool: its save is behind, and the next
 * harvest asks again. @param {number} slot @param {any} tool @param {number} now the shared clock's milliseconds
 * @returns {Promise<string | null>}
 */
export function toolWordFor(slot, tool, now) {
  const code = toolCode(toolGiftsOf(tool));
  if (!home?.toolWord || !code) return Promise.resolve(null);
  const of = `${tool.uid ?? ''}:${code}`;
  const held = toolWords.get(slot);
  if (held?.of === of && now - held.at < VOUCHER_KEEP_MS) return held.word;
  const word = home.toolWord(slot).then(
    (answer) => (answer?.ok === true && typeof answer.v === 'string' && wordGives(answer.v, code) ? answer.v : null),
    () => null,
  );
  const entry = { of, at: now, word };
  toolWords.set(slot, entry);
  word.then((given) => {
    if (given === null && toolWords.get(slot) === entry) toolWords.delete(slot);
  });
  return word;
}

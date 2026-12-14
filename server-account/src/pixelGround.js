// @ts-check
// The account service's questions to the game server's judge: what ground a map pixel stands on, and a dungeon's
// (groundLaw.js). The service holds no map, so it asks the judge (judgeAsk.js). Ground does not change while the realm
// runs, so each isolate keeps the answers it was given. A service with no judge bound, a judge that does not answer in
// time, or a dungeon id the judge knows no place for gets null: the harvest then works the ground at its least worth.
import { askJudge } from './judgeAsk.js';
import { groundRequest, groundAnswerOf, dungeonGroundRequest, dungeonGroundAnswerOf } from '../../src/net/realm/groundLaw.js';
import { pixelKey } from '../../src/net/nodeLaw.js';

/** @typedef {import('../../src/net/realm/groundLaw.js').PixelGround} PixelGround */
/** @typedef {import('../../src/net/realm/groundLaw.js').DungeonGround} DungeonGround */

/** How long a harvest waits for the judge's reading, milliseconds: past it the harvest goes on without one. */
const GROUND_WAIT_MS = 2_000;
/** How many answers an isolate keeps of each kind; a store is emptied when it fills, as ground is cheap to ask again. */
const GROUND_KEPT_MOST = 8_192;

/** The answers this isolate was given, by pixel key. @type {Map<string, PixelGround>} */
const keptGround = new Map();
/** The dungeons' answers this isolate was given, by dungeon id. @type {Map<number, DungeonGround>} */
const keptDungeons = new Map();

/**
 * The judge's reading of the ground at map pixel (x, y), or null when no judge is bound, it does not answer in time,
 * or it cannot read that pixel.
 * @param {any} env
 * @param {number} x @param {number} y
 * @returns {Promise<PixelGround | null>}
 */
export async function judgedGround(env, x, y) {
  const key = pixelKey(x, y);
  const kept = keptGround.get(key);
  if (kept) return kept;
  const ground = groundAnswerOf(await askJudge(env, groundRequest(x, y), GROUND_WAIT_MS));
  if (ground) keepGround(key, ground);
  return ground;
}

/**
 * The judge's reading of the ground of the dungeon the professions key `id`, or null when no judge is bound, it does
 * not answer in time, it cannot read that place or the id names no place it knows.
 * @param {any} env
 * @param {number} id
 * @returns {Promise<DungeonGround | null>}
 */
export async function judgedDungeon(env, id) {
  const kept = keptDungeons.get(id);
  if (kept) return kept;
  const ground = dungeonGroundAnswerOf(await askJudge(env, dungeonGroundRequest(id), GROUND_WAIT_MS));
  if (ground) keepAnswer(keptDungeons, id, ground);
  return ground;
}

/** Keeps one pixel's answer. @param {string} key @param {PixelGround} ground */
const keepGround = (key, ground) => keepAnswer(keptGround, key, ground);

/**
 * Keeps one answer in `store`, emptying the store first when it is full.
 * @template Key, Answer
 * @param {Map<Key, Answer>} store @param {Key} key @param {Answer} answer
 */
function keepAnswer(store, key, answer) {
  if (store.size >= GROUND_KEPT_MOST) store.clear();
  store.set(key, answer);
}

/** Empties this isolate's kept answers, for a test that binds a different judge. */
export function forgetJudgedGround() {
  keptGround.clear();
  keptDungeons.clear();
}

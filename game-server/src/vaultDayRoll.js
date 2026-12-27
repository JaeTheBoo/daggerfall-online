// @ts-check
// A delve vault in a rerolled dungeon's day room is rolled over the dungeon that day's roll lays. The judge's threads
// never wait on the network, so the judge's main thread reads that roll from the account service (dayRollReads.js)
// and hands it to the thread beside the ask's body. Every other body is judged as it came.
import { TextDecoder } from 'node:util';
import { SPOIL_ROLL_KIND } from '../../src/net/realm/spoilBook.js';
import { dayRollToRead } from './dungeonRoomRoll.js';

/** The most bytes of a body read for a vault's room: a spoils ask is a few hundred, an act with its save far more. */
export const VAULT_ASK_BYTES_MAX = 2048;

/** The answer where the day's roll could not be read: the home answers `judge`, and the page asks again later. */
export const NO_DAY_ROLL = Object.freeze({ status: 503, body: Object.freeze({ ok: false, why: 'day' }), k: SPOIL_ROLL_KIND, id: '-' });

const decoder = new TextDecoder();

/**
 * The day's roll judge body `bytes` needs: `{ id, day }` for a delve vault's spoils ask whose room names a rerolled
 * dungeon's day, else null.
 * @param {Uint8Array} bytes
 * @returns {?{ id: number, day: number }}
 */
export function vaultDayRollWanted(bytes) {
  if (bytes.byteLength > VAULT_ASK_BYTES_MAX) return null;
  let ask = null;
  try {
    ask = JSON.parse(decoder.decode(bytes));
  } catch {
    return null;
  }
  if (ask?.k !== SPOIL_ROLL_KIND || ask.p !== 'delve' || typeof ask.t?.w !== 'string') return null;
  return dayRollToRead(ask.t.w);
}

/**
 * Judge body `bytes` answered by `run`: a delve vault's with its room's day's roll beside it once `dayRolls` reads
 * it, or NO_DAY_ROLL where it reads none.
 * @param {Uint8Array} bytes
 * @param {{ run: (bytes: Uint8Array, dayRoll?: ?{ day: number, roll: object }) => Promise<any>,
 *   dayRolls: ?{ rollOf: (id: number, day: number) => Promise<object | null> } }} judge
 */
export async function judgedWithDayRoll(bytes, { run, dayRolls }) {
  const wanted = vaultDayRollWanted(bytes);
  if (!wanted) return run(bytes);
  const roll = dayRolls ? await dayRolls.rollOf(wanted.id, wanted.day) : null;
  return roll ? run(bytes, { day: wanted.day, roll }) : NO_DAY_ROLL;
}

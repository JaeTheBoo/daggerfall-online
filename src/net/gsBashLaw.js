// @ts-check
// A front door bashed in the street (the `deed` frame's `bs`, gsDeedLaw.js): the game server rolls DFU's two bash
// arms (PlayerActivate.ActivateStaticDoor) and tells the crime its notice finds (game-server/src/seatBash.js), and the
// page shows its answer (scenes/doorBash.js). The frame carries `m` the door, as a picked door's mark names it, `q` its
// answer's number, `o` 1 where the page's door stood open already, `lv` the page's lock for the building and `g` 1
// where the page shows a shop's quality in a box, which defers the second arm's roll past the door.
import { dice100 } from '../combat/formulas.js';
import { CRIMES } from '../systems/crimes.js';

/** The highest lock a bash may name: a quality-50 building's (buildingLocks.js buildingLockValue), which no bash opens. */
export const DEED_LOCK_MOST = 25;

const MARK = /^[\w:.,|-]{1,96}$/;
const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const flag = (/** @type {unknown} */ v) => v === undefined || v === 0 || v === 1;

/**
 * A `bs` frame as the server takes it, or null for anything malformed. @param {any} frame
 * @returns {{ k: 'bs', q: number, m: string, o: number, lv: number, g: number } | null}
 */
export function readGsBash(frame) {
  if (!frame || typeof frame !== 'object' || frame.k !== 'bs') return null;
  const q = frame.q === undefined ? 0 : frame.q;
  const lv = frame.lv === undefined ? 0 : frame.lv;
  if (!count(q) || typeof frame.m !== 'string' || !MARK.test(frame.m) || !flag(frame.o) || !flag(frame.g)) return null;
  if (!count(lv) || lv > DEED_LOCK_MOST) return null;
  return { k: 'bs', q, m: frame.m, o: frame.o === 1 ? 1 : 0, lv, g: frame.g === 1 ? 1 : 0 };
}

/**
 * The server's answer to a bash, as the page takes it: `ok` 1 the door gave, `n` 1 the bash was noticed, `no` 1 for no
 * roll at all (a door its street does not hold), or null for anything malformed. @param {any} frame
 * @returns {{ q: number, open: boolean, noticed: boolean, no: boolean } | null}
 */
export function readGsBashAnswer(frame) {
  if (!frame || frame.t !== 'deed' || frame.k !== 'bs' || !count(frame.q)) return null;
  if ((frame.ok !== 0 && frame.ok !== 1) || (frame.n !== 0 && frame.n !== 1) || (frame.no !== undefined && frame.no !== 1)) return null;
  return { q: frame.q, open: frame.ok === 1, noticed: frame.n === 1, no: frame.no === 1 };
}

/** The chance in a hundred a bash is noticed, on either arm (PlayerActivate.cs `Dice100.SuccessRoll(10)`). */
export const BASH_NOTICE_CHANCE = 10;
/** The lock a bash is rolled against: `FailedRoll(25 - lock)` (PlayerActivate.cs). */
export const BASH_LOCK_BASE = 25;

/**
 * A bash's two arms rolled on `rand`, the page's and the server's (game-server/src/seatBash.js): whether the door
 * gave, and the crime noticed (0 for none).
 * @param {number} lock @param {boolean} opened @param {boolean} deferred @param {() => number} rand
 */
export function bashRolled(lock, opened, deferred, rand = Math.random) {
  if (!opened && !dice100(BASH_LOCK_BASE - lock, rand())) {
    return { open: false, crime: dice100(BASH_NOTICE_CHANCE, rand()) ? CRIMES.Attempted_Breaking_And_Entering : 0 };
  }
  if (deferred) return { open: true, crime: 0 };
  return { open: true, crime: dice100(BASH_NOTICE_CHANCE, rand()) ? CRIMES.Breaking_And_Entering : 0 };
}

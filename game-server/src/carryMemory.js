// Each realm character's carries (seatEvents.js) kept over a stop of the game server, so a deploy forgets none: its
// led foes at their wounds and its bodies with their lists (ledCarry.js), the wards and buffs the server judged on
// it, its skill uses' fractions and its swing and jump buckets. They are written once, at the stop, after every seat
// has left and handed its carries back, a line a character; every time on them is on the wall clock already. A start
// reads them once and deletes the file, so a crash later brings back nothing older than what the server last held.
// A line that does not read is left out.
import * as nodeFs from 'node:fs';
import { join } from 'node:path';

/** The file the carries are kept in, in the rooms' memory folder (roomMemory.js). */
export const CARRY_FILE = 'carries.log';

/**
 * The carries the last stop wrote in `dir`, by the key each is kept under (seatEvents.js carryKeyOf), and the file
 * deleted. A file that is not there is none. One line is logged.
 * @param {string} dir @param {{ fs?: typeof nodeFs, log?: (line: string) => void }} [o]
 * @returns {Map<string, any>}
 */
export function readCarries(dir, { fs = nodeFs, log = console.log } = {}) {
  const path = join(dir, CARRY_FILE);
  const held = new Map();
  let unread = 0;
  let text = '';
  try {
    text = fs.readFileSync(path, 'utf8');
  } catch {
    text = '';
  }
  for (const line of text.split('\n')) {
    if (!line) continue;
    let rec = null;
    try {
      rec = JSON.parse(line);
    } catch {
      rec = null;
    }
    if (typeof rec?.k !== 'string' || !rec.d || typeof rec.d !== 'object' || Array.isArray(rec.d)) {
      unread++;
      continue;
    }
    held.set(rec.k, rec.d);
  }
  try {
    fs.rmSync(path, { force: true });
  } catch (e) {
    // a file that stays would bring these back after a crash: none of them stand
    log(`carry memory: ${path} could not be deleted (${/** @type {any} */ (e)?.message ?? e}); no carries kept`);
    return new Map();
  }
  log(`carry memory: ${held.size} characters' carries kept from the last run${unread ? `, ${unread} lines that did not read left out` : ''}, in ${dir}`);
  return held;
}

/**
 * The carries `entries` gives (`[key, data]`, data as seatEvents.js carryOut gives it) written to `dir`, whole and put
 * in place at once, as the stop leaves. Answers how many; a disk that fails is one line and none are kept.
 * @param {string} dir @param {Iterable<[string, any]>} entries @param {{ fs?: typeof nodeFs, log?: (line: string) => void }} [o]
 */
export function writeCarries(dir, entries, { fs = nodeFs, log = console.log } = {}) {
  const path = join(dir, CARRY_FILE);
  let n = 0;
  let fd = null;
  try {
    fs.mkdirSync(dir, { recursive: true });
    fd = fs.openSync(`${path}.tmp`, 'w');
    // a line at a time: four thousand characters' carries are no one string
    for (const [k, d] of entries) {
      if (!d) continue;
      fs.writeSync(fd, `${JSON.stringify({ k, d })}\n`);
      n++;
    }
    fs.fsyncSync(fd);
    fs.closeSync(fd);
    fd = null;
    fs.renameSync(`${path}.tmp`, path);
  } catch (e) {
    try {
      if (fd !== null) fs.closeSync(fd);
    } catch {
      // the write failed first, and that is what is said
    }
    log(`carry memory: ${path} could not be written (${/** @type {any} */ (e)?.message ?? e}); no carries kept`);
    return 0;
  }
  return n;
}

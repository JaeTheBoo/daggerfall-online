// @ts-check
// What a seat's counts stand on, read off its character's record: each skill's value and mastery, which weigh its
// uses, the pack, whose rounds it spends, and the sky it plays under. The home (server/src/characterHome.js) keeps the
// read of the save and the sky it holds. When either moves one, the home asks the seat that plays the copy to read the
// record again, and a moved skill keeps its value before until that seat has read. A use goes into the copy only at
// what its skill held when it was sent (ownedFields.js applyOwn), so a seat on a sheet the record left behind earns at
// the record's values.

/** FNV-1a over a string, as 8 hex digits. @param {string} s */
const fnv = (s) => {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 0x01000193);
  return (h >>> 0).toString(16).padStart(8, '0');
};

/**
 * How far a use's send time may stand from the read that moved its skill and still be weighed at either value: the
 * game server stamps both, but the relay holds a read's time to its own clock, which may differ by a little.
 */
export const OWN_READ_SLACK_MS = 1000;

/**
 * The read of an owned copy made off a save (ownedFields.js ownOf): its skills' values and masteries, and its pack's
 * pieces and counts, digested, and its book and its level, health and attributes, digested. With them the character's
 * sky, digested: the tree packed as the vault hands it, which no save carries (null: none).
 * @param {any} own @param {string | null} [firm] @returns {OwnRead}
 */
export const ownReadOf = (own, firm = null) => ({
  val: [...own.skills.val],
  ma: [...(own.skills.ma ?? [])],
  pack: fnv(
    Object.keys(own.items)
      .sort()
      .map((k) => `${k}=${own.items[k]}`)
      .join('\n'),
  ),
  // the book and the level group, so a spell bought or made, or a level gained, asks a read as the pack does
  book: fnv(own.spells.join('\n')),
  lv: fnv(JSON.stringify(own.level)),
  sky: fnv(firm ?? ''),
  ch: {},
  rr: false,
});

/** A skill's value, and 1 when it is mastered or 0: what a use says it was weighed at (`w`). @typedef {[number, number]} Weighed */
/**
 * The read: each skill's value (`val`) and the mastered ones (`ma`), the pack's digest, each moved skill's value before
 * (`was`) and when the seat read the move (`at`, null until it does), and whether a read is asked (`rr`). A loose read
 * weighs nothing until that read: it was made for a copy that had none.
 * @typedef {{ val: number[], ma: number[], pack: string, book?: string, lv?: string, sky?: string, ch: Record<string, { was: Weighed, at: number | null }>, rr: boolean, loose?: boolean }} OwnRead
 */

/** What `read` holds for skill `s`. @param {OwnRead} read @param {number} s @returns {Weighed} */
const heldAt = (read, s) => [read.val[s] ?? 0, read.ma.includes(s) ? 1 : 0];
/** @param {unknown} w @param {Weighed} x */
const same = (w, x) => Array.isArray(w) && w[0] === x[0] && w[1] === x[1];

/**
 * `read` moved to `now`, the read of the save and the sky the home holds now. A skill whose value or mastery moved
 * keeps the one before until the seat that plays the copy reads the record: a second move before that read keeps the
 * first one's value before, the one that seat still holds. Answers whether anything moved, which asks that read
 * (`rr`): a skill, a mastery, the pack, the book, the level group or the sky.
 * @param {OwnRead} read @param {OwnRead} now
 */
export function ownReadMoved(read, now) {
  let moved = read.pack !== now.pack;
  if (read.book !== now.book || read.lv !== now.lv) moved = true;
  if (read.sky !== now.sky) moved = true;
  const slots = Math.max(read.val.length, now.val.length);
  for (const s of new Set([...Array(slots).keys(), ...read.ma, ...now.ma])) {
    const was = heldAt(read, s);
    if (same(was, heldAt(now, s))) continue;
    moved = true;
    if (read.ch[s]?.at !== null) read.ch[s] = { was, at: null };
  }
  read.val = now.val;
  read.ma = now.ma;
  read.pack = now.pack;
  read.book = now.book;
  read.lv = now.lv;
  read.sky = now.sky;
  if (moved) read.rr = true;
  return moved;
}

/**
 * The seat that plays the copy read the record at `at`, on the clock its uses are sent on (`m`): each move it had not
 * read stands from then on, and no read is asked. Answers whether one was.
 * @param {OwnRead | null | undefined} read @param {unknown} at
 */
export function ownReadSeen(read, at) {
  if (!read?.rr || !Number.isSafeInteger(at)) return false;
  for (const c of Object.values(read.ch)) if (c.at === null) c.at = /** @type {number} */ (at);
  read.rr = false;
  delete read.loose;
  return true;
}

/**
 * Whether a use of skill `s` weighed at `w` and sent at `m` was weighed at what the record held for the skill then: the
 * value before a move for a use sent before the seat read it, the value now for one sent after, and either while the
 * seat has not read it or within OWN_READ_SLACK_MS of that read. A use that names no weight passes, as does every use
 * of a loose read. A use it drops asks the read again: its seat stands on a sheet the record left behind.
 * @param {OwnRead | null | undefined} read @param {number} s @param {unknown} w @param {unknown} m
 */
export function ownReadTakes(read, s, w, m) {
  if (!read || read.loose || !Array.isArray(w)) return true;
  const is = heldAt(read, s);
  const c = read.ch[s];
  const sent = Number.isSafeInteger(m) ? /** @type {number} */ (m) : Infinity;
  let takes = same(w, is);
  if (c) {
    const at = c.at;
    const either = at === null || Math.abs(sent - at) <= OWN_READ_SLACK_MS;
    takes = either ? takes || same(w, c.was) : same(w, sent < /** @type {number} */ (at) ? c.was : is);
  }
  if (!takes) read.rr = true;
  return takes;
}

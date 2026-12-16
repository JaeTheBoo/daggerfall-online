// Why the clock of a held foe's blows found a page asking for no swing (ledFoes.js ledClock). A page that keeps its
// foe from fighting and an honest page whose foe was busy look alike to the clock. So each blow it finds is named by
// what last held the fight, logged with what the server knew of the foe then, and counted by cause for the seat's
// leave line. A blow's cause is the balance log's own name for it (balanceLog.js sourceOf).
import { sourceOf } from './balanceLog.js';
import { foeWord } from './seatVitals.js';

/**
 * How long a held foe may go unreported before its page counts as silent, in milliseconds. A page reports its held
 * foes five times a second, so a whole second with no report is a page that stopped leading the foe.
 */
export const LED_REPORT_QUIET_MS = 1000;

/** What each cause says on a log line and a leave line. A blow's cause not named here says its own name. */
export const CLOCK_CAUSES = Object.freeze({
  silent: 'with its page silent',
  swing: "after its page's swing",
  companion: "after a companion's blow",
  power: 'after a power',
  melee: 'after its melee',
  arrow: 'after its arrow',
  spell: 'after its spell',
  spellRound: "after its spell's round",
  rider: "after a weapon's rider",
  reflect: 'after a reflected spell',
  charge: 'after its charge',
  told: 'after a number its page told',
});

/** Milliseconds as a log line gives them: seconds to a tenth. @param {number} ms */
const seconds = (ms) => `${(ms / 1000).toFixed(1)} s`;

/** What a cause says, its own name where CLOCK_CAUSES has none. @param {string} cause */
const causeWords = (cause) => CLOCK_CAUSES[/** @type {keyof typeof CLOCK_CAUSES} */ (cause)] ?? `after its ${cause}`;

/**
 * What last held a held foe's fight with `seat` when the clock came due, as its name and what it was struck with.
 * A page that has gone silent comes first, since a page that stopped running asks for nothing. Otherwise it is the
 * later of the seat's last blow on the foe and the page's last swing at the seat.
 * @param {any} foe the held foe
 * @param {any} seat the seat the clock found it in a fight with
 * @param {number} nowMs the room's clock, in milliseconds
 * @returns {{ cause: string, with: string|null }} the cause, and the weapon, power, spell or companion it names
 */
export function clockCause(foe, seat, nowMs) {
  if (foe.ledAt == null || nowMs - foe.ledAt > LED_REPORT_QUIET_MS) return { cause: 'silent', with: null };
  const lastBlowMs = foe.by === seat ? foe.byMs : -Infinity;
  const lastSwingMs = foe.ledAsked?.seat === seat ? foe.ledAsked.ms : -Infinity;
  if (lastSwingMs > lastBlowMs) return { cause: 'swing', with: null };
  const blow = sourceOf(foe.byHow, foe.bySource);
  return { cause: blow.how, with: blow.with ?? null };
}

/**
 * The cause as the log line says it, with how long ago it came.
 * @param {any} foe the held foe
 * @param {{ cause: string, with: string|null }} found what last held the fight
 * @param {number} nowMs the room's clock, in milliseconds
 * @returns {string}
 */
function causeSaid(foe, { cause, with: struckWith }, nowMs) {
  if (cause === 'silent') return foe.ledAt == null ? 'with its page never reporting it' : `with its page silent for ${seconds(nowMs - foe.ledAt)}`;
  const atMs = cause === 'swing' ? foe.ledAsked.ms : foe.byMs;
  return `${causeWords(cause)}${struckWith ? ` (${struckWith})` : ''} ${seconds(nowMs - atMs)} ago`;
}

/**
 * The clock's finding as its log line tells it: the cause and how long ago, the foe, how far it stood from the seat,
 * its page's last report, how long it went without a swing against the wait, and what the server holds on it. Read
 * before the clock marks the foe as having swung.
 * @param {any} foe the held foe
 * @param {any} seat the seat the clock found it in a fight with
 * @param {number[]} seatFeet the seat's body as the server believes it, `[x, y, z]` in metres
 * @param {{ found: { cause: string, with: string|null }, nowMs: number, waitMs: number }} at what last held the fight,
 *   the room's clock, and how long the clock waits for a swing (both in milliseconds)
 * @returns {string}
 */
export function clockFinding(foe, seat, seatFeet, { found, nowMs, waitMs }) {
  const feet = foe.ai.feet;
  const apartM = Math.hypot(seatFeet[0] - feet[0], seatFeet[2] - feet[2]);
  const blade = foe.by === seat && foe.ledMeleeMs != null ? `, its blade on it ${seconds(nowMs - foe.ledMeleeMs)} ago` : '';
  const askedBy = foe.asker === (seat.account ?? seat) ? '' : ", led by another seat's page";
  const report = foe.ledAt == null ? 'never reported' : `reported ${seconds(nowMs - foe.ledAt)} ago, ${foe.ai.moving ? 'moving' : 'still'}`;
  const quiet = foe.ledSwungMs == null ? 'no swing since it stood' : `no swing in ${seconds(nowMs - foe.ledSwungMs)}`;
  const kinds = [...new Set((foe.entity.activeEffects ?? []).map((effect) => effect.kind ?? '?'))];
  const onIt = kinds.length ? `on it: ${kinds.join(', ')}` : 'nothing on it';
  return `${causeSaid(foe, found, nowMs)}; led foe ${foe.i}, ${foeWord(foe)}${askedBy}, ${apartM.toFixed(1)} m off${blade}; ${report}; ${quiet} against a wait of ${seconds(waitMs)}; ${onIt}`;
}

/**
 * Counts one blow the clock found for `seat`, by its cause.
 * @param {WeakMap<object, { count: number, causes: Map<string, number> }>} tallies the room's, by seat
 * @param {object} seat the seat the clock found the blow for
 * @param {string} cause what last held the fight
 * @returns {number} how many the clock has found for the seat in this room
 */
export function countUnasked(tallies, seat, cause) {
  const tally = tallies.get(seat) ?? { count: 0, causes: new Map() };
  tallies.set(seat, tally);
  tally.count++;
  tally.causes.set(cause, (tally.causes.get(cause) ?? 0) + 1);
  return tally.count;
}

/**
 * The blows the clock found for `seat`, for its leave line: how many, and how many of each cause, the most first.
 * Empty for a seat it found none for.
 * @param {WeakMap<object, { count: number, causes: Map<string, number> }>} tallies the room's, by seat
 * @param {object} seat the seat leaving
 * @param {string} mode GS_HELD_SWINGS: whether the clock swung them or only counted them
 * @returns {string}
 */
export function unaskedSummary(tallies, seat, mode) {
  const tally = tallies.get(seat);
  if (!tally) return '';
  const byCause = [...tally.causes]
    .sort(([, a], [, b]) => b - a)
    .map(([cause, count]) => `${count} ${causeWords(cause)}`)
    .join(', ');
  return `, ${tally.count} held-foe blows the clock ${mode === 'server' ? 'swung' : 'would have swung'} (${byCause})`;
}

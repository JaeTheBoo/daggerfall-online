// @ts-check
// A performance: one player playing one part of a song, from a start on the shared clock. The score says each note's
// key and moment; the player's presses are judged against it. A press in time with the right key is a hit, the rest
// are misses, and the hits make the performance's quality. The notes are only judged from the bar the player came in
// at, so a player who joins a song already playing is judged from there. Pure: the clock is passed in.
import { songOf, partNotes, barSeconds, songSeconds, SONG_PARTS } from './songScores.js';

/** How long a note is in the lane before its moment, seconds: how far ahead a player sees it coming. */
export const LANE_LEAD_S = 2.4;
/** How far from its moment a press still hits a note, seconds: a great hit and a good one. */
export const HIT_GREAT_S = 0.07;
export const HIT_GOOD_S = 0.15;
/** What a hit is worth to the quality: a great one whole, a good one most of it. */
export const GOOD_WORTH = 0.7;
/** A start is a whole number of these, ms, so every member of a song says the same start. */
export const START_STEP_MS = 100;

/** The first moment a new song may start after `nowMs`: the lane's lead, rounded up to START_STEP_MS. */
export const soloStartMs = (/** @type {number} */ nowMs) =>
  Math.ceil((nowMs + LANE_LEAD_S * 1000) / START_STEP_MS) * START_STEP_MS;

/** The first bar a player joining a song started at `startMs` is judged from: the first whose notes the lane can still
 *  show in full. Past the last bar, there is no bar to come in at (-1). */
export function joinBar(/** @type {any} */ song, /** @type {number} */ startMs, /** @type {number} */ nowMs) {
  const barMs = barSeconds(song) * 1000;
  const bar = Math.max(0, Math.ceil((nowMs + LANE_LEAD_S * 1000 - startMs) / barMs));
  return bar < song.bars ? bar : -1;
}

/**
 * A performance begun: `song` (an index or a key), the `part` played, the shared start in ms and the bar the player came
 * in at. Null for no such song or part.
 * @param {{ song: number | string, part: string, startMs: number, fromBar?: number }} o
 */
export function createPerformance({ song, part, startMs, fromBar = 0 }) {
  const score = songOf(song);
  if (!score || !SONG_PARTS.includes(part) || !Number.isFinite(startMs)) return null;
  const notes = partNotes(score, part).filter((n) => n.bar >= fromBar);
  return {
    song: score,
    part,
    startMs,
    fromBar,
    notes,
    /** Each note's judgement: 0 to come, 2 a great hit, 1 a good one, -1 a miss. */
    marks: new Int8Array(notes.length),
    /** The first note not yet judged. */
    next: 0,
    lastHit: /** @type {{ at: number, mark: number, key: number } | null} */ (null),
  };
}

/** A note's moment, shared ms. */
export const noteMs = (/** @type {any} */ perf, /** @type {number} */ i) => perf.startMs + perf.notes[i].at * 1000;
/** The song's end, shared ms. */
export const performanceEndMs = (/** @type {any} */ perf) => perf.startMs + songSeconds(perf.song) * 1000;
export const performanceDone = (/** @type {any} */ perf, /** @type {number} */ nowMs) =>
  nowMs > performanceEndMs(perf) + HIT_GOOD_S * 1000;

/** Every note whose window has closed unjudged is a miss. Answers how many were marked. */
export function sweepMisses(/** @type {any} */ perf, /** @type {number} */ nowMs) {
  let n = 0;
  while (perf.next < perf.notes.length && nowMs > noteMs(perf, perf.next) + HIT_GOOD_S * 1000) {
    if (perf.marks[perf.next] === 0) {
      perf.marks[perf.next] = -1;
      n++;
    }
    perf.next++;
  }
  return n;
}

/**
 * A key pressed at `nowMs`: the nearest unjudged note of that key inside the good window is hit. Answers 'great',
 * 'good' or 'stray' (no note there to hit).
 */
export function judgePress(/** @type {any} */ perf, /** @type {number} */ key, /** @type {number} */ nowMs) {
  sweepMisses(perf, nowMs);
  let best = -1,
    bestOff = Infinity;
  for (let i = perf.next; i < perf.notes.length; i++) {
    const off = Math.abs(nowMs - noteMs(perf, i));
    if (noteMs(perf, i) - nowMs > HIT_GOOD_S * 1000) break;
    if (perf.marks[i] !== 0 || perf.notes[i].key !== key) continue;
    if (off < bestOff) {
      best = i;
      bestOff = off;
    }
  }
  if (best < 0) return 'stray';
  const mark = bestOff <= HIT_GREAT_S * 1000 ? 2 : 1;
  perf.marks[best] = mark;
  perf.lastHit = { at: nowMs, mark, key };
  return mark === 2 ? 'great' : 'good';
}

/** The quality so far, 0 to 1: the hits' worth over the notes judged (a stray press costs nothing but the note). */
export function performanceQuality(/** @type {any} */ perf) {
  let judged = 0,
    worth = 0;
  for (const mark of perf.marks) {
    if (mark === 0) continue;
    judged++;
    worth += mark === 2 ? 1 : mark === 1 ? GOOD_WORTH : 0;
  }
  return judged ? worth / judged : 1;
}

/** The notes in the lane at `nowMs`: each to come inside the lead, with how far down the lane it is (0 the top, 1 the
 *  line) and its mark. */
export function laneNotes(/** @type {any} */ perf, /** @type {number} */ nowMs) {
  const out = [];
  const lead = LANE_LEAD_S * 1000;
  for (let i = Math.max(0, perf.next - 4); i < perf.notes.length; i++) {
    const at = noteMs(perf, i);
    if (at - nowMs > lead) break;
    const down = 1 - (at - nowMs) / lead;
    if (down > 1.15) continue;
    out.push({ key: perf.notes[i].key, down, held: (perf.notes[i].held * 1000) / lead, mark: perf.marks[i] });
  }
  return out;
}

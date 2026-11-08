// @ts-check
// The songs: four-part arrangements written as code, so nothing ships but code. Each part is one instrument's line,
// every note one of its eight keys (D Dorian, instrumentVoices.js NOTE_SCALES), so a song's notes are the keys the
// player presses. A line is written a step a character: a digit the key struck, `-` the note held, `.` a rest, `|` a
// bar line (checked). The Lute's line is built from the bars' chords and a pattern, the Tambourine's from a beat and
// its fill, so each song is written as its tune, its descant and its harmony. A song's index is its name on the wire
// and on its sheet: the table only grows at its end.
import { INSTRUMENT_KINDS } from './instrumentIds.js';
import { t } from '../textManager.js';
import { POSE_SONG_MAX } from '../../net/wire.js';

/** The parts a song has, in the instruments' order: a part is the instrument that plays it. */
export const SONG_PARTS = INSTRUMENT_KINDS;
/** The most songs the wire and a sheet can name: the pose's bound (net/wire.js). */
export const SONG_INDEX_MAX = POSE_SONG_MAX;

/**
 * One line read: its notes as `[step, key, steps held]`. Throws on a bar of the wrong length or a stray character, so
 * a mistyped song fails its import and its test, never a performance.
 * @param {string} line @param {number} barSteps @returns {ReadonlyArray<readonly [number, number, number]>}
 */
export function readLine(line, barSteps) {
  const bars = line.replace(/\s+/g, '').split('|').filter((b) => b.length);
  /** @type {Array<[number, number, number]>} */
  const out = [];
  let step = 0;
  for (const bar of bars) {
    if (bar.length !== barSteps) throw new Error(`songScores: a bar of ${bar.length} steps, not ${barSteps}: ${bar}`);
    for (const mark of bar) {
      if (mark >= '1' && mark <= '8') out.push([step, Number(mark), 1]);
      else if (mark === '-') {
        const last = out[out.length - 1];
        if (!last || last[0] + last[2] !== step) throw new Error(`songScores: a hold with no note before it: ${bar}`);
        last[2]++;
      } else if (mark !== '.') throw new Error(`songScores: no such step '${mark}' in ${bar}`);
      step++;
    }
  }
  return Object.freeze(out.map((n) => Object.freeze(n)));
}

/** A chord's tone as a key: the root `r`, its third `t`, its fifth `f`, its octave `o`, folded into the eight keys. */
export function chordTone(root, tone) {
  const up = { r: 0, t: 2, f: 4, o: 7 }[tone] ?? 0;
  const k = root + up;
  return k > 8 ? k - 7 : k;
}

/** A Lute line from a chord a bar (`chords`, root keys) and one bar's pattern of r/t/f/o, `-` and `.`. */
export function chordLine(chords, pattern) {
  return chords
    .map((root) => [...pattern].map((tone) => ('rtfo'.includes(tone) ? String(chordTone(root, tone)) : tone)).join(''))
    .join('|');
}

/** A Tambourine line: `beat` each bar, `fill` each fourth, `end` the last. */
export function drumLine(bars, beat, fill, end) {
  return Array.from({ length: bars }, (_, i) => (i === bars - 1 ? end : (i + 1) % 4 === 0 ? fill : beat)).join('|');
}

/**
 * A song from its sections: A, its answer A2 and B, played A A2 B A2, each four bars of a chord a bar.
 * @param {{ key: string, title: () => string, home: string | null, spm: number, barSteps: number, buff: string,
 *   chords: { A: number[], A2: number[], B: number[] }, flute: { A: string, A2: string, B: string },
 *   recorder: { A: string, A2: string, B: string }, lute: string, beat: string, fill: string, end: string }} spec
 */
function song(spec) {
  const form = /** @type {const} */ (['A', 'A2', 'B', 'A2']);
  const chords = form.flatMap((section) => spec.chords[section]);
  const bars = chords.length;
  const tune = (part) => form.map((section) => part[section]).join('|');
  return Object.freeze({
    key: spec.key,
    /** Its name, in the player's language. */
    get title() {
      return spec.title();
    },
    home: spec.home,
    spm: spec.spm,
    barSteps: spec.barSteps,
    bars,
    buff: spec.buff,
    parts: Object.freeze({
      lute: readLine(chordLine(chords, spec.lute), spec.barSteps),
      flute: readLine(tune(spec.flute), spec.barSteps),
      recorder: readLine(tune(spec.recorder), spec.barSteps),
      tambourine: readLine(drumLine(bars, spec.beat, spec.fill, spec.end), spec.barSteps),
    }),
  });
}

/** Every song, in its index's order. `home` is the province its sheets are found in (null: anywhere). */
export const SONGS = Object.freeze([
  song({
    key: 'simple-air', title: () => t('song.title.simpleAir', 'A Simple Air'), home: null, spm: 200, barSteps: 8, buff: 'simple-air',
    chords: { A: [1, 7, 1, 5], A2: [1, 7, 5, 1], B: [3, 7, 4, 5] },
    flute: { A: '1-2-3-5-|4-3-2---|1-2-3-5-|7-6-5---', A2: '8-7-6-5-|4-3-2-4-|5---2-3-|1-------', B: '5-5-6-7-|7-6-5-4-|6-4-6-8-|7---5---' },
    recorder: { A: '5-------|4---2---|5---6---|7-------', A2: '3---5---|4---7---|2---5---|1-------', B: '3---5---|4---2---|6---4---|5---7---' },
    lute: 'r---f---', beat: '1---3---', fill: '1---7---', end: '1-------',
  }),
  song({
    key: 'wayrest-rose', title: () => t('song.title.wayrestRose', 'The Wayrest Rose'), home: 'HighRock', spm: 216, barSteps: 6, buff: 'wayrest-rose',
    chords: { A: [1, 4, 7, 1], A2: [1, 4, 5, 1], B: [3, 7, 4, 5] },
    flute: { A: '1-3-5-|6---4-|2-4-7-|8-----', A2: '8-7-6-|4---6-|5-3-2-|1-----', B: '3-5-7-|7-6-4-|6-8-6-|5-----' },
    recorder: { A: '5-----|6-----|4-----|5-----', A2: '3-----|8-----|7-----|5-----', B: '5-----|4-----|8-----|7-----' },
    lute: 'r-f-o-', beat: '1.3.3.', fill: '1.3.7-', end: '1-----',
  }),
  song({
    key: 'sentinel-sands', title: () => t('song.title.sentinelSands', 'Sentinel Sands'), home: 'Hammerfell', spm: 240, barSteps: 8, buff: 'sentinel-sands',
    chords: { A: [1, 1, 7, 5], A2: [1, 1, 7, 1], B: [4, 7, 3, 5] },
    flute: { A: '1.1.3-2.|1.5-4-3.|2.2.4-3.|5-------', A2: '1.1.3-2.|1.5-6-5.|4.4.2-7.|8-------', B: '4-6-8-6-|7-6-4-2-|3-5-7-5-|5-------' },
    recorder: { A: '5---3---|5---8---|7---4---|5-------', A2: '3---5---|1---3---|2---4---|1-------', B: '6-------|7-------|5-------|7-------' },
    lute: 'r.rf.r.f', beat: '1..31.2.', fill: '1..31.7-', end: '1-------',
  }),
  song({
    key: 'throat-night', title: () => t('song.title.throatNight', 'The Long Night of the Throat'), home: 'Skyrim', spm: 150, barSteps: 6, buff: 'throat-night',
    chords: { A: [1, 7, 4, 5], A2: [1, 7, 5, 1], B: [4, 1, 7, 5] },
    flute: { A: '1---5-|4---2-|4-6-8-|7-5---', A2: '8---5-|7---4-|5-3-2-|1-----', B: '6---4-|5---3-|7-6-4-|5-----' },
    recorder: { A: '5-----|7-----|8-----|7-----', A2: '3-----|4-----|2-----|1-----', B: '8-----|5-----|4-----|2-----' },
    lute: 'r---f-', beat: '1---3-', fill: '1---8-', end: '1-----',
  }),
  song({
    key: 'ash-wind', title: () => t('song.title.ashWind', 'Ash on the Wind'), home: 'Morrowind', spm: 210, barSteps: 6, buff: 'ash-wind',
    chords: { A: [1, 1, 7, 7], A2: [1, 1, 5, 1], B: [4, 4, 3, 5] },
    flute: { A: '1-2-3.|5-3-2.|2-4-2.|7-----', A2: '1-2-3.|5-6-5.|5-3-2.|1-----', B: '4-6-8.|6-4-1.|3-5-7.|7-5---' },
    recorder: { A: '5-----|3-----|4-----|2-----', A2: '8-----|5-----|7-----|8-----', B: '6-----|8-----|5-----|5-----' },
    lute: 'r--f--', beat: '1.32.3', fill: '1.37--', end: '1-----',
  }),
  song({
    key: 'ruby-road', title: () => t('song.title.rubyRoad', 'The Ruby Road'), home: 'Imperial', spm: 224, barSteps: 8, buff: 'ruby-road',
    chords: { A: [1, 4, 7, 5], A2: [1, 4, 5, 1], B: [7, 3, 4, 5] },
    flute: { A: '1-1-5-5-|6-6-4---|7-7-4-2-|5-------', A2: '1-1-5-5-|6-6-8---|7-5-3-2-|1-------', B: '7-7-2-4-|5-5-3---|6-6-4-8-|7---5---' },
    recorder: { A: '3---5---|4---6---|2---7---|5---7---', A2: '5---8---|6---8---|5---7---|8-------', B: '4-------|3-------|8-------|7-------' },
    lute: 'r-f-r-f-', beat: '1.3.1.3.', fill: '1.3.1.33', end: '1-------',
  }),
  song({
    key: 'under-hist', title: () => t('song.title.underHist', 'Under the Hist'), home: 'BlackMarsh', spm: 192, barSteps: 8, buff: 'under-hist',
    chords: { A: [1, 3, 4, 1], A2: [1, 3, 7, 1], B: [7, 4, 3, 5] },
    flute: { A: '1---2-3-|5---3---|4-6-4-2-|1-------', A2: '1---2-3-|5---7---|4---2---|1-------', B: '7---4---|6---4---|5---3---|5-------' },
    recorder: { A: '5-------|3-------|6-------|5-------', A2: '8-------|7-------|7-------|8-------', B: '2-------|8-------|7-------|7-------' },
    lute: 'r---f-t-', beat: '6---6---', fill: '6---7---', end: '5-------',
  }),
  song({
    key: 'two-moons', title: () => t('song.title.twoMoons', 'Two Moons Dancing'), home: 'Elsweyr', spm: 240, barSteps: 6, buff: 'two-moons',
    chords: { A: [1, 7, 1, 5], A2: [1, 7, 5, 1], B: [3, 4, 7, 5] },
    flute: { A: '5-3-1.|2-4-7.|5-3-5.|5-----', A2: '5-3-1.|2-4-7.|5-7-2.|1-----', B: '3-5-7.|6-4-8.|7-4-2.|5-7-5.' },
    recorder: { A: '8-----|7-----|8-----|7-----', A2: '3-----|4-----|5-----|3-----', B: '5-----|6-----|4-----|2-----' },
    lute: 'r.fo.f', beat: '1.21.2', fill: '1.21.7', end: '1-----',
  }),
  song({
    key: 'green-pact', title: () => t('song.title.greenPact', 'The Green Pact'), home: 'Valenwood', spm: 256, barSteps: 8, buff: 'green-pact',
    chords: { A: [1, 4, 1, 5], A2: [1, 4, 5, 1], B: [3, 7, 1, 5] },
    flute: { A: '1-3-4-6-|8-6-4---|5-3-1-3-|2---5---', A2: '1-3-4-6-|8-6-4-6-|5-3-2-7-|8-------', B: '3-5-7-5-|4-2-7-2-|1-3-5-3-|2---7---' },
    recorder: { A: '5---3---|4---6---|3---5---|7-------', A2: '8---5---|6---8---|7---5---|5-------', B: '5-------|4-------|3-------|5-------' },
    lute: 'r.f.o.f.', beat: '3.3.1.3.', fill: '3.3.1.77', end: '1-------',
  }),
  song({
    key: 'tower-light', title: () => t('song.title.towerLight', 'The Tower of Light'), home: 'Sumurset', spm: 180, barSteps: 6, buff: 'tower-light',
    chords: { A: [1, 4, 7, 5], A2: [1, 4, 5, 1], B: [3, 7, 4, 5] },
    flute: { A: '5---8-|6---4-|7---4-|5-----', A2: '5---8-|6---8-|7-5-3-|1-----', B: '3---5-|4---2-|6---8-|7-----' },
    recorder: { A: '3-----|4-----|2-----|7-----', A2: '1-----|6-----|7-----|8-----', B: '7-----|7-----|8-----|5-----' },
    lute: 'r-f-o-', beat: '1---3-', fill: '1---7-', end: '1-----',
  }),
  song({
    key: 'lantern-waltz', title: () => t('song.title.lanternWaltz', 'The Lantern Waltz'), home: null, spm: 240, barSteps: 6, buff: 'lantern-waltz',
    chords: { A: [1, 1, 7, 7], A2: [1, 1, 5, 1], B: [4, 7, 3, 5] },
    flute: { A: '1-2-3-|5---3-|2-4-7-|2-----', A2: '1-2-3-|5---8-|7-5-2-|1-----', B: '4-6-8-|7-4-2-|3-5-7-|5-----' },
    recorder: { A: '5-----|8-----|4-----|7-----', A2: '3-----|5-----|5-----|8-----', B: '6-----|7-----|5-----|7-----' },
    lute: 'r-f.f.', beat: '1-3.3.', fill: '1-3.7.', end: '1-----',
  }),
  song({
    key: 'long-road', title: () => t('song.title.longRoad', 'The Long Road Home'), home: null, spm: 208, barSteps: 8, buff: 'long-road',
    chords: { A: [1, 7, 4, 1], A2: [1, 7, 5, 1], B: [3, 4, 7, 5] },
    flute: { A: '5---4-3-|2---7---|6-5-4-6-|5-------', A2: '5---4-3-|2---4---|5-3-2-7-|8-------', B: '3---5-7-|6---4---|7---4-2-|5-------' },
    recorder: { A: '3-------|4-------|8-------|3-------', A2: '1-------|2-------|7-------|1-------', B: '5-------|6-------|4-------|7-------' },
    lute: 'r---f-o-', beat: '1---3-3-', fill: '1---3-7-', end: '1-------',
  }),
]);

/** The song every bard knows before any sheet is found. */
export const STARTER_SONG = 'simple-air';

const BY_KEY = new Map(SONGS.map((song, i) => [song.key, i]));
/** A song's index by its key, or -1. */
export const songIndexOf = (key) => BY_KEY.get(key) ?? -1;
/** A song by its index or its key, or null. */
export function songOf(which) {
  const i = typeof which === 'string' ? songIndexOf(which) : which;
  return Number.isInteger(i) && i >= 0 && i < SONGS.length ? SONGS[i] : null;
}

/** A step's length, a bar's and the whole song's, seconds. */
export const stepSeconds = (song) => 60 / song.spm;
export const barSeconds = (song) => stepSeconds(song) * song.barSteps;
export const songSeconds = (song) => barSeconds(song) * song.bars;

/**
 * A part's notes in time: `{ at, key, held, bar }` - `at` and `held` seconds from the song's start.
 * @param {any} song @param {string} part
 */
export function partNotes(song, part) {
  const line = song?.parts?.[part];
  if (!line) return [];
  const step = stepSeconds(song);
  return line.map(([at, key, steps]) => ({ at: at * step, key, held: steps * step, bar: Math.floor(at / song.barSteps) }));
}

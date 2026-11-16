// THE COMPOSER'S MEASURES: for each of MIDI.BSA's 131 songs, a few numbers read off the freeware - its tempo, its length
// in ticks and the tick its last note ends, its key (the tonic and mode its notes' pitch classes, weighted by length,
// best fit), how its notes spread over eight even sections of its playing, and for each channel its instrument, its note count, its lowest, highest and mean note, its
// mean velocity and length, and its volume and pan. Numbers only: the Composer (src/systems/song/composer.js) writes
// its own song from them, never a note of the classic one.
//
//   ARENA2_PATH=... node tools/songMeasure.mjs            prints the module
//   ARENA2_PATH=... node tools/songMeasure.mjs --write    writes src/systems/song/songTable.js, formatted as its folder is
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { MidiBsaFile } from '../src/formats/hmiFile.js';
import { transform } from './format.mjs';

const MODULE = 'src/systems/song/songTable.js';
/** The sections a song's notes are counted over. */
export const SONG_SECTIONS = 8;
const DRUMS = 9;
// Krumhansl and Kessler's key profiles, the usual weights for finding a key from pitch classes.
const MAJOR = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
const MINOR = [6.33, 2.68, 3.52, 5.38, 2.6, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];

/** The tonic (0 C to 11 B) and mode (0 major, 1 minor) whose profile best matches `classes`. */
export function keyOf(classes) {
  const mean = (values) => values.reduce((sum, value) => sum + value, 0) / values.length;
  const fit = (profile, tonic) => {
    const shifted = classes.map((_, k) => profile[(k - tonic + 12) % 12]);
    const [meanA, meanB] = [mean(classes), mean(shifted)];
    let both = 0,
      left = 0,
      right = 0;
    for (let k = 0; k < 12; k++) {
      both += (classes[k] - meanA) * (shifted[k] - meanB);
      left += (classes[k] - meanA) ** 2;
      right += (shifted[k] - meanB) ** 2;
    }
    return both / Math.sqrt(left * right || 1);
  };
  let best = [0, 0],
    score = -Infinity;
  for (let tonic = 0; tonic < 12; tonic++)
    for (const [mode, profile] of [MAJOR, MINOR].entries()) {
      const value = fit(profile, tonic);
      if (value > score) [score, best] = [value, [tonic, mode]];
    }
  return best;
}

/** A note is heard: the songs open some channels on a note at velocity 1, a placeholder no ear hears. */
const heard = (event) => event.type === 'noteOn' && event.velocity > 4;

/** One song's numbers: [bpm, ticks, end, tonic, mode, sections, channels], each channel [channel, program, notes, low,
 *  high, mean, velocity, length, volume, pan]. */
export function measureSong(song) {
  const ticks = song.durationTicks;
  const end = song.events.filter(heard).reduce((last, event) => Math.max(last, event.tick + (event.duration || 0)), 0);
  const classes = new Array(12).fill(0);
  const sections = new Array(SONG_SECTIONS).fill(0);
  const channels = new Map();
  const channel = (at) => {
    if (!channels.has(at))
      channels.set(at, {
        program: -1,
        notes: 0,
        low: 127,
        high: 0,
        sum: 0,
        velocity: 0,
        length: 0,
        volume: -1,
        pan: -1,
      });
    return channels.get(at);
  };
  let notes = 0;
  for (const event of song.events) {
    if (event.channel == null) continue;
    const one = channel(event.channel);
    if (event.type === 'programChange' && one.program < 0) one.program = event.program;
    if (event.type === 'controller' && event.controller === 7 && one.volume < 0) one.volume = event.value;
    if (event.type === 'controller' && event.controller === 10 && one.pan < 0) one.pan = event.value;
    if (!heard(event)) continue;
    one.notes++;
    one.low = Math.min(one.low, event.note);
    one.high = Math.max(one.high, event.note);
    one.sum += event.note;
    one.velocity += event.velocity;
    one.length += event.duration || 0;
    notes++;
    sections[Math.min(SONG_SECTIONS - 1, Math.floor((event.tick / Math.max(1, end)) * SONG_SECTIONS))]++;
    if (event.channel !== DRUMS) classes[event.note % 12] += Math.max(1, event.duration || 0);
  }
  const [tonic, mode] = keyOf(classes);
  const rows = [...channels.entries()]
    .filter(([, one]) => one.notes)
    .sort((a, b) => a[0] - b[0])
    .map(([at, one]) => [
      at,
      Math.max(0, one.program),
      one.notes,
      one.low,
      one.high,
      Math.round(one.sum / one.notes),
      Math.round(one.velocity / one.notes),
      Math.round(one.length / one.notes),
      one.volume < 0 ? 100 : one.volume,
      one.pan < 0 ? 64 : one.pan,
    ]);
  return [
    song.beatsPerMinute,
    ticks,
    end,
    tonic,
    mode,
    sections.map((count) => Math.round((100 * count) / (notes || 1))),
    rows,
  ];
}

/** Every song's measure, by its record name. */
export function measureSongTable(arena2) {
  const file = new MidiBsaFile();
  file.load(new Uint8Array(readFileSync(join(arena2, 'MIDI.BSA'))));
  const table = {};
  for (let index = 0; index < file.count; index++) table[file.getSongName(index)] = measureSong(file.getSong(index));
  return table;
}

/** The module's text, its table replaced by `table`'s. */
export function songTableModule(source, table) {
  const at = /(export const SONG_TABLE\b[^=]*= Object\.freeze\()[\s\S]*?(\);\n)/;
  if (!at.test(source)) throw new Error(`${MODULE}: no SONG_TABLE`);
  return source.replace(at, (_, head, tail) => `${head}${JSON.stringify(table)}${tail}`);
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const text = transform(songTableModule(readFileSync(MODULE, 'utf8'), measureSongTable(arena2)), MODULE);
  if (process.argv.includes('--write')) writeFileSync(MODULE, text);
  else process.stdout.write(text);
}

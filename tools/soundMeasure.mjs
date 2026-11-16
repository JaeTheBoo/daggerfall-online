// THE SYNTH'S MEASURES: for each of DAGGER.SND's 459 clips, a few numbers read off the freeware - its record id, its
// name in DFU's SoundClips (MIT), its length in samples at 11,025 a second, and over 32 even windows its loudness, its
// noisiness (the share of samples that cross zero), its pitch (the period a window best matches itself at, 0 for none)
// and its brightness (the step from a sample to the next against the sample). Numbers only: the Synth
// (src/systems/synth/soundSynth.js) makes its own clip from them, never a sample of the classic one.
//
//   ARENA2_PATH=... node tools/soundMeasure.mjs [--names SoundClips.cs]            prints the module
//   ARENA2_PATH=... node tools/soundMeasure.mjs [--names SoundClips.cs] --write    writes src/systems/synth/soundTable.js
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { SndFile } from '../src/formats/sndFile.js';

const MODULE = 'src/systems/synth/soundTable.js';
/** The windows a clip is read in. */
export const SOUND_WINDOWS = 32;
const round = (value, places = 3) => Math.round(value * 10 ** places) / 10 ** places || 0;

/** One clip's numbers from its 8-bit unsigned samples: [length, then per window loudness, noisiness, pitch, brightness]. */
export function measureClip(bytes) {
  const samples = Float32Array.from(bytes, (value) => (value - 128) / 128);
  const length = samples.length;
  const windows = [];
  for (let k = 0; k < SOUND_WINDOWS; k++) {
    const from = Math.floor((k * length) / SOUND_WINDOWS),
      to = Math.max(from + 1, Math.floor(((k + 1) * length) / SOUND_WINDOWS));
    let energy = 0,
      crossings = 0,
      steps = 0;
    for (let i = from; i < to && i < length; i++) {
      energy += samples[i] ** 2;
      if (i > from) {
        if (samples[i] >= 0 !== samples[i - 1] >= 0) crossings++;
        steps += (samples[i] - samples[i - 1]) ** 2;
      }
    }
    const count = Math.max(1, Math.min(to, length) - from);
    const loud = Math.sqrt(energy / count);
    // The period (20 to 400 samples: about 27 Hz to 550 Hz) a window best matches itself at, where the match is strong.
    let best = 0,
      period = 0;
    if (loud > 0.02 && count > 80)
      for (let lag = 20; lag <= Math.min(400, count / 2); lag++) {
        let sum = 0,
          norm = 0;
        for (let i = from; i + lag < Math.min(to, length); i++) {
          sum += samples[i] * samples[i + lag];
          norm += samples[i] ** 2;
        }
        const match = norm ? sum / norm : 0;
        if (match > best) [best, period] = [match, lag];
      }
    windows.push(
      round(loud),
      round(crossings / count),
      best > 0.6 ? period : 0,
      round(Math.sqrt(steps / (energy || 1))),
    );
  }
  return [length, ...windows];
}

/** DFU's SoundClips names by record index, read off its enum. */
export function clipNames(source) {
  const names = {};
  for (const match of source.matchAll(/^\s+([A-Za-z0-9_]+) = (\d+),/gm)) names[Number(match[2])] = match[1];
  return names;
}

/** Every clip's measure, by index: [record id, name, length, ...windows]. */
export function measureSoundTable(arena2, names = {}) {
  const file = new SndFile();
  file.load(new Uint8Array(readFileSync(join(arena2, 'DAGGER.SND'))));
  const table = {};
  for (let index = 0; index < file.count; index++) {
    const clip = file.getSound(index);
    const id = file._bsa.getRecordId(index);
    table[index] = [id, names[index] ?? '', ...(clip?.waveData?.length ? measureClip(clip.waveData) : [0])];
  }
  return table;
}

/** The names the table already gives each clip, by index. */
export async function tableNames() {
  const { SOUND_TABLE } = await import('../src/systems/synth/soundTable.js');
  return Object.fromEntries(Object.entries(SOUND_TABLE).map(([index, row]) => [index, row[1]]));
}

/** The module's text, its table replaced by `table`'s. */
export function soundTableModule(source, table) {
  const at = /(export const SOUND_TABLE\b[^=]*= Object\.freeze\()[\s\S]*?(\);\n)/;
  if (!at.test(source)) throw new Error(`${MODULE}: no SOUND_TABLE`);
  return source.replace(at, (_, head, tail) => `${head}${JSON.stringify(table)}${tail}`);
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const at = process.argv.indexOf('--names');
  const namesFile = at > 0 ? process.argv[at + 1] : null;
  if (at > 0 && (!namesFile || !existsSync(namesFile)))
    throw new Error(`--names: no file at ${namesFile ?? '(none given)'}`);
  // Without --names a clip keeps the name the table already gives it, so a re-measure never empties the roles.
  const names = namesFile ? clipNames(readFileSync(namesFile, 'utf8')) : await tableNames();
  const text = soundTableModule(readFileSync(MODULE, 'utf8'), measureSoundTable(arena2, names));
  if (process.argv.includes('--write')) writeFileSync(MODULE, text);
  else process.stdout.write(text);
}

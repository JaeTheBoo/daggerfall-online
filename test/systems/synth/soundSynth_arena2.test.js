// The Synth on ARENA2: its table is the freeware's measure, and no clip is its classic clip - the two waveforms
// barely move together (a steady tone at the measured pitch can line up by its phase, never by its samples).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};
const ROOT = new URL('../../../', import.meta.url);

test('the Synth on ARENA2: the table measured again is the table; no clip is its classic clip', needsData, async () => {
  const { measureSoundTable, tableNames } = await import('../../../tools/soundMeasure.mjs');
  const { SOUND_TABLE } = await import('../../../src/systems/synth/soundTable.js');
  const { synthClip } = await import('../../../src/systems/synth/soundSynth.js');
  const { SndFile } = await import('../../../src/formats/sndFile.js');
  assert.deepEqual(measureSoundTable(ARENA2, await tableNames()), JSON.parse(JSON.stringify(SOUND_TABLE)), 'tools/soundMeasure.mjs: the table, measured again');
  const file = new SndFile();
  file.load(new Uint8Array(readFileSync(join(ARENA2, 'DAGGER.SND'))));
  const likeness = [];
  for (const index of Object.keys(SOUND_TABLE).map(Number)) {
    const clip = synthClip(index);
    if (!clip) continue;
    const classic = file.getSound(index).waveData;
    let both = 0,
      ours = 0,
      theirs = 0;
    for (let i = 0; i < clip.length; i++) {
      const value = (classic[i] - 128) / 128;
      both += value * clip[i];
      ours += clip[i] ** 2;
      theirs += value ** 2;
    }
    const like = Math.abs(both) / Math.sqrt(ours * theirs || 1);
    assert.ok(like < 0.9, `${index}: ${like.toFixed(2)} alike`);
    likeness.push(like);
  }
  likeness.sort((a, b) => a - b);
  assert.ok(likeness[likeness.length >> 1] < 0.1, `half the clips under a tenth alike: ${likeness[likeness.length >> 1].toFixed(3)}`);
});

test('the measure tool keeps the table\'s names without --names, and refuses a --names file that is not there', needsData, () => {
  const run = (...args) => spawnSync(process.execPath, ['tools/soundMeasure.mjs', ...args], { cwd: ROOT, encoding: 'utf8', env: { ...process.env, ARENA2_PATH: ARENA2 }, maxBuffer: 1 << 26 });
  const missing = run('--names', 'no/such/SoundClips.cs');
  assert.notEqual(missing.status, 0, 'a missing names file fails');
  assert.match(missing.stderr, /--names: no file at no\/such\/SoundClips\.cs/);
  assert.equal(missing.stdout, '', 'and prints no table');
  const plain = run();
  assert.equal(plain.status, 0, plain.stderr);
  assert.equal(plain.stdout, readFileSync(new URL('src/systems/synth/soundTable.js', ROOT), 'utf8'), 'a re-run with no names writes the table as it stands');
});

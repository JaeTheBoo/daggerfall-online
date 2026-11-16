// The Composer on ARENA2: its table is the freeware's measure, and no song is its classic song - its notes are
// struck on a classic note's tick and pitch only by chance.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('the Composer on ARENA2: the table measured again is the table; no song strikes a tenth of its classic notes', needsData, async () => {
  const { measureSongTable } = await import('../../../tools/songMeasure.mjs');
  const { SONG_TABLE } = await import('../../../src/systems/song/songTable.js');
  const { composeSong } = await import('../../../src/systems/song/composer.js');
  const { MidiBsaFile } = await import('../../../src/formats/hmiFile.js');
  assert.deepEqual(measureSongTable(ARENA2), JSON.parse(JSON.stringify(SONG_TABLE)), 'tools/songMeasure.mjs: the table, measured again');
  const file = new MidiBsaFile();
  file.load(new Uint8Array(readFileSync(join(ARENA2, 'MIDI.BSA'))));
  const shares = [];
  for (const name of Object.keys(SONG_TABLE)) {
    const classic = new Set(
      file
        .getSong(file.getSongIndex(name))
        .events.filter((event) => event.type === 'noteOn' && event.velocity > 4)
        .map((event) => `${event.channel}:${event.tick}:${event.note}`),
    );
    const notes = composeSong(name).events.filter((event) => event.type === 'noteOn');
    const share = notes.filter((event) => classic.has(`${event.channel}:${event.tick}:${event.note}`)).length / Math.max(1, notes.length);
    assert.ok(share < 0.1, `${name}: ${(share * 100).toFixed(1)}% of its notes on a classic note`);
    shares.push(share);
  }
  shares.sort((a, b) => a - b);
  assert.ok(shares[shares.length >> 1] < 0.01, 'half the songs strike under one note in a hundred of the classic\'s');
});

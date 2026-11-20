// DAGGER.SND through src/formats/sndFile.js: every record's id, name, the index its id resolves to, and hashes of its
// WAV header, its 8-bit PCM and the Float32 samples audio.js decodes it to.
import { SndFile } from '../../../src/formats/sndFile.js';
import { pcm8ToFloat32 } from '../../../src/systems/audio.js';
import { fnv, readArena2 } from './_util.mjs';

export default function (arena2) {
  const f = new SndFile();
  if (!f.load(readArena2(arena2, SndFile.filename))) throw new Error('DAGGER.SND did not load');
  const records = [];
  for (let i = 0; i < f.count; i++) {
    const id = f.bsaFile.getRecordId(i);
    const s = f.getSound(i);
    records.push({
      id,
      name: s.name,
      indexOfId: f.getRecordIndex(id),
      size: s.waveData.length,
      header: fnv(s.waveHeader),
      data: fnv(s.waveData),
      stream: fnv(f.getStream(i)),
      samples: fnv(pcm8ToFloat32(s.waveData)),
    });
  }
  return { count: f.count, records };
}

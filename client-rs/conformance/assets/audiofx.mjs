// The sound-effect logic crates/dfo-audio adds past the mix: the reverb impulses of src/systems/reverbPresets.js at
// three sample rates, the music-pack naming of src/systems/musicReplacement.js and the loose-WAV naming of
// src/systems/soundReplacer.js. Every case is made here; no ARENA2 bytes are read.
import { REVERB_PRESET, reverbImpulseSamples, mbToGain } from '../../../src/systems/reverbPresets.js';
import { replacementKey, replacementEntry, indexReplacements } from '../../../src/systems/musicReplacement.js';
import { soundEntry } from '../../../src/systems/soundReplacer.js';

const STRIDE = 211;

function impulses() {
  const out = [];
  for (const [name, p] of Object.entries(REVERB_PRESET)) {
    for (const rate of [22050, 44100, 48000]) {
      const chans = reverbImpulseSamples(p, rate);
      out.push({
        name,
        rate,
        length: chans[0].length,
        // every STRIDE-th sample, the first nonzero index and the energy of each channel
        channels: chans.map((c) => ({
          every: Array.from(c.filter((_, i) => i % STRIDE === 0)),
          first: c.findIndex((s) => s !== 0),
          energy: c.reduce((a, s) => a + s * s, 0),
        })),
      });
    }
  }
  return { stride: STRIDE, cases: out };
}

const NAMES = [
  'GDAY___D.HMI', 'gday___d.hmi', ' Gday___d.Hmi ', 'A.HMI.HMI', 'NOEXT', '', 'song_x.hmi',
  'music/song_gday___d.MP3', 'song_GNIGHT_1.ogg', 'pack/GDAY___D.wav', 'a\\b\\GDAY___D.flac', '.ogg', 'cover.jpg',
  'x.M4A', 'SONG_.ogg', 'readme', 'dir.v2/file', 'tune.ogg.bak',
];
const SOUND_NAMES = [
  'AmbientCrickets.wav', 'pack\\Sound/AMBIENTcrickets.WAV', 'AmbientDistantHowl.wav', 'AmbientCrickets.ogg',
  'xAmbientCrickets.wav', 'Sound/', '',
];

export default function () {
  return {
    mb: [-10000, -1000, -302, 0, 83, 500].map((mb) => ({ mb, g: mbToGain(mb) })),
    impulses: impulses(),
    keys: NAMES.map((n) => ({ n, key: replacementKey(n), entry: replacementEntry(n) })),
    index: Object.fromEntries(
      indexReplacements(['a/GDAY___D.wav', 'song_gday___d.mp3', 'gday___d.ogg', 'x.mp3', 'X.flac', 'y.wav', 'Y.m4a', 'cover.png']),
    ),
    sounds: SOUND_NAMES.map((n) => ({ n, entry: soundEntry(n) })),
  };
}

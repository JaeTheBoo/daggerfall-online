// @ts-check
// STONE'S THROW'S RECORDINGS, INSTALLED.
// The spell tears a stone out of the ground, throws it, and the stone breaks where it lands. Its four sounds come from
// Freesound, each fetched from its sound page's own preview, decoded in Chromium (tools/sfxBake.mjs decodeAudio) and
// baked to DAGGER.SND's 11025 Hz unsigned 8-bit mono by tools/sndify.mjs, as the soundscape's recordings are
// (tools/soundscapeSfxInstall.mjs).
//
//     node tools/stoneSfxInstall.mjs     # fetches into scratch/stone-sounds/ (gitignored), writes public/sfx/
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { bake, writeWav8 } from './sndify.mjs';
import { decodeAudio, withDecoder, measure, measureLine } from './sfxBake.mjs';
import { isMain } from './lib/isMain.mjs';

// Why these: the owner chose the rise, the throw and the crack. Their takes are CC BY 4.0, which asks that a player be
// told whose they are, so each is credited by name on the About screen (src/ui/credits.js); the crumble is CC0. A
// pick's `startSeconds` and `maxSeconds` cut one event out of its take, so the rise and the crack are two events of one
// take, and its `edges` ease the cut in and out so neither end clicks. Each preview's SHA-256 is held, so a rebuild
// bakes the same bytes or stops. public/sfx/SOURCES.md's table carries the provenance, and
// test/tooling/doctrine.test.js a row for each file.

/** Where the fetched previews are kept: gitignored, so a rebuild fetches only what it lacks. */
const DOWNLOAD_DIRECTORY = 'scratch/stone-sounds';
/** Where the baked files are written: Vite serves this folder at the site root. */
const OUTPUT_DIRECTORY = 'public/sfx';
/** The name the fetch gives itself: the tool, never a person. */
const USER_AGENT = 'Daggerfall-Online-sfx/1.0';

/**
 * The four picks, one a slot, in the order the spell plays them. Each names its Freesound page, title, author and
 * license as the page states them, the page's own HQ preview and that preview's SHA-256, the cut (`startSeconds` into
 * the take, at most `maxSeconds` long, `edges` the fade in and out in seconds), the `peak` it is baked to, and `why`.
 */
export const STONE_SOUND_PICKS = Object.freeze([
  Object.freeze({
    file: 'stone-rise.wav',
    slot: 'the stone torn out of the ground',
    page: 'https://freesound.org/people/Artninja/sounds/847898/',
    freesoundId: 847898,
    title: 'artninja__custom_rock_impact_sound_pt4_03122026',
    author: 'Artninja',
    license: 'CC BY 4.0',
    preview: 'https://cdn.freesound.org/previews/847/847898_10996917-hq.mp3',
    previewSha256: '4b5f84a22fce38790795bf6f80672438439bc6aa858d4ba28b151adec681f490',
    startSeconds: 0.97,
    maxSeconds: 1.2,
    edges: Object.freeze([0.005, 0.35]),
    peak: 0.86,
    why: "the take's first event, cut on its first crunch so the cast is heard at once: rock breaking loose, a heavier blow as it comes free, and grit after",
  }),
  Object.freeze({
    file: 'stone-throw.wav',
    slot: 'the stone thrown',
    page: 'https://freesound.org/people/newagesoup/sounds/377830/',
    freesoundId: 377830,
    title: 'long wispy woosh1.wav',
    author: 'newagesoup',
    license: 'CC BY 4.0',
    preview: 'https://cdn.freesound.org/previews/377/377830_4067257-hq.mp3',
    previewSha256: '881d69bafae790484243c9244e92cd1871e54abbde4826070eec220ffa6b93b5',
    startSeconds: 0,
    maxSeconds: 0.9,
    edges: Object.freeze([0.003, 0.1]),
    peak: 0.86,
    why: 'a long, slowed-down whoosh made for motion design, whole: light and airy, it swells for a quarter second and fades',
  }),
  Object.freeze({
    file: 'stone-crack.wav',
    slot: 'the stone breaking where it lands',
    page: 'https://freesound.org/people/Artninja/sounds/847898/',
    freesoundId: 847898,
    title: 'artninja__custom_rock_impact_sound_pt4_03122026',
    author: 'Artninja',
    license: 'CC BY 4.0',
    preview: 'https://cdn.freesound.org/previews/847/847898_10996917-hq.mp3',
    previewSha256: '4b5f84a22fce38790795bf6f80672438439bc6aa858d4ba28b151adec681f490',
    startSeconds: 3.35,
    maxSeconds: 0.9,
    edges: Object.freeze([0.002, 0.25]),
    peak: 0.9,
    why: "the take's second event, a rock hit at full force from its first 20 ms, and the pieces after",
  }),
  Object.freeze({
    file: 'stone-crumble.wav',
    slot: 'the debris settling',
    page: 'https://freesound.org/people/AlanCat/sounds/381645/',
    freesoundId: 381645,
    title: 'RockFall1b.wav',
    author: 'AlanCat',
    license: 'CC0',
    preview: 'https://cdn.freesound.org/previews/381/381645_5486695-hq.mp3',
    previewSha256: '26572662bfed13027dc512722d9f2cf5f382a75a0e24ca2e3641af8d5dc2d341',
    startSeconds: 1,
    maxSeconds: 1.1,
    edges: Object.freeze([0.04, 0.3]),
    peak: 0.84,
    why: 'small boulders tumbling down a slope, cut after the first blow: rubble rolling and settling away',
  }),
]);

/**
 * Where a pick's preview is kept: one file a Freesound id, so two cuts of one take fetch it once.
 * @param {(typeof STONE_SOUND_PICKS)[number]} pick
 * @returns {string}
 */
const downloadPathOf = (pick) => join(DOWNLOAD_DIRECTORY, `${pick.freesoundId}.mp3`);

/**
 * The SHA-256 of some bytes, in lowercase hex.
 * @param {Uint8Array} bytes
 * @returns {string}
 */
const sha256Of = (bytes) => createHash('sha256').update(bytes).digest('hex');

/**
 * Fetches a pick's preview unless it is already kept, and refuses bytes whose hash is not the one the pick holds:
 * a preview the site re-encoded would bake a different file under the same provenance.
 * @param {(typeof STONE_SOUND_PICKS)[number]} pick
 * @returns {Promise<string>} the kept preview's path
 */
async function fetchPreview(pick) {
  const path = downloadPathOf(pick);
  if (!existsSync(path)) {
    const response = await fetch(pick.preview, { headers: { 'user-agent': USER_AGENT } });
    if (!response.ok) throw new Error(`${pick.preview}: ${response.status}`);
    const bytes = new Uint8Array(await response.arrayBuffer());
    if (sha256Of(bytes) !== pick.previewSha256) throw new Error(`${pick.preview}: not the preview this pick was baked from`);
    writeFileSync(path, bytes);
  }
  if (sha256Of(readFileSync(path)) !== pick.previewSha256) throw new Error(`${path}: not the preview this pick holds`);
  return path;
}

/**
 * Cuts a pick's one event out of its decoded take and bakes it to DAGGER.SND's format.
 * @param {(typeof STONE_SOUND_PICKS)[number]} pick
 * @param {number} sampleRate the take's rate
 * @param {Float32Array} monoSamples the take, mixed to mono
 * @returns {Uint8Array} 11025 Hz unsigned 8-bit samples
 */
function bakePick(pick, sampleRate, monoSamples) {
  const fromSample = Math.round(pick.startSeconds * sampleRate);
  // a copy, so the fades that bake applies to a trimmed view never reach the decoded take
  const take = monoSamples.slice(fromSample);
  return bake(take, sampleRate, { peak: pick.peak, maxSeconds: pick.maxSeconds, edges: [...pick.edges] });
}

if (isMain(import.meta.url)) {
  mkdirSync(DOWNLOAD_DIRECTORY, { recursive: true });
  mkdirSync(OUTPUT_DIRECTORY, { recursive: true });
  const previewPaths = new Map();
  for (const pick of STONE_SOUND_PICKS) previewPaths.set(pick, await fetchPreview(pick));
  console.log(
    'clip'.padEnd(52),
    'secs'.padStart(6),
    'attack'.padStart(8),
    'crest'.padStart(7),
    'tail'.padStart(7),
    'bright'.padStart(8),
  );
  await withDecoder(async (page) => {
    for (const pick of STONE_SOUND_PICKS) {
      const { rate, mono } = await decodeAudio(page, previewPaths.get(pick));
      const baked = bakePick(pick, rate, mono);
      writeFileSync(join(OUTPUT_DIRECTORY, pick.file), writeWav8(baked));
      console.log(measureLine(pick.file, measure(baked)));
    }
  });
}

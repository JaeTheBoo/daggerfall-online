// THE RECORDED CLIPS (vendor/cc0-sounds): every clip the sound mods ask for by name is a public-domain recording the
// owner chose by ear, cut at the name's rate (and a wind clip at its table's length); each is set to the level the mod's
// law gives it as it is decoded. Node decodes none (no AudioContext); the names, the files, the provenance and the
// levelling laws are read here.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { RECORDED, recordedClip, recordedClipOf, retro, RETRO, toLength, trimLead } from '../../src/audio/recordedClips.js';
import { BA_CLIPS, BA_RAIN_CLIP, BA_RAIN_LAYERS, betterAmbienceRecipe, IF_LOUDNESS, immersiveFootstepsClipInTurn, immersiveFootstepsRecipe, LEVEL_SPREAD_DB, RAIN_LEVEL } from '../../src/audio/synth/clips.js';
import { clipNames, SOUND_CLIP_QUALITY } from '../../src/systems/immersiveFootsteps.js';
import { baClipNames, MISSING_CLIPS } from '../../src/systems/betterAmbience.js';
import { WINDFALL_CLIP_TABLE } from '../../src/systems/windfallEffects.js';
import { windfallClip, windfallLevelOf, windfallVoiceFamily, WINDFALL_LEVEL } from '../../src/systems/windfall/windfallClips.js';
import { CSA_CLIP_FORMAT, CSA_OARS } from '../../src/systems/comeSailAway/csaSynth/csaClips.js';

const root = new URL('../../', import.meta.url);
const vendor = (p) => new URL(`vendor/cc0-sounds/${p}`, root);
const read = (p) => readFileSync(new URL(p, root), 'utf8');

test('RECORDED: every name the four mods ask for is a recording at its rate - Immersive Footsteps\' 105 in both qualities, Better Ambience\'s 29 (not water_001, which never was), Windfall\'s 27 at their table\'s length, the oar\'s sweep - and nothing else is cut (mutant: a name with no clip)', () => {
  const want = new Map();
  for (const q of [SOUND_CLIP_QUALITY.High, SOUND_CLIP_QUALITY.Low]) {
    for (const name of clipNames(q)) {
      const r = immersiveFootstepsRecipe(name);
      assert.ok(r, `${name}: a recipe`);
      want.set(`if/${r.recording}`, 44100);
    }
  }
  assert.equal(want.size, 105, 'both qualities play the one High recording');
  for (const name of baClipNames()) {
    if (MISSING_CLIPS.includes(name)) { assert.equal(betterAmbienceRecipe(name), null, `${name}: never was`); continue; }
    want.set(`ba/${name}`, betterAmbienceRecipe(name).rate);
  }
  for (const row of WINDFALL_CLIP_TABLE) want.set(`wind/${row.name}`, row.rate);
  for (const [name, recording] of Object.entries(CSA_OARS)) if (recording) want.set(`csa/${recording}`, CSA_CLIP_FORMAT[name].rate);
  assert.deepEqual(Object.keys(RECORDED.clips).sort(), [...want.keys()].sort(), 'exactly the names asked for');
  for (const [key, rate] of want) {
    const c = RECORDED.clips[key];
    assert.equal(c.rate, rate, `${key}: its rate`);
    assert.ok(existsSync(vendor(c.file)), `${key}: ${c.file} on disk`);
    assert.ok(c.file.endsWith(key === `ba/${BA_RAIN_CLIP}` ? '.wav' : '.mp3'), `${key}: the rain loop a WAV (no decoder's lead-in breaks its seam), the rest MP3`);
  }
  for (const row of WINDFALL_CLIP_TABLE) assert.ok(Math.abs(RECORDED.clips[`wind/${row.name}`].samples - row.samples) <= 2, `${row.name}: its table's length`);
  assert.equal(RECORDED.clips[`ba/${BA_RAIN_CLIP}`].samples, Math.round(29.546 * RAIN_LEVEL.rate), 'the rain loop: 29.546 s');
  assert.deepEqual(BA_RAIN_LAYERS, [BA_RAIN_CLIP], 'the rain is one recording');
  let bytes = 0;
  for (const c of Object.values(RECORDED.clips)) bytes += statSync(vendor(c.file)).size;
  assert.ok(bytes < 8 * 2 ** 20, `${(bytes / 2 ** 20).toFixed(1)} MB`);
});

test('RECORDED: every clip names the packs it was cut from, and every pack is public domain - CC0 or the Public Domain Mark - with its page in the folder\'s README (mutant: a pack under other terms)', () => {
  const readme = readFileSync(vendor('README.md'), 'utf8');
  const used = new Set(Object.values(RECORDED.clips).flatMap((c) => c.sources));
  assert.deepEqual([...used].sort(), Object.keys(RECORDED.packs).sort(), 'every pack used, and only those');
  for (const [dir, p] of Object.entries(RECORDED.packs)) {
    assert.match(p.licence, /^(CC0|Public Domain Mark)/, `${dir}: ${p.licence}`);
    assert.match(p.page, /^https:\/\/(opengameart\.org|archive\.org)\//, `${dir}: its page`);
    assert.ok(readme.includes(p.page), `${dir}: in the README`);
  }
  const sources = JSON.parse(read('tools/ownSounds/sources.json')).packs;
  for (const dir of used) assert.ok(sources.some((s) => s.dir === dir), `${dir}: the build fetches it`);
});

test('RECORDED: the decoder\'s lead-in is trimmed to a millisecond before a one-shot\'s onset, never past its cap; a clip is cut or padded to its length (mutants: the onset cut into, no cap)', () => {
  const rate = 44100;
  const x = new Float32Array(rate / 10);
  for (let i = 1200; i < x.length; i++) x[i] = Math.sin(i) * Math.exp(-(i - 1200) / 800);
  const t = trimLead(x, rate);
  assert.equal(x.length - t.length, 1200 - 44, 'from 1 ms before the onset');
  assert.equal(t[44], x[1200]);
  const late = new Float32Array(rate / 5);
  late[rate / 10] = 1;
  assert.equal(trimLead(late, rate).length, late.length, 'an onset past the cap: left whole');
  assert.equal(trimLead(x.subarray(1200), rate).length, x.length - 1200, 'no lead-in: whole');
  assert.deepEqual([...toLength(Float32Array.of(1, 2, 3), 2)], [1, 2]);
  assert.deepEqual([...toLength(Float32Array.of(1, 2), 4)], [1, 2, 0, 0]);
});

test('RECORDED: the Low quality is the High recording under 7 kHz and on 8 bits, at 22.05 kHz; each Immersive Footsteps clip is set to its kind\'s level, the same in both qualities (mutants: the retro filter dropped, a kind misread)', () => {
  assert.deepEqual({ ...RETRO }, { rate: 22050, lowpassHz: 7000, bits: 8 });
  const tone = (hz) => Float32Array.from({ length: 22050 }, (_, i) => 0.5 * Math.sin((2 * Math.PI * hz * i) / 22050));
  const power = (x) => x.slice(4000).reduce((s, v) => s + v * v, 0) / (x.length - 4000);
  assert.ok(power(retro(tone(10000))) < power(tone(10000)) * 0.3, '10 kHz falls away');
  assert.ok(power(retro(tone(1000))) > power(tone(1000)) * 0.9, '1 kHz stays');
  for (const v of retro(tone(1000))) assert.ok(Math.abs(v * 128 - Math.round(v * 128)) < 1e-6, 'on 8 bits');
  const kind = (name) => immersiveFootstepsRecipe(name).loudness;
  const near = (v, base) => Math.abs(v - base) <= LEVEL_SPREAD_DB + 1e-9;
  assert.ok(near(kind('HQ_Grass_Footstep_1'), IF_LOUDNESS.step));
  assert.ok(near(kind('HQ_Shallow_Water_Footstep_1'), IF_LOUDNESS.wade));
  assert.ok(near(kind('HQ_Deep_Water_Footstep_1'), IF_LOUDNESS.swim));
  assert.ok(near(kind('HQ_Plate_Swaying_2'), IF_LOUDNESS.sway));
  assert.ok(near(kind('HQ_Plate_Hard_Landing_1'), IF_LOUDNESS.landing));
  assert.ok(near(kind('HQ_Plate_Hard_Landing_2'), IF_LOUDNESS.hurtLanding));
  assert.ok(near(kind('HQ_Water_Landing_1'), IF_LOUDNESS.waterLanding));
  const hi = immersiveFootstepsRecipe('HQ_Wood_Footstep_2'), lo = immersiveFootstepsRecipe('LQ_Wood_Footstep_2');
  assert.deepEqual([hi.recording, hi.loudness, hi.retro, lo.retro, lo.rate], [lo.recording, lo.loudness, false, true, 22050], 'one sound in two qualities');
  assert.equal(immersiveFootstepsRecipe('HQ_Grass_Footstep_7'), null);
  const w = betterAmbienceRecipe('sfx_footstep_wood_002');
  assert.ok(Math.abs(w.loudness - BA_CLIPS.sfx_footstep_wood.loudness) <= LEVEL_SPREAD_DB);
  assert.deepEqual(betterAmbienceRecipe(BA_RAIN_CLIP), { rate: 22050, loop: true, loudness: null }, 'the rain set by its RMS');
});

test('RECORDED: a wind clip is set to its family\'s level - a gust and a ruffle by their peak, a passage by its RMS under a peak cap (mutant: a gust set by its RMS)', () => {
  assert.deepEqual({ ...WINDFALL_LEVEL }, { gustPeak: 0.53, passageRms: 0.05, passagePeak: 0.45, rufflePeak: 0.6 });
  const x = Float32Array.from({ length: 1000 }, (_, i) => (i === 10 ? 0.5 : 0.01 * Math.sin(i)));
  assert.equal(windfallLevelOf('gust', x), 0.53 / 0.5);
  assert.equal(windfallLevelOf('ruffle', x), 0.6 / 0.5);
  assert.equal(windfallLevelOf('blowing', x), 0.45 / 0.5, 'a passage\'s peak caps it');
  const even = Float32Array.from({ length: 1000 }, (_, i) => 0.1 * Math.sin(i / 3));
  const rms = Math.sqrt(even.reduce((s, v) => s + v * v, 0) / even.length);
  assert.ok(Math.abs(windfallLevelOf('whistling', even) - 0.05 / rms) < 1e-9, 'an even passage by its RMS');
  assert.deepEqual(['wind_gust_01', 'wind_blowing_02_ultrasoft', 'whistling_wind_03_ultrasoft', 'open_wind_01_ultrasoft', 'leaf_ruffle_06'].map(windfallVoiceFamily), ['gust', 'blowing', 'whistling', 'open', 'ruffle']);
});

test('RECORDED: node decodes nothing - every door answers null with no browser, and the wiring sets each clip\'s level as it is decoded (by source)', async () => {
  assert.equal(await recordedClip('if', 'Grass_Footstep_1'), null);
  assert.equal(await immersiveFootstepsClipInTurn('HQ_Grass_Footstep_1'), null);
  assert.equal(await windfallClip(WINDFALL_CLIP_TABLE[0]), null);
  assert.ok(recordedClipOf('if', 'Grass_Footstep_1') && !recordedClipOf('if', 'Grass_Footstep_9'));
  // Vite rewrites only the literal call: a cast round import.meta hides it, and the game fetches nothing
  assert.match(read('src/audio/recordedClipUrls.js'), /\?\s+import\.meta\.glob\('\.\.\/\.\.\/vendor\/cc0-sounds\/clips\/\*\/\*\.\{mp3,wav\}'/);
  const clips = read('src/audio/synth/clips.js');
  assert.match(clips, /const samples = recipe\.retro \? retro\(clip\.samples\) : clip\.samples;\n\s+return \{ samples: Float32Array\.from\(loudnessTo\(samples, clip\.rate, recipe\.loudness\)\), rate: clip\.rate \};/);
  assert.match(clips, /recordedClip\('ba', name, \{ rate: recipe\.rate, oneShot: !recipe\.loop \}\)/);
  assert.match(read('src/systems/windfall/windfallClips.js'), /const samples = toLength\(made\.samples, Math\.max\(2, Math\.floor\(clip\.samples\)\)\);/);
  assert.match(read('src/systems/comeSailAway/csaSynth/csaClips.js'), /loudnessTo\(clip\.samples, fmt\.rate, CSA_CLIP_LEVEL\.strokeLoudness\)/);
  assert.match(read('src/systems/windfallEffects.js'), /const \{ windfallClip \} = await import\('\.\/windfall\/windfallClips\.js'\);/);
});

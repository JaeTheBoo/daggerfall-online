// Where one forge layer pokes through another in a composed frame (tools/sprite-forge/clipcheck.py): a shirt through
// a cuirass, the body through a robe, a tail through a jerkin. The check weighs every pair a look can wear as
// composeFrame does, and `--write` keeps what it measured in tools/sprite-forge/clipped/<body>.json. These hold that
// record to the strips as they stand and to tools/clipBaseline.json, which only goes down.
//
//   - CL1 each animation the index draws has a record measured on its strips as they stand
//   - CL2 no pair pokes through over its baseline, or over the threshold where it has none; a pair under its
//     baseline lowers it
//   - CL3 the record names only layers and animations the index draws, and pairs over the threshold
//   - CL4 the ratchet: over its baseline or past the threshold fails, under it lowers it
//   - CL5 the check weighs as the composer does: its parts, its tail's and seam's reach and its form's edge are the composer's
//
// Bytes only: no strip is decoded. After strips are drawn again: python -I tools/sprite-forge/clipcheck.py --write,
// then --lower.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { layerPath, PART, TAIL_UNDER, FORM_EDGE, SEAM_REACH } from '../../../src/systems/studioArt/forgeLayers.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const STUDIO = join(root, 'public/art/studio');
const CLIPPED = join(root, 'tools/sprite-forge/clipped');
const BASELINE = JSON.parse(readFileSync(join(root, 'tools/clipBaseline.json'), 'utf8'));
const hasArt = existsSync(join(STUDIO, layerPath('male', 'body', 'walk')));
const MEASURE = 'python -I tools/sprite-forge/clipcheck.py --body <body> --anims <anim> --write';

/** A body's record: by animation, the mark of the strips it was measured on and each pair's worst frame. */
const recordOf = (body) => {
  const path = join(CLIPPED, `${body}.json`);
  return existsSync(path) ? JSON.parse(readFileSync(path, 'utf8')) : {};
};

/** The strips of `anim` as they stand, as clipcheck.py `Strips.mark` hashes them: each layer the index draws there whose
 *  strips are in the folder, by name, its name, order and cover and its colour's and depth's bytes. */
function markOf(body, anim) {
  const h = createHash('sha256');
  const names = Object.entries(LOOKS.bodies[body].layers).filter(([, anims]) => anims.includes(anim)).map(([n]) => n).sort();
  for (const name of names) {
    const paths = [false, true].map((depth) => join(STUDIO, layerPath(body, name, anim, depth)));
    if (!paths.every((p) => existsSync(p))) continue;
    const order = /** @type {any} */ (LOOKS.order)?.[name] ?? 0, cover = /** @type {any} */ (LOOKS.cover)?.[name] ?? 0;
    h.update(`${name} ${order.toFixed(6)} ${cover.toFixed(6)}\n`);
    for (const p of paths) h.update(readFileSync(p));
  }
  return h.digest('hex').slice(0, 12);
}

/** Each pair's worst frame over every animation a body's record holds. @returns {Record<string, number>} */
function worstOf(record) {
  /** @type {Record<string, number>} */
  const out = {};
  for (const { pairs } of Object.values(record)) {
    for (const [pair, peak] of Object.entries(pairs)) out[pair] = Math.max(out[pair] ?? 0, peak);
  }
  return out;
}

/** The ratchet: the pairs measured over their baseline (or over the threshold with none), and those under it. */
function verdict(worst, base, threshold) {
  const over = Object.entries(worst).filter(([pair, peak]) => peak > (base[pair] ?? threshold)).map(([pair, peak]) => `${pair} ${peak}`);
  const lower = Object.entries(base).filter(([pair, peak]) => (worst[pair] ?? 0) < peak).map(([pair]) => pair);
  return { over, lower };
}

test('CL1: each animation the index draws has a record measured on its strips as they stand', { skip: !hasArt && 'no forge strips' }, () => {
  for (const body of Object.keys(LOOKS.bodies)) {
    const record = recordOf(body);
    const stale = Object.keys(LOOKS.bodies[body].anims).filter((anim) => record[anim]?.mark !== markOf(body, anim));
    assert.deepEqual(stale, [], `${body}: strips not measured as they stand - ${MEASURE}, then --lower`);
  }
});

test('CL2: no pair pokes through over its baseline, and the baseline only goes down', { skip: !hasArt && 'no forge strips' }, () => {
  for (const body of Object.keys(LOOKS.bodies)) {
    const { over, lower } = verdict(worstOf(recordOf(body)), BASELINE[body] ?? {}, BASELINE.threshold);
    assert.deepEqual(over.slice(0, 20), [], `${body}: ${over.length} pairs poke through (inner outer texels): fix the layer, the fit or the composer (clipcheck.py --sheet shows them)`);
    assert.deepEqual(lower.slice(0, 20), [], `${body}: ${lower.length} pairs poke through less - lower the baseline: python -I tools/sprite-forge/clipcheck.py --lower`);
  }
});

test('CL3: the record names only layers and animations the index draws, and pairs over the threshold', () => {
  assert.ok(Number.isInteger(BASELINE.threshold) && BASELINE.threshold >= 0, 'a threshold in texels a frame');
  for (const body of Object.keys(LOOKS.bodies)) {
    const own = LOOKS.bodies[body];
    for (const [anim, { mark, pairs }] of Object.entries(recordOf(body))) {
      assert.ok(own.anims[anim], `${body}: no animation ${anim}`);
      assert.match(mark, /^[0-9a-f]{12}$/);
      for (const [pair, peak] of Object.entries(pairs)) {
        const [inner, outer] = pair.split(' ');
        assert.ok(own.layers[inner]?.includes(anim) && own.layers[outer]?.includes(anim), `${body} ${anim}: ${pair}`);
        assert.ok(peak > BASELINE.threshold, `${body} ${anim}: ${pair} at ${peak}, under the threshold`);
      }
    }
    for (const pair of Object.keys(BASELINE[body] ?? {})) assert.equal(pair.split(' ').length, 2, pair);
  }
});

test('CL4: the ratchet: over its baseline or past the threshold fails, under it lowers it', () => {
  const { over, lower } = verdict({ 'a b': 9, 'c d': 5, 'e f': 3 }, { 'a b': 9, 'c d': 6, 'g h': 7 }, 4);
  assert.deepEqual(over, []);
  assert.deepEqual(lower, ['c d', 'g h']);
  assert.deepEqual(verdict({ 'a b': 10, 'x y': 5 }, { 'a b': 9 }, 4).over, ['a b 10', 'x y 5']);
});

test('CL5: the check weighs as the composer does: its parts, its tail\'s and seam\'s reach and its form\'s edge are the composer\'s', () => {
  const src = readFileSync(join(root, 'tools/sprite-forge/clipcheck.py'), 'utf8');
  const parts = Object.fromEntries([...src.match(/^PART = \{([^}]*)\}/m)[1].matchAll(/'(\w+)': (\d+)/g)].map((m) => [m[1], Number(m[2])]));
  assert.deepEqual(parts, { ...PART });
  assert.equal(Number(src.match(/^TAIL_UNDER = ([\d.]+)/m)[1]), TAIL_UNDER);
  assert.equal(Number(src.match(/^JUMP = ([\d.]+)/m)[1]), FORM_EDGE);
  assert.equal(Number(src.match(/^SEAM_REACH = ([\d.]+)/m)[1]), SEAM_REACH);
});

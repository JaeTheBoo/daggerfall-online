// Every forge strip fits the bare body that stands now (tools/sprite-forge/layers.py `write_fitted`). A layer's strip
// is listed in tools/sprite-forge/fitted/<body>.json under the hash of the body strips it was drawn over, in its
// animation. When the body is drawn again, every strip drawn over the old one fails here until it is drawn again: a
// garment drawn on a broader body lies behind the new one, and the skin shows through it.
//
//   - FIT1 each layer the index lists, in each animation, is listed under its body's strips as they stand now
//   - FIT2 the list names only layers and animations the index has
//
// Bytes only: no strip is decoded.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { layerPath } from '../../../src/systems/studioArt/forgeLayers.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const STUDIO = join(root, 'public/art/studio');
const FITTED = join(root, 'tools/sprite-forge/fitted');
const hasArt = existsSync(join(STUDIO, layerPath('male', 'body', 'walk')));

/** The bare body's strips in `anim`, colour then depth, as layers.py `fitted_mark` hashes them; null with none. */
function bodyMark(body, anim) {
  const h = createHash('sha256');
  for (const depth of [false, true]) {
    const path = join(STUDIO, layerPath(body, 'body', anim, depth));
    if (!existsSync(path)) return null;
    h.update(readFileSync(path));
  }
  return h.digest('hex').slice(0, 12);
}

/** A body's fitted list: by animation, each mark's layers as a set. */
function fittedOf(body) {
  const raw = JSON.parse(readFileSync(join(FITTED, `${body}.json`), 'utf8'));
  return Object.fromEntries(Object.entries(raw).map(([anim, marks]) =>
    [anim, Object.fromEntries(Object.entries(/** @type {Record<string, string[]>} */ (marks)).map(([m, names]) => [m, new Set(names)]))]));
}

test('FIT1: every layer strip is drawn over the bare body strips that stand now', { skip: !hasArt && 'no forge strips' }, () => {
  for (const [body, own] of Object.entries(LOOKS.bodies)) {
    const fitted = fittedOf(body);
    /** @type {Record<string, string | null>} */
    const marks = {};
    const stale = [];
    for (const [layer, anims] of Object.entries(own.layers)) {
      if (layer.startsWith('body')) continue;   // a body: the bare one, or a beast race's drawn in its place
      for (const anim of /** @type {string[]} */ (anims)) {
        const mark = (marks[anim] ??= bodyMark(body, anim));
        if (mark && !fitted[anim]?.[mark]?.has(layer)) stale.push(`${layer}_${anim}`);
      }
    }
    assert.equal(stale.length, 0, `${body}: ${stale.length} strips not drawn over the body as it stands, e.g. ${stale.slice(0, 12).join(' ')}`);
  }
});

test('FIT2: the fitted lists name only layers and animations the index draws', () => {
  for (const [body, own] of Object.entries(LOOKS.bodies)) {
    const extra = [];
    for (const [anim, marks] of Object.entries(fittedOf(body))) {
      for (const names of Object.values(marks)) for (const layer of names) if (!own.layers[layer]?.includes(anim)) extra.push(`${layer}_${anim}`);
    }
    assert.deepEqual(extra, [], `${body}: listed but not drawn`);
  }
});

// The files the forge writes beside its index stay the index's: each body's points (forgepoints.py) name every
// animation it draws, on its cell and root and with a picture a frame; each strip the index lists has a key in its
// body's keys at the cell it was drawn on (layers.py `Keys`), and no key names a strip the index does not list. A file
// left behind by a render or a merge fails here, not in the game.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };

const read = (p) => JSON.parse(readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8'));

test('FD1: each body\'s points name every animation it draws, on its cell and root, a picture a frame in each view', () => {
  for (const body of ['male', 'female']) {
    const points = read(`src/systems/studioArt/forgePoints-${body}.json`);
    const anims = LOOKS.bodies[body].anims;
    assert.deepEqual(Object.keys(points.anims).sort(), Object.keys(anims).sort(), `${body}: the same animations`);
    for (const [anim, at] of Object.entries(anims)) {
      const p = points.anims[anim];
      assert.deepEqual([p.cell, p.root], [at.cell, at.root], `${body} ${anim}: its cell and root`);
      assert.equal(p.views.length, 5, `${body} ${anim}: five views`);
      for (const view of p.views) assert.equal(view.length, at.frames, `${body} ${anim}: a frame each`);
    }
  }
});

test('FD2: every strip the index lists is keyed at the cell it is drawn on, and no key names a strip it does not list', () => {
  for (const [name, body] of Object.entries(LOOKS.bodies)) {
    const path = `tools/sprite-forge/keys/keys-${name}.json`;
    if (!existsSync(new URL(`../../../${path}`, import.meta.url))) continue;
    const keys = read(path);
    const listed = new Set();
    for (const [layer, anims] of Object.entries(body.layers)) {
      for (const anim of anims) {
        const strip = `${layer}_${anim}`;
        listed.add(strip);
        const at = body.cells?.[layer]?.[anim] ?? body.anims[anim];
        assert.ok(keys[strip], `${name} ${strip}: keyed`);
        assert.deepEqual(keys[strip].cell, [at.cell, at.root], `${name} ${strip}: keyed at its cell`);
      }
    }
    const stray = Object.keys(keys).filter((strip) => !listed.has(strip));
    assert.deepEqual(stray, [], `${name}: no key without its strip`);
  }
});

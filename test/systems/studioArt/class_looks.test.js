import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { CLASS_ARCHIVES } from '../../../src/characters/enemy/classKits.js';
import { TOWNSFOLK, TOWNSFOLK_ARCHIVES } from '../../../src/characters/mobile/townsfolkKits.js';
import { TextureFile, texName } from '../../../src/formats/textureFile.js';
import { classLooks } from '../../../tools/sprite-forge/classLooks.mjs';

const ROOT = new URL('../../../', import.meta.url);
const LOOKS = JSON.parse(readFileSync(new URL('src/systems/studioArt/forgeLooks.json', ROOT), 'utf8'));
const ARENA2 = process.env.ARENA2_PATH;
const archives = () => {
  const out = new Set(TOWNSFOLK_ARCHIVES);
  for (let id = 128; id <= 146; id++) for (const k of ['maleTexture', 'femaleTexture']) out.add(ENEMY_BASICS[id][k]);
  return [...out].sort();
};

test('class looks: every class foe\'s archive, either sex, and every townsfolk archive has a forged look and an outfit of its own', () => {
  for (const archive of archives()) {
    assert.ok(LOOKS.looks[archive], `${archive} has a look: no class foe draws Daggerfall's sprite`);
    assert.ok(CLASS_ARCHIVES[archive] || TOWNSFOLK[archive], `${archive} names the class or the person it is drawn as`);
  }
});

test('class looks: each look wears what classLooks.mjs makes of the kits (run it when classKits.js changes)', () => {
  const made = JSON.parse(readFileSync(new URL('tools/sprite-forge/specs/class-looks.json', ROOT), 'utf8'));
  assert.deepEqual(classLooks(), made);
  for (const [archive, own] of Object.entries(made)) {
    const look = LOOKS.looks[archive];
    assert.equal(look.body, own.body, archive);
    // each layer of its outfit drawn in every move the look plays, the rest left off until they are rendered
    const drawn = LOOKS.bodies[own.body].layers;
    const anims = new Set([...look.records, ...look.own].map((r) => r.anim));
    const worn = own.gear.filter((g) => [...anims].every((a) => drawn[g]?.includes(a)));
    assert.deepEqual(look.gear.filter((g) => g !== 'spark'), worn, `${archive}: layers.py --index`);
    assert.deepEqual(look.dyes ?? {}, Object.fromEntries(Object.entries(own.dyes).filter(([g]) => worn.includes(g))), archive);
  }
});

test('class looks: a caster\'s records 20-24 play the spell, a thirty-record archive\'s 25-29 the bow', () => {
  for (let id = 128; id <= 146; id++) {
    const b = ENEMY_BASICS[id];
    for (const archive of [b.maleTexture, b.femaleTexture]) {
      const recs = LOOKS.looks[archive].records;
      if (b.hasSpellAnimation) assert.ok(recs.slice(20, 25).every((r) => r.anim === 'spell'), `${id} on ${archive}`);
      if (recs.length === 30) assert.ok(recs.slice(25).every((r) => r.anim === 'bow'), `${archive}`);
    }
  }
});

test('class looks (ARENA2): each look has its archive\'s records, each its own frame count', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, () => {
  for (const archive of archives()) {
    const path = join(ARENA2, texName(archive));
    if (!existsSync(path)) continue;
    const t = new TextureFile();
    t.load(new Uint8Array(readFileSync(path)), texName(archive));
    const recs = LOOKS.looks[archive].records;
    assert.equal(recs.length, t.recordCount, `${archive} records`);
    recs.forEach((r, i) => {
      assert.equal(r.frames, t.getFrameCount(i), `${archive} record ${i}`);
      if (r.keys) assert.equal(r.keys.length, r.frames, `${archive} record ${i} keys`);
    });
  }
});

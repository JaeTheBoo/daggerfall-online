// The casting hands' forged frames (src/combat/castForge.js): the frames against their catalogue and the forge's spec
// (tools/sprite-forge/specs/CAST.json), the loader taking them all or none, and both draws wearing their layers - the
// two hands of a cast and the one spell hand beside a weapon.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readPng } from '../../tools/pngIO.mjs';
import { CAST_FORGE_DIR, CAST_LAYERS, CAST_LIGHTS, CAST_OUTFIT, CAST_RECORDS, castForgeFiles, castFrameFile, castLayerNames, castSetFiles } from '../../src/combat/castForge.js';
import { RUN_SETS } from '../../src/combat/runForge.js';
import { fistRecordLook } from '../../src/combat/fistArmour.js';
import { snapForgeFrame } from '../../src/combat/forgeFrames.js';
import { frameToColor32 } from '../../src/combat/fpsWeapon.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { CLIMB_LAYERS, CLIMB_OUTFIT } from '../../src/combat/climbForge.js';
import { ELEMENT_TYPES, NATIVE_SPELL_W, SMALL_FRAME_ADJUST, RIGHT_HAND_UV, attachCastForgeArt, drawSpellCastHands, loadCastForgeArt, loadSpellCastArt, spellHandRects } from '../../src/combat/fpsSpellCasting.js';
import { drawSpellHand } from '../../src/combat/twoHands/spellHand.js';

const root = new URL('../../', import.meta.url);
const rd = (p) => readFileSync(new URL(p, root));
const spec = JSON.parse(rd('tools/sprite-forge/specs/CAST.json'));
const png = (r, layer) => readPng(rd(`public/${castFrameFile(r, layer)}`));
/** A palette whose colours are their own indices' greys, but for one band of tan: enough for the snap to find a home. */
const rgbAt = (i) => (i < 64 ? [i * 3, i * 2, i] : [i, i, i]);
const palette = { getRed: (i) => rgbAt(i)[0], getGreen: (i) => rgbAt(i)[1], getBlue: (i) => rgbAt(i)[2], get: (i) => ({ r: rgbAt(i)[0], g: rgbAt(i)[1], b: rgbAt(i)[2] }) };

test('CAST-FORGE the catalogue is the spec: each record its canvas, the small frames 40 in, every element named in the game\'s order', () => {
  assert.equal(spec.weapon, 'castarm');
  assert.equal(spec.records.length, CAST_RECORDS.length);
  spec.records.forEach((rec, r) => {
    assert.deepEqual(rec.canvas, [CAST_RECORDS[r].width, CAST_RECORDS[r].height], `record ${r}`);
    const small = r === 0 || r === 5;   // FPSSpellCasting's small frames, pushed in by SMALL_FRAME_ADJUST of the screen
    assert.deepEqual(rec.screen, [small ? Math.round(SMALL_FRAME_ADJUST * NATIVE_SPELL_W) : 0, 200 - rec.canvas[1]], `record ${r}: bottom-aligned`);
    assert.equal(rec.series.name, `cast-${r}`);
    assert.equal(rec.series.frames, 1);
  });
  assert.deepEqual(Object.keys(spec.elements), [...CAST_LIGHTS]);
  for (const [name, e] of Object.entries(ELEMENT_TYPES)) assert.equal(CAST_LIGHTS[e], { Fire: 'fire', Cold: 'frost', Poison: 'poison', Shock: 'shock', Magic: 'magic' }[name]);
  assert.deepEqual(CAST_LAYERS, CLIMB_LAYERS, 'the casting arm is the climbing arm: the same layers');
  assert.deepEqual(CAST_OUTFIT, CLIMB_OUTFIT, 'and the same garments');
});

test('CAST-FORGE a record wears its garments, then its element\'s light; no light, no layers', () => {
  assert.deepEqual(castLayerNames(ELEMENT_TYPES.Fire), ['linen', 'gauntlet', 'fire']);
  assert.deepEqual(castLayerNames(ELEMENT_TYPES.Magic, { hand: 'plate' }), ['linen', 'plate', 'magic'], 'armour swaps a garment');
  assert.equal(castLayerNames(9), null);
  assert.equal(castFrameFile(3, 'shock'), `${CAST_FORGE_DIR}shock/cast-3.png`);
  const files = castForgeFiles();
  assert.equal(files.length, CAST_RECORDS.length * (CAST_LAYERS.length + CAST_LIGHTS.length), 'every garment\'s and every light\'s frames, once each');
  assert.equal(new Set(files).size, files.length);
});

test('CAST-FORGE the frames: each its record\'s size, edges hard; the glove and the light never grey; no light at rest', () => {
  for (const file of castForgeFiles()) {
    const r = Number(/cast-(\d)\.png$/.exec(file)[1]);
    const p = readPng(rd(`public/${file}`));
    assert.deepEqual([p.width, p.height], [CAST_RECORDS[r].width, CAST_RECORDS[r].height], file);
    let drawn = 0;
    for (let i = 0; i < p.width * p.height; i++) {
      const a = p.data[i * 4 + 3];
      assert.ok(a === 0 || a === 255, `${file}: texel ${i} half clear`);
      if (!a) continue;
      drawn++;
      // the glove and the light are never grey, which the snap reads as metal (the sleeve is grey, as the fists' is)
      const [R, G, B] = p.data.subarray(i * 4, i * 4 + 3);
      if (!file.includes(`/${CAST_OUTFIT.arm}/`)) assert.ok(!(R === G && G === B), `${file}: texel ${i} grey, which the snap reads as metal`);
    }
    // the glove is on every record (the sleeve under its long cuff barely shows); the light gathers from the second on
    const light = CAST_LIGHTS.some((l) => file.includes(`/${l}/`));
    if (file.includes(`/${CAST_OUTFIT.hand}/`)) assert.ok(drawn > 300, `${file}: the hand drawn`);
    else if (light && r === 0) assert.equal(drawn, 0, `${file}: no light at rest (the readied hands' frame)`);
    else if (light) assert.ok(drawn > 40, `${file}: its light drawn`);
  }
  // the light lies over the hand where it is in front and is cut where it is behind: never the whole hand
  for (const l of CAST_LIGHTS) {
    const hand = png(3, 'gauntlet'), lit = png(3, l);
    let over = 0, on = 0;
    for (let i = 0; i < hand.width * hand.height; i++) if (hand.data[i * 4 + 3]) { on++; if (lit.data[i * 4 + 3]) over++; }
    assert.ok(over > 0 && over < on * 0.5, `${l}: the light wraps the hand (${over} of ${on})`);
  }
});

/** The loader's doors: each file's picture from the build, or a broken one. */
const doors = (broken = null) => {
  const uploads = [];
  return {
    uploads,
    renderer: { uploadTexture: (kind, key) => (uploads.push(key), { key }) },
    fetchArt: async (file) => { if (file === broken) throw new Error('404'); return file; },
    decode: async (file) => png(Number(/cast-(\d)/.exec(file)[1]), file.split('/')[2]),
  };
};

test('CAST-FORGE the loader takes every record\'s layers, garments first, or none at all', async () => {
  const d = doors();
  const art = await loadCastForgeArt(palette, d.renderer, ELEMENT_TYPES.Shock, d);
  assert.equal(art.forged, true);
  assert.equal(art.element, ELEMENT_TYPES.Shock);
  assert.equal(art.records.length, 6);
  art.records.forEach((rec, r) => {
    assert.deepEqual([rec.width, rec.height], [CAST_RECORDS[r].width, CAST_RECORDS[r].height]);
    assert.deepEqual(rec.layers.map((t) => t.key), ['linen', 'gauntlet', 'shock'].map((l) => `fpsc:forge:${castFrameFile(r, l)}`));
  });
  const broken = doors(castFrameFile(4, 'gauntlet'));
  const warn = console.warn;
  console.warn = () => {};
  try {
    assert.equal(await loadCastForgeArt(palette, broken.renderer, ELEMENT_TYPES.Shock, broken), null, 'one frame missing: the classic art stands in');
    const wrong = doors();
    wrong.decode = async () => ({ width: 3, height: 3, data: new Uint8Array(36) });
    assert.equal(await loadCastForgeArt(palette, wrong.renderer, ELEMENT_TYPES.Fire, wrong), null, 'a frame not its record\'s size is no frame');
  } finally {
    console.warn = warn;
  }
  assert.equal(await loadCastForgeArt(palette, d.renderer, 9, d), null, 'an element with no light');
});

test('CAST-FORGE the classic hands stand at once; the forge\'s are laid over them once every frame is in, never half, and never with the forge\'s art off', async () => {
  const d = doors();
  // a plain casting CIF: six single-frame records of the casting records' own sizes
  const bytes = () => {
    const parts = CAST_RECORDS.map(({ width: w, height: h }) => {
      const b = new Uint8Array(12 + w * h);
      const v = new DataView(b.buffer);
      v.setInt16(4, w, true); v.setInt16(6, h, true); v.setUint16(8, 0, true); v.setUint16(10, w * h, true);
      b.fill(1, 12);
      return b;
    });
    const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
    let at = 0;
    for (const p of parts) { out.set(p, at); at += p.length; }
    return out;
  };
  const art = await loadSpellCastArt(async () => bytes(), palette, d.renderer, ELEMENT_TYPES.Poison);
  assert.ok(!art.forged && art.records.every((rec) => rec.tex), 'the classic archive\'s hands first');
  assert.equal(await attachCastForgeArt(art, palette, d.renderer, ELEMENT_TYPES.Poison, d), art);
  assert.equal(art.forged, true, 'then the forge\'s, on the same art the rig holds');
  assert.equal(art.records[5].layers.length, 3);
  // the forge's art off: the classic hands, its frames never fetched
  const unforged = await loadSpellCastArt(async () => bytes(), palette, d.renderer, ELEMENT_TYPES.Shock);
  let fetched = 0;
  await attachCastForgeArt(unforged, palette, d.renderer, ELEMENT_TYPES.Shock, { ...d, on: false, fetchArt: (file) => { fetched++; return d.fetchArt(file); } });
  assert.ok(!unforged.forged && unforged.records.every((rec) => rec.tex) && fetched === 0, 'the forge\'s art off: the classic hands alone');
  const slow = await loadSpellCastArt(async () => bytes(), palette, d.renderer, ELEMENT_TYPES.Fire);
  attachCastForgeArt(slow, palette, d.renderer, ELEMENT_TYPES.Fire, { ...d, fetchArt: () => new Promise(() => {}) });
  await new Promise((res) => setTimeout(res, 0));
  assert.ok(!slow.forged && slow.records[0].tex, 'a fetch that never answers leaves the classic hands drawing');
  const warn = console.warn;
  console.warn = () => {};
  try {
    const broken = doors(castFrameFile(2, 'fire'));
    const kept = await loadSpellCastArt(async () => bytes(), palette, broken.renderer, ELEMENT_TYPES.Fire);
    await attachCastForgeArt(kept, palette, broken.renderer, ELEMENT_TYPES.Fire, broken);
    assert.ok(!kept.forged, 'a frame missing: the classic hands stay, whole');
  } finally {
    console.warn = warn;
  }
});

test('CAST-FORGE both hands of a cast wear every layer, the right mirrored; the forged fire\'s fourth frame is no small one', () => {
  const calls = [];
  const renderer = { drawScreenQuad: (tex, dst, src) => calls.push({ tex, dst, src }) };
  const canvas = { width: 600, height: 400 };
  const art = { element: ELEMENT_TYPES.Fire, forged: true, records: CAST_RECORDS.map((s, r) => ({ ...s, layers: ['a', 'b', 'c'].map((l) => `${l}${r}`) })) };
  assert.equal(drawSpellCastHands(renderer, canvas, art, 4, { offsetHeight: 0 }), true);
  assert.deepEqual(calls.map((c) => c.tex), ['a4', 'a4', 'b4', 'b4', 'c4', 'c4'], 'each layer in order, both hands');
  const { left, right } = spellHandRects(canvas, CAST_RECORDS[4], { frameIndex: 4, element: null, offsetHeight: 0 });
  assert.equal(left.x, 0, 'the classic fire\'s small fourth frame does not push the forged hand in');
  for (let i = 0; i < 6; i += 2) {
    assert.deepEqual(calls[i].dst, left);
    assert.equal(calls[i].src, undefined);
    assert.deepEqual(calls[i + 1].dst, right);
    assert.deepEqual(calls[i + 1].src, RIGHT_HAND_UV);
  }
  calls.length = 0;
  drawSpellCastHands(renderer, canvas, art, 0, { offsetHeight: 0 });
  assert.equal(calls[0].dst.x, canvas.width * SMALL_FRAME_ADJUST, 'the small frames still sit in');
});

test('CAST-FORGE the spell hand beside a weapon wears every layer on its own side alone, lowered by its guard', () => {
  const calls = [];
  const renderer = { drawScreenQuad: (tex, dst, src) => calls.push({ tex, dst, src }) };
  const canvas = { width: 600, height: 400 };
  const art = { element: ELEMENT_TYPES.Frost, forged: true, records: CAST_RECORDS.map((s, r) => ({ ...s, layers: ['a', 'b', 'c'].map((l) => `${l}${r}`) })) };
  assert.equal(drawSpellHand(renderer, canvas, art, 2, { side: 'right', offsetHeight: 0 }), true);
  const { right } = spellHandRects(canvas, CAST_RECORDS[2], { frameIndex: 2, element: null, offsetHeight: 0 });
  assert.deepEqual(calls.map((c) => c.tex), ['a2', 'b2', 'c2']);
  for (const c of calls) {
    assert.deepEqual(c.dst, right);
    assert.deepEqual(c.src, RIGHT_HAND_UV);
  }
  calls.length = 0;
  drawSpellHand(renderer, canvas, art, 2, { side: 'left', offsetHeight: 0, guard: 1 });
  assert.equal(calls.length, 3);
  assert.ok(calls.every((c) => c.src === undefined && c.dst.y > right.y), 'the left hand as painted, lowered by its guard');
});

// ---- the gauntlets: each armour set's whole arm one layer under the element's light (tools/sprite-forge/fparmset.py)

const iron = { hand: 'Iron', foot: null, handMaterial: ARMOR_MATERIAL.Iron, footMaterial: null };

test('CAST-FORGE-SETS every set the fists wear has its arm: each record its size, edges hard, the hand drawn', () => {
  assert.deepEqual(castLayerNames(ELEMENT_TYPES.Fire, CAST_OUTFIT, 'Iron'), ['Iron', 'fire'], 'the set\'s arm, then the light');
  assert.deepEqual(castLayerNames(ELEMENT_TYPES.Fire, CAST_OUTFIT, null), ['linen', 'gauntlet', 'fire'], 'none: the garments');
  assert.equal(castLayerNames(9, CAST_OUTFIT, 'Iron'), null);
  for (const set of RUN_SETS) {
    castSetFiles(set).forEach((file, r) => {
      const p = readPng(rd(`public/${file}`));
      assert.deepEqual([p.width, p.height], [CAST_RECORDS[r].width, CAST_RECORDS[r].height], file);
      let drawn = 0;
      for (let i = 3; i < p.data.length; i += 4) {
        assert.ok(p.data[i] === 0 || p.data[i] === 255, `${file}: half clear`);
        drawn += p.data[i] ? 1 : 0;
      }
      assert.ok(drawn > 300, `${file}: the hand drawn (${drawn})`);
    });
  }
});

/** The loader's doors over the build's frames, each upload kept with its picture; `missing` files fail. */
const setDoors = (missing = () => false) => {
  const uploads = [];
  return {
    uploads,
    renderer: { uploadTexture: (kind, key, c32) => (uploads.push({ key, c32 }), { key }) },
    fetchArt: async (file) => { if (missing(file)) throw new Error('404'); return file; },
    decode: async (file) => readPng(rd(`public/${file}`)),
  };
};

test('CAST-FORGE-SETS the loader takes the gauntlets\' set for every record, else the bare garments for every record, never a mix', async () => {
  const d = setDoors();
  const art = await loadCastForgeArt(palette, d.renderer, ELEMENT_TYPES.Cold, { ...d, armour: iron });
  assert.equal(art.set, 'Iron');
  const dye = fistRecordLook(iron, 0).dye;
  art.records.forEach((rec, r) => {
    assert.deepEqual(rec.layers.map((t) => t.key), [`fpsc:forge:${castFrameFile(r, 'Iron')}:${dye}`, `fpsc:forge:${castFrameFile(r, 'frost')}`]);
  });
  const gap = setDoors((f) => f === castFrameFile(3, 'Iron'));
  const bare = await loadCastForgeArt(palette, gap.renderer, ELEMENT_TYPES.Cold, { ...gap, armour: iron });
  assert.equal(bare.set, null, 'one of the set\'s frames missing: the bare hands');
  bare.records.forEach((rec, r) => {
    assert.deepEqual(rec.layers.map((t) => t.key), ['linen', 'gauntlet', 'frost'].map((l) => `fpsc:forge:${castFrameFile(r, l)}`), `record ${r}: never a mix`);
  });
  const none = setDoors();
  assert.equal((await loadCastForgeArt(palette, none.renderer, ELEMENT_TYPES.Cold, { ...none, armour: null })).set, null, 'no gauntlets: the bare hands');
  const nothing = { hand: null, foot: 'Iron', handMaterial: null, footMaterial: ARMOR_MATERIAL.Iron };
  assert.equal((await loadCastForgeArt(palette, none.renderer, ELEMENT_TYPES.Cold, { ...none, armour: nothing })).set, null, 'boots alone: the bare hands');
});

test('CAST-FORGE-SETS only the set\'s layer takes the gauntlets\' dye; the light never', async () => {
  const d = setDoors();
  await loadCastForgeArt(palette, d.renderer, ELEMENT_TYPES.Shock, { ...d, armour: iron });
  const dye = fistRecordLook(iron, 0).dye;
  assert.notEqual(dye, null, 'iron gauntlets are dyed');
  const baked = (file, withDye) => frameToColor32(snapForgeFrame(readPng(rd(`public/${file}`)), palette), palette, withDye).colors;
  const set = d.uploads.find((u) => u.key.startsWith(`fpsc:forge:${castFrameFile(2, 'Iron')}`));
  const light = d.uploads.find((u) => u.key === `fpsc:forge:${castFrameFile(2, 'shock')}`);
  assert.deepEqual(set.c32.colors, baked(castFrameFile(2, 'Iron'), dye), 'the set\'s arm dyed');
  assert.notDeepEqual(set.c32.colors, baked(castFrameFile(2, 'Iron'), null), 'and the dye shows');
  assert.deepEqual(light.c32.colors, baked(castFrameFile(2, 'shock'), null), 'the light as drawn');
  const steel = { hand: 'Steel', foot: null, handMaterial: ARMOR_MATERIAL.Steel, footMaterial: null };
  const s = setDoors();
  const art = await loadCastForgeArt(palette, s.renderer, ELEMENT_TYPES.Shock, { ...s, armour: steel });
  assert.equal(art.records[1].layers[0].key, `fpsc:forge:${castFrameFile(1, 'Steel')}`, 'steel\'s band is its own: no dye');
});

test('CAST-FORGE-SETS the attached art names its set, and both draws wear its two layers', async () => {
  const d = setDoors();
  const art = { element: ELEMENT_TYPES.Magic, records: [] };
  await attachCastForgeArt(art, palette, d.renderer, ELEMENT_TYPES.Magic, { ...d, armour: iron, on: true });
  assert.equal(art.forged, true);
  assert.equal(art.set, 'Iron');
  const calls = [];
  const renderer = { drawScreenQuad: (tex) => calls.push(tex.key) };
  drawSpellCastHands(renderer, { width: 600, height: 400 }, art, 3, { offsetHeight: 0 });
  assert.deepEqual(calls.map((k) => k.split(':')[2]), [castFrameFile(3, 'Iron'), castFrameFile(3, 'Iron'), castFrameFile(3, 'magic'), castFrameFile(3, 'magic')]);
  calls.length = 0;
  drawSpellHand(renderer, { width: 600, height: 400 }, art, 3, { side: 'left', offsetHeight: 0 });
  assert.equal(calls.length, 2, 'the spell hand beside a weapon: the set\'s arm and the light');
});

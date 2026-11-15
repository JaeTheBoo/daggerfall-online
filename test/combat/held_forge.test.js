// What the left hand holds in first person, in the forge's own art (src/combat/heldForge.js, tools/sprite-forge/fptorch.py,
// fplantern.py and fpheldforge.py): the torch and the lantern Handheld Torches draws, each in two layers - the held thing
// with its flame, and the hands over it in the gauntlets worn, dyed as the fists' are. The studio names every layer; every
// layer stands at its record's canvas with hard edges; the loader lays the hands over the held thing and keys the frame by
// the look; the door's own picture stands where the forge has no layer; and the torch component loads its sprites again
// when the gauntlets change.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng, writePng } from '../../tools/pngIO.mjs';
import {
  HANDS_LAYER as HANDS, LANTERN_LAYER, LANTERN_RECORD, LANTERN_SIZE, SHIELD_LAYER, SHIELD_MAKES, SHIELD_TIER_RECORDS, TORCH_LAYER,
  TORCH_RECORD, TORCH_SIZE, heldHandsKey,
  heldHandsLook, layHeld, shieldDye, shieldLayers, shieldMake, shieldSprites, torchSprites,
} from '../../src/combat/heldForge.js';
import { SPRITE_ARCHIVE as TORCH_ARCHIVE } from '../../src/systems/handheldTorches.js';
import { SHIELD_FRAMES, SHIELD_RECORDS, SHIELD_TEXTURE_COUNT, shieldTextureName } from '../../src/combat/shieldWidget.js';
import { SHIELD_ARCHIVE_SIZES } from '../../src/combat/shieldWidgetAssets.js';
import { createShieldTextures } from '../../src/combat/shieldTextures.js';
import { GAUNTLETS_TEMPLATE, fistArmourOf } from '../../src/combat/fistArmour.js';
import { HAND_SETS } from '../../src/combat/bowLook.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { armorDyeColor } from '../../src/systems/item/itemDye.js';
import { METAL_DYE_BAND } from '../../src/characters/dyes.js';
import {
  forgeHeldFile, forgeHeldPicture, installStudioArt, studioFile, studioUrl, _resetStudioArt, STUDIO_INDEX,
} from '../../src/systems/studioArt/studioArt.js';
import { studioListing } from '../../scripts/studioArtIndex.mjs';
import { createHandheldTorches, readTorchSettings, SPRITE_ARCHIVE } from '../../src/systems/handheldTorches.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const folder = join(root, 'public/art/studio/forge/held');
const spec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/TORCH.json'), 'utf8'));
const rd = (f) => readFileSync(join(root, f), 'utf8');
const slotsIn = (material) => ({ [EQUIP_SLOTS.Gloves]: { templateIndex: GAUNTLETS_TEMPLATE, material } });

/** A palette of 256 colours: the metal band greys, every other index a colour of its own, never grey. */
function palette() {
  const rgb = (i) => (i >= METAL_DYE_BAND && i < METAL_DYE_BAND + 16
    ? [16 * (i - METAL_DYE_BAND), 16 * (i - METAL_DYE_BAND), 16 * (i - METAL_DYE_BAND)]
    : [(i * 37) % 256, (i * 91 + 40) % 256, (i * 53 + 7) % 256]);
  return {
    getRed: (i) => rgb(i)[0], getGreen: (i) => rgb(i)[1], getBlue: (i) => rgb(i)[2],
    get: (i) => ({ r: rgb(i)[0], g: rgb(i)[1], b: rgb(i)[2] }),
  };
}
const solid = ([w, h], rgba, drawn = () => true) => ({ width: w, height: h, data: Uint8Array.from({ length: w * h * 4 },
  (_, i) => (drawn((i >> 2) % w, Math.floor((i >> 2) / w)) ? rgba[i % 4] : 0)) });

test('HELD-FORGE the studio names the torch\'s layers and the hands in every set, and nothing else in the folder', () => {
  assert.deepEqual(forgeHeldFile('forge/held/112359_0-3_Torch.png'),
    { path: 'forge/held/112359_0-3_Torch.png', archive: 112359, record: 0, frame: 3, layer: 'Torch', key: '112359_0-3_Torch' });
  for (const set of ['', ...HAND_SETS]) assert.equal(forgeHeldFile(`forge/held/112359_0-0_Hands${set}.png`)?.layer, `Hands${set}`);
  assert.deepEqual(forgeHeldFile('forge/held/112359_1-2_Lantern.png'),
    { path: 'forge/held/112359_1-2_Lantern.png', archive: 112359, record: 1, frame: 2, layer: 'Lantern', key: '112359_1-2_Lantern' });
  for (const bad of ['forge/held/112359_1-0_Candle.png', 'forge/held/112359_0-0_HandsGold.png', 'forge/held/488_0-0_Torch.png',
    'forge/WEAPON04/112359_0-0_Torch.png', 'forge/held/112359_0-0.png']) assert.equal(forgeHeldFile(bad), null, bad);
  assert.equal(studioFile('forge/held/112359_0-0_Torch.png'), null, 'never worn as a texture replacement of its own');
  const listed = studioListing(root).files.filter((p) => forgeHeldFile(p));
  assert.equal(listed.length, readdirSync(folder).length, 'the served index lists every held layer');
});

test('HELD-FORGE every torch frame and every set\'s hands stand at the mod\'s canvas, edges hard, the flame moving', () => {
  const [rec] = spec.records;
  assert.deepEqual(rec.canvas, [TORCH_SIZE.width, TORCH_SIZE.height], 'the forge renders the mod\'s own size');
  assert.ok(rec.still, 'the hand holds still: only the flame moves');
  const names = readdirSync(folder);
  const read = (name) => {
    assert.ok(names.includes(name), name);
    const p = readPng(readFileSync(join(folder, name)));
    assert.deepEqual([p.width, p.height], rec.canvas, name);
    for (let i = 3; i < p.data.length; i += 4) assert.ok(p.data[i] === 0 || p.data[i] === 255, `${name}: alpha ${p.data[i]}`);
    return p;
  };
  const frames = Array.from({ length: rec.frames }, (_, f) => read(`${TORCH_ARCHIVE}_${TORCH_RECORD}-${f}_${TORCH_LAYER}.png`));
  for (let f = 1; f < frames.length; f++) {
    assert.notDeepEqual([...frames[f].data], [...frames[0].data], `frame ${f}: the flame is its own`);
  }
  // the flame is the fire's colours, warm and never grey (the game reads grey as metal)
  const top = frames[0];
  let warm = 0;
  for (let y = 0; y < rec.flame_cut; y++) {
    for (let x = 0; x < top.width; x++) {
      const o = (y * top.width + x) * 4;
      if (!top.data[o + 3]) continue;
      assert.ok(!(top.data[o] === top.data[o + 1] && top.data[o + 1] === top.data[o + 2]), `flame (${x}, ${y}) grey`);
      if (top.data[o] > top.data[o + 2] + 40) warm++;
    }
  }
  assert.ok(warm > 200, `the flame is drawn (${warm} warm texels over the cage)`);
  for (const set of ['', ...HAND_SETS]) {
    const hands = read(`${TORCH_ARCHIVE}_${TORCH_RECORD}-0_${HANDS}${set}.png`);
    let drawn = 0;
    for (let i = 3; i < hands.data.length; i += 4) drawn += hands.data[i] ? 1 : 0;
    assert.ok(drawn > 2000, `${set || 'the bare glove'}: a hand and an arm (${drawn} texels)`);
  }
});

/** The texels of a picture joined to its largest drawn piece (4-way), as a mask. */
function body(p) {
  const { width: w, height: h, data } = p;
  const seen = new Int32Array(w * h).fill(-1);
  let best = -1, bestSize = 0;
  for (let i = 0; i < w * h; i++) {
    if (seen[i] !== -1 || !data[i * 4 + 3]) continue;
    const stack = [i];
    seen[i] = i;
    let size = 0;
    while (stack.length) {
      const k = stack.pop();
      size++;
      const x = k % w, y = (k / w) | 0;
      for (const [nx, ny] of [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]]) {
        const n = ny * w + nx;
        if (nx < 0 || ny < 0 || nx >= w || ny >= h || seen[n] !== -1 || !data[n * 4 + 3]) continue;
        seen[n] = i;
        stack.push(n);
      }
    }
    if (size > bestSize) { best = i; bestSize = size; }
  }
  return (k) => seen[k] === best;
}

test('HELD-FORGE the torch\'s fire burns from its coals, whole on the screen, the arm held out straight', () => {
  const hands = readPng(readFileSync(join(folder, '112359_0-0_Hands.png')));
  let handTop = hands.height;
  for (let i = 3; i < hands.data.length; i += 4) if (hands.data[i]) { handTop = Math.floor((i >> 2) / hands.width); break; }
  for (let f = 0; f < 4; f++) {
    const p = readPng(readFileSync(join(folder, `112359_0-${f}_Torch.png`)));
    const { width: w, height: h, data } = p;
    // the canvas's right edge is drawn mid-screen: a texel on it, or on the top row, is a flame cut flat
    for (let y = 0; y < h; y++) for (const x of [w - 1, w - 2]) assert.equal(data[(y * w + x) * 4 + 3], 0, `${f}: cut at the right edge, row ${y}`);
    for (let x = 0; x < w; x++) assert.equal(data[x * 4 + 3], 0, `${f}: cut at the top, column ${x}`);
    const inBody = body(p);
    let fire = 0, joined = 0, lowest = -1;
    for (let k = 0; k < w * h; k++) {
      const [r, b, a] = [data[k * 4], data[k * 4 + 2], data[k * 4 + 3]];
      if (!a || r < 180 || r - b < 60) continue;
      fire++;
      joined += inBody(k) ? 1 : 0;
      lowest = Math.max(lowest, Math.floor(k / w));
    }
    assert.ok(joined >= fire * 0.8, `${f}: the fire stands on the torch, not off it (${joined} of ${fire})`);
    assert.ok(handTop - lowest <= 18, `${f}: the fire burns down in the cage to its coals (${handTop - lowest} rows above the fist)`);
  }
  const shape = JSON.parse(rd('tools/sprite-forge/specs/TORCH-shape.json'));
  assert.equal(shape.e_bend, 0, 'the torch arm goes on straight past the elbow');
});

test('HELD-FORGE a shield\'s boards are drawn, grain and seams, never one flat colour', () => {
  for (const archive of [112361, 112362, 112363]) {
    const { data } = readPng(readFileSync(join(folder, `${archive}_0-0_${SHIELD_LAYER}.png`)));
    const count = new Map();
    let wood = 0;
    for (let i = 0; i < data.length; i += 4) {
      if (!data[i + 3] || (data[i] === data[i + 1] && data[i + 1] === data[i + 2])) continue;   // clear, or metal
      wood++;
      const key = (data[i] << 16) | (data[i + 1] << 8) | data[i + 2];
      count.set(key, (count.get(key) ?? 0) + 1);
    }
    const most = Math.max(...count.values());
    assert.ok(count.size >= 60 && most < wood * 0.25, `${archive}: ${count.size} colours, the commonest ${most} of ${wood}`);
  }
});

test('HELD-FORGE the hands are the gauntlets worn, dyed as the fists\' are: the bare glove with none', () => {
  assert.deepEqual(heldHandsLook(null), { layer: 'Hands', dye: null });
  assert.deepEqual(heldHandsLook(fistArmourOf({})), { layer: 'Hands', dye: null });
  assert.deepEqual(heldHandsLook(fistArmourOf(slotsIn(ARMOR_MATERIAL.Leather))), { layer: 'HandsLeather', dye: null });
  assert.deepEqual(heldHandsLook(fistArmourOf(slotsIn(ARMOR_MATERIAL.Daedric))),
    { layer: 'HandsDaedric', dye: armorDyeColor(ARMOR_MATERIAL.Daedric) });
  const keys = [null, ARMOR_MATERIAL.Leather, ARMOR_MATERIAL.Iron, ARMOR_MATERIAL.Daedric]
    .map((m) => heldHandsKey(heldHandsLook(m == null ? null : fistArmourOf(slotsIn(m)))));
  assert.equal(new Set(keys).size, keys.length, 'no two looks share a texture');
});

test('HELD-FORGE the hands are laid over the torch where they are drawn; a layer missing or the wrong size is none', () => {
  const pal = palette();
  const size = [4, 2];
  const torch = solid(size, [200, 120, 40, 255]);
  const hands = solid(size, [90, 60, 30, 255], (x) => x >= 2);
  const laid = layHeld(torch, hands, pal, { width: 4, height: 2 });
  const px = (x) => [...new Uint8Array(laid.colors.buffer).subarray(x * 4, x * 4 + 4)];
  assert.notDeepEqual(px(0), px(3), 'the hand over the torch on the right');
  assert.deepEqual(px(0), px(1));
  assert.deepEqual(px(2), px(3));
  assert.equal(layHeld(torch, null, pal, { width: 4, height: 2 }), null);
  assert.equal(layHeld(torch, solid([4, 3], [1, 2, 3, 255]), pal, { width: 4, height: 2 }), null, 'not the canvas: not worn');
  assert.equal(layHeld(torch, hands, null, { width: 4, height: 2 }), null, 'no palette yet');
  // grey snaps into the metal band, and the band takes the dye
  const plate = solid(size, [128, 128, 128, 255]);
  const plain = layHeld(torch, plate, pal, { width: 4, height: 2 });
  const dyed = layHeld(torch, plate, pal, { width: 4, height: 2 }, { hands: armorDyeColor(ARMOR_MATERIAL.Daedric) });
  assert.notDeepEqual([...new Uint8Array(dyed.colors.buffer)], [...new Uint8Array(plain.colors.buffer)], 'the gauntlets\' dye');
});

test('HELD-FORGE the torch\'s door: the forge\'s torch in the gauntlets worn, keyed by the look; the mod\'s where it has none', async () => {
  const pal = palette();
  const size = [TORCH_SIZE.width, TORCH_SIZE.height];
  const asked = [];
  const have = new Set([`0-0_${TORCH_LAYER}`, `0-1_${TORCH_LAYER}`, '0-0_Hands', '0-0_HandsIron']);
  const ask = async (archive, record, frame, layer) => {
    asked.push(`${archive} ${record}-${frame} ${layer}`);
    return have.has(`${record}-${frame}_${layer}`) ? solid(size, [180, 100, 30, 255]) : null;
  };
  let slots = {};
  const mod = [];
  const fallback = async (record, frame) => { mod.push(`${record}-${frame}`); return { width: 1, height: 1, colors: new Uint8ClampedArray(4) }; };
  const door = torchSprites({ palette: pal, slots: () => slots, fallback, ask });
  const bare = await door.loadSprite(0, 1);
  assert.deepEqual([bare.width, bare.height], size);
  assert.equal(bare.key, 'forge:Hands:', 'keyed by the look');
  assert.deepEqual(asked.slice(-2), [`${TORCH_ARCHIVE} 0-1 Torch`, `${TORCH_ARCHIVE} 0-0 Hands`], 'the hand of frame 0 at every frame');
  const keyBare = door.spriteKey();
  slots = slotsIn(ARMOR_MATERIAL.Iron);
  assert.notEqual(door.spriteKey(), keyBare, 'new gauntlets, a new look');
  const iron = await door.loadSprite(0, 0);
  assert.equal(iron.key, `forge:HandsIron:${armorDyeColor(ARMOR_MATERIAL.Iron)}`);
  assert.deepEqual(mod, []);
  assert.equal((await door.loadSprite(0, 2)).key, undefined, 'a frame the forge has not made: the mod\'s');
  assert.equal((await door.loadSprite(1, 0)).key, undefined, 'a lantern frame the forge has no layer of: the door\'s own');
  slots = slotsIn(ARMOR_MATERIAL.Daedric);
  await door.loadSprite(0, 0);
  assert.deepEqual(mod, ['0-2', '1-0', '0-0'], 'a set with no hands layer: the door\'s picture, never a bare torch');
});

test('HELD-FORGE the lantern\'s door: the forge\'s lantern at its own size in the gauntlets worn, the hand still (mutant: torch only)', async () => {
  const pal = palette();
  const size = [LANTERN_SIZE.width, LANTERN_SIZE.height];
  const asked = [];
  const ask = async (archive, record, frame, layer) => {
    asked.push(`${archive} ${record}-${frame} ${layer}`);
    if (record !== LANTERN_RECORD) return null;
    return layer === LANTERN_LAYER || layer === 'HandsIron' ? solid(size, [180, 100, 30, 255]) : null;
  };
  const mod = [];
  const fallback = async (record, frame) => { mod.push(`${record}-${frame}`); return { width: 1, height: 1, colors: new Uint8ClampedArray(4) }; };
  const door = torchSprites({ palette: pal, slots: () => slotsIn(ARMOR_MATERIAL.Iron), fallback, ask });
  const iron = await door.loadSprite(LANTERN_RECORD, 3);
  assert.deepEqual([iron.width, iron.height], size, 'the lantern\'s own canvas');
  assert.equal(iron.key, `forge:HandsIron:${armorDyeColor(ARMOR_MATERIAL.Iron)}`, 'keyed by the look');
  assert.deepEqual(asked, [`${TORCH_ARCHIVE} 1-3 Lantern`, `${TORCH_ARCHIVE} 1-0 HandsIron`], 'its own frame, the hand of frame 0');
  assert.deepEqual(mod, [], 'nothing of the door\'s own while the forge has both layers');
  const wrong = torchSprites({ palette: pal, slots: () => slotsIn(ARMOR_MATERIAL.Iron), fallback,
    ask: async () => solid([TORCH_SIZE.width, TORCH_SIZE.height], [180, 100, 30, 255]) });
  assert.equal((await wrong.loadSprite(LANTERN_RECORD, 0)).key, undefined, 'a layer not the lantern\'s size is not worn');
});

test('HELD-FORGE every lantern frame and every set\'s hands stand at the lantern\'s canvas, edges hard, the candle moving', () => {
  const names = readdirSync(folder);
  const read = (name) => {
    assert.ok(names.includes(name), name);
    const p = readPng(readFileSync(join(folder, name)));
    assert.deepEqual([p.width, p.height], [LANTERN_SIZE.width, LANTERN_SIZE.height], name);
    for (let i = 3; i < p.data.length; i += 4) assert.ok(p.data[i] === 0 || p.data[i] === 255, `${name}: alpha ${p.data[i]}`);
    return p;
  };
  const frames = [0, 1, 2, 3].map((f) => read(`${TORCH_ARCHIVE}_${LANTERN_RECORD}-${f}_${LANTERN_LAYER}.png`));
  for (let f = 1; f < frames.length; f++) assert.notDeepEqual([...frames[f].data], [...frames[0].data], `frame ${f}: the candle is its own`);
  let grey = 0, amber = 0;
  const { data } = frames[0];
  for (let o = 0; o < data.length; o += 4) {
    if (!data[o + 3]) continue;
    if (data[o] === data[o + 1] && data[o + 1] === data[o + 2]) grey++;   // the iron, dyed as metal is
    else if (data[o] > data[o + 2] + 80 && data[o + 1] > data[o + 2]) amber++;   // the panes lit by the candle
  }
  assert.ok(grey > 300, `the lantern's iron is drawn grey (${grey} texels)`);
  assert.ok(amber > 600, `its panes glow amber (${amber} texels)`);
  for (const set of ['', ...HAND_SETS]) {
    const hands = read(`${TORCH_ARCHIVE}_${LANTERN_RECORD}-0_${HANDS}${set}.png`);
    let drawn = 0;
    for (let i = 3; i < hands.data.length; i += 4) drawn += hands.data[i] ? 1 : 0;
    assert.ok(drawn > 1500, `${set || 'the bare glove'}: a hand and an arm (${drawn} texels)`);
  }
  assert.deepEqual(names.filter((n) => n.startsWith(`${TORCH_ARCHIVE}_${LANTERN_RECORD}-`) && !n.includes('_Hands')).sort(),
    [0, 1, 2, 3].map((f) => `${TORCH_ARCHIVE}_${LANTERN_RECORD}-${f}_${LANTERN_LAYER}.png`), 'four frames of its own, the hand once');
});

test('HELD-FORGE the studio serves a held layer as it serves the bow\'s pictures', async () => {
  _resetStudioArt();
  try {
    const pic = { width: 2, height: 1, data: Uint8Array.from([1, 2, 3, 255, 4, 5, 6, 255]) };
    const files = ['forge/held/112359_0-2_Torch.png'];
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      if (url === studioUrl(files[0])) return new Response(Uint8Array.from(writePng(pic)), { status: 200 });
      return new Response('not here', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (b) => readPng(b) });
    assert.deepEqual([...(await forgeHeldPicture(112359, 0, 2, 'Torch')).data], [...pic.data]);
    assert.equal(await forgeHeldPicture(112359, 0, 1, 'Torch'), null, 'a frame with none: none');
    assert.equal(await forgeHeldPicture(112359, 0, 2, 'HandsIron'), null);
  } finally {
    _resetStudioArt();
  }
});

test('HELD-FORGE the torch\'s sprites load again when the look changes, each upload keyed by its look (mutant: no reload)', async () => {
  const defaults = readTorchSettings();
  let look = 'a';
  const loads = [];
  const h = createHandheldTorches({
    settings: () => defaults, audio: null, say() {}, rolls: () => 0.5, handedness: () => false,
    torches: () => ({ spawnLightSource() {}, spawnLightSourceProjectile() {}, setOnPickedUp() {} }),
    loadSprite: async (record, frame) => {
      loads.push(`${look} ${record}-${frame}`);
      return record === 0 && frame < 2 ? { width: 1, height: 1, colors: new Uint8ClampedArray(4), key: look } : null;
    },
    spriteKey: () => look,
  });
  const uploads = [];
  const renderer = { uploadTexture: (archive, key) => { uploads.push(key); return { key }; } };
  const entity = { items: [], equip: { slots: {} }, lightSource: null, stats: { speed: 50, strength: 50 }, activeEffects: [] };
  const ctx = { renderer, canvas: { width: 640, height: 400 }, entity, machine: { state: 'Idle' }, sheathed: false, usingRightHand: true,
    castPlaying: false, spellArmed: false, thirdPerson: false, climbing: false, swimming: false, transformedLycanthrope: false,
    motion: { grounded: true, standing: true, speedRatio: 1, baseSpeed: 1, localVel: [0, 0, 0] }, look: [0, 0], swingHeld: false,
    cursorActive: false, camera: () => ({ pos: [0, 1.7, 0], feet: [0, 0, 0], yaw: 0, pitch: 0, forward: [0, 0, 1], right: [1, 0, 0], up: [0, 1, 0] }),
    collider: () => null, actionDown: () => false, sheathWeapons() {} };
  const settle = () => new Promise((r) => setTimeout(r, 0));
  try {
    h.update(0.016, ctx);
    await settle();
    h.update(0.016, ctx);
    assert.deepEqual(uploads, [`ht:${SPRITE_ARCHIVE}_0-0:a`, `ht:${SPRITE_ARCHIVE}_0-1:a`]);
    const first = loads.length;
    look = 'b';
    h.update(0.016, ctx);
    await settle();
    h.update(0.016, ctx);
    assert.ok(loads.length > first, 'the new gauntlets load the hand again');
    assert.deepEqual(uploads.slice(-2), [`ht:${SPRITE_ARCHIVE}_0-0:b`, `ht:${SPRITE_ARCHIVE}_0-1:b`], 'each look its own texture');
    const settled = loads.length;
    h.update(0.016, ctx);
    await settle();
    assert.equal(loads.length, settled, 'the same look: nothing loaded again');
  } finally {
    h.dispose();
  }
  assert.match(rd('src/combat/weapon/weaponRig.js'), /createHandheldTorches\(\{[^}]*\.\.\.torchSprites\(\{ palette, slots: \(\) => entity\?\.equip\?\.slots, fallback: modTorchSprite \}\)/,
    'the rig hands the torch the forge\'s door, the mod\'s behind it');
});

test('HELD-FORGE a shield is its wear\'s layer at the mod\'s frame, in its metal\'s make, dyed by its own metal as the paper doll dyes it', () => {
  assert.equal(forgeHeldFile('forge/held/112362_10-3_Shield.png')?.layer, 'Shield');
  for (const make of SHIELD_MAKES) assert.equal(forgeHeldFile(`forge/held/112362_10-3_Shield${make}.png`)?.layer, `Shield${make}`);
  for (const bad of ['ShieldGold', 'ShieldLeather', 'ShieldChain']) assert.equal(forgeHeldFile(`forge/held/112362_0-0_${bad}.png`), null, bad);
  assert.deepEqual([shieldMake(null), shieldMake({ material: ARMOR_MATERIAL.Leather }), shieldMake({ material: ARMOR_MATERIAL.Chain })],
    ['', '', ''], 'leather and chain: the plain wooden shield');
  for (const make of SHIELD_MAKES) assert.equal(shieldMake({ material: ARMOR_MATERIAL[make] }), make);
  assert.equal(shieldLayers(5, 'Daedric').own.layer, 'ShieldDaedric');
  assert.deepEqual(SHIELD_TIER_RECORDS, [0, 10, 20]);
  for (let index = 0; index < SHIELD_TEXTURE_COUNT; index++) {
    const { archive, record, frame } = shieldTextureName(index);
    const l = shieldLayers(index);
    assert.equal(l.archive, archive);
    assert.equal(l.frame, frame);
    assert.equal(l.own.record, SHIELD_TIER_RECORDS[Math.floor(record / 10)], `${index}: every material group of a tier shares its shield`);
    assert.equal(l.own.layer, SHIELD_LAYER);
    assert.equal(l.hands.record, 0);
  }
  assert.equal(SHIELD_RECORDS * SHIELD_FRAMES * 4, SHIELD_TEXTURE_COUNT);
  assert.equal(shieldDye(null), null);
  for (const m of [ARMOR_MATERIAL.Leather, ARMOR_MATERIAL.Chain, ARMOR_MATERIAL.Steel]) assert.equal(shieldDye({ material: m }), null, `${m}: its own colour`);
  for (const m of [ARMOR_MATERIAL.Iron, ARMOR_MATERIAL.Silver, ARMOR_MATERIAL.Daedric]) assert.equal(shieldDye({ material: m }), armorDyeColor(m));
});

test('HELD-FORGE the shields\' door: the forge\'s shield in its metal and the gauntlets worn; nothing while a layer is not to be had, and the rig asks again', async () => {
  const pal = palette();
  const asked = [];
  let slots = {}, shield = { material: ARMOR_MATERIAL.Iron };
  const ask = async (archive, record, frame, layer) => {
    asked.push(`${archive}_${record}-${frame}_${layer}`);
    const { width, height } = SHIELD_ARCHIVE_SIZES[archive];
    if (layer === 'HandsDaedric' || layer === 'ShieldIron') return null;   // a set and a make the forge has not drawn
    const metal = layer.startsWith(SHIELD_LAYER);
    return solid([width, height], layer === 'ShieldDaedric' ? [96, 96, 96, 255] : metal ? [128, 128, 128, 255] : [90, 60, 30, 255],
      (x) => metal || x < 20);
  };
  const door = shieldSprites({ palette: pal, slots: () => slots, item: () => shield, ask });
  const index = 150 * 2 + 5 * 13 + 3;   // the Kite, the worn tier's Iron record, frame 3
  const iron = await door.image(index);
  assert.deepEqual(asked, ['112362_10-3_ShieldIron', '112362_0-3_Hands', '112362_10-3_Shield'], 'its make not drawn: the plain shield');
  assert.deepEqual([iron.width, iron.height], [157, 125]);
  shield = { material: ARMOR_MATERIAL.Silver };
  const silver = await door.image(index);
  assert.notDeepEqual([...new Uint8Array(silver.colors.buffer)], [...new Uint8Array(iron.colors.buffer)], 'one grey, dyed by each metal');
  shield = { material: ARMOR_MATERIAL.Iron };
  const k = door.key(index);
  shield = { material: ARMOR_MATERIAL.Daedric };
  assert.notEqual(door.key(index), k, 'a new metal, a new look');
  asked.length = 0;
  const daedric = await door.image(index);
  assert.deepEqual(asked, ['112362_10-3_ShieldDaedric', '112362_0-3_Hands'], 'its own make');
  assert.notDeepEqual([...new Uint8Array(daedric.colors.buffer)], [...new Uint8Array(iron.colors.buffer)], 'the metal\'s make and dye');
  slots = slotsIn(ARMOR_MATERIAL.Iron);
  assert.notEqual(door.key(index), k, 'new gauntlets, a new look');
  assert.equal((await door.image(index)).key, `forge:HandsIron:${armorDyeColor(ARMOR_MATERIAL.Iron)}:${armorDyeColor(ARMOR_MATERIAL.Daedric)}:Daedric`);
  slots = slotsIn(ARMOR_MATERIAL.Daedric);
  assert.equal(await door.image(index), null, 'a layer missing: nothing, never a picture of another hand');
  const rig = rd('src/combat/weapon/weaponRig.js');
  assert.match(rig, /const shieldArt = shieldSprites\(\{ palette, slots: \(\) => entity\?\.equip\?\.slots, item: [^\n]*\) \}\);/);
  assert.match(rig, /const shieldTextures = createShieldTextures\(\{\s*art: shieldArt, modImage: shieldWidgetImage,/, 'the rig\'s textures are the cache\'s');
  assert.match(rig, /stamp: \(\) => `\$\{forgeArtOn\(\) \? 1 : 0\}:\$\{studioForgeStrips\(\) \? 1 : 0\}:\$\{studioGeneration\(\)\}:\$\{dfmodGeneration\(\)\}`/, 'a miss asked again when the switch, the install or the mods move');
});

test('HELD-FORGE the shield\'s textures: each look its own, the last look drawn while a new one loads, and a look the forge has none of asked once - again only when the stamp moves', async () => {
  const settle = () => new Promise((r) => setTimeout(r, 0));
  let look = 'A', stamp = 's0';
  const forge = new Map([['A', { width: 1, height: 1, key: 'forge:A' }]]);
  const asked = [];
  const textureFor = createShieldTextures({
    art: { key: (i) => `${i}:${look}`, image: async (i) => { asked.push(`${i}:${look}`); return forge.get(look) ?? null; } },
    modImage: async () => ({ width: 1, height: 1 }),
    upload: (name) => ({ name }),
    stamp: () => stamp,
  });
  assert.equal(textureFor(-1), null);
  assert.equal(textureFor(7), null, 'nothing until it loads');
  await settle();
  assert.deepEqual(textureFor(7), { name: 'sw:7:forge:A' }, 'the forge\'s look');
  look = 'B';
  assert.deepEqual(textureFor(7), { name: 'sw:7:forge:A' }, 'the last look drawn while the new one loads');
  await settle(); await settle();
  assert.deepEqual(textureFor(7), { name: 'sw:7' }, 'no forge picture of B: the mod\'s sprite, never A\'s picture');
  for (let i = 0; i < 5; i++) { textureFor(7); await settle(); }
  assert.deepEqual(asked, ['7:A', '7:B'], 'a definite miss sticks');
  stamp = 's1';
  forge.set('B', { width: 1, height: 1, key: 'forge:B' });
  textureFor(7);
  await settle();
  assert.deepEqual(textureFor(7), { name: 'sw:7:forge:B' }, 'the stamp moved (the studio installed): asked again, and given');
  textureFor(7); await settle();
  assert.deepEqual(asked, ['7:A', '7:B', '7:B']);
});

test('HELD-FORGE every shield, in every make, tier and frame, and every set\'s hands at it, stand at the mod\'s canvas, edges hard', () => {
  const names = new Set(readdirSync(folder));
  for (const [archive, { width, height }] of Object.entries(SHIELD_ARCHIVE_SIZES)) {
    for (let f = 0; f < SHIELD_FRAMES; f++) {
      const layers = [...['', ...SHIELD_MAKES].flatMap((make) => SHIELD_TIER_RECORDS.map((t) => `${archive}_${t}-${f}_${SHIELD_LAYER}${make}.png`)),
        ...['', ...HAND_SETS].map((set) => `${archive}_0-${f}_${HANDS}${set}.png`)];
      for (const name of layers) {
        assert.ok(names.has(name), name);
        const p = readPng(readFileSync(join(folder, name)));
        assert.deepEqual([p.width, p.height], [width, height], name);
        for (let i = 3; i < p.data.length; i += 4) assert.ok(p.data[i] === 0 || p.data[i] === 255, `${name}: alpha ${p.data[i]}`);
      }
      // a worn shield has lost some of its edge, a battered one more: fewer texels drawn than the whole one's
      const drawn = SHIELD_TIER_RECORDS.map((t) => {
        const p = readPng(readFileSync(join(folder, `${archive}_${t}-${f}_${SHIELD_LAYER}.png`)));
        let n = 0;
        for (let i = 3; i < p.data.length; i += 4) n += p.data[i] ? 1 : 0;
        return n;
      });
      if (f === 0) assert.ok(drawn[0] > drawn[1] && drawn[1] > drawn[2], `${archive}: worn and battered bite the edge (${drawn})`);
    }
    // each metal's make is its own: its whole shield drawn apart from the plain one's
    const plain = readPng(readFileSync(join(folder, `${archive}_0-0_${SHIELD_LAYER}.png`))).data;
    for (const make of SHIELD_MAKES) {
      const own = readPng(readFileSync(join(folder, `${archive}_0-0_${SHIELD_LAYER}${make}.png`))).data;
      let apart = 0;
      for (let i = 0; i < own.length; i += 4) apart += own[i] !== plain[i] || own[i + 3] !== plain[i + 3] ? 1 : 0;
      assert.ok(apart > 200, `${archive} ${make}: its own make (${apart} texels apart)`);
    }
  }
});

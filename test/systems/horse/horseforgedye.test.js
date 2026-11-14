// The horse under a forge rider dyed on the 3D horse's texels (systems/horse/horseTexelDye.js, studioArt/forgeLayers.js
// composeFrame): the forge draws a texel strip beside the horse layer's colour and depth (layers.py, horse.py
// `texel_kinds`), and the composer lays the look on each pixel by the texel it shows. The tack is never dyed, every coat
// changes the hide, a marking lands where the 3D horse wears it, and a shop mount look is its own material and its own
// layer. FORGE_LOOKS and FORGE_STRIPS read a trial render's index and strips in place of the game's.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng as readPngBytes } from '../../../tools/pngIO.mjs';
import { composeFrame, lookCell, layersOf, mountLayerOf, texelPath, forgeLayerFile, forgeLayerPaths, HORSE_LAYER } from '../../../src/systems/studioArt/forgeLayers.js';
import {
  setHorseCoatSource, horseCoatTexels, lookTexels, lookTexelsOf, dyeHorsePixel, maneOf, mountBodyTexels, isEyeTexel,
  boneAt, dissolves, HORSE_KIND, MANE_RAMPS, MOUNT_MATERIALS, COAT_MANES,
} from '../../../src/systems/horse/horseTexelDye.js';
import { horseLookCode, withMountLook, HORSE_COATS, HORSE_MOUNTS } from '../../../src/systems/horse/horseCoats.js';
import { forgeHorsePicture } from '../../../src/systems/horse/horsePortrait.js';
import * as K from '../../../tools/forgeViewer/kit.js';

const readPng = (path) => readPngBytes(readFileSync(path));
const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const LOOKS = JSON.parse(readFileSync(process.env.FORGE_LOOKS || join(root, 'src/systems/studioArt/forgeLooks.json'), 'utf8'));
const studio = (path) => (process.env.FORGE_STRIPS && existsSync(join(process.env.FORGE_STRIPS, path.split('/').slice(2).join('/')))
  ? join(process.env.FORGE_STRIPS, path.split('/').slice(2).join('/')) : join(root, 'public/art/studio', path));
const strip = async (path) => (existsSync(studio(path)) ? readPng(studio(path)) : null);
setHorseCoatSource(async () => ({
  bake: JSON.parse(readFileSync(join(root, 'src/assets/horse/courser.json'), 'utf8')),
  body: readPng(join(root, 'src/assets/horse/body.png')),
}));
const drawn = (body) => LOOKS.bodies?.[body]?.layers?.[HORSE_LAYER] ?? [];
const MOUNTS = ['warhorse', 'spectral', 'dawnfire', 'automaton'];

/** A horse-only look on `body` in horse look `coat`: no rider, the horse and its look's layer alone. */
const horseOnly = (coat, body = 'male') => ({ body, gear: [], records: [], own: [], coat });
const only = (path) => (/\/horse(_[a-z]+)?_horse[a-z]+(_[zt])?\.png$/.test(path) ? strip(path) : Promise.resolve(null));
/** The horse in look `coat`, `anim` frame `key`, view `view`, on the horse layer's own cell. */
async function horseFrame(coat, { body = 'male', anim = 'horsewalk', view = 2, key = 3 } = {}) {
  const look = horseOnly(coat, body);
  const { cell, root: at } = lookCell(look, anim, LOOKS);
  return composeFrame(look, anim, view, key, cell, at, only, LOOKS);
}
/** The texel strip's own pixel under each of a frame's: the horse layer's cell laid as the composer lays it. */
async function kindsOf(body, anim, view, key, canvas, place) {
  const t = await strip(texelPath(body, anim));
  const { cell: [cw, ch], root: r } = LOOKS.bodies[body].cells?.[HORSE_LAYER]?.[anim] ?? LOOKS.bodies[body].anims[anim];
  const [w, h] = canvas, out = new Int32Array(w * h).fill(-1);
  const dx = r[0] - place[0], dy = r[1] - place[1];
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const cx = x + dx, cy = y + dy;
    if (cx < 0 || cy < 0 || cx >= cw || cy >= ch) continue;
    const s = ((view * ch + cy) * t.width + key * cw + cx) * 4;
    if (t.data[s + 2]) out[y * w + x] = s;
  }
  return { t, at: out };
}

test('HORSE-TEXEL the strips: the horse layer has its texel strip in every mounted animation of both bodies, listed with the layers; only the horse has one', () => {
  for (const body of ['male', 'female']) {
    assert.deepEqual([...drawn(body)].sort(), ['horsegallop', 'horseidle', 'horsewalk'], body);
    for (const anim of drawn(body)) {
      assert.ok(existsSync(studio(texelPath(body, anim))), `${body} ${anim}: its texel strip`);
      const t = readPng(studio(texelPath(body, anim))), c = readPng(studio(`forge/layers/${body}/horse_${anim}.png`));
      assert.deepEqual([t.width, t.height], [c.width, c.height], `${body} ${anim}: laid as its colour`);
      let on = 0, both = 0;
      const kinds = new Set();
      for (let o = 0; o < c.data.length; o += 4) {
        if (!c.data[o + 3]) continue;
        on++;
        if (t.data[o + 2]) { both++; kinds.add(t.data[o + 2]); }
      }
      assert.equal(both, on, `${body} ${anim}: every horse pixel names what it shows`);
      for (const k of [HORSE_KIND.hide, HORSE_KIND.hair, HORSE_KIND.leather, HORSE_KIND.cloth, HORSE_KIND.metal]) assert.ok(kinds.has(k), `${body} ${anim}: kind ${k}`);
      assert.ok([...kinds].every((k) => k >= 1 && k <= 5), `${body} ${anim}: no other kind (${[...kinds]})`);
    }
  }
  const path = texelPath('male', 'horsewalk');
  assert.equal(forgeLayerFile(path, LOOKS)?.texel, true);
  assert.equal(forgeLayerFile('forge/layers/male/body_horsewalk_t.png', LOOKS), null, 'a texel strip is the horse\'s alone');
  assert.ok(forgeLayerPaths(LOOKS).includes(path), 'listed with the layers');
});

test('HORSE-TEXEL the dye: every coat changes the hide, the tack is never dyed, the mane takes the coat\'s mane colour (mutants: the tack dyed; a coat left bay; a palomino\'s black mane)', async () => {
  const look = horseOnly(0);
  const { cell, root: place } = lookCell(look, 'horsewalk', LOOKS);
  const { t, at } = await kindsOf('male', 'horsewalk', 2, 3, cell, place);
  const bay = await horseFrame(0);
  const kind = (i) => (at[i] < 0 ? -1 : t.data[at[i] + 2]);
  const counts = {};
  for (let i = 0; i < at.length; i++) if (kind(i) >= 0) counts[kind(i)] = (counts[kind(i)] ?? 0) + 1;
  assert.ok(counts[HORSE_KIND.hide] > 3000 && counts[HORSE_KIND.leather] > 300, JSON.stringify(counts));
  // the share of the horse that is hide: the whole body, the coordinator's 2D guess took about 39 per cent of it
  const all = Object.values(counts).reduce((a, b) => a + b, 0);
  assert.ok(counts[HORSE_KIND.hide] / all > 0.6, `most of the horse is hide (${counts[HORSE_KIND.hide]} of ${all})`);
  const same = (a, b, i) => a.data[i * 4] === b.data[i * 4] && a.data[i * 4 + 1] === b.data[i * 4 + 1] && a.data[i * 4 + 2] === b.data[i * 4 + 2];
  for (let coat = 0; coat < HORSE_COATS.length; coat++) {
    for (const pattern of [0, 1]) {
      const code = horseLookCode({ coat, pattern, legs: pattern ? 2 : 0, seed: 77 });
      const pic = await horseFrame(code);
      let hide = 0, moved = 0;
      for (let i = 0; i < at.length; i++) {
        const k = kind(i);
        if (k === HORSE_KIND.leather || k === HORSE_KIND.metal) assert.ok(same(pic, bay, i), `${HORSE_COATS[coat]}: the tack as drawn`);
        if (k === HORSE_KIND.hide) { hide++; if (!same(pic, bay, i)) moved++; }
      }
      assert.ok(moved > hide * 0.8, `${HORSE_COATS[coat]} ${pattern ? 'pinto' : 'solid'}: the hide dyed (${moved} of ${hide})`);
    }
  }
  const lightOfMane = async (coat) => {
    const pic = await horseFrame(horseLookCode({ coat, pattern: 0, legs: 0, seed: 2 }));
    let sum = 0, n = 0;
    for (let i = 0; i < at.length; i++) if (kind(i) === HORSE_KIND.hair) { sum += pic.data[i * 4] + pic.data[i * 4 + 1] + pic.data[i * 4 + 2]; n++; }
    return sum / n / 3;
  };
  const palomino = HORSE_COATS.indexOf('palomino'), bayCoat = HORSE_COATS.indexOf('bay'), grey = HORSE_COATS.indexOf('grey');
  assert.equal(COAT_MANES.palomino, 'flaxen');
  const [pm, bm, gm] = [await lightOfMane(palomino), await lightOfMane(bayCoat), await lightOfMane(grey)];
  assert.ok(pm > bm + 60 && gm > bm + 40, `a palomino's flaxen and a grey's grey mane over a bay's black points (${pm | 0}, ${gm | 0}, ${bm | 0})`);
});

test('HORSE-TEXEL the markings by texel: a pinto\'s white and a sock land where the 3D horse wears them, in every view (mutant: markings laid in the picture\'s frame)', async () => {
  const coat = await horseCoatTexels();
  const code = horseLookCode({ coat: HORSE_COATS.indexOf('black'), pattern: 1, legs: 2, seed: 4242 });
  const tex = lookTexels(code, coat);
  const white = (c, o) => Math.min(c[o], c[o + 1], c[o + 2]) > 150;
  for (const view of [0, 1, 2, 3, 4]) {
    const look = horseOnly(code);
    const { cell, root: place } = lookCell(look, 'horsewalk', LOOKS);
    const { t, at } = await kindsOf('male', 'horsewalk', view, 5, cell, place);
    const pic = await horseFrame(code, { view, key: 5 });
    let agree = 0, n = 0, whites = 0;
    for (let i = 0; i < at.length; i++) {
      if (at[i] < 0 || t.data[at[i] + 2] !== HORSE_KIND.hide) continue;
      const texel = (t.data[at[i] + 1] * tex.width + t.data[at[i]]) * 4;
      const wantWhite = white(tex.dyed, texel);
      const lit = pic.data[i * 4] + pic.data[i * 4 + 1] + pic.data[i * 4 + 2];
      const isWhite = Math.min(pic.data[i * 4], pic.data[i * 4 + 1], pic.data[i * 4 + 2]) > 60 && lit > 240;
      n++;
      if (wantWhite) whites++;
      if (wantWhite === isWhite) agree++;
    }
    assert.ok(whites > n * 0.1, `view ${view}: white shows (${whites} of ${n})`);
    assert.ok(agree > n * 0.85, `view ${view}: a pixel is white where its texel is (${agree} of ${n})`);
  }
});

test('HORSE-TEXEL the mount looks: each is its own layer the composer stacks over the horse, and its own material on the hide (mutants: a look\'s layer never stacked; a look painted over the coat)', async () => {
  for (const key of MOUNTS) {
    const code = withMountLook(horseLookCode({ coat: 1, pattern: 1, legs: 1, seed: 9 }), key);
    const look = horseOnly(code);
    assert.equal(mountLayerOf(look), `${HORSE_LAYER}_${key}`);
    for (const anim of ['horseidle', 'horsewalk', 'horsegallop']) {
      assert.ok(LOOKS.bodies.male.layers[`${HORSE_LAYER}_${key}`]?.includes(anim), `${key} drawn in ${anim}`);
      assert.ok(layersOf(look, anim, LOOKS).includes(`${HORSE_LAYER}_${key}`), `${key} stacked in ${anim}`);
    }
    assert.ok(!layersOf(horseOnly(horseLookCode({ coat: 1, pattern: 0, legs: 0, seed: 9 })), 'horsewalk', LOOKS).some((l) => l.startsWith(`${HORSE_LAYER}_`)), 'a coat stacks no look');
    // the look's own pieces show in the frame: composed with and without its layer's strips
    const withLayer = await horseFrame(code);
    const bare = await (async () => {
      const { cell, root: place } = lookCell(look, 'horsewalk', LOOKS);
      return composeFrame(look, 'horsewalk', 2, 3, cell, place, (p) => (p.includes(`/${HORSE_LAYER}_${key}_`) ? Promise.resolve(null) : only(p)), LOOKS);
    })();
    let differ = 0;
    for (let i = 0; i < withLayer.width * withLayer.height; i++) if (withLayer.data[i * 4 + 3] && (withLayer.data[i * 4] !== bare.data[i * 4] || withLayer.data[i * 4 + 2] !== bare.data[i * 4 + 2])) differ++;
    assert.ok(differ > 150, `${key}: its own pieces drawn (${differ} pixels)`);
    // its hide is its material whatever the coat and pattern under it
    const other = await horseFrame(withMountLook(horseLookCode({ coat: 2, pattern: 3, legs: 2, seed: 31 }), key));
    let same = 0, n = 0;
    for (let i = 0; i < other.width * other.height; i++) if (other.data[i * 4 + 3]) { n++; if (other.data[i * 4] === withLayer.data[i * 4] && other.data[i * 4 + 1] === withLayer.data[i * 4 + 1]) same++; }
    assert.ok(same > n * 0.97, `${key}: one look, whatever the coat under it (${same} of ${n})`);
  }
});

test('HORSE-TEXEL the materials: each look\'s body picture lays its own ramp, lights its eyes and its hooves, and glows where it says; a coat\'s mane by its colour (mutants: no eyes found; the ghost unlit)', async () => {
  const coat = await horseCoatTexels();
  let eyes = 0;
  for (let i = 0; i < coat.width * coat.height; i++) if (isEyeTexel(coat.map, coat.bay, i)) eyes++;
  assert.ok(eyes > 20 && eyes < 400, `the eyes found on the hide (${eyes} texels)`);
  for (const key of MOUNTS) {
    const m = MOUNT_MATERIALS[key];
    const { dyed, glow } = mountBodyTexels(coat.bay, coat.map, key);
    let eyeLit = 0, hideGlow = 0, hide = 0;
    for (let i = 0; i < glow.length; i++) {
      if (isEyeTexel(coat.map, coat.bay, i)) { assert.deepEqual([...dyed.subarray(i * 4, i * 4 + 3)], m.eyes, `${key}: its eyes`); if (glow[i] > 200) eyeLit++; }
      else if (coat.map.hide[i] && coat.map.placed[i]) { hide++; hideGlow += glow[i]; }
    }
    assert.ok(eyeLit > 20, `${key}: its eyes glow`);
    if (key === 'spectral') assert.ok(hideGlow / hide > 60, `the ghost lit from within (${(hideGlow / hide) | 0})`);
    if (key === 'warhorse') assert.equal(hideGlow, 0, 'the warhorse\'s hide black and unlit; its seams and eyes glow');
    const t = lookTexels(withMountLook(0, key), coat);
    assert.equal(t.mount, key);
    assert.equal(t.hair, m.hair);
  }
  assert.equal(maneOf(horseLookCode({ coat: HORSE_COATS.indexOf('grey'), pattern: 0, legs: 0, seed: 1 })), 'grey');
  assert.equal(maneOf(horseLookCode({ coat: HORSE_COATS.indexOf('dun'), pattern: 0, legs: 0, seed: 1 })), 'black');
  assert.equal(lookTexels(0, coat).hair, MANE_RAMPS.black);
  // a pixel of each kind: the leather and the metal as drawn whatever the look
  const t = lookTexels(withMountLook(0, 'dawnfire'), coat), out = new Uint8Array(4), src = [90, 50, 20, 255];
  for (const k of [HORSE_KIND.leather, HORSE_KIND.metal]) { dyeHorsePixel(out, 0, src, 0, t, k, 10, 10); assert.deepEqual([...out.subarray(0, 3)], [90, 50, 20]); }
  dyeHorsePixel(out, 0, [120, 30, 30, 255], 0, t, HORSE_KIND.cloth, 0, 0);
  assert.notDeepEqual([...out.subarray(0, 3)], [120, 30, 30], 'the blanket in the look\'s cloth');
  assert.ok(await lookTexelsOf(withMountLook(0, 'automaton')), 'a look\'s texels kept once laid');
});

test('HORSE-TEXEL the viewer and the shop: the viewer\'s rider changes with every coat and look, and the shop\'s portrait is the forge\'s horse in the look (mutants: the viewer\'s picture one for every coat; the portrait undyed)', async () => {
  const slots = K.slotsOf({ right: { templateIndex: 120, material: 0 } });
  const seen = new Set();
  for (const mount of [0, 1, 2, 3, 4]) {
    for (const coat of [0, 1, 2, 3]) {
      const look = K.personLook('male', slots, { mounted: true, coat: K.horseCode({ coat, pattern: 0, legs: 0, mount, seed: 1 }) });
      const plays = K.playsOf(look, 'person');
      const pic = await K.playPicture(look, plays.find((p) => p.anim === 'horsewalk' && p.view === 2), 0, strip);
      let h = 0;
      for (let i = 0; i < pic.data.length; i++) h = (Math.imul(h, 31) + pic.data[i]) >>> 0;
      seen.add(h);
      if (mount) break;   // a look is one whatever the coat under it
    }
  }
  assert.equal(seen.size, 4 + 4, 'four coats and four looks, eight pictures');
  const strips = { strip };
  const bay = await forgeHorsePicture(0, strips, LOOKS), war = await forgeHorsePicture(withMountLook(0, 'warhorse'), strips, LOOKS);
  assert.ok(bay && war && bay.width > 80 && bay.height > 60, 'the horse alone, cut to itself');
  const light = (p) => { let s = 0, n = 0; for (let o = 0; o < p.data.length; o += 4) if (p.data[o + 3]) { s += p.data[o] + p.data[o + 1] + p.data[o + 2]; n++; } return s / n; };
  assert.ok(light(war) < light(bay) - 30, 'the Daedric Warhorse black beside the bay');
  assert.equal(await forgeHorsePicture(0, null, LOOKS), null, 'no studio yet: none');
  assert.ok(HORSE_MOUNTS.includes('automaton'));
});

test('HORSE-TEXEL the looks\' designs: the ghost\'s bones glow through and its legs fade, the charger burns from its legs up, the automaton\'s plates are seamed in verdigris, the warhorse\'s hooves are embers; each look builds its own pieces (mutants: no bones; the legs never fade; one ramp for the charger)', async () => {
  const coat = await horseCoatTexels(), { map, bay } = coat, n = coat.width * coat.height;
  let bones = 0, ribs = 0;
  for (let i = 0; i < n; i++) if (map.hide[i] && map.placed[i] && boneAt(map, i)) { bones++; if (map.pos[i * 3 + 2] < 1.42 && map.pos[i * 3 + 2] > 0.98 && Math.abs(map.pos[i * 3 + 1]) < 0.4) ribs++; }
  assert.ok(bones > 600 && ribs > 150, `the ghost's bones (${bones} texels, ${ribs} of them ribs)`);
  const ghost = lookTexels(withMountLook(0, 'spectral'), coat);
  let low = -1, high = -1;
  for (let i = 0; i < n && (low < 0 || high < 0); i++) {
    if (!map.hide[i]) continue;
    if (low < 0 && map.up[i] < 0.05) low = i;
    if (high < 0 && map.up[i] > 0.7) high = i;
  }
  const faded = (i) => { let k = 0; for (let y = 0; y < 4; y++) for (let x = 0; x < 4; x++) if (dissolves(ghost, HORSE_KIND.hide, i % coat.width, Math.floor(i / coat.width), x, y)) k++; return k; };
  assert.ok(faded(low) >= 14 && faded(high) === 0, `a ghost's hooves fade out, its back never (${faded(low)}, ${faded(high)} of 16)`);
  assert.equal(dissolves(lookTexels(withMountLook(0, 'warhorse'), coat), HORSE_KIND.hide, 0, 0, 0, 0), false, 'only the ghost fades');
  const fire = mountBodyTexels(bay, map, 'dawnfire');
  const redness = (lo, hi) => { let r = 0, g = 0; for (let i = 0; i < n; i++) if (map.hide[i] && map.up[i] >= lo && map.up[i] < hi) { r += fire.dyed[i * 4]; g += fire.dyed[i * 4 + 1]; } return g / r; };
  assert.ok(redness(0, 0.15) < redness(0.8, 1.01) - 0.2, `the charger's legs burn red, its back gold (${redness(0, 0.15).toFixed(2)} vs ${redness(0.8, 1.01).toFixed(2)})`);
  const brass = mountBodyTexels(bay, map, 'automaton');
  let seams = 0;
  for (let i = 0; i < n; i++) if (map.hide[i] && brass.dyed[i * 4 + 1] > brass.dyed[i * 4] + 30) seams++;
  assert.ok(seams > 300, `the automaton's verdigris seams (${seams})`);
  const war = mountBodyTexels(bay, map, 'warhorse');
  let embers = 0;
  for (let i = 0; i < n; i++) if (map.placed[i] && !map.hide[i] && war.glow[i] > 150) embers++;
  assert.ok(embers > 50, `the warhorse's hooves smoulder (${embers})`);
  const forge = readFileSync(join(root, 'tools/sprite-forge/barding.py'), 'utf8');
  const builds = (look) => forge.slice(forge.indexOf(`def ${look}():`), forge.indexOf('\ndef ', forge.indexOf(`def ${look}():`) + 5));
  for (const [look, pieces] of Object.entries({
    warhorse: ['crest_blade_', 'horn_', 'chanfron_blade', 'peytral_spike_', 'croup_blade_', 'ember_'],
    automaton: ['collar_', 'fin_', 'lens_', 'gear_', 'piston_', 'joint_', 'tailseg_', 'core'],
    spectral: ['wisp_crest_', 'wisp_tail_', 'wisp_hoof_'],
    dawnfire: ['flame_crest_', 'flame_plume_', 'flame_tail_', 'flame_hoof_', "'sun'", 'ray_'],
  })) for (const piece of pieces) assert.ok(builds(look).includes(piece), `${look}: its ${piece}`);
});

// The ride's forged frames (src/systems/horse/rideForge.js, tools/sprite-forge/fpride.py): the Courser, the Morrowind
// lane's horse, from its rider's eye, in place of Daggerfall's riding picture (MRED00I0.CFA).
//
//   - the catalogue: each gait's frames as the forge renders them and the animator steps them, the folder holding
//     exactly them, every frame on the one canvas, hard-edged, the neck leaving it through its foot
//   - the coat maps: each frame's coat pixels named by the 3D horse's coat texel they show, on its hide
//   - the dye: a coat dyed on the 3D horse's texels, lit as the frame lights the bay; a bay pixel as drawn
//   - the loader: every frame snapped and dyed in the horse's look under its own record; all or nothing
//   - the riding art: a horse takes the forged ride, the cart the forged cart, either whose frames fail the classic one
//   - the cart: the same eye and gaits, the horse in its driving harness (blinkers and a studded headstall), never dyed
//   - the frame: still the stand, walking the walk's, else the gallop's, at the animator's frame; the classic four as before
//   - the law: drawn as the classic picture is, on the screen's foot in its middle, 0.8 as wide
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { readPng } from '../../../tools/pngIO.mjs';
import { RIDE_CANVAS, RIDE_FORGE_DIR, RIDE_GAITS, loadRideForgeArt, rideForgeFiles, rideFrameFile, rideFrameFiles, rideCoatFiles, rideCoatFile, rideHandsFiles, cartFrameFile, cartFrameFiles, ridingFrame, dyeRideFrame, coatInLook } from '../../../src/systems/horse/rideForge.js';
import { horseTexelMap } from '../../../src/world/horseModel.js';
import { HORSE_TEXTURE, CART_TEXTURE, RidingAnimator, SCALE_FACTOR_X, loadRidingArt, ridingRect } from '../../../src/systems/riding.js';
import { TRANSPORT_MODES } from '../../../src/systems/transport.js';
import { horseLookCode, horseLookOfCode } from '../../../src/systems/horse/horseCoats.js';

const root = new URL('../../../', import.meta.url);
const rd = (p) => readFileSync(new URL(p, root));
const png = (file) => readPng(rd(`public/${file}`));
const rgbAt = (i) => (i < 64 ? [i * 3, i * 2, i] : [i, i, i]);
const palette = { getRed: (i) => rgbAt(i)[0], getGreen: (i) => rgbAt(i)[1], getBlue: (i) => rgbAt(i)[2], get: (i) => ({ r: rgbAt(i)[0], g: rgbAt(i)[1], b: rgbAt(i)[2] }) };
const BLACK = horseLookCode(horseLookOfCode(2));

/** A canvas-sized picture: a warm hide over its lower half, clear above. */
const hide = (width = RIDE_CANVAS.width, height = RIDE_CANVAS.height) => {
  const data = new Uint8Array(width * height * 4);
  for (let y = height >> 1; y < height; y++) for (let x = 0; x < width; x++) data.set([120, 70, 36, 255], (y * width + x) * 4);
  return { width, height, data };
};
const recorder = () => {
  const up = [];
  return { up, renderer: { uploadTexture: (_kind, name, pic) => { up.push({ name, pic }); return name; } } };
};
const doors = (decode = async () => hide()) => ({ fetchArt: async (file) => file, decode });
/** The 3D horse's own coat and texel map, read from the tree as its rig reads them. */
let _coat = null;
const coat = async () => {
  if (!_coat) {
    const body = readPng(rd('src/assets/horse/body.png'));
    _coat = { bay: body.data, width: body.width, height: body.height, map: horseTexelMap(JSON.parse(rd('src/assets/horse/courser.json').toString()), body.width, body.height) };
  }
  return _coat;
};

test('RIDE-FORGE the catalogue: each gait\'s frames as the forge renders them and the animator steps them, and the folder holds exactly them', () => {
  const forge = rd('tools/sprite-forge/fpride.py').toString();
  const gaits = [...forge.match(/^GAITS = \{([^}]*)\}/m)[1].matchAll(/'(\w+)': \('\w+', (\d+)\)/g)].map((m) => [m[1], Number(m[2])]);
  assert.deepEqual(gaits, Object.entries(RIDE_GAITS), 'the forge\'s gaits');
  const animator = new RidingAnimator();
  animator.mount(TRANSPORT_MODES.Horse, { rolls: () => 0 });
  const seen = new Set();
  for (let i = 0; i < 200; i++) seen.add(animator.update(0.05, { mode: TRANSPORT_MODES.Horse, rolls: () => 0 }).frame);
  assert.deepEqual([...seen].sort(), [0, 1, 2, 3], 'the animator steps four frames');
  assert.equal(RIDE_GAITS.walk, seen.size);
  assert.equal(RIDE_GAITS.gallop, seen.size);
  assert.equal(rideFrameFile('gallop', 3), `${RIDE_FORGE_DIR}RIDE_gallop-3.png`);
  assert.equal(rideCoatFile('gallop', 3), `${RIDE_FORGE_DIR}RIDE_gallop-3_uv.png`);
  assert.equal(rideFrameFiles().length, 9);
  assert.deepEqual(rideCoatFiles(), rideFrameFiles().map((f) => f.replace('.png', '_uv.png')), 'a coat map a frame, in its order');
  assert.deepEqual(rideForgeFiles(), [...rideFrameFiles(), ...rideCoatFiles(), ...rideHandsFiles(), ...cartFrameFiles()], 'and the hands on the reins, and the cart');
  assert.deepEqual(readdirSync(new URL(`public/${RIDE_FORGE_DIR}`, root)).sort(), rideForgeFiles().map((f) => f.slice(RIDE_FORGE_DIR.length)).sort());
});

test('RIDE-FORGE every frame: the canvas\'s size, edges hard, the neck leaving through the foot; together they fill the canvas', () => {
  const { width, height } = RIDE_CANVAS;
  let top = height, left = width, right = -1;
  for (const file of rideFrameFiles()) {
    const p = png(file);
    assert.deepEqual([p.width, p.height], [width, height], file);
    let drawn = 0, foot = 0;
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const a = p.data[(y * width + x) * 4 + 3];
        assert.ok(a === 0 || a === 255, `${file}: alpha ${a}`);
        if (!a) continue;
        drawn++;
        if (y === height - 1) foot++;
        top = Math.min(top, y);
        left = Math.min(left, x);
        right = Math.max(right, x);
      }
    }
    assert.ok(drawn > 2000, `${file}: the head and neck drawn (${drawn})`);
    assert.ok(foot > 10, `${file}: the neck runs off the screen's foot (${foot})`);
  }
  assert.equal(top, 0, 'the highest reach on the canvas\'s top row');
  // the canvas's middle is the screen's, so the widest reach (the mane, to the left) touches one side
  assert.ok(left === 0 || right === width - 1, `the widest reach on a side (${left}..${right})`);
});

test('RIDE-FORGE the coat maps: each frame\'s coat pixels named by the 3D horse\'s coat texel they show, on its hide, where the frame draws', async () => {
  const { map, width } = await coat();
  for (const [i, file] of rideCoatFiles().entries()) {
    const m = png(file), f = png(rideFrameFiles()[i]);
    assert.deepEqual([m.width, m.height], [RIDE_CANVAS.width, RIDE_CANVAS.height], file);
    let coatPx = 0, onHide = 0;
    for (let o = 0; o < m.data.length; o += 4) {
      assert.ok(m.data[o + 3] === 0 || m.data[o + 3] === 255, `${file}: hard-edged`);
      if (!m.data[o + 3]) continue;
      assert.ok(f.data[o + 3], `${file}: only where its frame draws`);
      coatPx++;
      if (map.hide[m.data[o + 1] * width + m.data[o]]) onHide++;
    }
    assert.ok(coatPx > 1000, `${file}: the coat shows (${coatPx})`);
    assert.ok(onHide / coatPx > 0.97, `${file}: its texels on the hide (${onHide} of ${coatPx})`);
  }
});

test('RIDE-FORGE the dye: a coat dyed on the 3D horse\'s texels, lit as the frame lights the bay; a bay pixel as drawn, a white one white', () => {
  const bay = new Uint8Array([120, 70, 40, 255, 120, 70, 40, 255, 120, 70, 40, 255]);
  const dyed = new Uint8Array([120, 70, 40, 255, 230, 230, 230, 255, 40, 38, 36, 255]);
  const pic = { width: 3, height: 1, data: new Uint8Array([180, 118, 80, 255, 180, 118, 80, 255, 60, 39, 26, 255]) };
  const map = { data: new Uint8Array([0, 0, 0, 255, 1, 0, 0, 255, 2, 0, 0, 255]) };
  const out = dyeRideFrame(pic, map, bay, dyed, 3).data;
  assert.deepEqual([...out.subarray(0, 4)], [180, 118, 80, 255], 'a bay texel: the pixel as drawn');
  const [r, g, b] = out.subarray(4, 7);
  assert.ok(r === g && g === b && r > 230, `a white texel in the light: white, and grey exactly (${r},${g},${b})`);
  const [r2, g2, b2] = out.subarray(8, 11);
  assert.ok(Math.max(r2, g2, b2) < 50, `a black texel in the shade: dark (${r2},${g2},${b2})`);
  const unmapped = dyeRideFrame(pic, { data: new Uint8Array(12) }, bay, dyed, 3).data;
  assert.deepEqual([...unmapped], [...pic.data], 'no coat map, no dye: the mane is never the coat');
});

test('RIDE-FORGE the loader: every frame snapped and dyed in the horse\'s look under its own record; all or nothing', async () => {
  const bay = recorder();
  const art = await loadRideForgeArt(palette, bay.renderer, 0, doors());
  assert.equal(art?.forged, true);
  assert.deepEqual([art.width, art.height], [RIDE_CANVAS.width, RIDE_CANVAS.height]);
  assert.deepEqual(Object.fromEntries(Object.entries(art.gaits).map(([g, fs]) => [g, fs.length])), RIDE_GAITS);
  assert.deepEqual(art.records, rideFrameFiles().map((f) => `ride:${f}`), 'the bay as drawn keeps the plain records');
  const black = recorder();
  const dyed = await loadRideForgeArt(palette, black.renderer, BLACK, { ...doors(), coat });
  assert.ok(BLACK > 0);
  assert.deepEqual(dyed.records, rideFrameFiles().map((f) => `ride:${f}~${BLACK}`), 'a look\'s frames under its own records');
  const at = ((RIDE_CANVAS.height - 2) * RIDE_CANVAS.width + 10) * 4;
  const hideOf = (r) => [...new Uint8Array(r.up[0].pic.colors.buffer).subarray(at, at + 3)];
  assert.notDeepEqual(hideOf(black), hideOf(bay), 'the hide dyed on its texels');
  const { dyed: texels, bay: own, width } = await coatInLook(BLACK, coat);
  assert.notDeepEqual(texels.subarray((70 * width + 120) * 4, (70 * width + 120) * 4 + 3), own.subarray((70 * width + 120) * 4, (70 * width + 120) * 4 + 3), 'the 3D horse\'s texel the map names, dyed black');
  const fallback = recorder();
  await loadRideForgeArt(palette, fallback.renderer, BLACK, { ...doors(), coat: async () => { throw new Error('no coat'); } });
  assert.notDeepEqual(hideOf(fallback), hideOf(bay), 'no 3D coat: the look dyed on the picture, still');
  assert.equal(await loadRideForgeArt(palette, recorder().renderer, 0, { fetchArt: async () => { throw new Error('404'); } }), null, 'a missing frame: none');
  assert.equal(await loadRideForgeArt(palette, recorder().renderer, 0, doors(async () => hide(106, 105))), null, 'a frame off the canvas: none');
  assert.equal(await loadRideForgeArt(null, recorder().renderer, 0, doors()), null, 'no palette: none');
});

test('RIDE-FORGE the riding art: a horse takes the forged ride, the cart the forged cart, either whose frames fail Daggerfall\'s', async () => {
  const asked = [];
  const getBytes = async (name) => { asked.push(name); throw new Error(`classic ${name}`); };
  const art = await loadRidingArt(getBytes, palette, recorder().renderer, TRANSPORT_MODES.Horse, 0, doors());
  assert.equal(art.forged, true);
  assert.deepEqual(asked, [], 'no classic picture asked');
  const fetched = [];
  const counting = { fetchArt: async (f) => { fetched.push(f); return f; }, decode: async () => hide() };
  const cart = await loadRidingArt(getBytes, palette, recorder().renderer, TRANSPORT_MODES.Cart, 0, counting);
  assert.equal(cart.forged, true);
  assert.deepEqual(fetched.sort(), cartFrameFiles().sort(), 'the cart\'s own frames, and no coat map');
  await assert.rejects(loadRidingArt(getBytes, palette, recorder().renderer, TRANSPORT_MODES.Cart, 0, { fetchArt: async () => { throw new Error('404'); } }), /classic MRED01I0/);
  await assert.rejects(loadRidingArt(getBytes, palette, recorder().renderer, TRANSPORT_MODES.Horse, 0, { fetchArt: async () => { throw new Error('404'); } }), /classic MRED00I0/);
  assert.deepEqual(asked, [CART_TEXTURE, HORSE_TEXTURE]);
});

test('RIDE-FORGE the cart: the ride\'s eye and gaits on the ride\'s canvas, the horse in its driving harness, never dyed', async () => {
  assert.deepEqual(cartFrameFiles(), rideFrameFiles().map((f) => f.replace('RIDE_', 'CART_')));
  assert.equal(cartFrameFile('walk', 2), `${RIDE_FORGE_DIR}CART_walk-2.png`);
  const harness = rd('tools/sprite-forge/fpride.py').toString();
  assert.match(harness, /harness=bool\(HARNESS\)/, 'the cart is the ride\'s eye with the harness on');
  cartFrameFiles().forEach((file, i) => {
    const cart = png(file), ride = png(rideFrameFiles()[i]);
    assert.deepEqual([cart.width, cart.height], [RIDE_CANVAS.width, RIDE_CANVAS.height], file);
    let past = 0, shared = 0, both = 0;
    for (let o = 3; o < cart.data.length; o += 4) {
      assert.ok(cart.data[o] === 0 || cart.data[o] === 255, `${file}: hard edges`);
      if (cart.data[o] && !ride.data[o]) past++;
      if (cart.data[o] && ride.data[o]) both++;
      if (ride.data[o]) shared++;
    }
    assert.ok(past > 150, `${file}: the blinkers past the ride's outline (${past} texels)`);
    assert.ok(both / shared > 0.98, `${file}: the same horse where the ride draws it`);
  });
  const { up, renderer } = recorder();
  const art = await loadRideForgeArt(palette, renderer, BLACK, { ...doors(), cart: true, coat });
  assert.equal(art.look, 0, 'the cart is never dyed');
  assert.ok(up.every(({ name }) => /^ride:art\/ride\/CART_/.test(name) && !name.includes('~')), 'its own records');
  assert.deepEqual(Object.values(art.gaits).map((g) => g.length), Object.values(RIDE_GAITS));
});

test('RIDE-FORGE the frame: still the stand, walking the walk\'s, else the gallop\'s, at the animator\'s frame; the classic four as before', () => {
  const art = { gaits: { stand: ['s0'], walk: ['w0', 'w1', 'w2', 'w3'], gallop: ['g0', 'g1', 'g2', 'g3'] } };
  assert.equal(ridingFrame(art, 2, { standing: true }), 's0');
  assert.equal(ridingFrame(art, 2, { walking: true }), 'w2');
  assert.equal(ridingFrame(art, 3), 'g3');
  assert.equal(ridingFrame(art, 1, { standing: true, walking: true }), 's0', 'still is still, walking or not');
  assert.equal(ridingFrame({ frames: ['c0', 'c1', 'c2', 'c3'] }, 2, { walking: true }), 'c2', 'the classic picture by the frame alone');
});

test('RIDE-FORGE the shading: the coat and the mane graded onto the riding picture, channel for channel at the grade\'s shares', () => {
  const grade = JSON.parse(rd('tools/sprite-forge/specs/RIDE-grade.json').toString());
  assert.deepEqual(Object.keys(grade).sort(), ['horse', 'mane']);
  for (const [part, { rgb }] of Object.entries(grade)) {
    assert.equal(rgb.length, 3, part);
    for (const [mine, theirs] of rgb) {
      assert.ok(mine.length === 7 && mine.every((v, i) => i === 0 || v > mine[i - 1]), `${part}: seven shares, strictly rising`);
      assert.ok(theirs.length === 7 && theirs.every((v) => v >= 0 && v <= 255), `${part}: the reference's a colour`);
    }
  }
  const [r] = grade.mane.rgb;
  assert.ok(r[1][3] < 40 && r[1][6] > 80, 'a black mane, its brightest few texels glinting');
});

test('RIDE-FORGE the law: drawn as the classic picture is, on the screen\'s foot in its middle, 0.8 as wide', () => {
  const canvas = { width: 1280, height: 800 };
  const r = ridingRect(canvas, { width: RIDE_CANVAS.width, height: RIDE_CANVAS.height });
  const scale = canvas.height / 200;
  assert.deepEqual(r, { x: (canvas.width - RIDE_CANVAS.width * scale * SCALE_FACTOR_X) / 2, y: canvas.height - RIDE_CANVAS.height * scale, w: RIDE_CANVAS.width * scale * SCALE_FACTOR_X, h: RIDE_CANVAS.height * scale });
  const forge = rd('tools/sprite-forge/fpride.py').toString();
  assert.equal(Number(/^TEXEL_X = ([\d.]+)/m.exec(forge)[1]), SCALE_FACTOR_X, 'rendered at the texels the law draws');
});

test('RIDE-FORGE the mane: a mount look paints the frame\'s mane as the 3D horse\'s hair is painted - the bridle\'s leather and the coat as they were', async () => {
  const { rideManeMask, dyeRideMane } = await import('../../../src/systems/horse/rideForge.js');
  const { HORSE_MOUNTS } = await import('../../../src/systems/horse/horseCoats.js');
  const sat = (d, k) => { const hi = Math.max(d[k], d[k + 1], d[k + 2]); return hi ? (hi - Math.min(d[k], d[k + 1], d[k + 2])) / hi : 0; };
  for (const [gait, n] of Object.entries(RIDE_GAITS)) {
    for (let k = 0; k < n; k++) {
      const pic = png(rideFrameFile(gait, k)), map = png(rideCoatFile(gait, k));
      const mask = rideManeMask(pic, map);
      let hair = 0, leather = 0, offMap = 0;
      for (let i = 0; i < mask.length; i++) {
        if (!mask[i]) continue;
        hair++;
        if (sat(pic.data, i * 4) >= 0.45) leather++;
        if (map.data[i * 4 + 3]) offMap++;
      }
      assert.ok(hair > 2000, `${gait}-${k}: the mane found (${hair})`);
      assert.equal(offMap, 0, `${gait}-${k}: never a coat pixel`);
      assert.ok(leather < hair * 0.01, `${gait}-${k}: hardly a fleck of the bridle (${leather})`);
    }
  }
  const pic = png(rideFrameFile('stand', 0)), map = png(rideCoatFile('stand', 0));
  const mask = rideManeMask(pic, map);
  for (const look of ['warhorse', 'spectral', 'dawnfire', 'automaton']) {
    const mount = HORSE_MOUNTS.indexOf(look);
    assert.ok(mount > 0, look);
    const out = dyeRideMane(pic, map, mount).data;
    let changed = 0, kept = true;
    for (let i = 0; i < mask.length; i++) {
      const same = out[i * 4] === pic.data[i * 4] && out[i * 4 + 1] === pic.data[i * 4 + 1] && out[i * 4 + 2] === pic.data[i * 4 + 2] && out[i * 4 + 3] === pic.data[i * 4 + 3];
      if (mask[i]) changed += same ? 0 : 1;
      else kept &&= same;
    }
    assert.ok(changed > mask.reduce((a, b) => a + b, 0) * 0.8, `${look}: its mane painted (${changed})`);
    assert.ok(kept, `${look}: the coat and the bridle as they were`);
  }
  assert.match(rd('src/systems/horse/rideForge.js').toString(), /if \(dye && dyesPoints\(mount\)\) own = dyeRideMane\(own, maps\[i\]\.pic, mount\);/, 'the loader paints a mount look\'s mane');
});

test('RIDE-FORGE the gallop eased: each gait\'s frames sunk toward its lowest-eared by its share - the gallop\'s leap halved, the stand and the walk as drawn; the classic picture never sunk', async () => {
  const { RIDE_EASE, topRowOf, rideSinks, ridingSink } = await import('../../../src/systems/horse/rideForge.js');
  assert.deepEqual({ ...RIDE_EASE }, { stand: 0, walk: 0, gallop: 0.5 });
  const tops = rideFrameFiles().map((file) => topRowOf(png(file)));
  const sinks = rideSinks(tops);
  assert.deepEqual(sinks.stand, [0]);
  assert.ok(sinks.walk.every((s) => s === 0));
  const gallop = tops.slice(RIDE_GAITS.stand + RIDE_GAITS.walk);
  const leap = (rows) => Math.max(...rows.map((r, k) => Math.abs(r - rows[(k + 1) % rows.length])));
  const eased = gallop.map((top, k) => top + sinks.gallop[k]);
  assert.ok(leap(gallop) >= 40, `the forged gallop leaps (${leap(gallop)} rows)`);
  assert.ok(leap(eased) <= Math.ceil(leap(gallop) / 2) + 1, `eased by half (${leap(eased)} rows)`);
  assert.ok(sinks.gallop.every((s) => s >= 0), 'only ever down: no gap under the neck');
  const art = { sinks };
  assert.equal(ridingSink(art, 0, { standing: true }), 0);
  assert.equal(ridingSink(art, 4, {}), sinks.gallop[0], 'the animator\'s frame, round its strip');
  assert.equal(ridingSink({ frames: [] }, 2, {}), 0, 'the classic picture');
  assert.match(rd('src/player/mountRig.js').toString(), /rect\.y \+= \(ridingSink\(art, r\.frame, gaitNow\(\)\) \* rect\.h\) \/ art\.height;[^\n]*\n\s+\/\/ HORSE-LIT/, 'drawn sunk, the reins with it');
});

// The ride's forged frames (src/systems/horse/rideForge.js, tools/sprite-forge/fpride.py): the Courser, the Morrowind
// lane's horse, from its rider's eye, in place of Daggerfall's riding picture (MRED00I0.CFA).
//
//   - the catalogue: each gait's four-frame stride, turned either way, and the ear flicks standing, as the forge renders
//     them, the folder holding exactly them, every frame on the one canvas, hard-edged, the neck leaving it through its foot
//   - the mane: grown on the neck, a band down its left side as wide as Daggerfall's, floating and lying with the gallop
//   - the coat maps: each frame's coat pixels named by the 3D horse's coat texel they show, on its hide
//   - the dye: a coat dyed on the 3D horse's texels, lit as the frame lights the bay; a bay pixel as drawn
//   - the loader: every frame snapped and dyed in the horse's look under its own record; all or nothing
//   - the riding art: a horse takes the forged ride, the cart the forged cart, either whose frames fail the classic one
//   - the cart: the same eye and gaits, the horse in its driving harness (blinkers and a studded headstall), never dyed
//   - the frame: the shot the ride's motion names, else still the stand, walking the walk's, else the gallop's
//   - the law: drawn as the classic picture is, on the screen's foot in its middle, 0.8 as wide
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { readPng } from '../../../tools/pngIO.mjs';
import { benchFiles, touchFiles, RIDE_CANVAS, RIDE_FORGE_DIR, RIDE_GAITS, loadRideForgeArt, rideForgeFiles, rideFrameFile, rideFrameFiles, rideCoatFiles, rideCoatFile, rideHandsFiles, cartFrameFile, cartFrameFiles, ridingFrame, RIDE_FIDGETS, RIDE_TURNS, rideShotKey, rideShotKeys, dyeRideFrame, coatInLook, rideLookFiles } from '../../../src/systems/horse/rideForge.js';
import { horseTexelMap } from '../../../src/world/horseModel.js';
import { HORSE_TEXTURE, CART_TEXTURE, SCALE_FACTOR_X, loadRidingArt, ridingRect } from '../../../src/systems/riding.js';
import { TRANSPORT_MODES } from '../../../src/systems/transport.js';
import { horseLookCode, horseLookOfCode } from '../../../src/systems/horse/horseCoats.js';
import { RIDE_UPLOAD, RIDE_HANDS_CANVAS, evictRideArt, dragonFistFiles } from '../../../src/systems/horse/rideForge.js';
import { loadRideHandsArt } from '../../../src/systems/horse/rideHands.js';
import { Renderer, uploadTextureKey } from '../../../src/render/renderer.js';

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

test('RIDE-FORGE the catalogue: each gait\'s stride, turned either way, and the fidgets, as the forge renders them, and the folder holds exactly them', () => {
  const forge = rd('tools/sprite-forge/fpride.py').toString();
  const gaits = [...forge.match(/^GAITS = \{([^}]*)\}/m)[1].matchAll(/'(\w+)': \('\w+', (\d+)\)/g)].map((m) => [m[1], Number(m[2])]);
  assert.deepEqual(gaits, Object.entries(RIDE_GAITS), 'the forge\'s gaits, the riding animator\'s four frames a stride');
  const fidgets = [...forge.match(/^FIDGETS = \{([^}]*)\}/m)[1].matchAll(/'(\w+)': \(([^)]*)\)/g)].map((m) => [m[1], m[2].split(',').filter((x) => x.trim()).length]);
  assert.deepEqual(fidgets, Object.entries(RIDE_FIDGETS), 'the forge\'s fidgets');
  assert.match(forge, /^TURNS = \('L', 'R'\)/m);
  assert.deepEqual([...RIDE_TURNS], ['L', 'R']);
  const keys = rideShotKeys();
  assert.equal(keys.length, (1 + 4 + 4) * 3 + 3 + 3);
  assert.equal(new Set(keys).size, keys.length);
  for (const key of ['stand-0', 'stand-0_tL', 'walk-3_tR', 'gallop-3', 'earL-2', 'earR-0']) assert.ok(keys.includes(key), key);
  assert.ok(!keys.some((key) => key.startsWith('look')), 'no head turn standing');
  assert.equal(rideShotKey('gallop', 3, 'L'), 'gallop-3_tL');
  assert.equal(rideFrameFile('gallop-3_tL'), `${RIDE_FORGE_DIR}RIDE_gallop-3_tL.png`);
  assert.equal(rideCoatFile('earR-1'), `${RIDE_FORGE_DIR}RIDE_earR-1_uv.png`);
  assert.deepEqual(rideCoatFiles(), rideFrameFiles().map((f) => f.replace('.png', '_uv.png')), 'a coat map a frame, in its order');
  assert.deepEqual(rideForgeFiles(), [...rideFrameFiles(), ...rideCoatFiles(), ...rideLookFiles(), ...rideHandsFiles(), ...cartFrameFiles(), ...benchFiles(), ...touchFiles(), ...dragonFistFiles()], 'the mount looks\' pieces, and the hands on the reins, the cart, the bench, the dragon\'s fists, and the touch');
  assert.deepEqual(readdirSync(new URL(`public/${RIDE_FORGE_DIR}`, root)).sort(), rideForgeFiles().map((f) => f.slice(RIDE_FORGE_DIR.length)).sort());
});

/** A frame's mane: its unsaturated texels, black to grey, where the hide is a saturated warm brown. */
const maneOf = (f) => {
  const out = new Uint8Array(f.width * f.height);
  for (let i = 0; i < out.length; i++) {
    const [r, g, b, a] = f.data.subarray(i * 4, i * 4 + 4);
    out[i] = a && Math.max(r, g, b) - Math.min(r, g, b) < 28 && (r + g + b) / 3 < 150 ? 1 : 0;
  }
  return out;
};
/** The mane's mean width (texels) over a share of a frame's rows: from its left reach to the hide's first three texels. */
const maneWidth = (f, lo, hi) => {
  const mane = maneOf(f);
  let top = f.height;
  for (let i = 0; i < mane.length && top === f.height; i++) if (f.data[i * 4 + 3]) top = Math.floor(i / f.width);
  const widths = [];
  for (let y = 0; y < f.height; y++) {
    const at = (y - top) / (f.height - top);
    if (at < lo || at > hi) continue;
    const row = (x) => y * f.width + x;
    let x0 = 0;
    while (x0 < f.width && !f.data[row(x0) * 4 + 3]) x0++;
    let x1 = x0;
    while (x1 < f.width - 2 && ![0, 1, 2].every((d) => f.data[row(x1 + d) * 4 + 3] && !mane[row(x1 + d)])) x1++;
    widths.push(x1 - x0);
  }
  return widths.reduce((s, w) => s + w, 0) / widths.length;
};

test('RIDE-FORGE the mane: grown on the neck, a band down its left side as wide as Daggerfall\'s, floating and lying with the gallop', () => {
  const horse = rd('tools/sprite-forge/horse.py').toString();
  const forge = rd('tools/sprite-forge/fpride.py').toString();
  assert.match(forge, /harness=bool\(HARNESS\),\s+groomed=True\b/, 'the ride\'s mane grown on the neck, not the cards\' wing');
  assert.match(rd('tools/sprite-forge/fpreins.py').toString(), /groomed=True\)/, 'the reins hide behind the same mane');
  assert.match(horse, /H = w0 \* w0 \* w \* w \/ \(w0 \* w0 - w \* w \+ 2j \* z \* w0 \* w\)/, 'each lock a damped spring on its root');
  // MRED00I0's band, measured the same way: 24 to 36 texels at the neck's top, 39 to 43 midway, 44 to 46 at its foot
  for (const key of ['stand-0', 'walk-0', 'walk-1', 'walk-2', 'walk-3', 'gallop-2', 'gallop-3']) {
    const f = png(rideFrameFile(key));
    const [top, mid, foot] = [[0.3, 0.5], [0.5, 0.75], [0.75, 1]].map(([lo, hi]) => maneWidth(f, lo, hi));
    assert.ok(top > 20 && top < 40 && mid > 30 && mid < 48 && foot > 38 && foot < 52,
      `${key}: the band Daggerfall's width (${[top, mid, foot].map((w) => w.toFixed(1)).join(', ')})`);
  }
  const count = (gait) => [0, 1, 2, 3].map((k) => maneOf(png(rideFrameFile(`${gait}-${k}`))).reduce((s, v) => s + v, 0));
  const swing = (n) => Math.max(...n) / Math.min(...n);
  const [gallop, walk] = [count('gallop'), count('walk')];
  assert.ok(swing(gallop) > 1.15, `the gallop's mane floats on its light beat and lies on its heavy one (${gallop.join(', ')})`);
  assert.ok(swing(gallop) > swing(walk) + 0.1, `the gallop swings it more than the walk (${walk.join(', ')})`);
});

/** A row's runs of drawn texels between columns `x0` and `x1`: [[first, last], ...]. */
const runsOf = (f, y, x0 = 0, x1 = f.width) => {
  const out = [];
  for (let x = x0; x < x1; x++) {
    if (!f.data[(y * f.width + x) * 4 + 3]) continue;
    if (out.length && out.at(-1)[1] === x - 1) out.at(-1)[1] = x;
    else out.push([x, x]);
  }
  return out;
};
/** The ears of a frame: the highest drawn row, the row where both ears show (a little under the higher tip) and its two
 *  runs, and the row where the gap between them closes on the poll. */
const earsOf = (f) => {
  let top = 0;
  while (!runsOf(f, top).length) top++;
  let y = top;
  while (runsOf(f, y).length < 2) y++;
  y += 3;
  const [left, right] = [runsOf(f, y)[0], runsOf(f, y).at(-1)];
  let closed = y;
  while (closed < f.height && runsOf(f, closed, left[0], right[1] + 1).length >= 2) closed++;
  return { top, y, left, right, closed };
};
/** How high the hair between the ears stands: the highest texel in the middle half of the gap between them, as a share
 *  of the way from the ears' tips (0) down to where the gap closes (1). */
const tuftOf = (f) => {
  const { top, y, left, right, closed } = earsOf(f);
  const [g0, g1] = [left[1] + 1, right[0]];
  let high = f.height;
  for (let x = g0 + Math.floor((g1 - g0) / 4); x < g1 - Math.floor((g1 - g0) / 4); x++)
    for (let yy = y + 1; yy < high; yy++) if (f.data[(yy * f.width + x) * 4 + 3]) high = yy;
  return (high - top) / (closed - top);
};
/** A glossy stripe down the ears: each ear's light across its width, every row's run sampled at 8 points and averaged
 *  down the ear; a stripe stands as a peak over the profile's own smooth curve (a parabola: the cone's own shading).
 *  The two ears' peaks, averaged. */
const stripeOf = (f) => {
  const { top, closed } = earsOf(f);
  const lum = (x, y) => { const i = (y * f.width + x) * 4; return 0.299 * f.data[i] + 0.587 * f.data[i + 1] + 0.114 * f.data[i + 2]; };
  const peaks = [0, -1].map((side) => {
    const prof = new Array(8).fill(0);
    let rows = 0;
    for (let y = top; y < closed; y++) {
      const r = runsOf(f, y);
      if (r.length < 2) continue;
      const [a, b] = r.at(side);
      if (b - a < 5) continue;
      for (let k = 0; k < 8; k++) {
        const at = (k / 7) * (b - a), i = Math.floor(at), t = at - i;
        prof[k] += lum(a + i, y) * (1 - t) + (t ? lum(a + i + 1, y) * t : 0);
      }
      rows++;
    }
    const p = prof.map((v) => v / rows);
    // the least-squares parabola through the profile: the normal equations over x = 0..7
    const S = [0, 1, 2, 3, 4].map((e) => p.reduce((s, _, x) => s + x ** e, 0));
    const T = [0, 1, 2].map((e) => p.reduce((s, v, x) => s + v * x ** e, 0));
    const M = [[S[4], S[3], S[2]], [S[3], S[2], S[1]], [S[2], S[1], S[0]]];
    const det = (m) => m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0]) + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    const D = det(M), rhs = [T[2], T[1], T[0]];
    const [c2, c1, c0] = [0, 1, 2].map((c) => det(M.map((row, i) => row.map((v, j) => (j === c ? rhs[i] : v)))) / D);
    return Math.max(...p.map((v, x) => v - (c2 * x * x + c1 * x + c0)));
  });
  return (peaks[0] + peaks[1]) / 2;
};
/** The ears' fur: each texel's step from its 5x5 mean over the ears, on average. */
const earFurOf = (f) => {
  const { top, closed } = earsOf(f), W = f.width;
  const ear = new Uint8Array(W * f.height), lum = new Float64Array(W * f.height);
  for (let yy = top; yy < closed; yy++) {
    const r = runsOf(f, yy);
    if (r.length < 2) continue;
    for (const [a, b] of [r[0], r.at(-1)]) for (let x = a; x <= b; x++) ear[yy * W + x] = 1;
  }
  for (let i = 0; i < lum.length; i++) lum[i] = 0.299 * f.data[i * 4] + 0.587 * f.data[i * 4 + 1] + 0.114 * f.data[i * 4 + 2];
  const fine = [];
  for (let yy = top + 1; yy < closed - 1; yy++)
    for (let x = 1; x < W - 1; x++) {
      const i = yy * W + x;
      if (!ear[i] || !ear[i - 1] || !ear[i + 1] || !ear[i - W] || !ear[i + W]) continue;
      let s = 0, n = 0;
      for (let dy = -2; dy <= 2; dy++)
        for (let dx = -2; dx <= 2; dx++) {
          const j = (yy + dy) * W + x + dx;
          if (yy + dy >= 0 && yy + dy < f.height && x + dx >= 0 && x + dx < W && ear[j]) { s += lum[j]; n++; }
        }
      fine.push(Math.abs(lum[i] - s / n));
    }
  return fine.reduce((s, v) => s + v, 0) / fine.length;
};

test('RIDE-FORGE the ears and the forelock: matte and furred, no glossy stripe; the forelock a low tuft between the ears, no crest standing up', () => {
  // MRED00I0's hair between the ears stands 0.58 to 0.80 of the way down them at rest; a forelock arching off the poll
  // stood 0.36 to 0.50, a crest between the ears
  for (const key of rideShotKeys()) {
    const tuft = tuftOf(png(rideFrameFile(key)));
    assert.ok(tuft > 0.52, `${key}: the hair between the ears low, a tuft and no crest (${tuft.toFixed(2)} of the way down)`);
  }
  // a glossy stripe down each ear stood 13 to 17 over the cone's own shading; MRED00I0's fur steps 11 to 12.5
  for (const key of ['stand-0', 'walk-0', 'walk-2', 'gallop-0', 'gallop-2']) {
    const f = png(rideFrameFile(key));
    const [stripe, fine] = [stripeOf(f), earFurOf(f)];
    assert.ok(stripe < 11, `${key}: no glossy stripe down the ears (${stripe.toFixed(1)} over the cone)`);
    assert.ok(fine > 11, `${key}: the ears furred, as Daggerfall's (${fine.toFixed(1)})`);
  }
});

test('RIDE-FORGE the ears: a flick moves its ear and no more, the ears move on the move', () => {
  const forge = rd('tools/sprite-forge/fpride.py').toString();
  const stand = png(rideFrameFile('stand-0'));
  for (const key of ['earL-1', 'earR-1']) {
    const f = png(rideFrameFile(key));
    let changed = 0;
    for (let o = 3; o < f.data.length; o += 4) if (!f.data[o] !== !stand.data[o]) changed++;
    assert.ok(changed > 10 && changed < 300, `${key}: the ear alone moves, its root's hide stays (${changed} texels)`);
  }
  assert.match(forge, /out\[inside\] = \[\('y', /, 'a turn swivels the ears about their own axes');
  assert.match(forge, /return \{EAR_ON\[side\]: \[\('y', out_way \* share \* EAR_SWIVEL\), \('x', share \* EAR_BACK\)\]\}/);
  const horse = rd('tools/sprite-forge/horse.py').toString();
  assert.match(horse, /body = rest \+ self\.ear_ramp\[:, None\] \* \(body - rest\)/, 'an ear\'s turn fades from its root');
  for (const gait of ['walk', 'gallop']) assert.match(forge, new RegExp(`'${gait}': \\{'swivel': [\\d.]+, 'back'`), `${gait}: the ears move`);
  assert.match(forge, /'yaw': yaw, 'calm': calm\}/, 'every shot sways');
});

test('RIDE-FORGE Daggerfall\'s stride: the head held on its rows and swayed across instead, unevenly', () => {
  const forge = rd('tools/sprite-forge/fpride.py').toString();
  assert.match(forge, /^SWAY = \{'walk': \(0\.0, -2\.0, 0\.0, 1\.0\), 'gallop': \(0\.0, -4\.0, 0\.0, 2\.0\)\}/m, 'Daggerfall\'s 0, 4 left, 0, 2 right');
  for (const gait of ['walk', 'gallop']) {
    const at = [0, 1, 2, 3].map((k) => {
      const f = png(rideFrameFile(`${gait}-${k}`));
      let top = f.height;
      for (let y = 0; y < f.height && top === f.height; y++)
        for (let x = 0; x < f.width; x++) if (f.data[(y * f.width + x) * 4 + 3]) { top = y; break; }
      return top;
    });
    const span = Math.max(...at) - Math.min(...at);
    assert.ok(span <= 6, `${gait}: the ears hold their rows (${at.join(', ')})`);
  }
});

test('RIDE-FORGE every frame: the canvas\'s size, edges hard, the neck leaving through the foot; together they fill the canvas', () => {
  const { width, height } = RIDE_CANVAS;
  let top = height, left = width, right = -1;
  for (const file of [...rideFrameFiles(), ...cartFrameFiles()]) {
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
  // the canvas's middle is the screen's, so the widest reach of the ride or the cart (the blinkers) touches one side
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
  const off = { ...doors(), on: () => false };
  for (const how of [{}, { cart: true }, { bench: 'caravan' }, { touch: true }])
    assert.equal(await loadRideForgeArt(palette, recorder().renderer, 0, { ...off, ...how }), null, `the Daggerfall Online art switch off: none (${JSON.stringify(how)})`);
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
  assert.equal(cartFrameFile('walk-2'), `${RIDE_FORGE_DIR}CART_walk-2.png`);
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
  assert.equal(ridingFrame({ ...art, shots: { 'gallop-5_tR': 't5' } }, 0, { key: 'gallop-5_tR' }), 't5', 'the ride\'s motion names its shot');
  assert.equal(ridingFrame({ ...art, shots: {} }, 2, { walking: true, key: 'earL-1' }), 'w2', 'a shot not loaded: the gait\'s frame');
});

test('RIDE-FORGE the shading: the coat and the mane graded onto the riding picture, channel for channel at the grade\'s shares; the hide lit from high and matte', () => {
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
  const forge = rd('tools/sprite-forge/fpride.py').toString();
  const near = /^COAT = \{'roughness': ([\d.]+), 'specular': ([\d.]+), 'filter': 'Linear', 'fur': \(/m.exec(forge);
  assert.ok(near && Number(near[1]) >= 0.8 && Number(near[2]) === 0, 'the hide this near matte with no shine, its painted shading sampled smoothly, the ears furred');
  assert.match(forge, /groomed=True, coat=COAT, looks=looks, keep=in_ride\)/, 'the ride wears it');
  const sun = /^LIGHT = \{'lamp': \[[^\]]+\], 'sun': \[([-\d.]+), ([-\d.]+), ([-\d.]+), /m.exec(forge).slice(1).map(Number);
  assert.ok(-sun[2] > Math.hypot(sun[0], sun[1]), 'lit from high over the rider, so the crest catches it and the far side falls into shade');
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
      const pic = png(rideFrameFile(rideShotKey(gait, k))), map = png(rideCoatFile(rideShotKey(gait, k)));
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
  const pic = png(rideFrameFile(rideShotKey('stand', 0))), map = png(rideCoatFile(rideShotKey('stand', 0)));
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
  assert.match(rd('src/systems/horse/rideForge.js').toString(), /if \(dye\) own = dyeRideMane\(own, maps\[i\]\.pic, dye\);/, 'the loader paints the look\'s mane, a coat\'s or a mount look\'s');
});

test('RIDE-FORGE the gallop eased: each gait\'s frames sunk toward its lowest-eared by its share - the gallop\'s leap halved, the stand and the walk as drawn; the classic picture never sunk', async () => {
  const { RIDE_EASE, topRowOf, rideSinks, ridingSink } = await import('../../../src/systems/horse/rideForge.js');
  assert.deepEqual({ ...RIDE_EASE }, { stand: 0, walk: 0, gallop: 0.5 });
  const tops = Object.entries(RIDE_GAITS).flatMap(([gait, n]) => Array.from({ length: n }, (_, k) => topRowOf(png(rideFrameFile(rideShotKey(gait, k))))));
  const sinks = rideSinks(tops);
  assert.deepEqual(sinks.stand, [0]);
  assert.ok(sinks.walk.every((s) => s === 0));
  const gallop = tops.slice(RIDE_GAITS.stand + RIDE_GAITS.walk);
  const leap = (rows) => Math.max(...rows.map((r, k) => Math.abs(r - rows[(k + 1) % rows.length])));
  const eased = gallop.map((top, k) => top + sinks.gallop[k]);
  assert.ok(leap(eased) <= Math.ceil(leap(gallop) / 2) + 1, `eased by half (${leap(eased)} rows)`);
  assert.ok(sinks.gallop.every((s) => s >= 0), 'only ever down: no gap under the neck');
  const art = { sinks };
  assert.equal(ridingSink(art, 0, { standing: true }), 0);
  assert.equal(ridingSink(art, 4, {}), sinks.gallop[0], 'the animator\'s frame, round its strip');
  assert.equal(ridingSink({ frames: [] }, 2, {}), 0, 'the classic picture');
  assert.match(rd('src/player/mountRig.js').toString(), /rect\.y \+= \(ridingSink\(art, r\.frame, gaitNow\(\)\) \* rect\.h\) \/ art\.height;[^\n]*\n\s+\/\/ HORSE-LIT/, 'drawn sunk, the reins with it');
});

/** The renderer's own texture cache over a GL that hands out a texture and counts the ones deleted. */
function cacheRenderer() {
  const deleted = [];
  const gl = new Proxy({}, { get: (_, k) => (k === 'createTexture' ? () => ({}) : k === 'deleteTexture' ? (tex) => deleted.push(tex) : typeof k === 'string' && /^[A-Z_0-9]+$/.test(k) ? k : () => {}) });
  const renderer = Object.create(Renderer.prototype);
  Object.assign(renderer, { gl, textures: new Map(), _texKeysByBase: new Map(), _texGen: 0 });
  return { renderer, deleted };
}

test('RIDE-FORGE the pictures let go: the ride\'s, a look\'s and the hands\' pictures are uploaded clamped and let go under that same key, the classic frames under their plain one, through the renderer\'s own cache - nothing is left behind (mutants: the plain key evicted for a clamped picture; the upload unclamped)', async () => {
  assert.equal(uploadTextureKey('img', 'ride:x', RIDE_UPLOAD), 'img_ride:x#clamp', 'a clamped upload keys apart');
  assert.equal(uploadTextureKey('img', 'ride:x'), 'img_ride:x');
  const { renderer, deleted } = cacheRenderer();
  const art = await loadRideForgeArt(palette, renderer, BLACK, { ...doors(), coat });
  assert.ok(art.records.length > 0 && renderer.textures.size === art.records.length);
  assert.ok([...renderer.textures.keys()].every((key) => key.endsWith('#clamp')), 'each picture clamped at its edges');
  const pic = { width: RIDE_HANDS_CANVAS.width, height: RIDE_HANDS_CANVAS.height, data: new Uint8Array(RIDE_HANDS_CANVAS.width * RIDE_HANDS_CANVAS.height * 4) };
  const hands = await loadRideHandsArt(palette, renderer, null, { fetchArt: async (file) => file, decode: async () => pic });
  assert.equal(renderer.textures.size, art.records.length + hands.records.length);
  evictRideArt(renderer, art);
  evictRideArt(renderer, hands);
  assert.equal(renderer.textures.size, 0, 'every one let go');
  assert.equal(deleted.length, art.records.length + hands.records.length, 'and its texture deleted');
  const classic = { records: ['ride:MRED00I0.CFA:0~5'] };
  renderer.uploadTexture('img', classic.records[0], { width: 1, height: 1, colors: new Uint8ClampedArray(4) });
  evictRideArt(renderer, classic);
  assert.equal(renderer.textures.size, 0, 'the classic frames, uploaded plain, under their plain key');
  for (const file of ['src/systems/horse/touchView.js', 'src/systems/horse/benchView.js', 'src/systems/horse/rideHands.js', 'src/player/mountRig.js'])
    assert.doesNotMatch(rd(file).toString(), /evictTexture\?\.\(`img_/, `${file}: every eviction through evictRideArt`);
});

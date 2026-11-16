// The first-person forge's frames: the staff (WEAPON01.CIF), the dagger (WEAPON02.CIF), the sword (WEAPON04.CIF),
// the mace (WEAPON05.CIF), the flail (WEAPON06.CIF), the warhammer (WEAPON07.CIF), the battleaxe (WEAPON08.CIF), the bow
// (WEAPON09.CIF) and the fists (WEAPON10.CIF), rendered from the forge's own weapons seen by the eye, listed by the
// studio and worn by the first-person weapon in place of the classic frames, dyed by metal. A werecreature's claws
// (WEAPON11.CIF) wait outside the specs (tools/sprite-forge/beasts/claws) until their frames are drawn.
//
//   - each spec: its archive's records in the game's own table, each canvas where the game draws it on the screen (the
//     sword's at its own size and place, on the screen's foot)
//   - each folder: one picture a frame at its record's canvas, edges hard; grey only where the band is drawn (all the
//     blade, a punch's sleeve, never a kick's boot); a mirrored record is its source's screen flipped (lower if dropped,
//     along if shifted)
//   - the studio: lists the forge's frames by their weapon file and refuses one anywhere else
//   - the snap: grey into the metal band, every other colour outside it, clear below half alpha
//   - the loader: a forge frame stands in for the classic one, dyed; a mod's frame still answers first, and in a
//     record drawn on the forge's own canvas, brings back the classic frames and box
//   - the tables: one pose a fitted frame, the hand off the screen and below its middle (the bow's grip in sight),
//     within reach; the shape, the lamp and the grade in bounds
//   - the reference tool writes outside the repo only
//   - (ARENA2) each spec's frame counts are its archive's own, and its canvases unless it is drawn on its own, and the
//     loader wears the forge's frames
//
// The pictures and palettes the tests make are their own (tools/pngIO.mjs): no game data.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { writePng, readPng } from '../../tools/pngIO.mjs';
import { studioListing } from '../../scripts/studioArtIndex.mjs';
import {
  forgeCifFile, forgeWeaponPicture, installStudioArt, studioUrl, _resetStudioArt, STUDIO_INDEX, FORGE_FOLDER,
  forgeWearFile,
} from '../../src/systems/studioArt/studioArt.js';
import { snapForgeFrame, forgeBitmaps, forgeDropOf, forgeShiftOf } from '../../src/combat/forgeFrames.js';
import {
  WEAPON_TYPES, WEAPON_FILE, STATE_INDEX, getWeaponAnims, fpsWeaponQuad, frameToColor32, loadFpsWeaponArt, NATIVE_W,
  NATIVE_H,
} from '../../src/combat/fpsWeapon.js';
import { METAL_DYE_BAND, DYE_COLORS } from '../../src/characters/dyes.js';
import { WEAPON_MATERIALS, weaponDyeColor } from '../../src/characters/weapons.js';
import { CifRciFile } from '../../src/formats/cifRciFile.js';
import { pngBox, pngOffset } from '../../src/formats/pngOffset.js';
import { DFPalette } from '../../src/formats/dfPalette.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const specDir = join(root, 'tools/sprite-forge/specs');
const ARENA2 = process.env.ARENA2_PATH;
/**
 * Each forged weapon: its animation set, the parts its records may show, and whether every texel is metal. A weapon
 * whose fist is in sight (`rootSeen`) poses its forearm at the wrist (`joints`, each within its bounds, degrees).
 */
const WEAPONS = {
  // the staff is wood: its metal is the cap alone
  staff: { type: WEAPON_TYPES.Staff, parts: ['staff'], allMetal: false },
  dagger: { type: WEAPON_TYPES.Dagger, parts: ['dagger'], allMetal: false, rootSeen: true,
    joints: { lean: [-75, 75], swing: [-50, 50] } },
  // the sword's hilt and fist are in sight, its forearm turning at the wrist (tools/sprite-forge/fpsword.py JOINTS)
  sword: { type: WEAPON_TYPES.LongBlade, parts: ['sword'], allMetal: false, rootSeen: true,
    joints: { lean: [-60, 60], swing: [-35, 35] } },
  battleaxe: { type: WEAPON_TYPES.Battleaxe, parts: ['axe'], allMetal: false },
  flail: { type: WEAPON_TYPES.Flail, parts: ['flail'], allMetal: false },
  // the mace's haft is wood
  mace: { type: WEAPON_TYPES.Mace, parts: ['mace'], allMetal: false },
  warhammer: { type: WEAPON_TYPES.Warhammer, parts: ['hammer'], allMetal: false, reach: [0.08, 0.9] },
  fists: { type: WEAPON_TYPES.Melee, parts: ['fist', 'boot'], allMetal: false },
  // the bow's one record holds its draw, every attack's (its idle shows the first frame); its root is the grip, in sight
  bow: { type: WEAPON_TYPES.Bow, parts: ['bow'], allMetal: false, records: 1, rootSeen: true },
  // a werecreature's arm, right or left, its open hand posed joint by joint and each finger curled on its own
  claws: { type: WEAPON_TYPES.Werecreature, parts: ['claw', 'clawl'], allMetal: false, hand: true },
};
/** The bow's joints and their bounds (tools/sprite-forge/fpbow.py JOINTS): the draw, the arrow there or not, how far
 *  the loosed arrow has flown and its flight's turn, the drawing hand there or not, its turn about the arrow it holds
 *  and its hooked fingers, the bow arm's turn about the grip and its lean. */
const BOW_JOINTS = {
  draw: [0, 1], arrow: [0, 1], loose: [0, 40], fly_yaw: [-60, 60], fly_pitch: [-60, 60], hand_r: [0, 1],
  r_roll: [-180, 180], r_hook: [0, 100], r_curl: [0, 115], l_turn: [-90, 90], l_lean: [-40, 40],
};
const specs = readdirSync(specDir).filter((f) => /^WEAPON\d\d\.json$/.test(f)).sort()
  .map((f) => JSON.parse(readFileSync(join(specDir, f), 'utf8')));
const stem = (spec) => spec.archive.replace('.CIF', '');
const folderOf = (spec) => join(root, 'public/art/studio', FORGE_FOLDER, stem(spec));
const frameFile = (spec, r, f) => `${spec.archive}_${r}-${f}.png`;
/** A frame of the forge's, decoded with its PNG's place and box as the studio reads them (studioArt.js decodePlaced). */
const read = (spec, r, f) => {
  const bytes = readFileSync(join(folderOf(spec), frameFile(spec, r, f)));
  const at = pngOffset(new Uint8Array(bytes)), box = pngBox(new Uint8Array(bytes));
  if (!at) return readPng(bytes);
  return { ...readPng(bytes), place: [at.x, at.y], ...(box ? { box: [box.x, box.y, box.width, box.height] } : {}) };
};
const table = (spec, kind) => JSON.parse(readFileSync(join(specDir, `${stem(spec)}-${kind}.json`), 'utf8'));
/** A record's swing (combat/forgeSway.js): its frames stand as a record past the file's own. */
const swayFiles = (spec) => spec.records.flatMap((rec) => (rec.sway ? Array.from({ length: rec.sway.frames }, (_, k) => frameFile(spec, rec.sway.record, k)) : []));
const frameCount = (spec) => spec.records.reduce((n, rec) => n + rec.frames, 0) + swayFiles(spec).length;
const grey = (d, i) => d[i] === d[i + 1] && d[i + 1] === d[i + 2];

test('FP0: the forged archives are the staff, the dagger, the long blade, the mace, the flail, the warhammer, the battleaxe, the bow and the fists', () => {
  assert.deepEqual(specs.map((s) => s.archive), ['WEAPON01.CIF', 'WEAPON02.CIF', 'WEAPON04.CIF', 'WEAPON05.CIF',
    'WEAPON06.CIF', 'WEAPON07.CIF', 'WEAPON08.CIF', 'WEAPON09.CIF', 'WEAPON10.CIF']);
});

test('FP1: each spec is its archive\'s table - each record its state\'s, its canvas where the game draws it', () => {
  for (const spec of specs) {
    const W = WEAPONS[spec.weapon];
    assert.ok(W, spec.archive);
    assert.equal(spec.archive, WEAPON_FILE[W.type]);
    const anims = getWeaponAnims(W.type);
    assert.equal(spec.records.length, W.records ?? 7);
    spec.records.forEach((rec, r) => {
      const at = `${spec.archive} record ${r}`;
      const anim = anims[STATE_INDEX[rec.state]];
      assert.equal(anim.Record, r, `${at} is ${rec.state}'s`);
      assert.equal(rec.frames, anim.NumFrames, at);
      assert.ok(rec.part === undefined || W.parts.includes(rec.part), `${at}: part ${rec.part}`);
      // the boxes the refiner weighs more (fprefine.py): inside the canvas, each counting more, a record of one frame
      for (const [x0, y0, x1, y1, more] of rec.weigh ?? []) {
        assert.ok(rec.frames === 1 && !('mirror' in rec), `${at}: weighed, so refined`);
        assert.ok(x0 >= 0 && x0 < x1 && x1 <= rec.canvas[0] && y0 >= 0 && y0 < y1 && y1 <= rec.canvas[1], `${at}: box`);
        assert.ok(Number.isFinite(more) && more > 0, `${at}: weighs ${more} more`);
      }
      const art = { weaponType: W.type, anims, records: [] };
      // a record drawn on its own canvas (`placed`) or grown past Daggerfall's box (`grown`) is drawn at its drawn rect:
      // the canvas grown to all its frames draw (fpgrow.py), on the screen's foot, as every first-person frame stands; a
      // grown one says where the box lies in it, and the box is laid out as the classic frame
      const own = spec.placed || spec.grown;
      const [x, y, w, h] = own ? rec.drawn : [...rec.screen, ...rec.canvas];
      const box = spec.grown ? [rec.screen[0] - x, rec.screen[1] - y, ...rec.canvas] : null;
      art.records[r] = { width: w, height: h, frames: [null], ...(own ? { place: [x, y] } : {}), ...(box ? { box } : {}) };
      if (own) {
        assert.equal(y + h, NATIVE_H, `${at}: on the screen's foot`);
        assert.ok(x <= rec.screen[0] && y <= rec.screen[1] && x + w >= rec.screen[0] + rec.canvas[0], `${at}: round its canvas`);
      }
      const q = fpsWeaponQuad({ width: NATIVE_W, height: NATIVE_H }, art, rec.state, 0, { flipHorizontal: false, offsetHeight: 0 });
      // a centred record of odd width stands on a half pixel: its canvas is laid on the whole pixel left of it
      assert.deepEqual([Math.floor(q.rect.x), q.rect.y], [x, y], `${at}: drawn at its screen place`);
      if ('mirror' in rec) {
        const src = spec.records[rec.mirror];
        assert.ok(!('mirror' in src), `${at} mirrors a record that is drawn`);
        assert.equal(rec.screen[0], NATIVE_W - src.screen[0] - src.canvas[0], `${at}: its source's place, mirrored`);
        // a narrower one (WEAPON02's strike down right) is the flip cut short on its inner side
        assert.ok(rec.canvas[0] <= src.canvas[0], at);
        assert.equal(rec.part, src.part, at);
      }
    });
  }
});

test('FP2: each folder holds one picture a frame at its canvas, edges hard; grey is metal - all the blade, never a boot', () => {
  for (const spec of specs) {
    const want = [...spec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => frameFile(spec, r, f))), ...swayFiles(spec)];
    // a metal's own frames (forge_metals.test.js) stand beside the frames every metal shares, and so do the frames'
    // wear maps (weapon_wear.test.js); a weapon drawn in layers keeps them in a folder of their own (hand_layers.test.js)
    const shared = readdirSync(folderOf(spec), { withFileTypes: true }).filter((e) => e.isFile()).map((e) => e.name)
      .filter((n) => !forgeCifFile(`${FORGE_FOLDER}/${stem(spec)}/${n}`)?.metal && !forgeWearFile(`${FORGE_FOLDER}/${stem(spec)}/${n}`));
    assert.deepEqual(shared.sort(), want.sort());
    let greys = 0, colours = 0;
    spec.records.forEach((rec, r) => {
      for (let f = 0; f < rec.frames; f++) {
        const p = read(spec, r, f), at = frameFile(spec, r, f);
        assert.deepEqual([p.width, p.height], spec.placed || spec.grown ? rec.drawn.slice(2) : rec.canvas, at);
        let opaque = 0;
        for (let i = 0; i < p.data.length; i += 4) {
          assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
          if (!p.data[i + 3]) continue;
          opaque++;
          if (grey(p.data, i)) greys++;
          else colours++;
          if (WEAPONS[spec.weapon].allMetal) assert.ok(grey(p.data, i), `${at}: texel ${i / 4} is not grey`);
          if (rec.part === 'boot') assert.ok(!grey(p.data, i), `${at}: texel ${i / 4} of a boot is grey`);
        }
        // the dagger's strike down ends with only its point in sight, as Daggerfall's (44 texels)
        assert.ok(opaque > 30, `${at} draws`);
      }
    });
    if (!WEAPONS[spec.weapon].allMetal) assert.ok(greys > 1000 && colours > 1000, `${spec.archive}: ${greys} grey, ${colours} not`);
  }
});

test('FP3: a mirrored record is its source\'s screen flipped, as Daggerfall\'s own is', () => {
  for (const spec of specs) {
    spec.records.forEach((rec, r) => {
      if (!('mirror' in rec)) return;
      const src = spec.records[rec.mirror];
      // both stand on the screen's foot: the shorter loses rows at its top, or (dropped as low) at its foot
      const cut = src.canvas[1] - rec.canvas[1] - (rec.drop ?? 0);
      assert.ok(cut >= 0 && (rec.drop ?? 0) >= 0);
      // texel by texel on the screen, each picture where it is drawn (its place, or its record's classic one): the
      // flip's texel at x is its source's at the screen's far side, shifted along and dropped as Daggerfall drew it
      const placeOf = (pic, own) => pic.place ?? own.screen;
      let seen = 0;
      for (let f = 0; f < rec.frames; f++) {
        const a = read(spec, r, f), b = read(spec, rec.mirror, f);
        const [ax, ay] = placeOf(a, rec), [bx0, by0] = placeOf(b, src);
        for (let y = 0; y < a.height; y++) {
          for (let x = 0; x < a.width; x++) {
            const sx = NATIVE_W - 1 - (ax + x - (rec.shift ?? 0)), sy = ay + y - (rec.drop ?? 0);
            const bx = sx - bx0, by = sy - by0;
            if (bx < 0 || bx >= b.width || by < 0 || by >= b.height) continue;
            const i = (y * a.width + x) * 4, j = (by * b.width + bx) * 4;
            assert.deepEqual([...a.data.subarray(i, i + 4)], [...b.data.subarray(j, j + 4)], `${frameFile(spec, r, f)} at ${x},${y}`);
            seen++;
          }
        }
      }
      assert.ok(seen > rec.frames * 1000, `${spec.archive} record ${r}: ${seen} texels laid side by side`);
    });
  }
});

test('FP4: the studio lists the forge\'s first-person frames by their weapon file, and none anywhere else', () => {
  const { files, problems } = studioListing(root);
  assert.deepEqual(problems, []);
  for (const spec of specs) {
    const shared = files.filter((p) => p.startsWith(`${FORGE_FOLDER}/${stem(spec)}/`) && forgeCifFile(p) && !forgeCifFile(p)?.metal);
    assert.equal(shared.length, frameCount(spec), spec.archive);
  }
  assert.deepEqual(forgeCifFile('forge/WEAPON04/WEAPON04.CIF_1-2.png'),
    { path: 'forge/WEAPON04/WEAPON04.CIF_1-2.png', file: 'WEAPON04.CIF', record: 1, frame: 2, metal: null, key: 'WEAPON04.CIF_1-2' });
  assert.equal(forgeCifFile('forge/weapon04.cif_0-0.png').file, 'WEAPON04.CIF', 'read as the game asks it');
  assert.equal(forgeCifFile('maya/WEAPON04.CIF_0-0.png'), null, 'an artist\'s first-person frame has no door');
  assert.equal(forgeCifFile('forge/WEAPON04.CIF_0-0_Iron.png').metal, 'Iron', 'a metal shaped apart has its own frame');
  assert.equal(forgeCifFile('forge/WEAPON04.CIF_0-0_iron.png'), null, 'a metal as the game spells it, never another way');
  assert.equal(forgeCifFile('forge/488/488_0-0.png'), null, 'a class sprite is a texture, not a first-person frame');
});

/** A picture of the test's own: `w` x `h`, every texel `rgba`. */
const picture = (w, h, rgba) => ({ width: w, height: h, data: Uint8Array.from({ length: w * h * 4 }, (_, i) => rgba[i % 4]) });
/** A palette of the test's own: the metal band grey steps 10 apart from 220 down, every other index a colour. */
const palette = {
  getRed: (i) => (i >= METAL_DYE_BAND && i < METAL_DYE_BAND + 16 ? 220 - 10 * (i - METAL_DYE_BAND) : (i * 37) % 256),
  getGreen: (i) => (i >= METAL_DYE_BAND && i < METAL_DYE_BAND + 16 ? 220 - 10 * (i - METAL_DYE_BAND) : (i * 91) % 256),
  getBlue: (i) => (i >= METAL_DYE_BAND && i < METAL_DYE_BAND + 16 ? 220 - 10 * (i - METAL_DYE_BAND) : (i * 53) % 256),
};

test('FP5: the snap - grey into the metal band\'s nearest step, any other colour outside it, clear below half alpha', () => {
  const g = snapForgeFrame(picture(2, 2, [171, 171, 171, 255]), palette);
  assert.deepEqual([...g.data], Array(4).fill(METAL_DYE_BAND + 5), '171 is the step at 170');
  assert.equal(snapForgeFrame(picture(1, 1, [255, 255, 255, 255]), palette).data[0], METAL_DYE_BAND, 'past the band: its end');
  assert.equal(snapForgeFrame(picture(1, 1, [5, 5, 5, 255]), palette).data[0], METAL_DYE_BAND + 15);
  const nearly = snapForgeFrame(picture(1, 1, [171, 170, 171, 255]), palette).data[0];
  assert.ok(nearly && (nearly < METAL_DYE_BAND || nearly >= METAL_DYE_BAND + 16), `not grey is not metal: ${nearly}`);
  assert.equal(snapForgeFrame(picture(1, 1, [171, 171, 171, 127]), palette).data[0], 0, 'clear');
  assert.equal(snapForgeFrame(picture(1, 1, [171, 171, 171, 128]), palette).data[0], METAL_DYE_BAND + 5);
});

test('FP6: the forge\'s frames of a file, asked all at once; one not the classic frame\'s size is no frame', async () => {
  const shape = { recordCount: 2, getFrameCount: (r) => (r ? 2 : 1), getSize: (r) => (r ? { width: 3, height: 2 } : { width: 2, height: 2 }) };
  const asked = [];
  const ask = async (file, r, f) => {
    asked.push(`${file}:${r}:${f}`);
    if (r === 0) return picture(2, 2, [120, 120, 120, 255]);
    return f === 0 ? picture(2, 2, [120, 120, 120, 255]) : null;
  };
  const out = await forgeBitmaps('WEAPON04.CIF', shape, palette, ask);
  assert.deepEqual(asked.sort(), ['WEAPON04.CIF:0:0', 'WEAPON04.CIF:1:0', 'WEAPON04.CIF:1:1']);
  assert.equal(out[0][0].data[0], METAL_DYE_BAND + 10);
  assert.equal(out[1][0], null, 'the wrong size');
  assert.equal(out[1][1], null, 'none');
  const failing = await forgeBitmaps('WEAPON04.CIF', shape, palette, async () => { throw new Error('gone'); });
  assert.deepEqual(failing, [[null], [null, null]], 'a failed ask is the classic frame');
});

test('FP7: the studio serves a forge frame by its weapon file once its listing lands, and only the forge\'s', async () => {
  _resetStudioArt();
  try {
    const bytes = writePng(picture(2, 2, [90, 90, 90, 255]));
    const files = ['forge/WEAPON04/WEAPON04.CIF_0-0.png', 'maya/WEAPON04.CIF_1-0.png'];
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      if (files.some((p) => url === studioUrl(p))) return new Response(Uint8Array.from(bytes), { status: 200 });
      return new Response('not here', { status: 404 });
    };
    assert.equal(await installStudioArt({ fetch, decode: async (b) => readPng(b) }), 0, 'no texture of the studio\'s: a first-person frame is not one');
    const pic = await forgeWeaponPicture('WEAPON04.CIF', 0, 0);
    assert.deepEqual([pic.width, pic.height, ...pic.data.subarray(0, 4)], [2, 2, 90, 90, 90, 255]);
    assert.equal(await forgeWeaponPicture('weapon04.cif', 0, 0), pic, 'asked once, by the name the game asks');
    assert.equal(await forgeWeaponPicture('WEAPON04.CIF', 1, 0), null, 'an artist\'s is not the forge\'s');
    assert.equal(await forgeWeaponPicture('WEAPON04.CIF', 2, 0), null);
  } finally {
    _resetStudioArt();
  }
  assert.equal(await forgeWeaponPicture('WEAPON04.CIF', 0, 0), null, 'no listing asked: no frame, and no wait');
});

/** The arm's hand's joints (tools/sprite-forge/fphand.py JOINTS): name -> [low, high] degrees. */
const HAND_JOINTS = Object.fromEntries(
  [...readFileSync(join(root, 'tools/sprite-forge/fphand.py'), 'utf8').split('JOINTS = (')[1].split('\n)')[0].matchAll(/\('(\w+)', [\d.]+, \(([-\d.]+), ([-\d.]+)\)/g)]
    .map((m) => [m[1], [Number(m[2]), Number(m[3])]]),
);

/** How far a punch's fist may open or close (fphand.py FIST_REACH): name -> [low, high] degrees. */
const FIST_REACH = Object.fromEntries(
  [...readFileSync(join(root, 'tools/sprite-forge/fphand.py'), 'utf8').split('FIST_REACH = {')[1].split('}')[0].matchAll(/'(\w+)': \(([-\d.]+), ([-\d.]+)\)/g)]
    .map((m) => [m[1], [Number(m[2]), Number(m[3])]]),
);

/** Each finger's own curl (fphand.py CURLS), index to little: name -> [low, high] degrees. */
const CURL_JOINTS = (() => {
  const m = readFileSync(join(root, 'tools/sprite-forge/fphand.py'), 'utf8')
    .match(/CURLS = tuple\(\(f'\{n\}_curl', [\d.]+, \(([-\d.]+), ([-\d.]+)\).*for n in \(([^)]*)\)\)/);
  return Object.fromEntries([...m[3].matchAll(/'(\w+)'/g)].map((n) => [`${n[1]}_curl`, [Number(m[1]), Number(m[2])]]));
})();

/** The flail's chain joints (flails.py JOINTS): name -> [low, high] degrees. */
const CHAIN_JOINTS = Object.fromEntries(
  [...readFileSync(join(root, 'tools/sprite-forge/flails.py'), 'utf8').split('\nJOINTS = (')[1].split('))\n')[0].matchAll(/\('(\w+)', [\d.]+, \(([-\d.]+), ([-\d.]+)\)/g)]
    .map((m) => [m[1], [Number(m[2]), Number(m[3])]]),
);

test('FP8: the poses - one a fitted frame, the hand off the screen and below its middle (a dagger\'s fist in sight), within an arm\'s reach; a kick bends its ankle, a punch its hand to a fist, a dagger\'s forearm turns at the wrist', () => {
  assert.deepEqual(Object.keys(HAND_JOINTS), ['knuckle', 'fold', 'spread', 'thumb_in', 'thumb_bend', 'wrist', 'tilt']);
  for (const spec of specs) {
    const fit = table(spec, 'fit');
    const want = spec.records.flatMap((rec, r) => ('mirror' in rec ? [] : Array.from({ length: rec.frames }, (_, f) => `${r}:${f}`)));
    assert.deepEqual(Object.keys(fit).sort(), want.sort(), spec.archive);
    for (const [key, p] of Object.entries(fit)) {
      const at = `${spec.archive} ${key}`;
      const part = spec.records[Number(key.split(':')[0])].part;
      const W = WEAPONS[spec.weapon];
      // a kick's ankle flexes through its swing: a boot's pose may bend its joint, within reason; a punch's hand is the
      // arm's, its joints held to a fist; a bow's grip its own; a dagger's forearm turns at the wrist behind its fist; a
      // flail's chain hangs where its joints put it
      const joints = part === 'boot' && 'bend' in p ? ['bend'] : part === 'fist' && 'knuckle' in p ? Object.keys(HAND_JOINTS)
        : W.hand ? [...Object.keys(HAND_JOINTS), ...Object.keys(CURL_JOINTS)]
        : part === 'bow' ? Object.keys(BOW_JOINTS) : spec.weapon === 'flail' ? Object.keys(CHAIN_JOINTS) : Object.keys(W.joints ?? {});
      assert.deepEqual(Object.keys(p).sort(), ['base', 'depth', 'roll', 'tip', ...joints].sort(), at);
      if (part === 'bow') for (const [n, [lo, hi]] of Object.entries(BOW_JOINTS)) assert.ok(p[n] >= lo && p[n] <= hi, `${at}: ${n} ${p[n]}`);
      if ('bend' in p) assert.ok(Math.abs(p.bend) <= 60, `${at}: bend ${p.bend}`);
      for (const [n, [lo, hi]] of Object.entries(HAND_JOINTS)) if (n in p) assert.ok(p[n] >= lo - 5 && p[n] <= hi + 5, `${at}: ${n} ${p[n]}`);
      if (spec.weapon === 'flail') for (const [n, [lo, hi]] of Object.entries(CHAIN_JOINTS)) assert.ok(p[n] >= lo - 5 && p[n] <= hi + 5, `${at}: ${n} ${p[n]}`);
      if (W.hand) for (const [n, [lo, hi]] of Object.entries(CURL_JOINTS)) assert.ok(p[n] >= lo - 5 && p[n] <= hi + 5, `${at}: ${n} ${p[n]}`);
      if (part === 'fist' && 'knuckle' in p) {   // a fist, from a tight one to a loose one curled round a tunnel
        for (const n of ['knuckle', 'fold']) assert.ok(p[n] >= FIST_REACH[n][0] - 5 && p[n] <= FIST_REACH[n][1] + 5, `${at}: a fist's ${n} (${p[n]})`);
      }
      for (const [n, [lo, hi]] of Object.entries(W.joints ?? {})) assert.ok(p[n] >= lo && p[n] <= hi, `${at}: ${n} ${p[n]}`);
      const [u, v] = p.base;
      if (!W.rootSeen) {
        assert.ok(u <= 0 || u >= NATIVE_W || v >= NATIVE_H, `${at}: the hand at ${u}, ${v} is on the screen`);
        assert.ok(v >= NATIVE_H / 2, `${at}: the hand over the eye`);
      }
      const [near, far] = W.reach ?? [0.12, 0.9];   // a two-handed haft may come nearer (fpwarhammer.py REACH)
      assert.ok(p.depth >= near && p.depth <= far, `${at}: depth ${p.depth}`);
      for (const n of [...p.base, ...p.tip, p.roll]) assert.ok(Number.isFinite(n), at);
    }
  }
});

test('FP8b: a key, typed by hand, names a fitted frame and is a pose of its kind', () => {
  for (const spec of specs) {
    let keys;
    try { keys = table(spec, 'keys'); } catch { continue; }
    const fit = table(spec, 'fit');
    const own = WEAPONS[spec.weapon].joints ?? {};   // a weapon's own joints (the dagger's wrist), each in its bounds
    for (const [key, p] of Object.entries(keys)) {
      const at = `${spec.archive} key ${key}`;
      assert.ok(key in fit, `${at} names no fitted frame`);
      const mine = (k) => k in HAND_JOINTS || k in own || (spec.weapon === 'bow' && k in BOW_JOINTS)
        || (WEAPONS[spec.weapon].hand && k in CURL_JOINTS)
        || (spec.weapon === 'flail' && k in CHAIN_JOINTS);
      // its turn may be left out, and so may any joint: the fit is pulled only toward what a key names (fpfit.py)
      const place = Object.keys(p).filter((k) => k !== 'bend' && k !== 'hold' && !mine(k)).sort();
      assert.deepEqual(place.filter((k) => k !== 'roll'), ['base', 'depth', 'tip'], at);
      for (const [n, [lo, hi]] of Object.entries(own)) if (n in p) assert.ok(p[n] >= lo && p[n] <= hi, `${at}: ${n} ${p[n]}`);
      // a held joint is the key's, and so is a held part of its place: its root's screen point or its turn (fpfit.py PLACES)
      for (const n of p.hold ?? []) assert.ok((mine(n) || n === 'base' || n === 'roll') && n in p, `${at}: holds ${n}`);
      for (const n of [...p.base, ...p.tip, p.depth, p.roll ?? 0]) assert.ok(Number.isFinite(n), at);
    }
  }
});

test('FP8c: the fists\' idle is Daggerfall\'s raised fist the right way up, its hand held as its renders fit it', () => {
  // turned half round about the forearm, the fist fills the same outline with its little finger on top: the outline
  // cannot tell them apart, so the key holds the turn (fpstage.pose_matrix's roll: 40-130 puts the thumb's side up).
  // Its hand is refined by renders (fprefine.py), so its key holds every joint and the archive's fit keeps them.
  const spec = specs.find((s) => s.archive === 'WEAPON10.CIF');
  const key = table(spec, 'keys')['0:0'];
  for (const p of [key, table(spec, 'fit')['0:0']]) {
    assert.ok(p.roll >= 40 && p.roll <= 130, `the idle's roll ${p.roll}: its little finger on top`);
  }
  assert.deepEqual([...key.hold].sort(), Object.keys(HAND_JOINTS).sort(), 'the idle holds its hand');
  for (const j of Object.keys(HAND_JOINTS)) assert.equal(table(spec, 'fit')['0:0'][j], key[j], `the fit keeps the key's ${j}`);
  assert.ok(spec.records[0].weigh?.length, 'the idle weighs its ring');
});

test('FP9: the shape, the lamp and the grade - finite, in bounds, each grade curve rising within 0-255; a record or frame lit apart names one', () => {
  for (const spec of specs) {
    const { records: ownShapes = {}, ...S } = table(spec, 'shape');
    for (const [k, v] of Object.entries(S)) assert.ok(Number.isFinite(v), `${spec.archive} ${k}: ${v}`);
    for (const [r, own] of Object.entries(ownShapes)) {
      assert.ok(spec.records[Number(r)] && !('mirror' in spec.records[Number(r)]), `${spec.archive}: record ${r} shaped apart`);
      for (const [k, v] of Object.entries(own)) assert.ok(k in S && Number.isFinite(v), `${spec.archive} record ${r} ${k}: ${v}`);
    }
    assert.ok(S.focal > 100 && S.focal < 1000, `${spec.archive} focal ${S.focal}`);
    if (spec.weapon === 'sword') assert.ok(S.blade_w > 0 && S.blade_w < S.blade_len, 'a blade longer than wide');
    if (spec.weapon === 'battleaxe') {   // each bit a polygon about the socket (axes.py ANGLES), the haft longer than the head
      const corners = (p) => Array.from({ length: 11 }, (_, k) => S[`${p}_r${k}`]);
      for (const p of ['b', 'k']) assert.ok(corners(p).every((r) => r > 0 && r < 0.5), `${p}: its corners`);
      assert.ok(S.haft_len > Math.max(...corners('b')) + Math.max(...corners('k')), 'a haft longer than the head is wide');
    }
    if (spec.weapon === 'flail') {   // links enough to hang, a handle longer than its chain, a ball broader than a link
      assert.ok(Number.isInteger(S.links) && S.links >= 3, `${spec.archive}: ${S.links} links`);
      assert.ok(S.haft_len > S.links * S.link_len * S.link_pitch, 'a handle longer than the chain');
      assert.ok(S.link_bar > 0 && S.link_bar < 0.5, 'a link open in its middle');
      assert.ok(S.ball_r > S.link_w && S.fer_r > S.haft_r * S.haft_end, 'a ball broader than a link, a ferrule over the wood');
    }
    if (spec.weapon === 'mace') {   // each flange a polygon about the core (axes.py ANGLES), the flanges set round it
      const corners = Array.from({ length: 11 }, (_, k) => S[`f_r${k}`]);
      assert.ok(corners.every((r) => r > 0 && r < 0.5), 'a flange\'s corners');
      assert.ok(Number.isInteger(S.flanges) && S.flanges >= 3, `${S.flanges} flanges`);
      assert.ok(S.haft_len > S.head_len + S.spike_len, 'a haft longer than the head');
    }
    const { records: lit = {}, ...L } = table(spec, 'light');
    // a frame lit apart ('<record>:<frame>', fpfit.py --expose): a fitted frame, its own exposure alone
    const ownLights = Object.fromEntries(Object.entries(lit).filter(([k]) => !k.includes(':')));
    for (const [key, own] of Object.entries(lit).filter(([k]) => k.includes(':'))) {
      const [r, f] = key.split(':').map(Number);
      assert.ok(spec.records[r] && !('mirror' in spec.records[r]) && f >= 0 && f < spec.records[r].frames, `${spec.archive}: frame ${key} lit apart`);
      assert.deepEqual(Object.keys(own), ['exposure'], `${spec.archive} ${key}`);
      assert.ok(Number.isFinite(own.exposure), `${spec.archive} ${key}: exposure ${own.exposure}`);
    }
    for (const light of [L, ...Object.values(ownLights)]) {
      assert.equal(light.lamp.length, 4);
      // a lamp, or a sun alone with no lamp (fpfit.py fit_sun): some light either way
      assert.ok(light.lamp.every(Number.isFinite) && light.lamp[3] >= 0 && light.world >= 0, spec.archive);
      assert.ok(light.lamp[3] > 0 || light.sun?.[3] > 0, `${spec.archive}: a lamp or a sun`);
    }
    const { records: ownGrades = {}, frames: frameGrades = {}, ...base } = table(spec, 'grade');
    for (const r of [...Object.keys(ownLights), ...Object.keys(ownGrades)]) {
      assert.ok(spec.records[Number(r)] && !('mirror' in spec.records[Number(r)]), `${spec.archive}: record ${r} lit apart`);
    }
    // a frame graded apart (fpcolour.py --frames): a fitted frame of a record, its metal's brightness alone
    for (const [key, own] of Object.entries(frameGrades)) {
      const [r, f] = key.split(':').map(Number);
      const rec = spec.records[r];
      assert.ok(rec && !('mirror' in rec) && f >= 0 && f < rec.frames, `${spec.archive}: frame ${key} graded apart`);
      for (const g of Object.values(own)) assert.ok(g.lum && !g.rgb && !g.ramp, `${spec.archive} ${key}: a metal's brightness`);
    }
    // the archive's own grade, unless every record it draws is graded apart (the dagger's, each lit by hand)
    const allApart = spec.records.every((rec, r) => 'mirror' in rec || String(r) in ownGrades);
    assert.ok(Object.keys(base).length > 0 || allApart, spec.archive);
    for (const [name, g] of [...Object.entries(base), ...[...Object.values(ownGrades), ...Object.values(frameGrades)]
      .flatMap((o) => Object.entries(o))]) {
      // leather's ramp: its brightness share for share, and the reference's colour at each brightness (rising), each
      // colour within 0-255
      if (g.ramp) {
        assert.equal(g.ramp[2].length, g.ramp[3].length, `${spec.archive} ${name}`);
        for (const rgb of g.ramp[3]) assert.ok(rgb.length === 3 && rgb.every((c) => c >= 0 && c <= 255), `${spec.archive} ${name}`);
      }
      const curves = g.rgb ?? (g.ramp ? [g.ramp.slice(0, 2), [g.ramp[2], g.ramp[2]]] : [g.lum]);
      assert.ok(g.rgb ? curves.length === 3 : !!(g.lum || g.ramp), `${spec.archive} ${name}`);
      for (const [src, dst] of curves) {
        assert.equal(src.length, dst.length, `${spec.archive} ${name}`);
        for (const side of [src, dst]) {
          side.forEach((n, i) => {
            assert.ok(n >= 0 && n <= 255, `${spec.archive} ${name}: ${n}`);
            if (i) assert.ok(n >= side[i - 1], `${spec.archive} ${name}: falls at ${i}`);
          });
        }
      }
    }
  }
});

test('FP10: the reference tool will not write a first-person reference into the repo', () => {
  let code = 0, said = '';
  try {
    execFileSync(process.execPath, [join(root, 'tools/sprite-forge/reference.mjs'), 'WEAPON04.CIF', join(root, 'ref.json')], {
      env: { ...process.env, ARENA2_PATH: '/nowhere' }, stdio: 'pipe',
    });
  } catch (e) { code = e.status; said = String(e.stderr); }
  assert.equal(code, 2);
  assert.match(said, /outside the repo/);
});

const arena2Bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
const artPalette = () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  return pal;
};

test('FP11 (ARENA2): each spec\'s canvases and frame counts are its archive\'s own', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, () => {
  for (const spec of specs) {
    const cif = new CifRciFile();
    cif.load(new Uint8Array(readFileSync(join(ARENA2, spec.archive))), spec.archive, null);
    assert.equal(cif.recordCount, spec.records.length, spec.archive);
    spec.records.forEach((rec, r) => {
      assert.equal(cif.getFrameCount(r), rec.frames, `${spec.archive} record ${r}`);
      const { width, height } = cif.getSize(r);
      if (!spec.placed) assert.deepEqual([width, height], rec.canvas, `${spec.archive} record ${r}`);   // a placed one is its own
      if (spec.grown) assert.ok(rec.drawn[2] >= width && rec.drawn[3] >= height, `${spec.archive} record ${r}: grown round its box`);
    });
  }
});

test('FP11b (ARENA2): a mirror is Daggerfall\'s own flip, and a dropped or shifted one as far as Daggerfall moved it', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, () => {
  // each record's texels on the whole screen, where the game draws it
  const drawn = (cif, spec, r, f) => {
    const { width, height, data } = cif.getDFBitmap(r, f);
    const [x0, y0] = spec.records[r].screen, on = new Uint8Array(NATIVE_W * NATIVE_H);
    for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) on[(y0 + y) * NATIVE_W + x0 + x] = data[y * width + x] ? 1 : 0;
    return on;
  };
  let dropped = 0;
  for (const spec of specs) {
    const cif = new CifRciFile();
    cif.load(new Uint8Array(readFileSync(join(ARENA2, spec.archive))), spec.archive, null);
    spec.records.forEach((rec, r) => {
      if (!('mirror' in rec)) return;
      const overlap = (f, d, k = rec.shift ?? 0) => {   // Daggerfall's record against its source flipped, dropped d, shifted k
        const a = drawn(cif, spec, r, f), b = drawn(cif, spec, rec.mirror, f);
        let both = 0, either = 0;
        for (let y = 0; y < NATIVE_H; y++) {
          for (let x = 0; x < NATIVE_W; x++) {
            const bx = NATIVE_W - 1 - x + k;
            const p = a[y * NATIVE_W + x], q = y - d >= 0 && bx >= 0 && bx < NATIVE_W ? b[(y - d) * NATIVE_W + bx] : 0;
            both += p & q;
            either += p | q;
          }
        }
        return both / either;
      };
      const drop = rec.drop ?? 0, cut = spec.records[rec.mirror].canvas[1] - rec.canvas[1];
      if (drop) dropped++;
      for (let f = 0; f < rec.frames - 1; f++) {   // the last frame of a strike may be drawn apart
        const at = `${spec.archive} record ${r} frame ${f}`, own = overlap(f, drop);
        assert.ok(own > 0.9, `${at}: Daggerfall's is its source flipped (${own.toFixed(3)})`);
        if (drop) for (let d = 0; d <= cut; d++) assert.ok(own >= overlap(f, d) - 0.005, `${at}: dropped ${d}, not ${drop}`);
      }
    });
  }
  assert.ok(dropped >= 1, 'the mace\'s strike down right is dropped');
});

test('FP12 (ARENA2): each forged weapon wears the forge\'s frames, dyed as the classic ones are; a mod\'s frame answers first', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = artPalette();
  for (const spec of specs) {
    const type = WEAPONS[spec.weapon].type;
    const uploads = new Map();
    const renderer = { uploadTexture: (kind, key, c32) => { uploads.set(key, c32); return key; } };
    const forgeImage = async (file, r, f) => (file === spec.archive ? read(spec, r, f) : null);
    const R = spec.records.length > 1 ? 1 : 0;   // a strike past the idle, or the bow's one record
    const [w, h] = spec.records[R].canvas;
    const modded = picture(w, h, [1, 2, 3, 255]);
    const customImage = async (name) => (name === `${spec.archive}_${R}-1_Iron` ? { width: w, height: h, colors: modded.data } : null);
    const art = await loadFpsWeaponArt(arena2Bytes, pal, renderer, type, WEAPON_MATERIALS.Iron, null, { customImage, forgeImage, forgeFirst: false });
    assert.equal(art.records.length, WEAPONS[spec.weapon].records ?? 7);
    const want = frameToColor32(snapForgeFrame(read(spec, R, 2), pal), pal, weaponDyeColor(WEAPON_MATERIALS.Iron));
    // a record the forge drew on its own canvas is drawn whole or not at all: a mod's frame in it brings back the
    // classic frames and box, so the forge's frame is read from a load without the mod
    const forged = spec.placed || spec.grown
      ? await loadFpsWeaponArt(arena2Bytes, pal, renderer, type, WEAPON_MATERIALS.Iron, null, { customImage: async () => null, forgeImage })
      : art;
    assert.equal(forged.records[R].frames[2], `fpw:forge:${spec.archive}:${WEAPON_MATERIALS.Iron}:${R}:2`);
    assert.deepEqual(uploads.get(forged.records[R].frames[2]).colors, want.colors, `${spec.archive}: the forge's frame, snapped and dyed iron`);
    if (spec.placed || spec.grown) {
      const [x, y, w, h] = spec.records[R].drawn;
      assert.deepEqual([forged.records[R].width, forged.records[R].height, forged.records[R].place], [w, h, R === 0 ? [x + forgeShiftOf(spec.archive), y + forgeDropOf(spec.archive)] : [x, y]],
        `${spec.archive}: at its own canvas and place (the long blade's rest drawn lower, combat/forgeFrames.js FORGE_DROP)`);
      const box = spec.grown ? [spec.records[R].screen[0] - x, spec.records[R].screen[1] - y, ...spec.records[R].canvas] : undefined;
      assert.deepEqual(forged.records[R].box, box, `${spec.archive}: grown, the classic box in it`);
      assert.equal(art.records[R].frames[2], `fpw:${spec.archive}:${WEAPON_MATERIALS.Iron}:${R}:2`, 'beside a mod\'s frame, the classic one');
      assert.equal(art.records[R].place, undefined, 'in the classic box');
    }
    assert.equal(art.records[R].frames[1], `fpw:${spec.archive}_${R}-1_Iron`, 'the mod\'s frame');
    assert.equal(uploads.get(art.records[R].frames[1]).colors, modded.data, 'the mod\'s pixels, over the forge\'s');
    const steel = await loadFpsWeaponArt(arena2Bytes, pal, renderer, type, WEAPON_MATERIALS.Steel, null, { customImage: async () => null, forgeImage: async () => null });
    assert.equal(steel.records[R].frames[2], `fpw:${spec.archive}:${WEAPON_MATERIALS.Steel}:${R}:2`, 'no forge frame: the classic one');
  }
  const blade = specs.find((s) => s.weapon === 'sword');
  const ebony = frameToColor32(snapForgeFrame(read(blade, 1, 2), pal), pal, DYE_COLORS.Ebony).colors;
  const iron = frameToColor32(snapForgeFrame(read(blade, 1, 2), pal), pal, weaponDyeColor(WEAPON_MATERIALS.Iron)).colors;
  assert.notDeepEqual(ebony, iron, 'another metal, another colour');
});

test('FP12b (ARENA2): the forge\'s frames first (Enhancements/ForgeArt) - the mod set the port ships yields where the forge draws a record, a mod the player attached does not', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = artPalette();
  const spec = specs.find((s) => s.weapon === 'sword');
  const type = WEAPONS[spec.weapon].type;
  const renderer = { uploadTexture: (kind, key) => key };
  const forgeImage = async (file, r, f) => (file === spec.archive ? read(spec, r, f) : null);
  const [w, h] = spec.records[1].canvas;
  const modded = picture(w, h, [1, 2, 3, 255]);
  const shipped = async (name) => (name === `${spec.archive}_1-1_Iron` ? { width: w, height: h, colors: modded.data } : null);
  const ours = await loadFpsWeaponArt(arena2Bytes, pal, renderer, type, WEAPON_MATERIALS.Iron, null, { customImage: shipped, attachedImage: async () => null, forgeImage, forgeFirst: true });
  assert.equal(ours.records[1].frames[1], `fpw:forge:${spec.archive}:${WEAPON_MATERIALS.Iron}:1:1`, 'the shipped set yields to the forge');
  const attached = await loadFpsWeaponArt(arena2Bytes, pal, renderer, type, WEAPON_MATERIALS.Iron, null, { customImage: shipped, attachedImage: shipped, forgeImage, forgeFirst: true });
  assert.equal(attached.records[1].frames[1], `fpw:${spec.archive}_1-1_Iron`, 'a mod the player attached answers first');
  assert.deepEqual([ours.own, attached.own], [false, true], 'and the art says so: the forge\'s art laid on it later steps aside');
  const off = await loadFpsWeaponArt(arena2Bytes, pal, renderer, type, WEAPON_MATERIALS.Iron, null, { customImage: shipped, attachedImage: async () => null, forgeImage, forgeFirst: false });
  assert.equal(off.records[1].frames[1], `fpw:${spec.archive}_1-1_Iron`, 'switched off: the mod first, as before the forge');
});

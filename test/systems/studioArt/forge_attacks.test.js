// The forge's three swings a weapon: Daggerfall's attack and the forge's two more of the same kind, held in the attack
// records past Daggerfall's frames, and each blow's pick of them by an attack count every machine shares.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { SWINGS, SWING_COUNT, swingOf, swingsHeld, swingFrame, swingsOf, recordPlayAt, unitSwingFrame } from '../../../src/systems/studioArt/forgeAttacks.js';
import { recordPlays, forgeLookEntries, layerPath } from '../../../src/systems/studioArt/forgeLayers.js';
import { dressedLook, dressedArchive, _resetDressed } from '../../../src/systems/studioArt/forgeDressed.js';
import { spriteFor } from '../../../src/player/eyeOfTheBeholder/eotbSprite.js';
import { foeSwing } from '../../../src/characters/enemy/foeWeapon.js';
import { dressedSprite } from '../../../src/player/eyeOfTheBeholder/eotbDressed.js';
import { addVendorTextures, clearVendorTextures } from '../../../src/systems/textureReplacement.js';
import { recordAnims } from '../../../tools/forgeCanvas.mjs';
import { addForgeArchive, forgeFramePoints, forgePointsTable } from '../../../src/systems/studioArt/forgePoints.js';
import { writePng, readPng } from '../../../tools/pngIO.mjs';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { WEAPONS, WEAPON_MATERIALS } from '../../../src/characters/weapons.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const WRAP = 0x10000;

test('FA1: each blow plays one of three swings, never the one before it, the same for the same count and seed', () => {
  for (const seed of [0, 1, 77, 4095, 123456, 0xffffffff]) {
    const seen = [0, 0, 0];
    let prev = swingOf(WRAP - 1, seed);
    for (let c = 0; c < WRAP; c++) {
      const v = swingOf(c, seed);
      assert.notEqual(v, prev, `seed ${seed}, blow ${c}`);
      prev = v;
      seen[v]++;
    }
    assert.ok(seen.every((n) => n > WRAP / 4), `seed ${seed}: every swing played often (${seen})`);
  }
  assert.equal(swingOf(5, 9), swingOf(5, 9), 'a pure pick: every machine agrees');
  assert.equal(swingOf(WRAP + 12, 3), swingOf(12, 3), 'a count wraps as the wire\'s does');
  assert.equal(swingOf(-1, 3), swingOf(WRAP - 1, 3));
  const run = Array.from({ length: 12 }, (_, c) => swingOf(c));
  assert.ok(new Set(run.slice(0, 3)).size === 3, 'the first blows run through all three');
  const threes = run.slice(2).filter((_, i) => new Set(run.slice(i, i + 3)).size === 3).length;
  assert.ok(threes >= 5, 'mostly all three in any three blows running');
  assert.notDeepEqual(run, Array.from({ length: 12 }, (_, c) => c % 3), 'no plain rotation');
  assert.equal(swingOf(7, 0, 1), 0, 'one swing held: Daggerfall\'s');
  assert.deepEqual([0, 1, 2, 3].map((c) => swingOf(c, 0, 2)), [0, 1, 0, 1], 'two held: each in turn');
});

test('FA2: a record holds a swing where the texture door has its first frame; a blow draws its frame of that swing', () => {
  const held = (n) => (archive, record, frame) => archive === 70000 && record === 5 && frame < n * 6;
  assert.equal(swingsHeld(70000, 5, 6, held(3)), SWING_COUNT);
  assert.equal(swingsHeld(70000, 5, 6, held(1)), 1, 'Daggerfall\'s frames alone');
  assert.equal(swingsHeld(70000, 5, 6, held(2)), 2);
  for (let c = 0; c < 30; c++) {
    const f = swingFrame(70000, 5, 2, 6, c, 0, held(3));
    assert.equal(f % 6, 2, 'the same frame of its swing');
    assert.equal(Math.floor(f / 6), swingOf(c), 'the swing its count picks');
  }
  assert.equal(swingFrame(70000, 5, 2, 6, 4, 0, held(1)), 2, 'a record with Daggerfall\'s frames alone is drawn as ever');
  assert.equal(swingFrame(70000, 5, 7, 6, 1, 0, held(3)), 7, 'a frame past the table\'s stays');
  assert.deepEqual(recordPlayAt({ anim: 'attack_axe', frames: 6 }, 13), { anim: 'attack_axe_sweep', key: 1 });
  assert.deepEqual(recordPlayAt({ anim: 'attack_axe', frames: 5, keys: [0, 2, 3, 4, 5] }, 6), { anim: 'attack_axe_chop', key: 2 },
    'a five-frame record keys each swing as it keys its own');
  assert.deepEqual(recordPlayAt({ anim: 'walk', frames: 4 }, 2), { anim: 'walk', key: 2 });
});

test('FA3: the forge keys the same swings it names, in the same order, each six frames striking where its class strikes', () => {
  const py = readFileSync(join(root, 'tools/sprite-forge/attacks.py'), 'utf8');
  const named = [...py.match(/^ATTACKS = \{([^}]*)\}/m)[1].matchAll(/'(attack_[a-z_]+)': (\d+)/g)];
  assert.deepEqual(named.map((m) => Number(m[2])), named.map(() => 6), 'six frames each, as Daggerfall\'s attack');
  for (const [base, swings] of Object.entries(SWINGS)) {
    assert.equal(swings[0], base, 'Daggerfall\'s first');
    assert.deepEqual(swings.slice(1), named.map((m) => m[1]).filter((a) => a.startsWith(`${base}_`)), base);
  }
  assert.deepEqual(swingsOf('attack_staff'), SWINGS.attack_staff);
  assert.deepEqual(swingsOf('walk'), ['walk']);
  assert.match(py, /BLOW = \{'sword': \(2, 5\), 'axe': \(2,\), 'staff': \(3, 5\)\}/, 'the blows land where each class strikes');
  const layers = readFileSync(join(root, 'tools/sprite-forge/layers.py'), 'utf8');
  assert.match(layers, /\*\*\{a: n for a, n in attacks\.ATTACKS\.items\(\) if attacks\.KIND\[a\] == 'staff'\}/, 'a staff\'s swings drawn as the staff\'s');
  assert.match(layers, /and swing_of\(a\) in \(None, held\)/, 'an axe or a sword drawn in its own kind\'s swings alone');
});

const ALL = Object.values(SWINGS).flat();
/** A one-record look on a body drawing `drawn` (layer -> animations), each strip 1x1 a cell, its colour the swing's. */
function tiny(drawn) {
  const anims = [...new Set(Object.values(drawn).flat())];
  return {
    bodies: { male: { anims: Object.fromEntries(anims.map((a) => [a, { frames: 6, cell: [1, 1], root: [0, 0] }])), layers: drawn } },
    depth: { base: -3, scale: 10000 },
    looks: { 488: { body: 'male', gear: ['helm'], weapon: 'axe', own: [],
      records: [{ anim: 'attack_axe', view: 0, frames: 6, canvas: [1, 1], place: [0, 0] }] } },
  };
}
const SHADE = Object.fromEntries(ALL.map((a, i) => [a, 20 + i * 10]));
function stripsOf(index) {
  const out = {};
  for (const [layer, anims] of Object.entries(index.bodies.male.layers)) {
    for (const anim of anims) {
      const v = SHADE[anim] + (layer === 'body' ? 0 : 1);
      out[layerPath('male', layer, anim)] = { width: 6, height: 5, data: new Uint8Array(6 * 5 * 4).map((_, i) => (i % 4 === 3 ? 255 : v)) };
      out[layerPath('male', layer, anim, true)] = { width: 6, height: 5, data: new Uint8Array(6 * 5 * 4).map((_, i) => (i % 4 === 0 ? 100 : i % 4 === 3 ? 255 : layer === 'body' ? 10 : 0)) };
    }
  }
  return out;
}

test('FA4: a look\'s attack record holds its weapon\'s other swings past its own where it is whole in all of them, else its own alone', () => {
  const axe = SWINGS.attack_axe;
  const whole = tiny({ body: axe, helm: axe, axe });
  const listed = new Set(Object.keys(stripsOf(whole)));
  const look = whole.looks[488];
  const plays = recordPlays(look, look.records[0], listed, whole);
  assert.equal(plays.length, 18);
  assert.deepEqual(plays.map((p) => p.anim), axe.flatMap((a) => Array(6).fill(a)));
  assert.deepEqual(plays.slice(6, 12).map((p) => p.key), [0, 1, 2, 3, 4, 5]);
  const keyed = recordPlays(look, { ...look.records[0], frames: 5, keys: [0, 2, 3, 4, 5] }, listed, whole);
  assert.deepEqual(keyed.slice(5, 10).map((p) => p.key), [0, 2, 3, 4, 5], 'the guard\'s keys for each swing');
  const partial = tiny({ body: axe, helm: ['attack_axe', 'attack_axe_chop'], axe });
  assert.equal(recordPlays(look, look.records[0], new Set(Object.keys(stripsOf(partial))), partial).length, 6,
    'a piece not drawn in one swing: Daggerfall\'s alone, never a swing without it');
  const unshipped = new Set([...listed].filter((p) => !p.includes('attack_axe_sweep')));
  assert.equal(recordPlays(look, look.records[0], unshipped, whole).length, 6, 'a strip not shipped: its own alone');
  assert.equal(recordPlays(look, { anim: 'walk', view: 0, frames: 4 }, listed, whole).length, 4, 'a walk holds its own');
});

test('FA5: the class look and a dressed look register every swing\'s frames, each composed from its own swing\'s strips', async () => {
  const axe = SWINGS.attack_axe;
  const index = tiny({ body: axe, helm: axe, axe });
  const strips = stripsOf(index);
  const io = { bytes: async (p) => (strips[p] ? writePng(strips[p]) : null), decode: async (b) => readPng(b) };
  const entries = forgeLookEntries(Object.keys(strips), io, index);
  assert.deepEqual(entries.map((e) => e.frame), Array.from({ length: 18 }, (_, f) => f));
  for (const [frame, anim] of [[0, 'attack_axe'], [7, 'attack_axe_chop'], [14, 'attack_axe_sweep']]) {
    const pic = await entries[frame].build();
    assert.ok(pic, `frame ${frame}`);
  }
  _resetDressed();
  const registered = [];
  const dressed = dressedLook(488, [], { looks: index });
  const at = dressedArchive(dressed, { strips: { listed: new Set(Object.keys(strips)), strip: async () => null },
    register: (entries) => registered.push(...entries), looks: index });
  assert.ok(at != null, 'a dressed look of the class');
  assert.deepEqual(registered.filter((e) => e.archive === at && e.record === 0).map((e) => e.frame), Array.from({ length: 18 }, (_, f) => f),
    'a dressed look\'s record holds every swing too');
  _resetDressed();
  const blade = dressedLook(488, Object.assign([], { [EQUIP_SLOTS.RightHand]: { templateIndex: WEAPONS.Longsword, material: WEAPON_MATERIALS.Iron } }), { looks: index });
  assert.equal(blade.records[0].anim, 'attack_sword', 'a blade swings the sword\'s swings in the axe\'s records');
  assert.equal(recordPlays(blade, blade.records[0], new Set(Object.keys(strips)), index).length, 6, 'a body that draws none of the sword\'s: its own');
  assert.deepEqual(recordAnims({ weapon: 'axe' }, { anim: 'attack_axe' }), [...SWINGS.attack_axe, ...SWINGS.attack_sword],
    'the canvas holds every swing either weapon may play in the record');
  assert.deepEqual(recordAnims({ weapon: 'staff' }, { anim: 'attack_staff' }), SWINGS.attack_staff);
});

const mobile = (state = 'attack') => ({ state, frameCount: () => 6 });
const held3 = (archive, record, frame) => archive === 70002 && record >= 5 && record <= 9 && frame < 18;

test('FA6: a foe\'s blow draws the swing its attack count picks - an owner\'s own count, a peer\'s copy its owner\'s - never the last', () => {
  const foe = { mobile: mobile(), batch: { archive: 70002 }, _atkA: 0, _mout: { record: 5, frame: 2, flip: false }, mobileType: 145 };
  const picks = [];
  for (let n = 1; n <= 12; n++) {
    foe._atkA = n << 1 | (n & 1 && 0);
    const out = foeSwing(foe, held3);
    assert.equal(out.frame % 6, 2);
    assert.equal(out.record, 5);
    picks.push(Math.floor(out.frame / 6));
  }
  assert.ok(picks.every((v, i) => !i || v !== picks[i - 1]), `never twice running: ${picks}`);
  for (let n = 1; n <= 9; n++) {
    const copy = { ...foe, _atkA: undefined, _pup: { a: n << 1 }, _swungOut: undefined };
    const owner = { ...foe, _atkA: n << 1, _swungOut: undefined };
    assert.equal(foeSwing(copy, held3).frame, foeSwing(owner, held3).frame, `blow ${n}: its owner's count, every copy swings alike`);
    assert.equal(foeSwing({ ...owner, mobile: mobile('spell') }, held3).frame, 2, `blow ${n}: a cast plays Daggerfall's frames`);
  }
  assert.equal(foeSwing({ ...foe, _mout: { record: 15, frame: 0, flip: false } }, held3).frame, 0, 'no swing outside the attack records');
  assert.equal(foeSwing({ ...foe, batch: { archive: 488 } }, held3), foe._mout, 'an archive holding Daggerfall\'s swing alone');
  assert.equal(unitSwingFrame(mobile(), { record: 6, frame: 4 }, 70002, 3, 0, held3) % 6, 4, 'a peer drawn as a class sprite');
});

test('FA7: the player\'s own sprite and a peer walking in a dressed look draw the swing the shared swing count picks', () => {
  clearVendorTextures();
  try {
    const record = 5, archive = 70004;
    addVendorTextures(Array.from({ length: 18 }, (_, frame) => ({ archive, record, frame, studio: true, standIn: true, build: async () => null })));
    addVendorTextures(Array.from({ length: 3 }, (_, frame) => ({ archive, record: 15, frame, studio: true, standIn: true, build: async () => null })));
    const frames = new Set();
    for (let blow = 0; blow < 6; blow++) {
      const s = dressedSprite('AttackMelee', 0, 0, 5, archive, 488, false, blow);
      assert.equal(s.frame, swingOf(blow) * 6, `blow ${blow}`);
      frames.add(s.frame);
    }
    assert.equal(frames.size, 3);
    assert.equal(dressedSprite('AttackMelee', 0, 0, 5, archive, 488, false).frame, 0, 'no blow named: Daggerfall\'s');
    for (let blow = 0; blow < 6; blow++) assert.equal(dressedSprite('Idle', 0, 0, 1, archive, 488, false, blow).frame, 0, 'no swing outside the melee table');
    const asked = (blow) => spriteFor('AttackMelee', 0, 0, { dressed: archive, dressedBase: 488, blow });
    assert.equal(asked(4)?.frame, swingOf(4) * 6, 'the table\'s sprite takes the look\'s blow');
  } finally {
    clearVendorTextures();
  }
  const body = readFileSync(join(root, 'src/player/eyeOfTheBeholder/eotbBody.js'), 'utf8');
  assert.match(body, /meleeBlow = Number\.isInteger\(last\.swingN\) \? last\.swingN : strokeCount\+\+;/, 'my sprite picks by the rig\'s count, the wire\'s `an`');
  assert.match(body, /blow: meleeBlow \}\);/);
  const walkers = readFileSync(join(root, 'src/net/peer/peerRiders.js'), 'utf8');
  assert.match(walkers, /blow: o\.field === 'an' \? pose\.an \| 0 : null/, 'a walker\'s swing by the count its swing started at');
  assert.match(walkers, /dressedBase: dress\.base, blow: r\.shot\?\.blow \?\? null \}/, 'and drawn in its dressed look');
  const peers = readFileSync(join(root, 'src/net/remotePlayers.js'), 'utf8');
  assert.match(peers, /unitSwingFrame\(bundle\.mobileUnit, out, bundle\.archive, bundle\.blow\)/, 'a class-sprite peer');
  assert.match(peers, /if \(striking\) bundle\.blow = acted != null && an === entry\?\.lastAn \? null : an;/, 'a tool\'s blow is no swing');
  for (const host of ['src/scenes/exteriorFoes.js', 'src/scenes/dungeonContext.js', 'src/scenes/cityGuards.js']) {
    assert.match(readFileSync(join(root, host), 'utf8'), /= foeSwing\((f|g)\);/, host);
  }
});

test('FA8: a swing\'s frame stands the body\'s points where that swing posed it', async () => {
  const pts = (x) => [[x, 5, 0, 0], [x, 6, 0, 0]];
  const anims = Object.fromEntries(SWINGS.attack_axe.map((anim, i) => [anim, { cell: [9, 9], root: [4, 8],
    views: [Array.from({ length: 6 }, (_, k) => pts(i * 10 + k))] }]));
  const table = { points: ['head', 'crown'], anims };
  const read = async () => table;
  const look = { base: 488, body: 'pointsbody', gear: [], weapon: 'axe', own: [],
    records: [{ anim: 'attack_axe', view: 0, frames: 6, canvas: [9, 9], place: [4, 8] }] };
  const looks = { bodies: { pointsbody: { anims: { attack_axe: { frames: 6, cell: [9, 9], root: [4, 8] } }, layers: {} } }, looks: { 488: look } };
  addForgeArchive(77777, look, false);
  forgePointsTable('pointsbody', read);
  await new Promise((done) => setTimeout(done, 0));
  for (const [frame, x] of [[2, 2], [8, 12], [15, 23]]) {
    const got = forgeFramePoints(77777, 0, frame, 9, false, looks, read);
    assert.ok(got, `frame ${frame}`);
    assert.equal(got.pts[0], x, `frame ${frame}: its swing's own keyed frame`);
  }
});

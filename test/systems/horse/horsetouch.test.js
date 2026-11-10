// Touching my own horse on foot (src/systems/horse/horseTouch.js, touchView.js; src/systems/steedCare.js petHorse;
// src/systems/upkeep/upkeepRuntime.js act's 'pet'): Pet, Feed oats and Give an apple on the plaque over it.
//
//   - the pet's law: a little bond, at most once in PET_EVERY, none with care off; the line in the horse's name
//   - the runtime's pet: the horse here, its last pet kept by its seed, forgotten on a load
//   - the rows and the press: a pet always, the feeds with care on; a press runs the act, says its line, and a landed
//     one starts the moment, which runs its length
//   - the moment's sounds: each cue once as the moment passes it; the port's sounds off, a pet's low neigh alone
//   - the 3D horse: its head turned toward the player and lowered to the hand, the jaw chewing a feed, eased in and out
//   - the pool: the rows after the mod's own over my horse, and a press at the mod's reach
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { HORSE_CARE_HARD as HARD } from '../../../src/systems/upkeep/upkeepTiers.js';
import {
  petHorse, PET_BOND_TENTHS, PET_EVERY, PET_WAYS, STEED_TEXT, DAY_BOND_TENTHS, OATS_TEMPLATE, APPLE_TEMPLATES,
} from '../../../src/systems/steedCare.js';
import { createUpkeep, registerUpkeepUses } from '../../../src/systems/upkeep/upkeepRuntime.js';
import {
  TOUCH_ROW, TOUCH_TEXT, TOUCH_SECONDS, setHorseTouch, horseTouchRows, isTouchRow, touchHorse, touchMoment, endTouch,
  setTouchClock,
} from '../../../src/systems/horse/horseTouch.js';
import { createTouchView, TOUCH_CUES } from '../../../src/systems/horse/touchView.js';
import { HORSE_SFX } from '../../../src/systems/horse/horseVoice.js';
import { SOUND } from '../../../src/systems/soundClips.js';
import { touchTurns, bearingTo, TOUCH_TURN } from '../../../src/systems/horse/touchPose.js';
import { horseGait, horsePaletteShape, horsePoseScratch, writeHorsePalette } from '../../../src/world/horseModel.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const horse = (seed, extra = {}) => ({ group: 'Transportation', templateIndex: 94, horseSeed: seed, ...extra });
const oats = () => ({ group: 'UselessItems2', templateIndex: OATS_TEMPLATE });
const apple = () => ({ group: 'UselessItems2', templateIndex: APPLE_TEMPLATES[0] });
const T0 = 2_000_000;

test('TOUCH THE PET\'S LAW: with care on a pet grows the bond PET_BOND_TENTHS, at most once in PET_EVERY - between them the moment alone; with care off never; four pets a day are under half a day\'s oats; its line in the horse\'s name, the bond\'s word when it grew (mutants: the cooldown unread, the tier unread, care off counted)', () => {
  assert.ok(PET_BOND_TENTHS * (24 * 60 / PET_EVERY) < DAY_BOND_TENTHS / 2, 'feeding stays the bond\'s way');
  const h = horse(7, { horseBond: 148 });   // tenths: 14.8 points, Wary, a pet from Accepting
  const first = petHorse(h, T0, null, HARD, 'Shadow', 0);
  assert.deepEqual([first.ok, first.counted, first.gained, h.horseBond], [true, true, PET_BOND_TENTHS, 148 + PET_BOND_TENTHS]);
  assert.equal(first.text, `Shadow ${PET_WAYS[0]}. Your bond grows (Accepting).`);
  const soon = petHorse(h, T0 + PET_EVERY - 1, T0, HARD, 'Shadow', 1);
  assert.deepEqual([soon.ok, soon.counted, soon.gained, h.horseBond], [true, false, 0, 151]);
  assert.equal(soon.text, `Shadow ${PET_WAYS[1]}.`);
  assert.equal(petHorse(h, T0 + PET_EVERY, T0, HARD).counted, true, 'PET_EVERY on, it counts again');
  const off = horse(8);
  const r = petHorse(off, T0, null, null, 'Your horse', 5);
  assert.deepEqual([r.ok, r.counted, r.gained, off.horseBond], [true, false, 0, undefined], 'care off: the moment alone');
  assert.equal(r.text, `Your horse ${PET_WAYS[5 % PET_WAYS.length]}.`);
  assert.equal(petHorse({ templateIndex: 1 }, T0, null, HARD).ok, false);
});

test('TOUCH THE RUNTIME\'S PET: a horse here is petted, its last counted pet kept by its seed - a second soon after is the moment alone, one PET_EVERY on counts; a horse not here or stabled is refused; a load forgets the pets (mutants: near unread, the seed\'s memory unkept, the reset unread)', () => {
  let t = T0;
  const h = horse(11, { horseFed: T0 + 600 });
  const items = [h];
  const u = createUpkeep({ items: () => items, now: () => t, horseCare: () => HARD });
  assert.equal(u.act('pet', 0, { near: false }).text, STEED_TEXT.notHereToPet);
  assert.equal(u.act('pet', 0, { stabled: true }).text, STEED_TEXT.notHereToPet);
  assert.equal(u.act('pet', 0, { who: 'Shadow' }).gained, PET_BOND_TENTHS);
  t += 10;
  assert.equal(u.act('pet', 0).gained, 0, 'soon after: the moment alone');
  t += PET_EVERY;
  assert.equal(u.act('pet', 0).gained, PET_BOND_TENTHS);
  t += 10;
  u.reset();
  assert.equal(u.act('pet', 0).gained, PET_BOND_TENTHS, 'a load: no pet remembered');
  assert.equal(h.horseBond, 3 * PET_BOND_TENTHS);
  assert.equal(createUpkeep({ items: () => [], now: () => t, horseCare: () => HARD }).act('pet', 0).text, STEED_TEXT.noHorse);
});

test('TOUCH THE ROWS AND THE PRESS: none before the care runtime registers; then a pet always and the feeds while care is on; a press runs the row\'s act on horse 0 at the reach, in the horse\'s name, says its line, and only a landed act starts the moment, which runs its length and can be cut short (mutants: the feeds shown with care off, the verb\'s map, a refusal starting the moment)', () => {
  setHorseTouch(null);
  assert.deepEqual(horseTouchRows(), []);
  assert.equal(touchHorse(TOUCH_ROW.pet), false, 'nothing registered');
  let care = null;
  const acts = [];
  let answer = { ok: true, text: 'Shadow nuzzles your hand.' };
  setHorseTouch({ act: (verb, arg, o) => { acts.push([verb, arg, o]); return answer; }, reach: () => ({ near: true, wagonNear: true }), care: () => care });
  assert.deepEqual(horseTouchRows(), [{ id: TOUCH_ROW.pet, label: TOUCH_TEXT.pet }]);
  care = HARD;
  assert.deepEqual(horseTouchRows().map((r) => r.label), ['Pet', 'Feed oats', 'Give an apple']);
  assert.ok(Object.values(TOUCH_ROW).every(isTouchRow) && !isTouchRow('wagon:enter') && !isTouchRow('Grab'));
  let now = 100;
  setTouchClock(() => now);
  const said = [];
  assert.equal(touchHorse(TOUCH_ROW.pet, (l) => said.push(l), 'Shadow'), true);
  assert.deepEqual(acts.at(-1), ['pet', 0, { near: true, wagonNear: true, who: 'Shadow' }]);
  assert.deepEqual(said, ['Shadow nuzzles your hand.']);
  const m = touchMoment();
  assert.deepEqual([m.kind, m.t, m.length], ['pet', 0, TOUCH_SECONDS.pet]);
  now += TOUCH_SECONDS.pet + 0.01;
  assert.equal(touchMoment(), null, 'its length run');
  touchHorse(TOUCH_ROW.oats, null);
  touchHorse(TOUCH_ROW.apple, null);
  assert.deepEqual(acts.slice(-2).map((a) => a[0]), ['feed', 'treat']);
  assert.equal(touchMoment().kind, 'apple');
  endTouch();
  assert.equal(touchMoment(), null, 'cut short');
  answer = { ok: false, text: 'You have no apples.' };
  touchHorse(TOUCH_ROW.apple, (l) => said.push(l));
  assert.equal(said.at(-1), 'You have no apples.');
  assert.equal(touchMoment(), null, 'a refusal starts nothing');
  setHorseTouch(null);
  setTouchClock(() => performance.now() / 1000);
});

test('TOUCH THE CARE RUNTIME REGISTERS THE DOORS: registerUpkeepUses hands the touch its act, reach and tier, so a press pets through the runtime (mutant: the doors unhanded)', () => {
  let t = T0;
  const h = horse(21, { horseFed: T0 + 600 });
  const items = [h, oats(), apple()];
  const u = createUpkeep({ items: () => items, now: () => t, horseCare: () => HARD });
  registerUpkeepUses(u, { reach: () => ({ near: true, wagonNear: true }), pass: () => {}, horseCare: () => HARD, wagonUpkeep: () => null });
  const said = [];
  touchHorse(TOUCH_ROW.pet, (l) => said.push(l), 'Shadow');
  assert.equal(h.horseBond, PET_BOND_TENTHS);
  touchHorse(TOUCH_ROW.apple, (l) => said.push(l), 'Shadow');
  assert.match(said.at(-1), /^Shadow eats an apple/);
  assert.equal(items.some((x) => x.templateIndex === APPLE_TEMPLATES[0]), false, 'the apple eaten');
  touchHorse(TOUCH_ROW.oats, (l) => said.push(l));
  assert.match(said.at(-1), /^Your horse eats oats/);
  setHorseTouch(null);
});

test('TOUCH THE MOMENT\'S SOUNDS: each cue once as the moment passes it - a pet\'s nicker, an apple\'s bite and chewing, the oats\' chewing - on the horse\'s volume; the port\'s sounds off, a pet is Daggerfall\'s neigh low and soft and a feed silent; a new moment cues afresh (mutants: a cue twice, the volume unread, the fallback unread)', () => {
  let m = null;
  const view = createTouchView({ moment: () => m });
  const shots = [];
  const audio = { playOneShot: (...a) => shots.push(a), registerSound: async () => true };
  const step = (on) => view.step(1 / 60, { audio, soundsOn: () => on, volume: () => 0.5 });
  m = { kind: 'apple', t: 0.5, length: 3.2, id: 1 };
  step(true);
  assert.deepEqual(shots, []);
  m = { ...m, t: 1.0 };
  step(true);
  m = { ...m, t: 1.2 };
  step(true);
  step(true);
  assert.deepEqual(shots, [[HORSE_SFX.bite, 0.5], [HORSE_SFX.chew, 0.5]]);
  shots.length = 0;
  m = { kind: 'pet', t: 0.4, length: 2.4, id: 2 };
  step(false);
  assert.deepEqual(shots, [[SOUND.AnimalHorse, 0.5 * 0.35, 0.7]]);
  shots.length = 0;
  m = { kind: 'oats', t: 2, length: 3.2, id: 3 };
  step(false);
  assert.deepEqual(shots, [], 'a feed silent without the port\'s sounds');
  assert.deepEqual(TOUCH_CUES.oats.map(([, c]) => c), [HORSE_SFX.chew]);
});

test('TOUCH THE POOL: the rows after the mod\'s own over my horse, and a pressed row at the mod\'s reach goes to the touch in the horse\'s name, never to the mod\'s handler; the mount rig steps the moment\'s sounds (mutants: the rows unadded, the reach unread, the press handed to the mod)', () => {
  const pool = rd('src/scenes/horseCartPool.js');
  assert.match(pool, /if \(key === KEY_HORSE\) return withTouchRows\(withActions\(/);
  assert.match(pool, /if \(key === KEY_HORSE && isTouchRow\(mode\)\) \{[^\n]*\n\s*if \(!\(distance <= ACTIVATION_REACH\)\) \{ tooFar\?\.\(\); return true; \}\n[^\n]*\n\s*return touchHorse\(mode, say,/);
  assert.ok(pool.indexOf('isTouchRow(mode)') < pool.indexOf('if (key === KEY_HORSE) return runtime.handleStationaryHorseActivation'), 'before the mod\'s handler');
  assert.match(rd('src/systems/upkeep/upkeepRuntime.js'), /setHorseTouch\(\{ act: upkeep\.act, reach, care: horseCare \}\);/);
  assert.match(rd('src/player/mountRig.js'), /touch\.step\(dt, \{ audio, soundsOn, volume: horseVolume \}\);/);
});

test('TOUCH THE 3D HORSE: the bearing from a horse is positive to its right; on the Courser\'s bake a touch turns the head toward the player (right or left, mirrored, held to TOUCH_TURN.most) and a feed lowers it to the hand with the jaw working; the pose eases in from nothing and is gone with no moment; the pool turns my first horse alone (mutants: the turn\'s sign, the lowering, the ease, every horse turned)', () => {
  assert.ok(Math.abs(bearingTo([0, 0, 0], [0, 0, 1], [1, 1.6, 1]) - Math.PI / 4) < 1e-12, 'to the right of a horse facing +z');
  assert.ok(bearingTo([0, 0, 0], [0, 0, 1], [-1, 1.6, 0]) < 0, 'to its left');
  const bake = JSON.parse(rd('src/assets/horse/courser.json'));
  const shape = horsePaletteShape(bake);
  const pal = new Float32Array(shape.width * shape.height * 4);
  const idx = (n) => bake.bones.findIndex((b) => b.name === n);
  const at = (turns, bone = 'Head') => {
    const sc = horsePoseScratch(bake);
    writeHorsePalette(bake, horseGait(), pal, sc, turns && new Map([...turns].map(([n, R]) => [idx(n), R])));
    const b = idx(bone);
    return [sc.world[b * 12 + 3], sc.world[b * 12 + 7], sc.world[b * 12 + 11]];
  };
  const rest = at(null);
  const right = at(touchTurns({ kind: 'pet', t: 1.2, length: 2.4 }, Math.PI / 3));
  const left = at(touchTurns({ kind: 'pet', t: 1.2, length: 2.4 }, -Math.PI / 3));
  assert.ok(right[0] > rest[0] + 0.15 && Math.abs(right[0] + left[0]) < 1e-9, `toward the player, mirrored: ${right[0]} ${left[0]}`);
  const far = at(touchTurns({ kind: 'pet', t: 1.2, length: 2.4 }, Math.PI * 0.9));
  const most = at(touchTurns({ kind: 'pet', t: 1.2, length: 2.4 }, (TOUCH_TURN.most * Math.PI) / 180));
  assert.ok(far.every((v, k) => Math.abs(v - most[k]) < 1e-9), 'held to the most');
  const fed = at(touchTurns({ kind: 'apple', t: 1.6, length: 3.2 }, 0));
  assert.ok(fed[2] < rest[2] - 0.1, `a feed lowers the head: ${rest[2]} -> ${fed[2]}`);
  const jaw = (t) => {   // the jaw turns about its own joint: its axes move, not its joint
    const sc = horsePoseScratch(bake);
    const turns = touchTurns({ kind: 'apple', t, length: 3.2 }, 0);
    writeHorsePalette(bake, horseGait(), pal, sc, new Map([...turns].map(([n, R]) => [idx(n), R])));
    const b = idx('Jaw');
    return [0, 1, 2, 4, 5, 6, 8, 9, 10].map((k) => +sc.world[b * 12 + k].toFixed(4));
  };
  assert.notDeepEqual(jaw(1.0), jaw(1.2), 'the jaw works');
  assert.deepEqual(at(touchTurns({ kind: 'pet', t: 0, length: 2.4 }, 1)).map((v) => +v.toFixed(9)), rest.map((v) => +v.toFixed(9)), 'eased in from nothing');
  assert.equal(touchTurns(null, 1), null);
  assert.match(rd('src/scenes/horseCartPool.js'), /e\.horse\.turns = owner === '' && i === 1 \? touchTurns\(touchMoment\(\), bearingTo\(h\.position, h\.forward, _eye\)\) : null;/);
  assert.match(rd('src/world/horseRig.js'), /writeHorsePalette\(bake, h\.gait, h\.pal, h\.scratch, turnsOf\(h\)\);/);
});

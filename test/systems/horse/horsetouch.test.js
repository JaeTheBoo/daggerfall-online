// Touching my own horse on foot (src/systems/horse/horseTouch.js, touchView.js; src/systems/steedCare.js petHorse;
// src/systems/upkeep/upkeepRuntime.js act's 'pet'): Pet, Feed oats and Give an apple on the plaque over it.
//
//   - the pet's law: a little bond, at most once in PET_EVERY, none with care off; the line in the horse's name
//   - the runtime's pet: the horse here, its last pet kept by its seed in the save, so a reload keeps it and a new
//     character starts with none
//   - the rows and the press: a pet always, the feeds with care on; a press runs the act, says its line, and a landed
//     one starts the moment, which runs its length
//   - the moment's sounds: each cue once as the moment passes it; the port's sounds off, a pet's low neigh alone
//   - the 3D horse: its head turned toward the player and lowered to the hand, the jaw chewing a feed, eased in and out
//   - the pool: the rows after the mod's own over my horse, and a press at the mod's reach
//   - the close-up (tools/sprite-forge/fptouch.py, fpreins.py --touch): the forge's numbers the game's, every frame on
//     its canvas, the hand stroking the face and the food at the lips; its timeline; its draw, its end, and what stands
//     down for it
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { HORSE_CARE_HARD as HARD } from '../../../src/systems/upkeep/upkeepTiers.js';
import {
  petHorse, PET_BOND_TENTHS, PET_EVERY, PET_WAYS, STEED_TEXT, DAY_BOND_TENTHS, OATS_TEMPLATE, APPLE_TEMPLATES,
} from '../../../src/systems/steedCare.js';
import { createUpkeep, registerUpkeepUses } from '../../../src/systems/upkeep/upkeepRuntime.js';
import { HORSE_PETS_VENDOR, readHorsePets, lastPet, notePet, _resetHorsePets } from '../../../src/systems/horse/horsePets.js';
import { modSaveRecords, restoreModSaveRecords, newGameModSaveRecords, registeredModSaveVendors } from '../../../src/systems/modSaveData.js';
import {
  TOUCH_ROW, TOUCH_TEXT, TOUCH_SECONDS, setHorseTouch, horseTouchRows, isTouchRow, touchHorse, touchMoment, endTouch,
  setTouchClock,
} from '../../../src/systems/horse/horseTouch.js';
import { createTouchView, TOUCH_CUES } from '../../../src/systems/horse/touchView.js';
import { HORSE_SFX } from '../../../src/systems/horse/horseVoice.js';
import { SOUND } from '../../../src/systems/soundClips.js';
import { touchTurns, bearingFromHorse, TOUCH_TURN } from '../../../src/systems/horse/touchPose.js';
import { horseGait, horsePaletteShape, horsePoseScratch, writeHorsePalette } from '../../../src/world/horseModel.js';
import { TOUCH_LOWER, TOUCH_EARS, CHEW } from '../../../src/systems/horse/touchPose.js';
import { touchFrameAt, touchBite, touchFrameSeconds, TOUCH_LEAVE } from '../../../src/systems/horse/touchView.js';
import { touchShown } from '../../../src/systems/horse/horseTouch.js';
import {
  TOUCH_SHOTS, TOUCH_SEQUENCES, TOUCH_HAND_SHOTS, TOUCH_FOOD_SHOTS, TOUCH_CANVAS, TOUCH_HANDS_CANVAS, TOUCH_FOODS,
  touchFrameFile, touchCoatFile, touchHandFile, touchFoodFile, touchFiles,
} from '../../../src/systems/horse/rideForge.js';
import { RUN_SETS } from '../../../src/combat/runForge.js';
import { EYE_HEIGHT } from '../../../src/player/motor.js';
import { readPng } from '../../../tools/pngIO.mjs';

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
  assert.equal(first.text, 'Shadow nuzzles your hand. Your bond grows (Accepting).');
  const soon = petHorse(h, T0 + PET_EVERY - 1, T0, HARD, 'Shadow', 1);
  assert.deepEqual([soon.ok, soon.counted, soon.gained, h.horseBond], [true, false, 0, 151]);
  assert.equal(soon.text, 'Shadow leans into your hand.');
  assert.equal(petHorse(h, T0 + PET_EVERY, T0, HARD).counted, true, 'PET_EVERY on, it counts again');
  const off = horse(8);
  const r = petHorse(off, T0, null, null, 'Your horse', 5);
  assert.deepEqual([r.ok, r.counted, r.gained, off.horseBond], [true, false, 0, undefined], 'care off: the moment alone');
  assert.equal(r.text, 'Your horse nickers softly.', 'the ways by turns');
  assert.deepEqual([...PET_WAYS], ['nuzzles', 'leans', 'nickers']);
  assert.equal(petHorse({ templateIndex: 1 }, T0, null, HARD).ok, false);
});

test('TOUCH THE RUNTIME\'S PET: a horse here is petted, its last counted pet kept by its seed - a second soon after is the moment alone, one PET_EVERY on counts; a horse not here or stabled is refused; the last pet rides the save, so a reload keeps it and a new character has none (mutants: near unread, the seed\'s memory unkept, the save unwritten, the record unread)', () => {
  _resetHorsePets();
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
  const saved = modSaveRecords()[HORSE_PETS_VENDOR];
  assert.deepEqual(saved, { 11: t }, 'the save carries the minute, by the horse\'s seed');
  t += 10;
  // a reload: the runtime's keep reset, the save's record handed back (in either order, as the hosts' loads run them)
  restoreModSaveRecords({ [HORSE_PETS_VENDOR]: JSON.parse(JSON.stringify(saved)) });
  u.reset();
  assert.equal(u.act('pet', 0).gained, 0, 'a reload: the last pet kept, the moment alone');
  assert.equal(h.horseBond, 2 * PET_BOND_TENTHS);
  t += PET_EVERY;
  assert.equal(u.act('pet', 0).gained, PET_BOND_TENTHS, 'PET_EVERY on from the saved pet, it counts');
  t += 10;
  newGameModSaveRecords();
  u.reset();
  assert.equal(u.act('pet', 0).gained, PET_BOND_TENTHS, 'a new character: no pet remembered');
  assert.equal(h.horseBond, 4 * PET_BOND_TENTHS);
  restoreModSaveRecords({});
  assert.equal(lastPet(11), null, 'a save from before the slot: none');
  assert.equal(createUpkeep({ items: () => [], now: () => t, horseCare: () => HARD }).act('pet', 0).text, STEED_TEXT.noHorse);
  _resetHorsePets();
});

test('TOUCH THE SAVED PETS: the slot is registered when the module loads; a record is read defensively - a seed a horse may carry, a finite minute - and the rest dropped (mutants: a bad row kept, the seed\'s bound unread)', () => {
  assert.ok(registeredModSaveVendors().includes(HORSE_PETS_VENDOR));
  assert.deepEqual([...readHorsePets({ 11: 2_000_360, 0: 5, 65535: 1.5, 65536: 7, '-3': 9, x: 1, 12: 'soon', 13: null, 14: Infinity })],
    [[0, 5], [11, 2_000_360], [65535, 1.5]]);
  for (const rec of [null, undefined, 7, 'x', [1, 2]]) assert.equal(readHorsePets(rec).size, 0, String(rec));
  _resetHorsePets();
  notePet(70000, 1);
  notePet(12, Number.NaN);
  notePet(9, 40);
  assert.deepEqual(modSaveRecords()[HORSE_PETS_VENDOR], { 9: 40 });
  _resetHorsePets();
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
  m = { kind: 'apple', t: 0.5, length: 3.6, id: 1 };
  step(true);
  assert.deepEqual(shots, []);
  m = { ...m, t: 1.25 };
  step(true);
  m = { ...m, t: 1.45 };
  step(true);
  step(true);
  assert.deepEqual(shots, [[HORSE_SFX.bite, 0.5], [HORSE_SFX.chew, 0.5]]);
  shots.length = 0;
  m = { kind: 'pet', t: 0.4, length: 2.7, id: 2 };
  step(false);
  assert.deepEqual(shots, [[SOUND.AnimalHorse, 0.5 * 0.35, 0.7]]);
  shots.length = 0;
  m = { kind: 'oats', t: 2, length: 3.6, id: 3 };
  step(false);
  assert.deepEqual(shots, [], 'a feed silent without the port\'s sounds');
  assert.deepEqual(TOUCH_CUES.oats.map(([, c]) => c), [HORSE_SFX.chew]);
});

test('TOUCH THE POOL: the rows after the mod\'s own over my horse, and a pressed row at the mod\'s reach goes to the touch in the horse\'s name, never to the mod\'s handler; the mount rig steps the moment\'s sounds (mutants: the rows unadded, the reach unread, the press handed to the mod)', () => {
  const pool = rd('src/scenes/horseCartPool.js');
  assert.match(pool, /if \(key === KEY_HORSE\) return withTouchRows\(withActions\(/);
  assert.match(pool, /if \(key === KEY_HORSE && isTouchRow\(mode\)\) \{[^\n]*\n\s*if \(!\(distance <= ACTIVATION_REACH\)\) \{ tooFar\?\.\(\); return true; \}[^\n]*\n[^\n]*\n\s*return touchHorse\(mode, say,/);
  assert.ok(pool.indexOf('isTouchRow(mode)') < pool.indexOf('if (key === KEY_HORSE) return runtime.handleStationaryHorseActivation'), 'before the mod\'s handler');
  assert.match(rd('src/systems/upkeep/upkeepRuntime.js'), /setHorseTouch\(\{ act: upkeep\.act, reach, care: horseCare \}\);/);
  const rig = rd('src/player/mountRig.js');
  assert.match(rig, /const touchSounds = \{ audio, soundsOn, volume: horseVolume \};/);
  assert.match(rig, /touch\.step\(dt, touchSounds\);/);
});

test('TOUCH THE 3D HORSE: the bearing from a horse is positive to its right; on the Courser\'s bake a touch turns the head toward the player (right or left, mirrored, held to TOUCH_TURN.most) and a feed lowers it to the hand with the jaw working; the pose eases in from nothing and is gone with no moment; the pool turns my first horse alone (mutants: the turn\'s sign, the lowering, the ease, every horse turned)', () => {
  assert.ok(Math.abs(bearingFromHorse([0, 0, 0], [0, 0, 1], [1, 1.6, 1]) - Math.PI / 4) < 1e-12, 'to the right of a horse facing +z');
  assert.ok(bearingFromHorse([0, 0, 0], [0, 0, 1], [-1, 1.6, 0]) < 0, 'to its left');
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
  const fed = at(touchTurns({ kind: 'apple', t: 1.6, length: 3.6 }, 0));
  assert.ok(fed[2] < rest[2] - 0.025, `a feed lowers the head: ${rest[2]} -> ${fed[2]}`);
  const jaw = (t) => {   // the jaw turns about its own joint: its axes move, not its joint
    const sc = horsePoseScratch(bake);
    const turns = touchTurns({ kind: 'apple', t, length: 3.6 }, 0);
    writeHorsePalette(bake, horseGait(), pal, sc, new Map([...turns].map(([n, R]) => [idx(n), R])));
    const b = idx('Jaw');
    return [0, 1, 2, 4, 5, 6, 8, 9, 10].map((k) => +sc.world[b * 12 + k].toFixed(4));
  };
  assert.deepEqual(jaw(CHEW.from - 0.3), jaw(CHEW.from - 0.1), 'no chewing before the bite');
  assert.notDeepEqual(jaw(CHEW.from + 0.1), jaw(CHEW.from + 0.3), 'the jaw works');
  assert.deepEqual(at(touchTurns({ kind: 'pet', t: 0, length: 2.4 }, 1)).map((v) => +v.toFixed(9)), rest.map((v) => +v.toFixed(9)), 'eased in from nothing');
  assert.equal(touchTurns(null, 1), null);
  assert.match(rd('src/scenes/horseCartPool.js'), /e\.horse\.turns = owner === '' && i === 1 \? touchTurns\(touchMoment\(\), bearingFromHorse\(h\.position, h\.forward, _eye\), \(e\.turns \?\?= new Map\(\)\)\) : null;/);
  assert.match(rd('src/world/horseRig.js'), /writeHorsePalette\(bake, h\.gait, h\.pal, h\.scratch, turnsOf\(h\)\);/);
});

const png = (file) => readPng(readFileSync(new URL(`../../../public/${file}`, import.meta.url)));
const numbers = (src, name) => src.match(new RegExp(`^${name} = \\(([^)]*)\\)`, 'm'))[1].split(',').map(Number);

const py = (src, name) => JSON.parse(src.match(new RegExp(`^${name} = (\\{.*\\})$`, 'm'))[1].replaceAll("'", '"'));
const pyNumber = (src, name) => Number(src.match(new RegExp(`^${name} = (-?[\\d.]+)$`, 'm'))[1]);
/** fptouch.py's shots: each key, where its hand is (a pet's stroke point, null off the screen; a feed's rise) and
 *  whether the food is on the palm. */
const forgeShots = (touch) => [
  ...[...touch.matchAll(/\('(pet-\d+)', [-\d.]+, [-\d.]+, [-\d.]+, (None|-?[\d.]+)\)/g)].map((m) => ({ key: m[1], hand: m[2] === 'None' ? null : Number(m[2]), food: false })),
  ...[...touch.matchAll(/\('(feed-\d+)', [-\d.]+, [-\d.]+, [-\d.]+, \((-?[\d.]+), (True|False)\)\)/g)].map((m) => ({ key: m[1], hand: Number(m[2]), food: m[3] === 'True' })),
];

test('TOUCH THE CLOSE-UP\'S NUMBERS ARE THE GAME\'S: the forge\'s shots, sequences, hands and foods the catalogue\'s; its canvases; its turns, lowerings, ears and chewing touchPose.js\'s, so both lanes react alike; the chew on the sequence\'s beat; its eye the standing eye; every file served, on its canvas (mutants: a shot, a sequence or a hand apart, a turn apart, the eye\'s height)', () => {
  const touch = rd('tools/sprite-forge/fptouch.py'), reins = rd('tools/sprite-forge/fpreins.py');
  const shots = forgeShots(touch);
  assert.deepEqual(shots.map((sh) => sh.key), [...TOUCH_SHOTS]);
  assert.deepEqual(shots.filter((sh) => sh.hand !== null && sh.hand > -1).map((sh) => sh.key), [...TOUCH_HAND_SHOTS], 'a hand on the screen');
  assert.deepEqual(shots.filter((sh) => sh.food && sh.hand > -1).map((sh) => sh.key), [...TOUCH_FOOD_SHOTS], 'the food on the palm');
  const seq = touch.slice(touch.indexOf('SEQUENCES = {'), touch.indexOf('\n}\n', touch.indexOf('SEQUENCES = {')));
  for (const kind of ['pet', 'feed'])
    assert.deepEqual([...seq.slice(seq.indexOf(`'${kind}': (`)).split(')')[0].matchAll(/'((?:pet|feed)-\d+)'/g)].map((m) => m[1]), [...TOUCH_SEQUENCES[kind]], kind);
  assert.deepEqual(numbers(touch, 'CANVAS'), [TOUCH_CANVAS.width, TOUCH_CANVAS.height]);
  assert.deepEqual(numbers(reins, 'TOUCH_HANDS_CANVAS'), [TOUCH_HANDS_CANVAS.width, TOUCH_HANDS_CANVAS.height]);
  assert.equal(pyNumber(touch, 'EYE_HEIGHT'), EYE_HEIGHT, 'the standing eye');
  assert.equal(pyNumber(touch, 'MOST'), TOUCH_TURN.most);
  assert.deepEqual(py(touch, 'SHARE'), { ...TOUCH_TURN.share });
  assert.deepEqual([py(touch, 'PET_LOWER'), py(touch, 'FEED_LOWER')], [{ ...TOUCH_LOWER.pet }, { ...TOUCH_LOWER.apple }]);
  assert.equal(TOUCH_LOWER.oats, TOUCH_LOWER.apple);
  assert.deepEqual([pyNumber(touch, 'PET_EARS'), pyNumber(touch, 'FEED_EARS')], [TOUCH_EARS.pet, TOUCH_EARS.apple]);
  assert.equal(TOUCH_EARS.oats, TOUCH_EARS.apple);
  const forgeChew = touch.match(/^BITE, CHEW = [\d.]+, \(([^)]*)\)$/m)[1].split(',').map(Number);
  // the close-up's jaw moves whole (fphead.py), the 3D horse's shares the face, so its chew turns wider for a like opening
  assert.ok(forgeChew[0] < forgeChew[1] && forgeChew[1] <= 4 && CHEW.open[1] > 2 * forgeChew[1], `the chews: ${forgeChew} ${CHEW.open}`);
  const frame = touchFrameSeconds('apple');
  const loop = ['feed-8', 'feed-9', 'feed-10', 'feed-11'];
  assert.ok(TOUCH_SEQUENCES.feed.join(' ').includes([...loop, ...loop].join(' ')), 'two chews of four shots');
  assert.ok(Math.abs(CHEW.hz - 1 / (loop.length * frame)) < 1e-9, 'the 3D jaw on the close-up\'s beat');
  assert.ok(Math.abs(CHEW.from - TOUCH_SEQUENCES.feed.indexOf('feed-7') * frame) < 1e-9, 'from the jaw\'s first close');
  assert.equal(touchFiles().length, TOUCH_SHOTS.length * 2 + TOUCH_HAND_SHOTS.length * (1 + RUN_SETS.length) + TOUCH_FOODS.length * TOUCH_FOOD_SHOTS.length);
  for (const file of touchFiles()) {
    const p = png(file);
    const canvas = file.includes('TOUCHHAND_') || file.includes('TOUCHFOOD_') ? TOUCH_HANDS_CANVAS : TOUCH_CANVAS;
    assert.deepEqual([p.width, p.height], [canvas.width, canvas.height], file);
  }
});

/** A frame's opaque texels on the screen (x, y in the 400 x 200 screen; a hand's canvas sits on the screen's foot). */
const texels = (file) => {
  const p = png(file), drop = TOUCH_CANVAS.height - p.height, out = new Set();
  for (let y = 0; y < p.height; y++) for (let x = 0; x < p.width; x++) if (p.data[(y * p.width + x) * 4 + 3]) out.add((y + drop) * TOUCH_CANVAS.width + x);
  return out;
};
const near = (set, i, r) => { for (let dy = -r; dy <= r; dy++) for (let dx = -r; dx <= r; dx++) if (set.has(i + dy * TOUCH_CANVAS.width + dx)) return true; return false; };
const top = (set) => Math.floor(Math.min(...set) / TOUCH_CANVAS.width);

test('TOUCH THE CLOSE-UP\'S FRAMES: hard-edged; my horse in every frame, its coat map on it alone; the hand rises from the screen\'s foot, lies on the horse\'s face and strokes down it and back; the food sits on my palm, out of the horse\'s reach as the feed begins and at its lips at the bite (mutants: the stroke unmoved, the hand off the hide, the food off the palm, the lips short of it)', () => {
  for (const key of TOUCH_SHOTS) {
    const pic = png(touchFrameFile(key)), map = png(touchCoatFile(key));
    for (let i = 3; i < pic.data.length; i += 4) {
      assert.ok(pic.data[i] === 0 || pic.data[i] === 255, `${key}: hard-edged`);
      if (map.data[i]) assert.equal(pic.data[i], 255, `${key}: a coat texel where the horse is drawn`);
    }
    assert.ok(texels(touchFrameFile(key)).size > 15000, `${key}: the horse`);
  }
  for (const shot of TOUCH_HAND_SHOTS) {
    const hand = texels(touchHandFile(shot));
    assert.ok([...hand].some((i) => Math.floor(i / TOUCH_CANVAS.width) === TOUCH_CANVAS.height - 1), `${shot}: the arm from the screen's foot`);
  }
  const tops = ['pet-4', 'pet-5', 'pet-6', 'pet-7', 'pet-8', 'pet-9'].map((k) => top(texels(touchHandFile(k))));
  assert.ok(tops[0] < tops[1] && tops[1] < tops[2] && tops[2] < tops[3] && tops[3] > tops[4] && tops[4] > tops[5], `down the nose and back: ${tops}`);
  for (const shot of ['pet-3', 'pet-5', 'pet-7', 'pet-9']) {
    const hand = texels(touchHandFile(shot)), horse = texels(touchFrameFile(shot));
    const palm = [...hand].filter((i) => Math.floor(i / TOUCH_CANVAS.width) < top(hand) + 20);
    assert.ok(palm.filter((i) => horse.has(i)).length / palm.length > 0.9, `${shot}: the hand on the face`);
  }
  for (const kind of TOUCH_FOODS) for (const shot of TOUCH_FOOD_SHOTS) {
    const food = texels(touchFoodFile(kind, shot)), hand = texels(touchHandFile(shot));
    const on = [...food].filter((i) => near(hand, i, 12)).length;   // an apple stands 7 cm tall in the open mouth
    assert.ok(food.size > 30 && on / food.size > 0.9, `${kind} ${shot}: on the palm (${on}/${food.size})`);
  }
  for (const kind of TOUCH_FOODS) {
    const reach = (shot) => { const horse = texels(touchFrameFile(shot)), food = [...texels(touchFoodFile(kind, shot))]; return food.filter((i) => near(horse, i, 3)).length / food.length; };
    const seen = (shot) => texels(touchFoodFile(kind, shot)).size;
    assert.equal(reach('feed-1') + reach('feed-2'), 0, `${kind}: the horse not yet at it`);
    assert.ok(reach('feed-5') > 0.15, `${kind}: the lips about it as it bites (${reach('feed-5')})`);
    assert.ok(seen('feed-5') < 0.75 * seen('feed-2'), `${kind}: the lips over it (${seen('feed-5')} of ${seen('feed-2')} seen)`);
  }
});

/** The coat texels a frame shows within `r` of a texel of the coat's picture (its column and row). */
const coatNear = (key, [cx, cy], r) => {
  const map = png(touchCoatFile(key));
  let n = 0;
  for (let i = 0; i < map.data.length; i += 4) if (map.data[i + 3] && Math.hypot(map.data[i] - cx, map.data[i + 1] - cy) < r) n++;
  return n;
};
/** A frame's opaque texels the coat map leaves out (the tack, the mane, the eyes, the mouth), from row `from` down. */
const notCoat = (key, from = 0) => {
  const pic = png(touchFrameFile(key)), map = png(touchCoatFile(key));
  let n = 0;
  for (let i = from * pic.width * 4; i < pic.data.length; i += 4) if (pic.data[i + 3] && !map.data[i + 3]) n++;
  return n;
};
const PAINTED_EYE = [172.5, 206.5];   // the right eye the coat's picture paints, where fphead.py's eye sits

test('TOUCH THE CLOSE-UP\'S FACE: the eye is modelled over the coat\'s painted one wherever it is in view; the bite opens the mouth and the chew works it; the hand is drawn as its own picture is, the palm held out the glove\'s, not the sleeve\'s; the forge renders in the game\'s texel and dresses both its pictures\' horse alike (mutants: the eye unmodelled, the mouth shut, the texel square, the holdout undressed)', () => {
  for (const key of ['pet-3', 'pet-4', 'pet-5', 'pet-6', 'pet-7', 'pet-8', 'pet-9', 'feed-4', 'feed-5']) {
    assert.ok(coatNear(key, PAINTED_EYE, 2.5) > 25, `${key}: the eye in view`);
    assert.ok(coatNear(key, PAINTED_EYE, 1.5) <= 20, `${key}: the painted eye's middle under the modelled eye (${coatNear(key, PAINTED_EYE, 1.5)})`);
  }
  const low = (key) => notCoat(key, 110);
  assert.ok(low('feed-5') > low('feed-3') + 150, `the bite opens the mouth: ${low('feed-3')} -> ${low('feed-5')}`);
  const moved = (a, b, from) => {   // texels from row `from` down that differ between two frames
    const p = png(touchFrameFile(a)), q = png(touchFrameFile(b));
    let n = 0;
    for (let i = from * p.width * 4; i < p.data.length; i += 4)
      if (Math.abs(p.data[i] - q.data[i]) + Math.abs(p.data[i + 1] - q.data[i + 1]) + Math.abs(p.data[i + 2] - q.data[i + 2]) > 60) n++;
    return n;
  };
  assert.ok(moved('feed-9', 'feed-11', 110) > 100, `the chew works the mouth: ${moved('feed-9', 'feed-11', 110)} texels`);   // the head held, the jaw open and nearly shut
  for (const shot of ['feed-2', 'feed-3', 'feed-5']) {
    const p = png(touchHandFile(shot));
    let top = p.height;
    for (let i = 3; i < p.data.length; i += 4) if (p.data[i]) top = Math.min(top, Math.floor(i / 4 / p.width));
    let warm = 0, n = 0;
    for (let y = top; y < top + 10; y++) for (let x = 0; x < p.width; x++) {
      const i = (y * p.width + x) * 4;
      if (!p.data[i + 3]) continue;
      n++;
      if (p.data[i] > p.data[i + 2] + 20) warm++;
    }
    assert.ok(n > 20 && warm / n > 0.85, `${shot}: the palm and fingers the glove's leather (${warm}/${n})`);
  }
  const touch = rd('tools/sprite-forge/fptouch.py'), reins = rd('tools/sprite-forge/fpreins.py'), head = rd('tools/sprite-forge/fphead.py');
  assert.match(head, /sc\.render\.pixel_aspect_x, sc\.render\.pixel_aspect_y = 1\.0, 1\.0 \/ fpride\.TEXEL_X/);
  assert.match(touch, /fpride\.setup\(samples\)\n\s*fphead\.true_texels\(\)/);
  assert.equal(reins.match(/eye_for\(samples, TOUCH_HAND\)\n\s*fphead\.true_texels\(\)/g).length, 2, 'the hand and the food');
  assert.match(touch, /head = fphead\.Head\(courser\)/);
  assert.match(reins, /head = fphead\.Head\(courser\)\n\s*held = horse\._holdout\(\)/, 'the holdout wears the head too');
});

test('TOUCH THE CLOSE-UP\'S TIMELINE: each kind plays its sequence, a shot an equal share of the moment - a pet strokes down the nose and back twice, a feed chews twice; my hand where its shot has one, the food on my palm until the bite; the cues on the bite and the jaw\'s close (mutants: the food past the bite, the sequence\'s order, the hand in a shot without one)', () => {
  for (const kind of ['pet', 'apple', 'oats']) {
    const seq = TOUCH_SEQUENCES[kind === 'pet' ? 'pet' : 'feed'], frame = touchFrameSeconds(kind);
    assert.ok(Math.abs(frame * seq.length - TOUCH_SECONDS[kind]) < 1e-9);
    seq.forEach((shot, k) => {
      const f = touchFrameAt(kind, (k + 0.5) * frame);
      assert.equal(f.horse, shot, `${kind} ${k}`);
      assert.equal(f.hand, TOUCH_HAND_SHOTS.includes(shot) ? shot : null, `${kind} ${k}: the hand`);
      assert.equal(f.food, kind !== 'pet' && TOUCH_FOOD_SHOTS.includes(shot) ? `${kind}_${shot}` : null, `${kind} ${k}: the food`);
    });
    assert.equal(touchFrameAt(kind, TOUCH_SECONDS[kind] + 1).horse, seq.at(-1), 'held on its last');
  }
  assert.equal(touchFrameAt('oats', touchBite('oats') - 0.01).food, 'oats_feed-5');
  assert.equal(touchFrameAt('oats', touchBite('oats') + 0.01).food, null);
  assert.equal(TOUCH_CUES.apple[0][0], touchBite('apple'), 'the bite\'s crack as the food goes');
  assert.ok(Math.abs(TOUCH_CUES.apple[1][0] + 0.02 - CHEW.from) < 1e-9 && TOUCH_CUES.oats[0][0] === TOUCH_CUES.apple[1][0], 'the chewing\'s first knock on the jaw\'s first close');
});

test('TOUCH THE CLOSE-UP IN THE GAME: shut, nothing is drawn and nothing stands down; open, the close-up loads in my horse\'s look and my gauntlets and draws the horse, the hand and the food on the screen\'s middle, and the world\'s horse and the weapon stand down; a turn or a step away ends it; the mount rig draws it on foot behind the gate (mutants: the gate unread, the look unread, the leave unread, the stand-down unread)', async () => {
  let now = 50;
  setTouchClock(() => now);
  setHorseTouch({ act: () => ({ ok: true, text: '' }), reach: () => ({ near: true }), care: () => HARD });
  const quads = [], loads = [], handLoads = [];
  const renderer = { drawScreenQuad: (tex, rect) => quads.push({ tex, rect }), evictTexture() {} };
  const load = async (pal, r, look, opts) => { loads.push({ look, ...opts }); return { shots: Object.fromEntries(TOUCH_SHOTS.map((k) => [k, `horse:${k}`])), records: [] }; };
  const loadHands = async (pal, r, armour, opts) => {
    handLoads.push(opts);
    return { reins: Object.fromEntries(opts.reins.map(([n]) => [n, `food:${n}`])), fists: Object.fromEntries(opts.fists(null).map(([n]) => [n, `hand:${n}`])), records: [] };
  };
  const view = createTouchView({ renderer, palette: {}, load, loadHands });
  const canvas = { width: 1280, height: 800 };
  assert.equal(view.draw(canvas, { on: true }), false, 'no moment');
  touchHorse(TOUCH_ROW.apple);
  assert.equal(view.draw(canvas, { on: false }), false, 'the gate shut: third person, the 3D horse');
  assert.equal(touchShown(), false);
  assert.equal(view.draw(canvas, { on: true, look: 7, yaw: 0, pos: [0, 0, 0] }), false, 'loading');
  assert.deepEqual(loads, [{ look: 7, touch: true }]);
  assert.deepEqual(handLoads[0].reins, TOUCH_FOODS.flatMap((k) => TOUCH_FOOD_SHOTS.map((s) => [`${k}_${s}`, touchFoodFile(k, s)])));
  assert.deepEqual(handLoads[0].fists(null), TOUCH_HAND_SHOTS.map((s) => [s, touchHandFile(s)]));
  assert.deepEqual(handLoads[0].fists('Daedric')[0], [TOUCH_HAND_SHOTS[0], touchHandFile(TOUCH_HAND_SHOTS[0], 'Daedric')]);
  assert.equal(handLoads[0].fistCanvas, TOUCH_HANDS_CANVAS);
  await new Promise((r) => setTimeout(r, 0));
  now += 0.5;
  assert.equal(view.draw(canvas, { on: true, look: 7, yaw: 0.1, pos: [0.1, 0, 0] }), true);
  assert.deepEqual(quads.map((q) => q.tex), ['horse:feed-2', 'hand:feed-2', 'food:apple_feed-2'], 'the horse, then my hand, then the food');
  assert.deepEqual(quads[0].rect, { x: 0, y: 0, w: 1280, h: 800 }, 'the screen whole, on the riding picture\'s law');
  assert.deepEqual(quads[1].rect, { x: 0, y: 200, w: 1280, h: 600 }, 'the hand\'s canvas on the screen\'s foot');
  assert.equal(touchShown(), true, 'the world\'s horse and the weapon stand down');
  now += 0.8;
  quads.length = 0;
  view.draw(canvas, { on: true, look: 7, yaw: 0.1, pos: [0.1, 0, 0] });
  assert.deepEqual(quads.map((q) => q.tex), ['horse:feed-6', 'hand:feed-6'], 'the apple eaten');
  now += 0.6;
  quads.length = 0;
  view.draw(canvas, { on: true, look: 7, yaw: 0.1, pos: [0.1, 0, 0] });
  assert.deepEqual(quads.map((q) => q.tex), ['horse:feed-9'], 'chewing, my hand gone');
  view.draw(canvas, { on: true, look: 7, yaw: TOUCH_LEAVE.turn + 0.2, pos: [0.1, 0, 0] });
  assert.equal(touchMoment(), null, 'turned away: over');
  assert.equal(touchShown(), false);
  touchHorse(TOUCH_ROW.pet);
  view.draw(canvas, { on: true, look: 7, yaw: 0, pos: [0, 0, 0] });
  view.draw(canvas, { on: true, look: 7, yaw: 0, pos: [TOUCH_LEAVE.walk + 0.1, 0, 0] });
  assert.equal(touchMoment(), null, 'walked off: over');
  setHorseTouch(null);
  setTouchClock(() => performance.now() / 1000);
  const rig = rd('src/player/mountRig.js');
  assert.match(rig, /const on = !ridePaused && player\.transportMode === TRANSPORT_MODES\.Foot && mwViewTouchFirstPerson\(\);/);
  assert.match(rig, /touchState\.on = false;\n\s*touchState\.yaw = lookYaw\?\.\(\) \?\? 0;\n\s*touchState\.pos = player\.pos \?\? null;\n\s*if \(!on \|\| !touchMoment\(\)\) return touch\.draw\(screen, touchState\);/, 'the light read only when it draws');
  assert.match(rig, /if \(drawTouch\(ridePaused\)\) return r;/);
  assert.match(rd('src/player/mwView.js'), /export const mwViewTouchFirstPerson = \(\) =>\n\s*!mwViewThirdPerson\(\) && !mwViewHorseRig\(\) && !\(eotbLane\(\) && eotbBody\.hides\(\)\.horse\);/);
  assert.match(rd('src/combat/weapon/weaponRig.js'), /if \(c && touchShown\(\)\) return;[^\n]*\n\s*const tool = /);
  const pool = rd('src/scenes/horseCartPool.js');
  assert.match(pool, /if \(owner === '' && \(benchShown\(\) \|\| touchShown\(\)\)\) \{ dropTeamBatches\(owner, 0\); return; \}/);
  assert.match(pool, /\(mine && \(benchShown\(\) \|\| touchShown\(\)\)\)\) return \[\];/);
});

test('TOUCH MAKES NO GARBAGE A FRAME: a touch posed every frame writes its turns into one map, its rows over in place, as a fresh pose would - the jaw gone before the bite - and the rig reads them into the horse\'s own map by bone, its pose a fresh map\'s; the plaque\'s rows are one list over my horse until the tier or the mod\'s own rows change (mutants: a new map or new rows a frame; the jaw kept; the rig\'s map made anew; the plaque\'s list made each ask)', async () => {
  const out = new Map();
  const feed = (t) => ({ kind: 'apple', t, length: 3.6, id: 1 });
  assert.equal(touchTurns(feed(2), 0.4, out), out);
  const rows = new Map(out);
  assert.equal(touchTurns(feed(2.1), 0.5, out), out, 'the same map');
  for (const [bone, r] of out) assert.equal(r, rows.get(bone), `${bone}: its rows written over in place`);
  assert.deepEqual([...out], [...touchTurns(feed(2.1), 0.5)], 'as a fresh pose');
  touchTurns(feed(0.5), 0.5, out);
  assert.equal(out.has('Jaw'), false, 'before the bite, no chewing');
  assert.deepEqual([...out], [...touchTurns(feed(0.5), 0.5)]);
  assert.equal(touchTurns(null, 0, out), null, 'no moment, no pose');

  const { createHorseRig } = await import('../../../src/world/horseRig.js');
  const { PNG } = await import('pngjs');
  let sent = null;
  const renderer = {
    createSkinnedCharacterMesh: () => ({ vao: {}, count: 0, vbo: {}, floats: 0 }), createSkinPalette: () => ({ tex: {} }),
    releaseCharacterSkin: () => {}, createCharacterTexture: () => ({}), updateSkinPalette: (_mesh, pal) => { sent = pal.slice(); },
  };
  const rig = createHorseRig({
    renderer,
    fetchJson: async (u) => JSON.parse(readFileSync(new URL(u), 'utf8')),
    fetchBytes: async (u) => new Uint8Array(readFileSync(new URL(u))),
    decode: async (b) => { const p = PNG.sync.read(Buffer.from(b)); return { width: p.width, height: p.height, data: new Uint8Array(p.data) }; },
  });
  await rig.load();
  const bake = rig.bake();
  const idx = (n) => bake.bones.findIndex((b) => b.name === n);
  const h = rig.horse(1);
  h.turns = touchTurns(feed(2), 0.4, new Map());
  rig.step(h, { feet: [0, 0, 0], yaw: 0, dt: 0.016 });
  const byBone = h.turnsAt;
  const want = writeHorsePalette(bake, h.gait, new Float32Array(sent.length), horsePoseScratch(bake), new Map([...h.turns].map(([n, R]) => [idx(n), R])));
  assert.deepEqual([...sent], [...want], 'the pose a fresh map by bone would make');
  rig.step(h, { feet: [0, 0, 0], yaw: 0, dt: 0.016 });
  assert.equal(h.turnsAt, byBone, 'the horse\'s own map, written over');

  setHorseTouch(null);
  assert.equal(horseTouchRows(), horseTouchRows(), 'none: one empty list');
  let care = null;
  setHorseTouch({ act: () => ({ ok: true }), reach: () => ({}), care: () => care });
  const pet = horseTouchRows();
  assert.equal(horseTouchRows(), pet, 'asked again: the same list');
  assert.ok(Object.isFrozen(pet) && pet.every(Object.isFrozen), 'and never changed by its reader');
  care = HARD;
  assert.notEqual(horseTouchRows(), pet, 'the tier turned: the feeds join');
  assert.equal(horseTouchRows().length, 3);
  const { createHorseCartPool, KEY_HORSE } = await import('../../../src/scenes/horseCartPool.js');
  let modRows = () => [{ id: 1, label: 'Ride' }, { id: 4, label: 'Name' }];
  const pool = createHorseCartPool({ renderer: { uploadTexture: () => null }, meshes: { getGpuMesh: async () => null, cpuModels: new Map() }, collider: () => null, now: () => 0 });
  pool.attach({ horseTargetLabel: 'Bess', actionRows: (target) => (target === 'horse' ? modRows() : []), view: () => ({}) });
  const first = pool.hoverName(KEY_HORSE);
  assert.deepEqual(first.actions.map((r) => r.label), ['Ride', 'Name', 'Pet', 'Feed oats', 'Give an apple'], 'after the mod\'s own');
  assert.equal(pool.hoverName(KEY_HORSE).actions, first.actions, 'asked the next frame: the same list');
  modRows = () => [{ id: 1, label: 'Drive the wagon' }, { id: 4, label: 'Name' }];
  assert.equal(pool.hoverName(KEY_HORSE).actions[0].label, 'Drive the wagon', 'the mod\'s rows changed: a list of their own');
  setHorseTouch(null);
  assert.equal(pool.hoverName(KEY_HORSE).actions.length, 2, 'no care runtime: the mod\'s alone');
});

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
//   - the close-up (tools/sprite-forge/fptouch.py, fpreins.py --touch): the forge's numbers the game's, every frame on
//     its canvas, the head lowered to the palm for a feed; its timeline; its draw, its end, and what stands down for it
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
import { TOUCH_LOWER, EARS_FORWARD, CHEW } from '../../../src/systems/horse/touchPose.js';
import { touchFrameAt, TOUCH_BITE, TOUCH_LEAVE } from '../../../src/systems/horse/touchView.js';
import { touchShown } from '../../../src/systems/horse/horseTouch.js';
import {
  TOUCH_SHOTS, TOUCH_CANVAS, TOUCH_HANDS_CANVAS, TOUCH_POSES, TOUCH_FOODS, touchFrameFile, touchCoatFile, touchHandFile,
  touchFoodFile, touchFiles,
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
  assert.match(pool, /if \(key === KEY_HORSE && isTouchRow\(mode\)\) \{[^\n]*\n\s*if \(!\(distance <= ACTIVATION_REACH\)\) \{ tooFar\?\.\(\); return true; \}[^\n]*\n[^\n]*\n\s*return touchHorse\(mode, say,/);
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

const png = (file) => readPng(readFileSync(new URL(`../../../public/${file}`, import.meta.url)));
const numbers = (src, name) => src.match(new RegExp(`^${name} = \\(([^)]*)\\)`, 'm'))[1].split(',').map(Number);

test('TOUCH THE CLOSE-UP\'S NUMBERS ARE THE GAME\'S: the forge\'s shots, canvases and poses the catalogue\'s; its turns touchPose.js\'s, so both lanes react alike; its eye the standing eye; every file served, on its canvas (mutants: a shot or a pose apart, a turn apart, the eye\'s height)', () => {
  const touch = rd('tools/sprite-forge/fptouch.py'), reins = rd('tools/sprite-forge/fpreins.py');
  const block = touch.slice(touch.indexOf('SHOTS = ('), touch.indexOf('\n)\n', touch.indexOf('SHOTS = (')));
  assert.deepEqual([...block.matchAll(/\('((?:pet|feed)-\d)'/g)].map((m) => m[1]), [...TOUCH_SHOTS]);
  assert.deepEqual(numbers(touch, 'CANVAS'), [TOUCH_CANVAS.width, TOUCH_CANVAS.height]);
  assert.deepEqual(numbers(reins, 'TOUCH_HANDS_CANVAS'), [TOUCH_HANDS_CANVAS.width, TOUCH_HANDS_CANVAS.height]);
  assert.deepEqual([...reins.slice(reins.indexOf('TOUCH_POSES = {')).matchAll(/^\s+'([\w-]+)': \{'base'/gm)].map((m) => m[1]), [...TOUCH_POSES]);
  assert.equal(numbers(touch, 'EYE')[2], EYE_HEIGHT, 'the standing eye');
  assert.equal(Number(touch.match(/^MOST = ([\d.]+)/m)[1]), TOUCH_TURN.most);
  assert.deepEqual(JSON.parse(touch.match(/^SHARE = (\{[^}]*\})/m)[1].replaceAll("'", '"')), { ...TOUCH_TURN.share });
  const lower = JSON.parse(touch.match(/^LOWER = (\{.*\})$/m)[1].replaceAll("'", '"'));
  assert.deepEqual([lower.pet, lower.feed], [{ ...TOUCH_LOWER.pet }, { ...TOUCH_LOWER.apple }]);
  assert.equal(Number(touch.match(/^EARS = (-?[\d.]+)/m)[1]), EARS_FORWARD);
  assert.deepEqual(numbers(touch, 'CHEW'), [...CHEW.open]);
  assert.equal(touchFiles().length, TOUCH_SHOTS.length * 2 + TOUCH_POSES.length * (1 + RUN_SETS.length) + TOUCH_FOODS.length);
  for (const file of touchFiles()) {
    const p = png(file);
    const canvas = file.includes('TOUCHHAND_') || file.includes('TOUCHFOOD_') ? TOUCH_HANDS_CANVAS : TOUCH_CANVAS;
    assert.deepEqual([p.width, p.height], [canvas.width, canvas.height], file);
  }
});

test('TOUCH THE CLOSE-UP\'S FRAMES: hard-edged; my horse in every frame, its coat map on it alone; a feed holds its muzzle lower than a pet, down to the palm held out; the food sits on that palm; the hand in each pose reaches up from the screen\'s foot (mutants: the lowering unread, the food off the palm)', () => {
  const opaque = (p) => { let n = 0; for (let i = 3; i < p.data.length; i += 4) n += p.data[i] ? 1 : 0; return n; };
  for (const key of TOUCH_SHOTS) {
    const pic = png(touchFrameFile(key)), map = png(touchCoatFile(key));
    for (let i = 3; i < pic.data.length; i += 4) {
      assert.ok(pic.data[i] === 0 || pic.data[i] === 255, `${key}: hard-edged`);
      if (map.data[i]) assert.equal(pic.data[i], 255, `${key}: a coat texel where the horse is drawn`);
    }
    assert.ok(opaque(pic) > 15000, `${key}: the horse`);
  }
  const reachOf = (file) => { const p = png(file); let lo = p.height, n = 0; for (let y = 0; y < p.height; y++) for (let x = 0; x < p.width; x++) if (p.data[(y * p.width + x) * 4 + 3]) { lo = Math.min(lo, y); n++; } return { top: lo, n }; };
  assert.ok(reachOf(touchFrameFile('feed-2')).top > reachOf(touchFrameFile('pet-3')).top + 20, 'a feed lowers the head');
  for (const kind of TOUCH_FOODS) {
    const food = png(touchFoodFile(kind)), hand = png(touchHandFile('offer'));
    let on = 0, n = 0;
    for (let i = 3; i < food.data.length; i += 4) if (food.data[i]) { n++; for (let dy = -12; dy <= 12; dy++) { const j = i + dy * food.width * 4; if (j > 0 && j < hand.data.length && hand.data[j]) { on++; break; } } }
    assert.ok(n > 30 && on / n > 0.9, `${kind} on the palm held out (${on}/${n})`);
  }
  for (const pose of TOUCH_POSES) {
    const p = png(touchHandFile(pose));
    let foot = false;
    for (let x = 0; x < p.width; x++) foot ||= !!p.data[((p.height - 1) * p.width + x) * 4 + 3];
    assert.ok(foot, `${pose}: the arm from the screen's foot`);
  }
});

test('TOUCH THE CLOSE-UP\'S TIMELINE: a pet turns in, strokes four times down the face (the hand three places, back again) and turns away; a feed lowers to the palm with the food on it until the bite, bites, chews four beats and lifts away, the palm lowered once fed (mutants: the food past the bite, the strokes\' order, the ease frames)', () => {
  const at = (kind, ts) => ts.map((t) => Object.values(touchFrameAt(kind, t)).join(' '));
  assert.deepEqual(at('pet', [0, 0.3, 0.5, 0.9, 1.25, 1.6, 2.0, 2.3]), [
    'pet-0 stroke-0 ', 'pet-1 stroke-0 ', 'pet-2 stroke-0 ', 'pet-3 stroke-1 ', 'pet-4 stroke-2 ', 'pet-5 stroke-1 ', 'pet-6 stroke-0 ', 'pet-7 stroke-0 ',
  ]);
  assert.deepEqual(at('apple', [0.1, 0.4, 0.7, 0.9, 1.2, 1.6, 2.0, 2.4, 2.8, 3.1]), [
    'feed-0 offer apple', 'feed-1 offer apple', 'feed-2 offer apple', 'feed-3 offer-1 ', 'feed-4 offer-1 ', 'feed-5 offer-1 ', 'feed-6 offer-1 ', 'feed-7 offer-1 ', 'feed-8 offer-1 ', 'feed-9 offer-1 ',
  ]);
  assert.equal(touchFrameAt('oats', TOUCH_BITE - 0.01).food, 'oats');
  assert.equal(touchFrameAt('oats', TOUCH_BITE).food, null);
  for (const kind of ['pet', 'apple', 'oats']) for (let t = 0; t <= TOUCH_SECONDS[kind]; t += 0.05) {
    const f = touchFrameAt(kind, t);
    assert.ok(TOUCH_SHOTS.includes(f.horse) && TOUCH_POSES.includes(f.hand), `${kind} ${t}`);
  }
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
  assert.deepEqual(handLoads[0].reins.map(([n, f]) => [n, f]), TOUCH_FOODS.map((k) => [k, touchFoodFile(k)]));
  assert.equal(handLoads[0].fistCanvas, TOUCH_HANDS_CANVAS);
  await new Promise((r) => setTimeout(r, 0));
  now += 0.4;
  assert.equal(view.draw(canvas, { on: true, look: 7, yaw: 0.1, pos: [0.1, 0, 0] }), true);
  assert.deepEqual(quads.map((q) => q.tex), ['horse:feed-1', 'hand:offer', 'food:apple']);
  assert.deepEqual(quads[0].rect, { x: 0, y: 0, w: 1280, h: 800 }, 'the screen whole, on the riding picture\'s law');
  assert.equal(touchShown(), true, 'the world\'s horse and the weapon stand down');
  now += 0.6;
  quads.length = 0;
  view.draw(canvas, { on: true, look: 7, yaw: 0.1, pos: [0.1, 0, 0] });
  assert.deepEqual(quads.map((q) => q.tex), ['horse:feed-3', 'hand:offer-1'], 'the apple eaten');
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
  assert.match(rig, /if \(!on \|\| !touchMoment\(\)\) return touch\.draw\(screen, \{ on: false, yaw, pos \}\);/, 'the light read only when it draws');
  assert.match(rig, /if \(drawTouch\(ridePaused\)\) return r;/);
  assert.match(rd('src/player/mwView.js'), /export const mwViewTouchFirstPerson = \(\) =>\n\s*!mwViewThirdPerson\(\) && !mwViewHorseRig\(\) && !\(eotbLane\(\) && eotbBody\.hides\(\)\.horse\);/);
  assert.match(rd('src/combat/weapon/weaponRig.js'), /if \(c && touchShown\(\)\) return;[^\n]*\n\s*const tool = /);
  const pool = rd('src/scenes/horseCartPool.js');
  assert.match(pool, /if \(owner === '' && \(benchShown\(\) \|\| touchShown\(\)\)\) \{ dropTeamBatches\(owner, 0\); return; \}/);
  assert.match(pool, /\(mine && \(benchShown\(\) \|\| touchShown\(\)\)\)\) return \[\];/);
});

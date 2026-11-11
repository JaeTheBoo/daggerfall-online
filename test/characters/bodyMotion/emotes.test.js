// THE EMOTES: the gesture table's own laws, its clock and its sides, and each gesture laid on our own biped by the
// motion layer - a wave's hand above the shoulder, a kneel's knee on the ground, a sit's knees up, a bow given up to a
// walk, a one-hander's wave in the free hand.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { parseNif } from '../../../src/formats/morrowind/mwNifFile.js';
import { buildSkeleton, skeletonSpaceMatrices, injectSkeletonNodes, GRAPH_ROOT } from '../../../src/formats/morrowind/mwSkin.js';
import { offWeaponBoneAddon } from '../../../src/combat/twoHands/mirrorRig.js';
import { bodyOf } from '../../../src/characters/bodyMotion/bodyKit.js';
import { createBodyMotion, sceneInput } from '../../../src/characters/bodyMotion/bodyMotion.js';
import {
  EMOTES, EMOTE_WIRE, EMOTE_MOVE, emoteCode, emoteOfCode, keyTime, emoteWeight, emotePose, emoteSides, emoteMirrors,
  createEmotePlayer,
} from '../../../src/characters/bodyMotion/emotes.js';
import { EMOTES as CHAT_EMOTES } from '../../../src/net/chatCommands.js';
import { POSE_EMOTES } from '../../../src/net/wire.js';
import { retailSkeleton } from '../../fixtures/mw/retailRig.mjs';

const sm = (s, pose, root) => skeletonSpaceMatrices(s, pose, root);
const file = parseNif(retailSkeleton());
const sk = buildSkeleton(file);
injectSkeletonNodes(sk, offWeaponBoneAddon(sk, GRAPH_ROOT, sm, file));
const body = bodyOf(sk, GRAPH_ROOT, sm);
const L = body.leg;
const len = (a) => Math.hypot(a[0], a[1], a[2]);
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const at = (mats, ref) => mats.get(ref).t;

/** Stand the body, play `name` after `pre` seconds, and watch it: `each({ t, mats, report, motion })` every frame. */
function play(name, { seconds = 3, pre = 0.4, input = {}, each = null, opts = {} } = {}) {
  const motion = createBodyMotion();
  const dt = 1 / 60;
  let mats = null, report = null;
  for (let i = 0; i < Math.round((pre + seconds) / dt); i++) {
    const t = i * dt;
    if (name && Math.abs(t - pre) < dt / 2) assert.equal(motion.emote(name, opts), true, `${name} plays`);
    motion.step(dt, sceneInput({ kind: 'male', ...(typeof input === 'function' ? input(t) : input) }));
    const pose = new Map();
    for (const [ref, node] of sk.nodes) pose.set(ref, node.rest);
    report = motion.apply(sk, pose, GRAPH_ROOT, sm);
    mats = sm(sk, pose, GRAPH_ROOT);
    each?.({ t: t - pre, mats, report, motion });
  }
  return { mats, report, motion };
}

test('EMOTES the three tables name the same gestures: the chat\'s words, the body\'s choreography and the wire\'s order; a code round-trips; the wire\'s order keeps its first names where they stand and fits the pose\'s bound (mutants: a chat gesture with no body; the wire reordered; a code off by one)', () => {
  assert.deepEqual([...Object.keys(CHAT_EMOTES)].sort(), [...Object.keys(EMOTES)].sort(), 'every chat gesture plays on the body, and only those');
  assert.deepEqual([...EMOTE_WIRE].sort(), [...Object.keys(EMOTES)].sort(), 'the wire names every gesture once');
  assert.equal(new Set(EMOTE_WIRE).size, EMOTE_WIRE.length);
  assert.ok(EMOTE_WIRE.length <= POSE_EMOTES, 'the pose can name them all');
  assert.deepEqual(EMOTE_WIRE.slice(0, 6), ['wave', 'bow', 'nod', 'salute', 'greet', 'beckon'], 'append only: a reader on an older build reads these codes as these');
  for (const n of EMOTE_WIRE) assert.equal(emoteOfCode(emoteCode(n)), n);
  assert.equal(emoteCode('wave'), 1);
  assert.equal(emoteOfCode(0), null);
  assert.equal(emoteOfCode(EMOTE_WIRE.length + 1), null, 'a newer build\'s gesture is none here');
  assert.equal(emoteCode('nope'), 0);
});

test('EMOTES every gesture is whole: keys in time order from 0, a loop inside its keys, a hand within its arm\'s reach with unit ways, the sides its `hand` says, a body gesture\'s whole body, a hold\'s feet (mutants: a key out of reach; a loop past its keys)', () => {
  for (const [name, spec] of Object.entries(EMOTES)) {
    const keys = spec.keys;
    assert.equal(keys[0].t, 0, `${name} starts at 0`);
    for (let i = 1; i < keys.length; i++) assert.ok(keys[i].t > keys[i - 1].t, `${name} key ${i} after the one before`);
    assert.ok(spec.length >= keys[keys.length - 1].t && spec.length > 0.5, `${name} lasts`);
    if (spec.loop) {
      assert.ok(spec.loop.from >= 0 && spec.loop.to <= keys[keys.length - 1].t && spec.loop.to > spec.loop.from && spec.loop.times >= 2, `${name} loop`);
      assert.ok(keys.some((k) => k.t === spec.loop.from) && keys.some((k) => k.t === spec.loop.to), `${name} loops on its own keys`);
    }
    const sides = emoteSides(spec);
    assert.equal(sides.length, { one: 1, both: 2, none: 0 }[spec.hand], `${name}: ${spec.hand}`);
    for (const k of keys) {
      for (const s of ['R', 'L']) {
        assert.equal(!!k[s], sides.includes(s), `${name} t${k.t} side ${s} throughout`);
        if (!k[s]) continue;
        assert.ok(len(k[s].at) <= 1.0001, `${name} t${k.t} ${s} within reach (${len(k[s].at).toFixed(3)})`);
        for (const w of ['pole', 'fingers', 'palm']) assert.ok(Math.abs(len(k[s][w]) - 1) < 1e-9, `${name} ${s}.${w} unit`);
      }
    }
    if (keys.some((k) => k.feet)) assert.ok(spec.body, `${name}: a gesture that moves the feet is the whole body's`);
  }
  for (const n of ['bow', 'dance', 'kneel', 'sit']) assert.equal(EMOTES[n].body, true, n);
  for (const n of ['kneel', 'sit']) assert.equal(EMOTES[n].hold, true, n);
  assert.equal(EMOTES.wave.body, false, 'a wave goes on through a walk');
});

test('EMOTES the clock: the loop\'s span played its times over and the hold\'s last key held; the weight risen and let go; the pose at a key is the key, and mirrored is the other side\'s with every yaw and roll turned (mutants: the loop once; the hold falling; the mirror leaving a side)', () => {
  const wave = EMOTES.wave;
  const span = wave.loop.to - wave.loop.from;
  assert.equal(wave.length, wave.keys[wave.keys.length - 1].t + span * (wave.loop.times - 1));
  assert.ok(Math.abs(keyTime(wave, wave.loop.to + 0.1) - (wave.loop.from + 0.1)) < 1e-9, 'round again');
  assert.ok(Math.abs(keyTime(wave, wave.length) - wave.keys[wave.keys.length - 1].t) < 1e-9, 'out at the last key');
  assert.equal(emoteWeight(wave, 0), 0);
  assert.equal(emoteWeight(wave, wave.length / 2), 1);
  assert.equal(emoteWeight(wave, wave.length), 0);
  assert.equal(emoteWeight(EMOTES.kneel, 1e4), 1, 'a hold never lets go by itself');
  assert.equal(keyTime(EMOTES.kneel, 1e4), EMOTES.kneel.keys[EMOTES.kneel.keys.length - 1].t);
  const k = wave.keys[1];
  const p = emotePose(wave, k.t);
  assert.deepEqual(p.R.at, [...k.R.at]);
  assert.equal(p.L, null);
  const m = emotePose(wave, k.t, { mirror: true });
  assert.equal(m.R, null);
  assert.deepEqual(m.L.at, [-k.R.at[0], k.R.at[1], k.R.at[2]]);
  assert.deepEqual(m.L.palm, [-k.R.palm[0], k.R.palm[1], k.R.palm[2]]);
  assert.deepEqual(m.head, [-p.head[0], -p.head[1], p.head[2]]);
  const kn = emotePose(EMOTES.kneel, 2, { mirror: true });
  const kr = emotePose(EMOTES.kneel, 2);
  assert.deepEqual(kn.feet.L.at, [-kr.feet.R.at[0], kr.feet.R.at[1], kr.feet.R.at[2]], 'the kneeling knee on the other side');
});

test('EMOTES the player: a gesture plays its length and ends; a step ends a whole-body one but not a wave; a death, a recoil, a blow, a draw, the water and the air end any; a hold starts in place when asked; a name not in the table is refused (mutants: a walk ending a wave; a blow let through; a held start from the top)', () => {
  const still = sceneInput({ kind: 'male' });
  const run = (name, word, seconds, opts) => {
    const p = createEmotePlayer();
    assert.equal(p.play(name, opts), true);
    for (let t = 0; t < seconds; t += 1 / 60) p.step(1 / 60, word);
    return p;
  };
  assert.equal(run('wave', still, 1).name(), 'wave');
  assert.equal(run('wave', still, EMOTES.wave.length + 0.05).name(), null, 'over at its length');
  assert.equal(run('wave', sceneInput({ forward: 1, speed: 1.6 }), 1).name(), 'wave', 'waving while walking');
  assert.equal(run('bow', sceneInput({ forward: 1, speed: EMOTE_MOVE + 0.2 }), 0.1).name(), null, 'a step ends a bow');
  assert.equal(run('bow', sceneInput({ forward: 1, speed: EMOTE_MOVE - 0.1 }), 0.5).name(), 'bow', 'a shuffle does not');
  for (const [why, word] of [
    ['dead', sceneInput({ busy: 'dead' })], ['hit', sceneInput({ busy: 'hit' })], ['blow', sceneInput({ blow: { type: 'chop', section: 'windup', progress: 0 } })],
    ['draw', sceneInput({ equip: true })], ['swim', { ...still, swimming: true }], ['air', sceneInput({ grounded: false })],
  ])
    assert.equal(run('wave', word, 0.05).name(), null, why);
  const stopped = run('kneel', still, 3);
  assert.equal(stopped.name(), 'kneel', 'a kneel holds');
  stopped.stop();
  assert.equal(stopped.name(), null, 'stopped, it is letting go');
  assert.ok(stopped.now().w > 0.5, 'by its ease, never in a frame');
  for (let t = 0; t < 1.5; t += 1 / 60) stopped.step(1 / 60, still);
  assert.equal(stopped.now(), null, 'and gone');
  const held = createEmotePlayer();
  held.play('kneel', { held: true });
  held.step(1 / 60, still);
  assert.equal(held.now().w, 1, 'met already kneeling');
  assert.equal(held.now().clock >= EMOTES.kneel.length, true);
  const capped = run('sit', still, EMOTES.sit.length + 2.5, { hold: 2 });
  assert.equal(capped.name(), null, 'a hold with a bound lets go after it');
  assert.equal(createEmotePlayer().play('nope'), false);
  assert.equal(createEmotePlayer().play('constructor'), false);
});

test('EMOTES a one-handed gesture takes the free left hand while the right holds a weapon, never a hand with a torch, a shield or a spell in it, and a two-handed one keeps its sides (mutants: the mirror always; never)', () => {
  assert.equal(emoteMirrors(EMOTES.wave, { cls: 'free' }), false);
  for (const cls of ['one', 'two', 'wide', 'spear']) assert.equal(emoteMirrors(EMOTES.wave, { cls }), true, cls);
  assert.equal(emoteMirrors(EMOTES.wave, { cls: 'one', torch: true }), false);
  assert.equal(emoteMirrors(EMOTES.wave, { cls: 'one', shield: true }), false);
  assert.equal(emoteMirrors(EMOTES.wave, { cls: 'one', spellHand: true }), false);
  assert.equal(emoteMirrors(EMOTES.clap, { cls: 'one' }), false);
});

test('EMOTES on the body: a wave\'s right hand above its shoulder and on its mark, a one-hander\'s wave in the left, a wave kept through a walk, a bow given up to it (mutants: the emote\'s hands never asked; a one-hander\'s wave in the sword hand)', () => {
  const R = body.bones.R, Lb = body.bones.L;
  let up = 0, miss = 0;
  play('wave', { seconds: 1.2, each: ({ t, mats, report }) => {
    if (t < 0.5 || t > 1.1) return;
    if (at(mats, R.hand)[2] > at(mats, R.upper)[2] + 0.2 * body.arm) up++;
    miss = Math.max(miss, report?.reach?.R ?? 0);
  } });
  assert.ok(up > 30, `the hand up through the wave (${up} frames)`);
  assert.ok(miss < 0.05 * body.arm, `the wrist where the key puts it (${miss.toFixed(2)})`);
  let left = 0, right = 0;
  play('wave', { seconds: 1.2, input: { weapon: 1 }, each: ({ t, mats }) => {
    if (t < 0.5 || t > 1.1) return;
    if (at(mats, Lb.hand)[2] > at(mats, Lb.upper)[2]) left++;
    if (at(mats, R.hand)[2] > at(mats, R.upper)[2]) right++;
  } });
  assert.ok(left > 30 && right === 0, `the sword stays down and the left waves (${left}, ${right})`);
  let walking = 0;
  const w = play('wave', { seconds: 1.2, input: { forward: 1, speed: 1.6 }, each: ({ t, mats, motion }) => {
    if (t > 0.5 && t < 1.1 && motion.emoting() === 'wave' && at(mats, R.hand)[2] > at(mats, R.upper)[2]) walking++;
  } });
  assert.ok(walking > 30, `a wave on the walk (${walking})`);
  assert.equal(w.motion.status().mode, 'walk', 'the legs the gait\'s');
  const b = play('bow', { seconds: 0.6, input: { forward: 1, speed: 1.6 } });
  assert.equal(b.motion.emoting(), null, 'a bow is no gesture to walk in');
});

test('EMOTES the whole body: a bow folds the trunk forward over planted feet; a kneel drops the hips half a leg, the right knee to the ground and the left shin upright; a sit sets the hips near the ground with both knees up over them, not fallen out (mutants: the hips\' drop unread; the feet the gait\'s; the knee\'s way unread; the hands\' weight never the emote\'s)', () => {
  const { bones } = body;
  const hip = (m) => (at(m, bones.L.thigh)[2] + at(m, bones.R.thigh)[2]) / 2;
  const rest = sm(sk, new Map(), GRAPH_ROOT);
  const restHip = hip(rest);
  let bowed = 0;
  const bow = play('bow', { seconds: 1.4, each: ({ t, mats }) => {
    if (t > 0.7 && t < 1.3) bowed = Math.max(bowed, at(mats, bones.head)[1] - at(mats, bones.pelvis ?? bones.L.thigh)[1]);
  } });
  assert.ok(bowed > 0.35 * L, `the head well forward of the hips (${(bowed / L).toFixed(2)} legs)`);
  let readied = 0;
  play('bow', { seconds: 1.4, input: { spell: true }, each: ({ t, mats }) => {
    if (t > 0.7 && t < 1.3) readied = Math.max(readied, at(mats, bones.head)[1] - at(mats, bones.pelvis ?? bones.L.thigh)[1]);
  } });
  assert.ok(readied > 0.35 * L, `a spell readied, the clip's arms taken and the trunk with them (${(readied / L).toFixed(2)} legs)`);
  assert.ok(Math.abs(at(bow.mats, bones.R.foot)[1] - at(rest, bones.R.foot)[1]) < 0.1 * L, 'the feet where they stood');
  const kn = play('kneel', { seconds: 2 }).mats;
  assert.ok(restHip - hip(kn) > 0.4 * L, `the hips down (${((restHip - hip(kn)) / L).toFixed(2)} legs)`);
  assert.ok(at(kn, bones.R.calf)[2] < 0.15 * L, `the right knee on the ground (${(at(kn, bones.R.calf)[2] / L).toFixed(2)})`);
  const shin = sub(at(kn, bones.L.calf), at(kn, bones.L.foot));
  assert.ok(shin[2] / len(shin) > Math.cos((25 * Math.PI) / 180), 'the left shin upright');
  assert.ok(at(kn, bones.L.calf)[2] > hip(kn) - 0.15 * L, 'the left knee up at the hips');
  const sit = play('sit', { seconds: 2.4 }).mats;
  assert.ok(hip(sit) < 0.3 * L, `the hips near the ground (${(hip(sit) / L).toFixed(2)})`);
  for (const s of ['L', 'R']) {
    const knee = at(sit, bones[s].calf), joint = at(sit, bones[s].thigh);
    assert.ok(knee[2] > joint[2] + 0.2 * L, `${s} knee up`);
    assert.ok(Math.abs(knee[0] - joint[0]) < 0.25 * L, `${s} knee over its hip, not fallen out`);
  }
});

test('EMOTES the view: with the layer off (first person, the switch off) the body is the clip\'s and no gesture is posed, but its clock still runs, so a body seen again mid-gesture is where the gesture is (mutants: the clock stopped off)', () => {
  const motion = createBodyMotion();
  motion.emote('wave');
  const pose = new Map();
  for (const [ref, node] of sk.nodes) pose.set(ref, node.rest);
  for (let i = 0; i < 30; i++) motion.step(1 / 60, sceneInput({ on: false }));
  assert.equal(motion.apply(sk, pose, GRAPH_ROOT, sm), null);
  assert.equal(motion.emoting(), 'wave');
  for (let i = 0; i < 60 * EMOTES.wave.length; i++) motion.step(1 / 60, sceneInput({ on: false }));
  assert.equal(motion.emoting(), null, 'over on its own clock');
  assert.equal(motion.emote('nope'), false);
});

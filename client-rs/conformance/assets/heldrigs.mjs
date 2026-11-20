// What the hands hold and how the arms are posed, against the JS: src/combat/shieldWidget.js (the sprite pick, the
// settings reader and the component traced frame by frame), src/combat/climbRig.js and src/combat/twoHands/mirrorRig.js
// (posed on retail's vendored skeleton, vendor/weapon-sheathing/.../xbase_anim_sh.nif), src/combat/twoHands/twoHands.js's
// law, src/combat/gun/gunViewmodel.js and pistolLane.js. Read by crates/dfo-fpview/tests/held.rs and
// crates/dfo-mw/tests/rigs.rs. No game data: every input is made here or read from the repository's own vendored file.
import { readFileSync } from 'node:fs';
import * as SW from '../../../src/combat/shieldWidget.js';
import * as CR from '../../../src/combat/climbRig.js';
import * as MR from '../../../src/combat/twoHands/mirrorRig.js';
import * as HL from '../../../src/combat/twoHands/handsLaw.js';
import * as GV from '../../../src/combat/gun/gunViewmodel.js';
import { placeSprite } from '../../../src/combat/gun/gunPlacement.js';
import { unionDrawRect } from '../../../src/combat/gun/gunSheet.js';
import { createPistolLane } from '../../../src/combat/gun/pistolLane.js';
import { pistolWidgetSettings, PISTOL_PANEL } from '../../../src/combat/gun/pistolViewmodel.js';
import { PISTOLET_FEEL } from '../../../src/combat/gun/gunFeel.js';
import { liveStat } from '../../../src/systems/statMods.js';
import { thunderlockFrames } from '../../../src/combat/thunderlockArt.js';
import { bledFrames } from '../../../src/combat/gun/pistoletArt.js';
import { decodePng } from './jungle.mjs';
import { fnv } from './_util.mjs';
import { parseNif } from '../../../src/formats/morrowind/mwNifFile.js';
import { buildSkeleton, skeletonSpaceMatrices, GRAPH_ROOT } from '../../../src/formats/morrowind/mwSkin.js';

export const RETAIL = 'vendor/weapon-sheathing/Data Files/Animations/xbase_anim/xbase_anim_sh.nif';

/** A deterministic roll sequence (the Rust test makes the same). */
const rollsOf = () => {
  let k = 0;
  return () => ((++k * 0.137) % 1);
};
const arr = (a) => Array.from(a, Number);
const entryJson = (ref, e) => ({ ref, rotation: arr(e.rotation), translation: arr(e.translation), scale: e.scale ?? 1 });
const poseJson = (skeleton, pose) => [...skeleton.nodes.keys()].filter((r) => pose.has(r)).map((r) => entryJson(r, pose.get(r)));

// ---- the shield ----------------------------------------------------------------------------------------------------

function shieldTables() {
  const picks = [];
  for (const t of [108, 109, 110, 111, 112, 113])
    for (const m of [0, 256, 512, 513, 514, 515, 516, 517, 518, 519, 520, 521, 600])
      for (const c of [0, 10, 30, 31, 60, 61, 100])
        picks.push([t, m, c, SW.shieldTextureIndex({ templateIndex: t, nativeMaterialValue: m, conditionPercentage: c }, 60, 30)]);
  const names = [0, 4, 5, 149, 150, 299, 300, 451, 599].map((i) => {
    const n = SW.shieldTextureName(i);
    return [i, n.archive, n.record, n.frame];
  });
  const parts = [108, 109, 110, 111, 112].map((t) => [t, [0, 1, 2, 3, 4, 5, 6].filter((p) => SW.isPartShielded({ templateIndex: t }, p))]);
  const groups = [null, 109, 110, 111, 112, 113].map((t) => [t, SW.shieldAnimationGroup(t == null ? null : { templateIndex: t })]);
  return { picks, names, parts, groups };
}

const SETTINGS = {
  plain: { Enabled: true },
  modules: {
    Enabled: true, 'Shield.Speed': 0.4, 'Shield.WhenSheathed': 1, 'Shield.WhenAttacking': 2, 'Shield.WhenCasting': 1,
    'Shield.ConditionThresholdUpper': 60, 'Shield.ConditionThresholdLower': 30, 'Modules.Bob': true, 'Modules.Inertia': true,
    'Modules.Recoil': true, 'Bob.Length': 70, 'Bob.Offset': 0.3, 'Bob.Shape': 1, 'Bob.BobWhileIdle': true,
    'Recoil.Condition': 3, 'Recoil.Offset': true, 'Compatibility.TextureScaleFactor': 2,
  },
  animated: {
    Enabled: true, 'Modules.Animation': true, 'Animation.Speed': 0.6, 'Shield.WhenSheathed': 1, 'Shield.WhenAttacking': 1,
    'Shield.WhenCasting': 0, 'Modules.Recoil': true, 'Recoil.Condition': 5, 'Modules.Step': true, 'Step.Length': 2,
    'Shield.LockAspectRatio': true, 'Shield.ConditionThresholdUpper': 50, 'Shield.ConditionThresholdLower': 20,
  },
  hidden: { Enabled: true, 'Shield.WhenSheathed': 0, 'Shield.WhenAttacking': 0, 'Shield.WhenCasting': 3, 'Modules.Recoil': true, 'Recoil.Condition': 0 },
};

/** A frame script: what each frame hands the widget, and the events laid on it. */
function script(n, f) {
  return Array.from({ length: n }, (_, i) => f(i));
}
function shieldTrace(name, settingsObj, leftHanded, frames) {
  const w = SW.createShieldWidget({
    settings: () => SW.readShieldWidgetSettings(() => settingsObj),
    textures: { size: (i) => (i >= 0 && i < 600 ? { width: 60 + (i % 7), height: 50 + (i % 5) } : null) },
    audio: { playOneShot: (clip, v, p) => sounds.push(clip) },
    rolls: rollsOf(),
    handedness: () => leftHanded,
  });
  let sounds = [];
  const out = [];
  for (const fr of frames) {
    sounds = [];
    if (fr.thirdPerson != null) w.setThirdPerson(fr.thirdPerson);
    if (fr.off) w.offFrame();
    w.lateUpdate(fr.ctx);
    if (fr.hit) w.onAttackDamageCalculated(fr.hit);
    const drawRect = w.drawRect();
    w.endOfFrame();
    out.push({
      textureIndex: w.textureIndex, frame: w.frame, animating: w.animating, recoiling: w.recoiling,
      rect: w.rect, target: w.target, drawRect, position: w.position, scale: w.scale, sounds,
    });
  }
  return { name, settings: settingsObj, derived: SW.readShieldWidgetSettings(() => settingsObj), leftHanded, frames, out };
}
const entity = { stats: { speed: 64 } };
const item = (t, m, c, extra = {}) => ({ isShield: true, templateIndex: t, nativeMaterialValue: m, conditionPercentage: c, ...extra });
function shieldTraces() {
  const motor = (i) => ({
    speed: 4 + (i % 3), baseSpeed: 5.2, isGrounded: i % 17 !== 5, isCrouching: i % 23 === 7, isRiding: false,
    isStandingStill: i % 11 === 0, moveDirectionLocal: [Math.sin(i) * 6, (i % 17 === 5 ? 3 : 0), Math.cos(i * 0.7) * 8],
  });
  const look = (i) => ({ x: Math.sin(i * 0.3) * 0.4, y: Math.cos(i * 0.2) * 0.2, cursorActive: false, swingAction: i % 29 === 3 });
  const base = (i, o = {}) => ({
    dt: 1 / 60 + (i % 4) * 0.004, time: i / 60, screenRect: { x: 0, y: 0, width: 1280, height: 800 }, largeHudHeight: 0,
    item: item(111, 516, 80), attacking: false, sheathed: false, castingAnim: false, hasReadySpell: false,
    equipCountdownLeftHand: 0, isClimbing: false, isPaused: false, loadInProgress: false, entity, motor: motor(i), look: look(i), ...o,
  });
  const phases = (i) => ({
    attacking: (i >= 30 && i < 42) || (i >= 120 && i < 126),
    sheathed: i >= 60 && i < 90,
    castingAnim: i >= 95 && i < 110,
    largeHudHeight: i >= 140 ? 37.6 : 0,
    screenRect: i >= 150 ? { x: 10, y: 0, width: 960, height: 600 } : { x: 0, y: 0, width: 1280, height: 800 },
  });
  const hits = (i) =>
    i === 20 ? { targetIsPlayer: true, bodyPart: 2, damage: 7, item: item(111, 516, 55) }
      : i === 45 ? { targetIsPlayer: true, bodyPart: 0, damage: 0, item: item(111, 516, 25) }
        : i === 100 ? { targetIsPlayer: true, bodyPart: 5, damage: 12, item: item(111, 516, 15) }
          : i === 160 ? { targetIsPlayer: true, bodyPart: 4, damage: 3, item: item(111, 516, 15) } : null;
  const swap = (i) => (i >= 170 && i < 175 ? null : i >= 175 ? item(112, 512, 90) : item(111, 516, 80));
  const frames = (n) => script(n, (i) => ({ ctx: base(i, { ...phases(i), item: swap(i) }), hit: hits(i), thirdPerson: i === 80 ? true : i === 85 ? false : null, off: i === 130 }));
  return [
    shieldTrace('plain', SETTINGS.plain, false, frames(200)),
    shieldTrace('modules', SETTINGS.modules, false, frames(200)),
    shieldTrace('modules-left', SETTINGS.modules, true, frames(200)),
    shieldTrace('animated', SETTINGS.animated, false, frames(200)),
    shieldTrace('animated-left', SETTINGS.animated, true, frames(200)),
    shieldTrace('hidden', SETTINGS.hidden, false, frames(200)),
    shieldTrace('climb-pause', SETTINGS.modules, false, script(40, (i) => ({ ctx: base(i, { isClimbing: i >= 10 && i < 20, isPaused: i === 25, equipCountdownLeftHand: i >= 30 && i < 33 ? 0.2 : 0, entity: i === 35 ? null : entity }) }))),
  ];
}

// ---- the rigs --------------------------------------------------------------------------------------------------------

const skeletonOf = () => buildSkeleton(parseNif(new Uint8Array(readFileSync(new URL(`../../../${RETAIL}`, import.meta.url)))));
/** A pose with some bones turned off their rest, so a solve starts from a clip's shape. */
function turnedPose(skeleton, seed) {
  const pose = new Map();
  let k = seed;
  for (const [ref, node] of skeleton.nodes) {
    k = (k * 1103515245 + 12345) % 2147483648;
    if (k % 3) continue;
    const ang = ((k % 1000) / 1000 - 0.5) * 0.8;
    const axis = [Math.sin(k), Math.cos(k * 0.5), 0.3];
    const l = Math.hypot(...axis);
    pose.set(ref, { rotation: mat(CR.rotAxisAngle(axis.map((v) => v / l), ang), node.rest.rotation), translation: [...node.rest.translation], scale: node.rest.scale ?? 1 });
  }
  return pose;
}
function mat(a, b) {
  const o = new Float32Array(9);
  for (let r = 0; r < 3; r++) for (let c = 0; c < 3; c++) o[r * 3 + c] = a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
  return o;
}

function climbCases(skeleton) {
  const at = (pose, name) => skeletonSpaceMatrices(skeleton, pose, GRAPH_ROOT).get(skeleton.byName.get(name)).t;
  const out = [];
  for (const seed of [0, 7, 19]) {
    const start = seed ? turnedPose(skeleton, seed) : new Map();
    const hl = at(start, 'bip01 l hand'), hr = at(start, 'bip01 r hand'), head = at(start, 'bip01 head'), fl = at(start, 'bip01 l foot');
    const reqs = [
      { w: 1, hands: { L: { at: [hl[0] - 5, hl[1] + 30, hl[2] + 60], fingers: [0, 0.3, 1], palm: [0, 1, 0], curl: 0.8, shrug: 0.5, pole: [-1, -0.5, -0.3] }, R: { at: [hr[0] + 4, hr[1] + 25, hr[2] + 55], fingers: [0, 0.2, 1], palm: [0, 1, 0], curl: 0.6, w: 0.8 } }, fit: { up: 12, down: 20 }, look: { at: [head[0] + 30, head[1] + 80, head[2] + 10] } },
      { w: 0.7, offset: [0, 6, -2], swing: { pitch: 0.2, roll: -0.1 }, lean: { pitch: 0.3, roll: 0.05 }, hands: { L: { at: [hl[0], hl[1] + 40, hl[2] + 70] }, R: { at: [hr[0], hr[1] + 40, hr[2] + 70], releaseAtReach: true, reachAt: [hr[0], hr[1] + 50, hr[2] + 80] } }, feet: { L: { at: [fl[0], fl[1] + 20, fl[2] + 25], toe: [0, 0, 1], pole: [0, 1, 0] }, R: { at: [fl[0] + 25, fl[1] + 18, fl[2] + 10], hang: 0.8 } } },
      { w: 1, hands: { R: { ray: { from: [head[0], head[1], head[2]], dir: [0.2, 0.95, -0.24] }, fingers: [0, 1, 0], palm: [-1, 0, 0] } }, look: { at: [head[0] - 200, head[1] - 10, head[2]], w: 0.5 } },
      { w: 0 },
    ];
    for (const req of reqs) {
      const pose = new Map(start);
      const res = CR.applyClimbRig(skeleton, pose, GRAPH_ROOT, skeletonSpaceMatrices, req);
      out.push({ seed, start: poseJson(skeleton, start), req, res, pose: poseJson(skeleton, pose) });
    }
  }
  return out;
}

function climbMaps() {
  const wq = {
    w: 0.8, offset: [0.1, 0.05, -0.2], fit: { up: 0.3 }, swing: { pitch: 0.1, roll: 0 }, lean: { pitch: 0.2, roll: 0.1 },
    hands: { L: { at: [1.2, 2.1, 3.4], fingers: [0, 1, 0.2], palm: [0, 0, 1], w: 1, curl: 0.5, shrug: 0.3, releaseAtReach: true }, R: { at: [1.6, 2.0, 3.1], w: 0.5, pole: [1, 0, 0] } },
    feet: { L: { at: [1.3, 0.3, 3.0], toe: [0, 0.2, 1], w: 1, hang: 0.5 }, R: null },
    look: { at: [1.4, 2.6, 4.2], w: 0.7 },
  };
  const third = [0, 0.7, -2.1].map((yaw) => ({ yaw, out: CR.climbRequestToRig(wq, { feet: [1, 0, 2.5], yaw, unitsPerMetre: 70.4, weight: 1.05, height: 0.97 }) }));
  const first = [
    { eye: [1.4, 1.6, 2.4], yaw: 0.3, pitch: 0.2, fov: 1.2, lensFov: 0.9, lensPitch: -0.1, rigEye: [0, 5, 120], unitsPerMetre: 70 },
    { eye: [1.4, 1.6, 2.4], yaw: 2.9, pitch: -0.4, fov: 1.2, lensFov: 0.9, lensPitch: 0, rigEye: [0, 5, 120], unitsPerMetre: 0 },
  ].map((o) => ({ o, out: CR.climbRequestToFirstPerson(wq, o) }));
  return { wq, third, first };
}

function mirrorCases(skeleton, nif) {
  const out = [];
  const binds = MR.mirrorBindSources({ nif });
  const bindJson = binds.map((m) => [...m].map(([ref, a]) => ({ ref, a: arr(a.a), t: arr(a.t) })));
  const eye = skeleton.byName.get('bip01 head');
  const strikeA = turnedPose(skeleton, 3), strikeB = turnedPose(skeleton, 11);
  for (const seed of [0, 5]) {
    const start = seed ? turnedPose(skeleton, seed) : new Map();
    const other = turnedPose(skeleton, 23);
    const reqs = [
      { name: 'full', req: { full: true } },
      { name: 'limbR-mirror', req: { limbs: { R: { pose: null, side: 'L', mirror: true } } } },
      { name: 'limbL-copy-other', req: { limbs: { L: { pose: 'other', side: 'L', mirror: false } } } },
      { name: 'limbL-from-other-mirror', req: { limbs: { L: { pose: 'other', side: 'R', mirror: true } } } },
      { name: 'plane', req: { limbs: { L: { pose: null, side: 'R', mirror: true } }, plane: { ref: eye, dx: 1.5, binds: 'binds' } } },
      { name: 'plane-nobinds', req: { limbs: { L: { pose: null, side: 'R', mirror: true } }, plane: { ref: eye, dx: 0 } } },
      { name: 'dip-spread', req: { full: true, dip: { L: 0.3, R: 0.1 }, spread: 0.12 } },
      { name: 'spread-only', req: { spread: 0.2 } },
      { name: 'nothing', req: {} },
    ];
    for (const { name, req } of reqs) {
      const pose = new Map(start);
      const r = { ...req };
      if (r.limbs) r.limbs = Object.fromEntries(Object.entries(r.limbs).map(([s, l]) => [s, { ...l, pose: l.pose === 'other' ? other : null }]));
      if (r.plane?.binds) r.plane = { ...r.plane, binds };
      const wrote = MR.applyMirrorRig(skeleton, pose, GRAPH_ROOT, skeletonSpaceMatrices, r);
      out.push({ seed, name, req, start: poseJson(skeleton, start), other: poseJson(skeleton, other), wrote, pose: poseJson(skeleton, pose) });
    }
  }
  // the carry: a composition changing under a key, eased over frames
  const st = {};
  const carry = [];
  const steps = [
    { key: 'a', req: {} }, { key: 'b', req: { full: true } }, { key: 'b', req: { full: true } }, { key: 'b', req: { full: true } },
    { key: 'c', req: { dip: { L: 0.4, R: 0 } } }, { key: 'c', req: { dip: { L: 0.4, R: 0 } } }, { key: 'd', req: {} }, { key: 'd', req: {} },
    { key: 'd', req: {} }, { key: 'e', req: {} },
  ];
  const start = turnedPose(skeleton, 31);
  for (const s of steps) {
    const pose = new Map(start);
    const wrote = MR.applyMirrorRig(skeleton, pose, GRAPH_ROOT, skeletonSpaceMatrices, { ...s.req, carry: { key: s.key, dt: 0.05, tau: 0.06, state: st } });
    carry.push({ key: s.key, req: s.req, wrote, k: st.k, pose: poseJson(skeleton, pose) });
  }
  const side = MR.strikingSide(skeleton, GRAPH_ROOT, skeletonSpaceMatrices, strikeA, strikeB);
  const add = MR.offWeaponBoneAddon(skeleton, GRAPH_ROOT, skeletonSpaceMatrices, nif);
  const addRest = MR.offWeaponBoneAddon(skeleton, GRAPH_ROOT, skeletonSpaceMatrices, null);
  const addJson = (a) => a && { parent: a.records[0].name, name: a.records[1].name, ...entryJson(-1, a.records[1]) };
  const names = ['Bip01 L Hand', 'bip01 r upperarm', 'Weapon Bone', 'weapon bone left', 'Left Upper Arm', 'Bip01 L Finger01', 'shield bone', 'rl', 'l.r', 'left_hand', 'Bip01'].map((n) => [n, MR.counterpartName(n)]);
  return { cases: out, binds: bindJson, carry, carryStart: poseJson(skeleton, start), striking: { a: poseJson(skeleton, strikeA), b: poseJson(skeleton, strikeB), side }, addon: addJson(add), addonRest: addJson(addRest), names };
}

// ---- the two hands' law, the gun's frame -----------------------------------------------------------------------------

function handsLaw() {
  const states = ['Idle', 'StrikeDown', 'StrikeDownLeft', 'StrikeLeft', 'StrikeRight', 'StrikeDownRight', 'StrikeUp'];
  const painted = (s) => HL.MELEE_PAINTED_ARM[['Idle', 'StrikeDown', 'StrikeDownLeft', 'StrikeLeft', 'StrikeRight', 'StrikeDownRight', 'StrikeUp'].indexOf(s)] ?? 'R';
  const pictures = [];
  for (const hand of ['R', 'L']) for (const lh of [false, true]) for (const s of states) {
    pictures.push([hand, lh, s, HL.strikePicture(hand, s, { leftHanded: lh, painted }), HL.strikePicture(hand, s, { leftHanded: lh })]);
  }
  const eases = [];
  for (const [g, o, dt] of [[0, true, 0.016], [0.5, false, 0.033], [1, false, 0.1], [0.2, true, 0]]) eases.push([g, o, dt, HL.guardStep(g, o, dt)]);
  const offsets = [];
  for (const g of [0, 0.4, 1]) for (const side of ['left', 'right']) for (const hand of ['R', 'L']) for (const height of [null, 86.5])
    offsets.push([g, side, hand, height, HL.guardOffset(g, side, { time: 1.37, bounce: 0.6, hand, height })]);
  const follow = [];
  let p = 0.2;
  for (let i = 0; i < 40; i++) {
    const bob = i % 13 === 7 ? Math.PI : i % 9 === 4 ? null : 0.3 + i * 0.21;
    const np = HL.runPhaseFollow(p, bob == null ? null : HL.runPhaseOfBob(bob), 5.3, 1 / 60, i === 0);
    follow.push([p, bob, np]);
    p = np;
  }
  const pumps = [];
  for (let ph = -3; ph < 7; ph += 0.37) for (const hand of ['R', 'L']) pumps.push([ph, hand, HL.pumpOf(ph, hand)]);
  const weights = [];
  let w = 0;
  for (let i = 0; i < 60; i++) {
    const wanted = i < 30, punching = i === 20;
    w = HL.runWeightStep(w, wanted, punching, 1 / 50);
    weights.push([wanted, punching, w]);
  }
  const rects = [[{ x: 10, y: 20, w: 100, h: 50 }, 640, 0], [{ x: 500, y: 0, w: 90, h: 70 }, 640, 32]].map(([r, wd, x0]) => [r, wd, x0, HL.mirrorRect(r, wd, x0)]);
  return { pictures, eases, offsets, follow, pumps, weights, rects };
}

function gun() {
  const s = GV.gunWidgetSettings({ 'Modules.Bob': true, 'Modules.Offset': true, 'Bob.BobWhileIdle': true });
  const rig = GV.createGunRig();
  const frames = [];
  const motions = [
    GV.gunMotion({ walking: true, liveSpeed: 62 }),
    GV.gunMotion({ walking: true, running: true, liveSpeed: 62, strafe: 1 }),
    GV.gunMotion({ crouching: true, walking: true, liveSpeed: 40, strafe: -1 }),
    GV.gunMotion({ liveSpeed: 50, vertical: 2.5 }),
    GV.gunMotion({ liveSpeed: 80 }),
  ];
  for (let i = 0; i < 90; i++) {
    const motion = motions[Math.floor(i / 18)];
    GV.gunRigStep(rig, s, 1 / 60, { screenRect: { width: 1280, height: 800 }, motion, look: [Math.sin(i * 0.2) * 0.3, 0.1], idle: i % 30 < 25, shown: !(i >= 40 && i < 55), liveSpeed: 62 });
    const kick = { x: (i % 7) - 3, y: -(i % 5) };
    const anchor = { x: 12, y: 6, w: 140, h: 90 }, union = { x: 0, y: 0, w: 160, h: 98 };
    frames.push({
      rig: { position: rig.position, scale: rig.scale, offset: rig.offset, time: rig.time },
      rects: [false, true].map((flip) => GV.gunFrameRect({ canvasW: 1280, canvasH: 800, anchor, union, rig, kick, flip, widthPct: 0.44, align: 2, offset: 0.085, raise: -11 })),
    });
  }
  const settings = {
    offset: s.offset, bob: s.bob, inertia: s.inertia, offsetSpeed: s.offsetSpeed, bobShape: s.bobShape, moveSmoothSpeed: s.moveSmoothSpeed,
    bobWhileIdle: s.bobWhileIdle, bobLength: s.bobLength, bobSizeXMod: s.bobSizeXMod, bobSizeYMod: s.bobSizeYMod, bobOffset: s.bobOffset,
    bobSmoothSpeed: s.bobSmoothSpeed, inertiaScale: s.inertiaScale, inertiaSpeed: s.inertiaSpeed, inertiaForwardScale: s.inertiaForwardScale,
    inertiaForwardSpeed: s.inertiaForwardSpeed,
  };
  const places = [];
  for (const align of [0, 1, 2]) for (const flip of [false, true]) places.push([align, flip, placeSprite({ canvasW: 1024, canvasH: 768, frameW: 160, frameH: 98, widthPct: 0.44, align, offset: 0.05, flip, offsetHeight: -12 })]);
  const unions = [unionDrawRect({ x: 600, y: 400, w: 280, h: 180 }, { x: 12, y: 6, w: 140, h: 90 }, { x: 0, y: 0, w: 160, h: 98 })];
  return { settings, motions, frames, places, unions, hiddenTarget: [0, 0.55] };
}

const settingsJson = (s) => ({
  offset: s.offset, bob: s.bob, inertia: s.inertia, offsetSpeed: s.offsetSpeed, bobShape: s.bobShape, moveSmoothSpeed: s.moveSmoothSpeed,
  bobWhileIdle: s.bobWhileIdle, bobLength: s.bobLength, bobSizeXMod: s.bobSizeXMod, bobSizeYMod: s.bobSizeYMod, bobOffset: s.bobOffset,
  bobSmoothSpeed: s.bobSmoothSpeed, inertiaScale: s.inertiaScale, inertiaSpeed: s.inertiaSpeed, inertiaForwardScale: s.inertiaForwardScale,
  inertiaForwardSpeed: s.inertiaForwardSpeed,
});

/** The pistols' lane over a scripted pair: shots, a reload, a sheathe, the second pistol put away. */
function pistols() {
  const lane = createPistolLane();
  const pair = { R: { state: 'Idle', frame: 0, shots: 0, cooledMs: 0 }, L: { state: 'Idle', frame: 0, shots: 0, cooledMs: 0 }, order: ['L', 'R'], lead: 'R', last: null, inPair: false };
  let drawn = ['R', 'L'];
  pair.hands = () => drawn;
  const art = { anchor: { x: 20, y: 10, w: 120, h: 80 }, unionBox: { x: 0, y: 0, w: 160, h: 98 }, pose: { widthPct: 0.5, offset: 0.02, raise: -60 } };
  const frames = [];
  for (let i = 0; i < 120; i++) {
    const fire = (h, at) => {
      const t = i - at;
      if (t === 0) { pair[h].shots++; pair.last = h; }
      if (t >= 0 && t < 6) { pair[h].state = 'Firing'; pair[h].frame = t; }
      else if (t >= 6 && t < 30) { pair[h].state = 'Cooling'; pair[h].cooledMs = (t - 6) * 60; pair[h].frame = 0; }
      else if (t === 30) { pair[h].state = 'Idle'; pair[h].cooledMs = 0; }
    };
    fire('R', 5); fire('L', 12); fire('R', 50);
    if (i === 90) drawn = ['R'];
    const sheathed = i >= 100;
    const fired = lane.fired(pair, PISTOLET_FEEL);
    lane.step(1 / 60, pair, { feel: PISTOLET_FEEL, frame: { width: 1280, height: 800, motion: GV.gunMotion({ walking: i % 40 < 20, liveSpeed: 55 }), look: [0.1, -0.05] }, leftHanded: i >= 70 && i < 80, sheathed, liveSpeed: 55, lowered: (h) => i >= 60 && i < 65 && h === 'L' });
    const voice = [];
    lane.voice(pair, PISTOLET_FEEL, (clip, v) => voice.push([clip, v]));
    frames.push({
      machines: { R: { ...pair.R }, L: { ...pair.L } }, drawn: [...drawn], last: pair.last, leftHanded: i >= 70 && i < 80, sheathed, fired, voice,
      hands: ['R', 'L'].map((h) => ({ guard: lane.hands[h].guard, kick: lane.hands[h].kick, frame: lane.hands[h].frame, firing: lane.hands[h].firing, offset: lane.hands[h].rig.offset, position: lane.hands[h].rig.position, scale: lane.hands[h].rig.scale })),
      rects: ['R', 'L'].map((h) => lane.rect(pair, h, art, { width: 1280, height: 800 }, i >= 70 && i < 80)),
      order: lane.order(pair), glow: lane.glow(pair), brightest: lane.brightest(pair), sliding: lane.sliding(pair, PISTOLET_FEEL),
    });
  }
  return { settings: settingsJson(pistolWidgetSettings(PISTOL_PANEL)), art, frames };
}

/** The guns' own art: both strips in all three looks, every frame hashed. */
function gunArt() {
  const strip = (f) => decodePng(new Uint8Array(readFileSync(new URL(`../../../public/art/${f}`, import.meta.url))));
  const pack = (set) => set && { frames: set.frames.map((f) => ({ w: f.width, h: f.height, hash: fnv(f.data) })), anchor: set.anchor, union: set.union, muzzle: set.muzzle, lean: set.lean ?? null };
  const looks = [{}, { gilded: true }, { magic: true }];
  const tl = strip('thunderlock-frames.png'), pl = strip('pistol-frames.png');
  return {
    thunderlock: looks.map((o) => pack(thunderlockFrames(tl, o))),
    pistolet: looks.map((o) => pack(bledFrames(pl, o))),
  };
}

export default function heldrigs() {
  const nif = parseNif(new Uint8Array(readFileSync(new URL(`../../../${RETAIL}`, import.meta.url))));
  const skeleton = skeletonOf();
  return {
    liveSpeed: liveStat(entity, 'speed'),
    shield: { tables: shieldTables(), traces: shieldTraces() },
    climb: { cases: climbCases(skeleton), maps: climbMaps() },
    mirror: mirrorCases(skeleton, nif),
    hands: handsLaw(),
    gun: gun(),
    pistols: pistols(),
    art: gunArt(),
  };
}

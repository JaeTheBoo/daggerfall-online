// The first-person hands' last drawn parts, against the JS: src/combat/climbHands.js (the fists on the wall and the
// reaching arm, driven over a scripted climb), src/combat/gun/pistolStance.js (posed on retail's vendored skeleton,
// vendor/weapon-sheathing/.../xbase_anim_sh.nif), src/combat/weapon/weaponWidgetAssets.js and
// src/combat/shieldWidgetAssets.js (names, files, sizes). Read by crates/dfo-fpview/tests/guns2.rs. No game data: every
// input is made here or read from the repository's own vendored files. NaN is written as null.
import { readFileSync } from 'node:fs';
import * as CH from '../../../src/combat/climbHands.js';
import * as PS from '../../../src/combat/gun/pistolStance.js';
import * as CR from '../../../src/combat/climbRig.js';
import * as WA from '../../../src/combat/weapon/weaponWidgetAssets.js';
import * as SA from '../../../src/combat/shieldWidgetAssets.js';
import { pistolWidgetSettings, PISTOL_PANEL } from '../../../src/combat/gun/pistolViewmodel.js';
import { worldRectPx } from '../../../src/player/tapRay.js';
import { parseNif } from '../../../src/formats/morrowind/mwNifFile.js';
import { buildSkeleton, skeletonSpaceMatrices, GRAPH_ROOT } from '../../../src/formats/morrowind/mwSkin.js';

const RETAIL = 'vendor/weapon-sheathing/Data Files/Animations/xbase_anim/xbase_anim_sh.nif';
const arr = (a) => Array.from(a, Number);

// ---- the climbing hands --------------------------------------------------------------------------------------------

const sprite = (s) => s && { side: s.side, x: s.x, y: s.y, w: s.w, h: s.h, flip: s.flip };

/** A scripted climb: each frame `{ dt, climb, view }` and the law's answer. A move is one object for its frames (the
 *  law tells a new move by its identity); `id` names it for the Rust side. */
function climbScript() {
  const frames = [];
  let id = 0;
  const N = [0, 0, 1],
    N2 = [0.6, 0, 0.8];
  let p = [0, 1, 0];
  const push = (dt, climb, view) => frames.push({ dt, climb, view });
  // the hang: shimmy right, still (sway), the grip failing, the view turning off the wall and back past straight back
  for (let i = 0; i < 160; i++) {
    if (i < 50) p = [p[0] + 0.012, p[1], p[2]];
    else if (i > 110 && i < 130) p = [p[0] - 0.02, p[1], p[2]];
    const yaw = Math.PI + (i < 60 ? 0 : i < 90 ? (i - 60) * 0.05 : i < 100 ? 3.2 : -(i - 100) * 0.03);
    push(i === 70 ? 0.3 : i === 71 ? NaN : 1 / 60, { mode: 'hang', normal: N, track: [...p], lipY: i === 120 ? 2.5 : 2, grip: Math.max(0, 1 - i / 120), yaw: Math.PI }, { yaw, pitch: i > 130 ? -(i - 130) * 0.05 : 0.1 });
  }
  // the free climb: up, then a diagonal, then back down (the way turns), on a turned wall
  for (let i = 0; i < 140; i++) {
    p = i < 50 ? [p[0], p[1] + 0.01, p[2]] : i < 100 ? [p[0] + 0.006, p[1] + 0.006, p[2] - 0.0045] : [p[0], p[1] - 0.012, p[2]];
    push(1 / 60, { mode: 'climb', normal: N2, feet: [...p], grip: 0.6 }, { yaw: Math.atan2(-0.6, -0.8) + Math.sin(i / 9) * 0.6, pitch: Math.cos(i / 11) * 0.5 });
  }
  // every move, each from where the hands were and once from below
  const moves = [
    { kind: 'catch', speed: 3 },
    { kind: 'reach' },
    { kind: 'leap', from: [0, 1, 0], to: [0.4, 1.5, 0], dur: 0.5 },
    { kind: 'leap', from: [0, 1, 0], to: [0, 2, 0], dur: 0.4 },
    { kind: 'mantle', from: [0, 1, 0], to: [0, 2.2, 0.5], split: 0.4 },
    { kind: 'mantle', from: [0, 1, 0], to: [0, 1.4, 0.5], exit: true },
    { kind: 'vault' },
    { kind: 'lower' },
    { kind: 'corner', from: [0, 1, 0], to: [-0.5, 1, 0.5] },
    { kind: 'corner', from: [0, 1, 0], up: [0.3, 1, 0], to: [0.3, 1, 0.4] },
    { kind: 'wallrun', from: [0, 1, 0] },
    { kind: 'catch', hang: { normal: N2 } },
  ];
  for (const [k, m0] of moves.entries()) {
    const m = { ...m0, id: ++id };
    for (let i = 0; i <= 24; i++) {
      m.t = i / 24;
      const feet = [0, 1 + i * 0.05, 0];
      const climb = { mode: k === 11 ? null : 'hang', move: m, normal: k === 11 ? undefined : N, feet, yaw: k % 2 ? undefined : Math.PI };
      push(1 / 60, JSON.parse(JSON.stringify(climb)), { yaw: Math.PI + 0.2, pitch: -0.1 });
      frames[frames.length - 1].live = climb;
    }
    // a frame between moves off the wall, every third (the next move then comes from below)
    if (k % 3 === 2) for (let i = 0; i < 40; i++) push(1 / 60, null, { yaw: 0, pitch: 0 });
  }
  // DFU's own climb draws none; then off the wall
  for (let i = 0; i < 10; i++) push(1 / 60, { classic: true, mode: 'climb', normal: N }, {});
  for (let i = 0; i < 40; i++) push(1 / 60, null, {});
  return frames;
}

function climbHands() {
  const law = new CH.ClimbHands();
  const frames = climbScript();
  const out = [];
  for (const f of frames) {
    if (f.live) f.live.move.t = f.climb.move.t; // the move is one object over its frames: its clock as recorded
    const o = law.update(f.dt, f.live ?? f.climb, f.view);
    out.push({ dt: Number.isFinite(f.dt) ? f.dt : null, climb: f.climb, view: f.view, present: o.present, grips: o.grips.map(sprite), reach: sprite(o.reach) });
  }
  // the lenses: DFU's, a docked HUD's strip, a pillarbox, and points pinned through them
  const lenses = [];
  for (const [canvas, opts] of [
    [{ width: 1280, height: 800 }, { fov: (65 * Math.PI) / 180 }],
    [{ width: 1280, height: 800 }, { fov: 1.2, viewport: { x: 0, y: 0, w: 1, h: 0.85 }, offsetHeight: 40 }],
    [{ width: 960, height: 720, uiRect: { x: 160, y: 0 }, canvas: { width: 1280, height: 720 } }, { fov: 1.0, aspect: 1.5 }],
    [{ width: 0, height: 800 }, { fov: 1 }],
  ]) {
    const real = canvas.canvas ?? canvas;
    lenses.push({ size: [canvas.width, canvas.height], at: [canvas.uiRect?.x ?? 0, canvas.uiRect?.y ?? 0], world: worldRectPx(opts.viewport ?? null, real.width, real.height), fov: opts.fov, aspect: opts.aspect ?? null, offsetHeight: opts.offsetHeight ?? 0, lens: CH.climbLens(canvas, opts) });
  }
  const pins = [];
  for (const lens of [CH.DESIGN_LENS, lenses[1].lens])
    for (const [x, y] of [[67, 168], [253, 168], [160, 100], [10, 190], [310, 5]])
      for (const turn of [0, 0.3, -0.7, 1.4, 2.5])
        for (const pitch of [0, 0.4, -0.9, 1.5]) pins.push({ x, y, lens, turn, pitch, at: CH.pinToView(x, y, lens, turn, pitch) });
  return { frames: out, design: CH.DESIGN_LENS, lenses, pins };
}

// ---- the pistol's stances ------------------------------------------------------------------------------------------

const entryJson = (ref, e) => ({ ref, rotation: arr(e.rotation), translation: arr(e.translation), scale: e.scale ?? 1 });
const poseJson = (skeleton, pose) => [...skeleton.nodes.keys()].filter((r) => pose.has(r)).map((r) => entryJson(r, pose.get(r)));
function mat(a, b) {
  const o = new Float32Array(9);
  for (let r = 0; r < 3; r++) for (let c = 0; c < 3; c++) o[r * 3 + c] = a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
  return o;
}
/** heldrigs.mjs turnedPose: some bones turned off their rest. */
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
const limbJson = (h) => h && { at: h.at, fingers: h.fingers, palm: h.palm, pole: h.pole, curl: h.curl, shrug: h.shrug, w: h.w ?? null };

function pistols() {
  const skeleton = buildSkeleton(parseNif(new Uint8Array(readFileSync(new URL(`../../../${RETAIL}`, import.meta.url)))));
  const head = skeleton.byName.get('bip01 head');
  const att = { a: new Float32Array([0, -1, 0, 1, 0, 0, 0, 0, 1].map((v) => v * 1.1)), t: [2, -3, 5] };
  const optsList = [
    { ready: 0 },
    { ready: 1 },
    { ready: 0.4, attitude: att },
    { view: 'first', eyeRef: head, ready: 0.7 },
    { view: 'first', eyeRef: head, ready: 0, attitude: att, w: 0.5 },
    { view: 'first', ready: 1 },
    { only: 'R', ready: 0.5 },
    { only: 'R', free: 0.3, ready: 1 },
    { only: 'R', free: 0 },
    { pair: true },
    { only: 'L' },
    { w: 0 },
  ];
  const out = [];
  for (const seed of [0, 5, 17]) {
    const start = seed ? turnedPose(skeleton, seed) : new Map();
    for (const o of optsList) {
      const mats = skeletonSpaceMatrices(skeleton, start, GRAPH_ROOT);
      const req = PS.pistolStanceRequest(skeleton, mats, o);
      const pose = new Map(start);
      const res = PS.applyPistolStance(skeleton, pose, GRAPH_ROOT, skeletonSpaceMatrices, o);
      out.push({
        seed,
        start: poseJson(skeleton, start),
        opts: { ...o, attitude: o.attitude ? { a: arr(o.attitude.a), t: o.attitude.t } : null },
        req: req && { w: req.w, L: limbJson(req.hands.L), R: limbJson(req.hands.R) },
        res,
        pose: poseJson(skeleton, pose),
      });
    }
  }
  return out;
}

// ---- the widgets' pictures -----------------------------------------------------------------------------------------

function widgets() {
  const names = [];
  for (const file of ['WEAPON04.CIF', 'WEAPON12.CIF', 'WEAPON09.CIF'])
    for (const [r, f] of [[0, 0], [3, 4], [12, 1]])
      for (const m of [null, -1, 0, 4, 9])
        for (const ds of [true, false]) names.push([file, r, f, m, ds, WA.widgetTextureName(file, r, f, m, ds), WA.widgetMetalName(m)]);
  const stored = [
    'dfmod/weapon widget.dfmod', 'dfmod/WeaponWidget.dfmod', 'dfmod/weapon_x_widget.dfmod', 'dfmod/weapon-xx-widget.dfmod',
    'dfmod/seasons of the iliac bay.dfmod', 'weapon widget.dfmod', 'loose/w_WEAPON04.CIF_0-1.png', 'WEAPON04.png',
    'x/_weapo.png', 'x/ww_weapon.png', 'x/a_weapon.png', 'x/wweapon.png', 'W_Weapon.PNG', 'x/weapon.jpg',
  ];
  WA.setWeaponWidgetSources(stored, () => null);
  const kept = stored.filter((n) => {
    WA.setWeaponWidgetSources([n], () => null);
    return WA.weaponWidgetSourcesCount() === 1;
  });
  const shields = [];
  for (const i of [-1, 0, 1, 4, 5, 149, 150, 299, 300, 451, 599, 600]) shields.push([i, i >= 0 && i < 600 ? SA.shieldTextureFileName(i) : null, i >= 0 && i < 600 ? SA.shieldSpritePath(i) : null, SA.shieldWidgetSize(i)]);
  // every vendored sprite's real size against the table
  const files = [];
  for (let i = 0; i < 600; i++) {
    const b = readFileSync(new URL(`../../../${SA.shieldSpritePath(i)}`, import.meta.url));
    const img = { width: b.readUInt32BE(16), height: b.readUInt32BE(20) }; // the PNG's IHDR
    if (img.width !== SA.shieldWidgetSize(i).width || img.height !== SA.shieldWidgetSize(i).height) files.push([i, img.width, img.height]);
  }
  const pistolSettings = [null, { offset: false, bob: true }, { offset: true, bob: false }].map((sw) => ({ switches: sw, settings: pistolWidgetSettings(PISTOL_PANEL, sw) }));
  return { names, stored, kept, mods: [WA.WEAPON_WIDGET_MOD, SA.SHIELD_WIDGET_MOD], shields, archives: SA.SHIELD_ARCHIVES, sizeMisses: files, pistolSettings };
}

export default function guns2() {
  return { climb: climbHands(), pistols: pistols(), widgets: widgets() };
}

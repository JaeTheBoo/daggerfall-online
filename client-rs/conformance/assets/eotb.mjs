// Eye Of The Beholder and the Morrowind view (src/player/eyeOfTheBeholder/, src/player/mwView.js, mwCamera.js,
// src/systems/weaponSheathing.js): the billboard's tables, the sprite keys and offsets, the rider masks (hashed), the
// lantern, back shield and holster placements, the layered weapon drawn into synthetic canvases (hashed), both
// cameras driven through scripted frames, and the sheathing parts of the vendored _sh meshes.
// Read by crates/dfo-fpview/tests/eotb.rs. Nothing here reads ARENA2.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { fnv } from './_util.mjs';
import * as BB from '../../../src/player/eyeOfTheBeholder/eotbBillboard.js';
import * as SP from '../../../src/player/eyeOfTheBeholder/eotbSprite.js';
import { RIDER_MASKS } from '../../../src/player/eyeOfTheBeholder/eotbRiderMasks.js';
import * as LN from '../../../src/player/eyeOfTheBeholder/eotbLantern.js';
import * as BS from '../../../src/player/eyeOfTheBeholder/eotbBackShield.js';
import * as HO from '../../../src/player/eyeOfTheBeholder/eotbHolster.js';
import * as WS from '../../../src/systems/weaponSheathing.js';
import { parseNif } from '../../../src/formats/morrowind/mwNifFile.js';
import * as LW from '../../../src/player/eyeOfTheBeholder/layeredWeapon.js';
import { createEotbCamera, readCameraSettings, bodyVector, eyeBasis, eyeVector } from '../../../src/player/eyeOfTheBeholder/eotbCamera.js';
import { createMwCamera, createFocalOffset } from '../../../src/player/mwCamera.js';
import { seaZoomStep, seaZoomReach } from '../../../src/player/seaZoom.js';
import * as MV from '../../../src/player/mwView.js';

const repo = join(dirname(fileURLToPath(import.meta.url)), '../../..');
const num = (v) => (Number.isFinite(v) ? v : null);
const v3 = (a) => [num(a[0]), num(a[1]), num(a[2])];

/** A deterministic RGBA picture: a slanted blade with a wider hilt, row 0 the bottom. */
function bladePicture(w, h, slant, seed) {
  const c = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const along = y / h, mid = w / 2 + (along - 0.5) * slant * w;
      const half = along > 0.75 ? 4 : 1.5;
      if (Math.abs(x - mid) <= half) {
        const o = (y * w + x) * 4;
        c[o] = (x * 7 + seed) & 255; c[o + 1] = (y * 5 + seed * 3) & 255; c[o + 2] = (x * y + seed) & 255; c[o + 3] = 255;
      }
    }
  return { width: w, height: h, colors: c };
}

function billboard() {
  const tables = Object.keys(BB.STATE_TABLES).map((t) => ({
    t, base: BB.STATE_TABLES[t].base, frames: BB.frameCount(t),
    arch: [[0, 0, 0], [3, 2, 1], [5, 1, 2]].map(([a, b, c]) => BB.tableArchive(t, { onFoot: a, onHorse: b, lycanthropyType: c })),
    states: Array.from({ length: 10 }, (_, o) => { const s = BB.stateFor(t, o - 1); return s && [s.record, s.mirror, s.frames]; }),
    mirror: [0, 1, 2, 3].map((a) => Array.from({ length: 8 }, (_, o) => BB.mirrorFlips(a, t, o, 1 + (o % 2)))),
  }));
  const dirs = [[1, 0, 0], [0, 0, 1], [-1, 0, 0.3], [0.2, 0, -1], [0, 0, 0], [-0.7, 0, -0.7], [0.5, 0, 0.5]];
  const angles = [];
  for (const a of dirs) for (const b of dirs) angles.push([BB.signedAngleY(a, b), BB.orientationFor(a, b)]);
  const yaws = [];
  for (let o = -1; o < 9; o++) for (const d of dirs) yaws.push(num(BB.portrayedYaw(o, d)));
  const facing = [];
  for (let k = 0; k < 64; k++) {
    const s = { turnToView: k % 4, floating: !!(k & 4), animating: !!(k & 8), sheathed: !(k & 16), spellcasting: !!(k & 32), stopped: !!(k & 2), boatForward: k % 9 === 0 ? [0.3, 0, 0.9] : null };
    const mv = k % 3 === 0 ? null : dirs[k % dirs.length], last = k % 5 === 0 ? null : dirs[(k + 2) % dirs.length];
    facing.push({ s, mv, last, cam: dirs[(k + 4) % dirs.length], out: BB.facingFor(s, mv, last, dirs[(k + 4) % dirs.length]) });
  }
  const choose = [];
  for (let k = 0; k < 256; k++) {
    const s = { transformed: !!(k & 1), riding: !!(k & 2), stopped: !!(k & 4), sheathed: !!(k & 8), spellcasting: !!(k & 16), usingBow: !!(k & 32), moveSpeed: (k & 64) ? 12 : 6, readyStance: (k >> 6) % 3 };
    choose.push([s, BB.chooseTable(s)]);
  }
  const clocks = [];
  for (let k = 0; k < 16; k++) {
    clocks.push([BB.frameTime(!!(k & 1), 0.5 + k / 8), BB.speedMod({ running: !!(k & 1), crouching: !!(k & 2), sneaking: !!(k & 4) }),
      BB.isFootstepFrame(k, !!(k & 1)), BB.tableMoveSpeed(!!(k & 1), !!(k & 2), k * 1.3), BB.meleeAnimTickTime(0.3 + k / 10, 1 + (k % 6)),
      BB.meleeStrokeFrames(k % 7, k % 3), BB.forwardFrames(k % 6), BB.holdDrawFrames(k % 6), BB.mirrorRevertTime(k / 3, !!(k & 1))]);
  }
  const keys = ['transformed', 'riding', 'spellcasting', 'sheathed', 'ranged'];
  const toggles = [];
  for (let k = 0; k < 96; k++) {
    const now = Object.fromEntries(keys.map((n, i) => [n, !!((k * 7) >> i & 1)]));
    const prev = k % 3 === 0 ? null : Object.fromEntries(keys.map((n, i) => [n, !!((k * 13 + 5) >> i & 1)]));
    toggles.push({ now, prev, forced: k % 5 === 0, rows: BB.autoToggleRows(now, prev, { forced: k % 5 === 0 }) });
  }
  return { tables, angles, yaws, facing, choose, clocks, toggles, round: [-2.5, -1.5, -0.5, 0.5, 1.5, 2.5, 3.49, -3.51].map(BB.roundToInt) };
}

function sprite() {
  const looks = [{}, { onFoot: 3, onHorse: 2, lycanthropyType: 1, horse: 0 }, { onFoot: 7, onHorse: 4, lycanthropyType: 2, horse: 0 }];
  const fors = [];
  for (const t of Object.keys(BB.STATE_TABLES)) for (let o = 0; o < 8; o++) for (const [i, look] of looks.entries())
    fors.push({ t, o, f: (o + i) % 4, look: i, flip: !!(o & 1), s: SP.spriteFor(t, o, (o + i) % 4, look, { flip: !!(o & 1) }) });
  const offsets = [];
  for (const k of Object.keys(JSON.parse(readFileSync(join(repo, 'vendor/eye-of-the-beholder/spriteInfo.json'), 'utf8')).offsets).slice(0, 60))
    { const [a, r] = k.split('-')[0].split('_').map(Number); offsets.push([a, r, SP.spriteOffset(a, r)]); }
  for (const [a, r] of [[112374, 44], [112374, 45], [112374, 59], [112374, 60], [1, 1]]) offsets.push([a, r, SP.spriteOffset(a, r)]);
  const sizes = [];
  for (let k = 0; k < 8; k++) { const st = { riding: !!(k & 1), transformed: !!(k & 2), scale: 1 + k / 7 }; sizes.push([st, SP.sizeMod(st), SP.spriteSize(40 + k, 90 - k, st, 1 + (k % 3) / 4)]); }
  const keys = Object.keys(BB.STATE_TABLES).map((t) => [t, SP.tableKeys(t, 1, looks[1])]);
  const masks = Object.entries(RIDER_MASKS).map(([k, m]) => {
    const [w, h] = m.slice(0, m.indexOf(':')).split('x').map(Number);
    return [k, w, h, fnv(SP.riderSpareOf(RIDER_MASKS, k, w, h)), SP.riderSpareOf(RIDER_MASKS, k, w + 1, h)];
  });
  const pic = new Uint32Array(35).map((_, i) => i * 2654435761);
  return { fors, offsets, sizes, keys, masks, flip: fnv(SP.flipRows(pic, 5, 7)) };
}

function lantern() {
  const l = LN.createSpriteLantern(), out = [];
  for (let k = 0; k < 40; k++) {
    const yaw = k * 0.21, fx = Math.sin(yaw), fz = Math.cos(yaw), speed = k % 7 < 4 ? 3 : 0;
    const stride = LN.spriteStride(speed > 0, speed, k % 4, 0.07 * (k % 3), 0.25, 4);
    if (k === 30) LN.restSpriteLantern(l);
    LN.stepSpriteLantern(l, 1 / 30, fx, fz, speed, stride);
    LN.hangSpriteLantern(l, [k * 0.1, 0, 2], 1.8, fx, fz, [k * 0.1 - 2, 1.7, -1], [k * 0.1, 0, 2], k * 0.17, 1 + (k % 3) / 5, { w: 12, h: 30 });
    out.push({ fx, fz, speed, stride, hook: v3(l.hook), right: v3(l.right), up: v3(l.up), origin: v3(l.origin), mid: v3(l.mid), w: l.w, h: l.h, fullH: l.fullH, d: v3(l.d) });
  }
  return { rear: Array.from({ length: 12 }, (_, o) => LN.isRearView(o - 2)), frames: out };
}

function backShield() {
  const pics = [[20, 30, 1], [7, 41, 5], [33, 12, 9]].map(([w, h, s]) => {
    const face = bladePicture(w, h, 0.4, s).colors, inside = bladePicture(w, h, -0.3, s + 1).colors;
    const p = BS.backShieldPicture({ width: w, height: h, face, inside });
    return { w, h, s, width: p.width, height: p.height, colors: fnv(p.colors), mirror: fnv(p.mirror), mw: p.w, mh: p.h };
  });
  return { pics, seen: Array.from({ length: 10 }, (_, v) => BS.backShieldSeen({ w: 0.5 }, v - 1).w) };
}

function holster() {
  const pics = [[16, 48, 0.4, 1], [40, 40, 1.2, 2], [9, 70, -0.8, 3], [3, 3, 0, 4]].map(([w, h, sl, s]) => {
    const img = bladePicture(w, h, sl, s);
    const ax = HO.weaponPictureAxis(img), up = HO.uprightWeaponPicture(img);
    return { w, h, sl, s, ax, up: up && { width: up.width, height: up.height, colors: fnv(up.colors), mirror: fnv(up.mirror), w: up.w, h: up.h } };
  });
  const figs = [
    { base: 0, mpp: 0.019 },
    { base: 0.1, mpp: 0.029, shift: 0.05, marks: { art: 1.2, chest: 3, chestHalf: 11 } },
    { base: 0, mpp: 0.019, marks: { head: -2, chestHalf: 9 } },
  ];
  const hangs = [];
  for (const [fi, fig] of figs.entries()) for (let view = 0; view < 8; view++) {
    const eye = [Math.sin(view) * 3, 1.7, Math.cos(view * 1.3) * 3], cr = [Math.cos(view * 0.4), 0, -Math.sin(view * 0.4)];
    const l = HO.hangSpriteHolster(HO.createSpriteHolster(), fig, view, [0.5, 0.2, -0.3], eye, cr, { w: 0.2, h: 1.1 }, view % 2 ? HO.BACK_HOLSTER : { ...BS.BACK_SHIELD, side: 0.07 });
    hangs.push({ fi, view, eye, cr, alt: view % 2 === 0, l: l && { right: v3(l.right), up: v3(l.up), origin: v3(l.origin), mid: v3(l.mid), w: l.w, h: l.h, fullH: l.fullH, mirror: l.mirror } });
  }
  const onBack = Array.from({ length: 450 }, (_, t) => HO.holstersOnBack({ templateIndex: t + 100 }));
  return { pics, hangs, onBack };
}

function sheathing() {
  const root = join(repo, 'vendor/weapon-sheathing/Data Files');
  const files = new Map();
  const walk = (d) => { for (const n of readdirSync(d)) { const p = join(d, n); if (statSync(p).isDirectory()) walk(p); else if (n.endsWith('.nif')) files.set(WS.vendoredDataPath(p), p); } };
  walk(root);
  const find = (p) => { const f = files.get(p.toLowerCase()); return f ? { get: () => new Uint8Array(readFileSync(f)) } : null; };
  const weapons = [...files.keys()].filter((p) => p.startsWith('meshes/')).sort();
  const T = WS.SHEATHING_BONE;
  const types = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
  const cases = [];
  const weaponBytes = new Uint8Array([1, 2, 3, 4, 5]), ammo = { bytes: new Uint8Array([9, 9, 9]) };
  for (const [i, sh] of weapons.entries()) {
    const model = sh.slice('meshes/'.length).replace('_sh.nif', '.nif');
    const mwType = types[i % types.length];
    const ammoType = mwType === 9 ? 12 : mwType === 10 ? 13 : mwType === 11 ? 11 : 12;
    const r = WS.resolveHolsterParts({ mwType, weaponModel: model, weaponBytes, ammo: { ...ammo, type: ammoType }, ammoCount: i % 4 === 0 ? Number.MAX_SAFE_INTEGER : i % 4, find, hasBone: () => i % 17 !== 3, parseNif });
    cases.push({ model, mwType, ammoType, count: i % 4 === 0 ? -1 : i % 4, noBone: i % 17 === 3, info: r.info, notes: r.notes, parts: r.parts.map((p) => ({ slot: p.slot, bone: p.bones[0], bytes: fnv(p.bytes), exclude: p.excludeNode ?? null, under: p.underNode ?? null, pre: p.preTransform ? [...p.preTransform.a, ...p.preTransform.t] : null, inherit: p.inheritOffsetFrom ?? null, tag: p.tag ? [p.tag.i, p.tag.n] : null })) });
  }
  cases.push({ model: 'w/no_such_blade.nif', mwType: 1, ammoType: 12, count: 0, noBone: false, ...(() => { const r = WS.resolveHolsterParts({ mwType: 1, weaponModel: 'w/no_such_blade.nif', weaponBytes, find, hasBone: () => true, parseNif }); return { info: r.info, notes: r.notes, parts: r.parts.map((p) => ({ slot: p.slot, bone: p.bones[0], bytes: fnv(p.bytes), exclude: null, under: null, pre: null, inherit: null, tag: null })) }; })() });
  const paths = ['meshes/w/sword.nif', 'meshes/w.x/sword', 'sword', '', 'Meshes\\Base_Anim.NIF', 'meshes/xbase_anim.1st.nif', 'a/b.c/d'];
  const names = [['animations/base_anim/a.nif', 'Animations\\Base_Anim\\B.NIF', 'animations/base_anim/c.kf', 'animations/xbase_anim/d.nif'], ['animations/xbase_anim/d.nif', 'animations/xbase_anim/e.nif']];
  const archives = names.map((n) => ({ list: () => n }));
  return {
    files: [...files.keys()].sort(),
    cases,
    bones: Array.from({ length: 16 }, (_, t) => [T[t - 2] ?? null, WS.holsters(t - 2)]),
    paths: paths.map((p) => [WS.sheathedMeshPath(p), WS.animationsDirOf(p), WS.vendoredDataPath(p), WS.holsterPartPaths({ weaponModel: p })]),
    sources: [WS.boneSourcesFor('meshes/base_anim.nif', 'meshes/xbase_anim.nif', archives), WS.boneSourcesFor('meshes/base_anim.nif', 'meshes/base_anim.nif', archives)],
    hidden: ['holster', 'sheath', 'quiver', 'other'].flatMap((s) => [[false, false, null], [true, true, { i: 2, n: 3 }], [false, true, { i: 1, n: 3 }], [true, true, null]].map(([w, a, tag]) => [s, w, a, tag, WS.holsterHidden(s, w, { arrowShown: a, tag })])),
  };
}


/** A canvas with a body-like blob, deterministic. */
function bodyCanvas(w, h, seed) {
  const data = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const dx = (x - w / 2) / (w / 4), dy = (y - h / 2) / (h / 2.4);
    if (dx * dx + dy * dy <= 1 || (x + y * 3 + seed) % 97 === 0) {
      const o = (y * w + x) * 4;
      data[o] = (x * 3 + seed) & 255; data[o + 1] = (y * 2 + seed) & 255; data[o + 2] = (x ^ y) & 255; data[o + 3] = 255;
    }
  }
  return { width: w, height: h, data };
}
/** A bow picture: a straight string and a bowed limb with a grip gap in the middle. */
function bowPicture(w, h) {
  const c = new Uint8Array(w * h * 4);
  const put = (x, y) => { if (x >= 0 && y >= 0 && x < w && y < h) { const o = (y * w + x) * 4; c[o] = 120 + y; c[o + 1] = 80; c[o + 2] = x * 9; c[o + 3] = 255; } };
  for (let y = 0; y < h; y++) {
    put(2, y);
    const t = y / (h - 1), x = Math.round(2 + 9 * Math.sin(Math.PI * t));
    if (Math.abs(t - 0.5) > 0.06) { put(x, y); put(x + 1, y); }
  }
  return { width: w, height: h, colors: c };
}

function layered() {
  const shapes = Object.entries(LW.WEAPON_SHAPES);
  const codes = shapes.map(([, sh], i) => `${sh}${i % 10}`).concat(['0', 'ls', 'xx3']);
  const of = [];
  for (let t = 100; t < 600; t++) for (const [m, g] of [[3, undefined], [12, 'Weapons'], [5.5, 'Armor'], [-1, null]]) {
    const r = LW.layeredWeaponOf({ templateIndex: t, material: m, group: g });
    if (r || t % 50 === 0) of.push([t, m, g ?? null, r]);
  }
  const tables = ['AttackSpell', 'IdleSpell', 'MoveSpell', 'AttackRanged', 'IdleRanged', 'MoveRanged', 'IdleMelee', 'MoveMelee', 'AttackMelee', 'Idle', 'Move'];
  const shown = [];
  for (const t of tables) for (const c of [...codes, null]) for (const sh of [false, true]) shown.push([t, c, sh, LW.weaponShownFor(t, c, sh)]);
  const cuts = [...codes, null].map((c) => [c, LW.swingKindOf(c), LW.swingCutOf(c), LW.swingCutOf(c, true), LW.isBowCode(c), LW.isGunCode(c)]);
  const blade = bladePicture(14, 40, 0.3, 7), bow = bowPicture(16, 50);
  const pics = { blade: LW.heldPicture(blade), chain: LW.heldChain(LW.heldPicture(blade)), bow: LW.heldBow(bow) };
  const picOut = (p) => p && Object.fromEntries(Object.entries(p).filter(([k]) => !['img', 'bridge', 'handle', 'chain'].includes(k)));
  const draws = [], thrusts = [], offs = [];
  for (const body of ['male', 'female']) {
    const len = LW.weaponLen(body), cm = LW.weaponCm(body);
    for (const rf of Object.keys(JSON.parse(readFileSync(join(repo, 'vendor/layered-armor/weapon/manifest.json'), 'utf8'))[body].frames)) {
      for (const [ti, top] of ['l', 'c', 'p'].entries()) {
        const fr = LW.weaponRigOf(body, rf, top);
        if (!fr) continue;
        const view = Number(rf.split('-')[0]) % 5, frame = Number(rf.split('-')[1]);
        for (const [ci, code] of codes.entries()) {
          if ((ci + ti + frame) % 3) continue;
          const swing = ci % 2 === 0, mirror = ci % 4 === 1;
          const pic = ci % 5 === 0 ? (LW.isBowCode(code) ? pics.bow : code.startsWith('fl') ? pics.chain : pics.blade) : null;
          const out = bodyCanvas(132, 104, ci + frame);
          LW.drawWeapon(out, fr, code, len, view, { bow: LW.bowLen(body), pic, cm, swing, mirror, frame: swing ? frame : null });
          draws.push([body, rf, top, code, view, swing, mirror, !!pic, fnv(out.data)]);
          const th = LW.thrustRigOf(fr, code, view, frame === 2 ? 2 : frame, len);
          thrusts.push([body, rf, top, code, view, th && { w: th.w, d: th.d, side: th.side }]);
        }
        const o = LW.offRigOf(fr);
        offs.push([body, rf, top, o && { w: o.w, d: o.d, side: o.side, cv: o.cv ?? null }]);
      }
    }
  }
  // removeWeapon, maskTile, fillFrom over a synthetic three-tile strip
  const strip = { width: 132 * 3, height: 104, data: new Uint8Array(132 * 3 * 104 * 4) };
  for (let y = 0; y < 104; y++) for (let x = 0; x < 132 * 3; x++) {
    const o = (y * 132 * 3 + x) * 4, tx = x % 132;
    if (Math.abs(tx - 60 - y * 0.3) < 3 + (x / 132 | 0)) { strip.data[o] = 128 + ((tx + y) % 9) - 4; strip.data[o + 1] = 128 + ((tx * y) % 7) - 3; strip.data[o + 2] = (tx + y) % 11 === 0 ? 40 : 255; strip.data[o + 3] = 200; }
  }
  const removes = [];
  for (const [k, top] of ['l', 'c', 'p'].entries()) {
    const mask = LW.maskTile(strip, top), from = LW.fillFrom(strip, top);
    for (const fill of [null, [0, 3, -2], [1, 64, 1]]) for (const useFrom of [false, true]) {
      const out = bodyCanvas(132, 104, k);
      LW.removeWeapon(out, mask, fill, useFrom ? from : null);
      removes.push([top, fill, useFrom, fnv(mask), fnv(from), fnv(out.data)]);
    }
  }
  const misc = [];
  for (let k = 0; k < 6; k++) {
    const a = bodyCanvas(60, 50, k * 11), ref = bodyCanvas(60, 50, k * 11 + 3);
    for (let i = 0; i < 40; i++) { const o = ((i * 7 + k) % 50 * 60 + (i * 13) % 60) * 4; ref.data[o + 3] = 255 - ref.data[o + 3]; }
    const px = LW.artBowPx(a);
    const b2 = { ...a, data: a.data.slice() }; LW.bowFrom(b2, ref);
    const was = a.data.slice(), sp = { ...a, data: a.data.slice() };
    for (let i = 0; i < 30; i++) { const o = (((i * 37 + k * 5) % 3000)) * 4; sp.data[o] = 7; sp.data[o + 3] = 255; }
    LW.dropSpecks(sp, was);
    const fr = LW.weaponRigOf('male', '1-1', 'l'), rh = { ...a, data: a.data.slice() };
    LW.recolourHammer(rh, new Uint8Array(3000).fill(1), { ...fr, t: [30, 25], hr: 9 + k }, k);
    misc.push([fnv(px), fnv(b2.data), fnv(sp.data), fnv(rh.data)]);
  }
  const chains = [];
  for (let k = 0; k < 40; k++) {
    const cv = k % 4 === 0 ? null : [Math.sin(k) * 2, Math.cos(k * 1.7)];
    const L = { ux: Math.cos(k * 0.3), uy: Math.sin(k * 0.3) };
    chains.push([cv, L.ux, L.uy, k % 3 !== 0, k % 7, LW.chainWay(cv, L, k % 3 !== 0, k % 7 === 6 ? null : k % 7)]);
  }
  return {
    of, shown, cuts, draws, thrusts, offs, removes, misc, chains,
    pics: { blade: picOut(pics.blade), chain: pics.chain && { ...picOut(pics.chain), chain: pics.chain.chain && { ...pics.chain.chain, img: fnv(pics.chain.chain.img.colors) } }, bow: picOut(pics.bow) },
    bodies: ['male', 'female', 'other'].map((b) => [LW.weaponLen(b), LW.bowLen(b), LW.weaponCm(b)]),
    span: LW.WEAPON_SPAN,
  };
}

/** A wall: the plane z = c, hit from either side, as the cameras' raycast. Mirrored in tests/eotb.rs. */
const wallCast = (c) => (o, d, m) => {
  if (Math.abs(d[2]) < 1e-9) return null;
  const t = (c - o[2]) / d[2];
  return t >= 0 && t <= m ? t : null;
};
const SETTINGS = [
  null,
  { 'Camera.StartInThirdPerson': true, 'Camera.LongitudinalDistance': 3, 'Camera.Dampen': 0, 'Camera.SwitchResetTime': 0.5 },
  { 'Camera.StartInThirdPerson': true, 'Camera.MinimumDistance': 0.5, 'AutoTogglePerspective.OnFootMelee': 2, 'AutoTogglePerspective.OnHorse': 1, 'AutoTogglePerspective.OnTransitionInterior': 1, 'AutoTogglePerspective.OnTransitionExterior': 2, 'CameraOverrideWeapon.Enable': true, 'CameraOverrideWeapon.FrontalPlaneOffset': [0.4, 0.3], 'CameraOverrideMount.Enable': true, 'CameraOverrideMount.LongitudinalDistance': 4 },
  { 'CameraScrolling.ScrollIncrement': 0.7, 'Camera.FrontalPlaneOffset': [0.6, 0.2], 'CameraOverrideBoat.Enable': true, 'CameraOverrideBoat.Target': 0, 'Graphics.Enable': false, 'Debug.ShowMessages': false },
];
/** A scripted camera session: each op as data, so tests/eotb.rs replays it. */
function cameraOps() {
  const ops = [['load', 0], ['start'], ['start']];
  for (let k = 0; k < 140; k++) {
    const st = { riding: k % 23 > 17, weaponReady: k % 11 > 5, transformed: k % 37 > 33, spellcasting: k % 13 === 4, usingBow: k % 17 > 13, ...(k % 9 === 0 ? { sheathed: k % 2 === 0 } : {}) };
    if (k % 10 === 3) ops.push(['wheel', k % 20 === 3 ? -1 : 2]);
    if (k % 10 === 7) ops.push(['wheel', k % 3 === 0 ? 1 : -2]);
    if (k % 29 === 5) ops.push(['switch']);
    if (k % 31 === 9) ops.push(['toggleAuto']);
    if (k % 41 === 12) ops.push(['transition', k % 2 ? 'Interior' : 'Exterior']);
    if (k % 47 === 20) ops.push(['pos', [k * 0.1, -0.2, 3]]);
    if (k % 25 === 20) ops.push(['load', (k / 25 | 0) % SETTINGS.length + 1]);
    if (k === 70) ops.push(['newGame', true]);
    if (k === 90) ops.push(['loadGame', false]);
    if (k === 60) ops.push(['seaReach', 25]);
    if (k === 100) ops.push(['seaReach', 0]);
    if (k === 110) ops.push(['sail', true]);
    if (k === 125) ops.push(['sail', false]);
    if (k % 33 === 16) ops.push(['toggleOffset', k % 2 === 0]);
    ops.push(['tick', st]);
    ops.push(['eye', { fpEye: [k * 0.05, 1.6 + (k % 5) * 0.01, 2 - k * 0.02], feet: [k * 0.05, 0, 2 - k * 0.02], yaw: k * 0.07, pitch: Math.sin(k * 0.2) * 0.6, dt: 1 / 60 + (k % 3) / 200, wall: k % 4 === 1 ? 2 - k * 0.02 - 1.1 : null, pivotFloor: k % 6 === 0 ? 1.7 : null, state: st }]);
  }
  return ops;
}
const BOAT = { position: [3, 0.5, -4], center: [3.5, 1, -3], extents: [2, -1.5, 4], flag: [3, 5, -4.5] };
function eotbCameraSession() {
  const cam = createEotbCamera(), events = [];
  cam.setBillboard({ toggle: (a, fp) => events.push(['billboard', a, fp]), torchDefault: () => events.push(['torch']), reload: () => events.push(['reload']) });
  cam.setPopup((m) => events.push(['popup', m]));
  cam.setLog((m) => events.push(['log', m]));
  cam.onToggleOffset((on) => events.push(['offset', on]));
  let sail = null;
  const boatObj = { position: BOAT.position, inverseTransformVector: (v) => v, childCount: 2, getChild: (i) => (i ? { name: 'FlagObject', position: BOAT.flag } : { name: 'Mast', position: [0, 0, 0] }) };
  cam.setComeSailAway({ send: (msg, data, cb) => { if (msg === 'OnUpdateSailing') sail = data; else cb?.(msg, boatObj); }, colliderBounds: () => ({ center: BOAT.center, extents: BOAT.extents }) });
  const out = [];
  for (const op of cameraOps()) {
    let r;
    switch (op[0]) {
      case 'load': { const set = SETTINGS[op[1] - 1] ?? null; cam.loadSettings(set ? (sec, key) => set[key] : null); r = null; break; }
      case 'start': r = cam.start(); break;
      case 'wheel': r = cam.wheel(op[1]); break;
      case 'switch': r = cam.switchShoulder(); break;
      case 'toggleAuto': r = cam.toggleAuto(); break;
      case 'transition': r = [cam.transition(op[1]), cam.transitionDecides(op[1])]; break;
      case 'pos': cam.onPositionUpdate(op[1]); r = null; break;
      case 'newGame': r = cam.onNewGame(op[1]); break;
      case 'loadGame': r = cam.onLoad(op[1]); break;
      case 'seaReach': cam.setSeaReach(op[1]); r = null; break;
      case 'sail': sail(op[1]); r = cam.sailing().isSailing; break;
      case 'toggleOffset': r = cam.toggleOffset(op[1]); break;
      case 'tick': r = [cam.tick(op[1]), cam.scroll(), cam.mirrored(), cam.autoArmed()]; break;
      case 'eye': {
        const e = op[1], o = cam.eye({ fpEye: e.fpEye, feet: e.feet, yaw: e.yaw, pitch: e.pitch, dt: e.dt, raycast: e.wall != null ? wallCast(e.wall) : null, pivotFloor: e.pivotFloor, ...e.state });
        r = { eye: v3(o.eye), third: o.thirdPerson, distance: num(o.distance), focal: o.focal && v3(o.focal), bounds: cam.bounds() };
        break;
      }
    }
    out.push({ op, r, ev: events.splice(0) });
  }
  return out;
}
function mwCameraSession() {
  const cam = createMwCamera(), out = [];
  const spire = [];
  for (let k = 0; k < 160; k++) {
    const op = {};
    if (k % 9 === 2) op.wheel = [k % 18 === 2 ? 3 : -2, k % 4 !== 0];
    if (k % 25 === 7) op.shoulder = ['off', 'right', 'left', 'bogus'][(k / 25 | 0) % 4];
    if (k === 40) op.sea = 30;
    if (k === 80) op.sea = 0;
    if (k % 37 === 30) op.restore = [k % 2 === 0, 250 + k];
    op.ready = k % 7 !== 3;
    op.stance = k % 11 < 4 ? 'combat' : k % 11 < 6 ? null : 'normal';
    op.dt = 1 / 60 + (k % 4) / 300;
    op.eye = { fpEye: [k * 0.03, 1.62, -k * 0.01], feet: [k * 0.03, 0, -k * 0.01], yaw: k * 0.05 - 1, pitch: Math.cos(k * 0.15) * 0.8, heightScale: 1 + (k % 3) / 10, cast: k % 5, wall: -k * 0.01 - 0.9 - (k % 4) * 0.4, pivotFloor: k % 8 === 0 ? 1.9 : null };
    if (op.wheel) cam.wheel(op.wheel[0], { ready: op.wheel[1] });
    if (op.shoulder) cam.setShoulder(op.shoulder);
    if (op.sea != null) cam.setSeaReach(op.sea);
    if (op.restore) cam.restore({ firstPerson: op.restore[0], baseDistance: op.restore[1] });
    cam.update({ ready: op.ready });
    cam.stepShoulder(op.dt, op.stance);
    const e = op.eye, wall = wallCast(e.wall);
    const sphere = (o, r, d, m) => { const h = wall(o, d, m + r); return h == null ? null : Math.max(0, h - r); };
    const o = cam.eye({ fpEye: e.fpEye, feet: e.feet, yaw: e.yaw, pitch: e.pitch, heightScale: e.heightScale, raycast: e.cast === 1 || e.cast === 3 ? wall : null, spherecast: e.cast >= 3 ? sphere : null, pivotFloor: e.pivotFloor });
    out.push({ op, eye: v3(o.eye), third: o.thirdPerson, distance: num(o.distance), focal: o.focal && v3(o.focal), mode: cam.mode(), queued: cam.queued(), base: cam.baseDistance(), dist: cam.cameraDistance(), sh: cam.shoulder(), shs: cam.shoulderState() ?? null, fo: cam.focalOffset(), far: num(cam.seaFar()), state: cam.state() });
    // the Spire's hooks over this frame's eye
    MV.setSpireCamera(() => k % 30 < 20);
    MV.setSpireShaft(() => (k % 40 < 25 ? { way: k % 3 ? [Math.sin(k), Math.cos(k)] : null, still: k % 13 === 0 } : null));
    const sp = { eye: o.eye, thirdPerson: o.thirdPerson, distance: o.distance, focal: o.focal };
    MV.spireCameraFrame(sp, MV.SPIRE_EOTB_FULL_M, op.dt);
    const pitch = MV.spireShaftPitch(e.pitch, e.yaw, op.dt, o.thirdPerson);
    MV.spireShaftLook(sp, e.yaw, pitch);
    spire.push({ eye: v3(sp.eye), distance: num(sp.distance), pitch, pivot: num(MV.spireShaftPivot(k % 2 ? 1.5 : null, 1.2)), look: sp.look ? v3(sp.look) : null, bias: MV.spireShaftBias() });
  }
  MV.setSpireCamera(null);
  MV.setSpireShaft(null);
  const focal = createFocalOffset(), fo = [];
  for (let k = 0; k < 30; k++) {
    if (k % 7 === 0) focal.setTarget([k * 3 - 20, 15 - k]);
    if (k % 11 === 5) focal.setSpeed(k % 2 ? 5 : 1);
    if (k === 20) focal.instant();
    fo.push(focal.step(1 / 30 + k / 1000));
  }
  return { out, spire, fo };
}

function cameras() {
  const settings = SETTINGS.map((set) => readCameraSettings(set ? (sec, key) => set[key] : null));
  const basis = [];
  for (let k = 0; k < 12; k++) basis.push([bodyVector([1, 2, 3], k * 0.6), eyeBasis(k * 0.6, k * 0.1 - 0.5), eyeVector([0.3, -1, 2], k * 0.6, k * 0.1 - 0.5)]);
  const sea = [];
  for (let k = 0; k < 20; k++) sea.push([seaZoomReach(k * 1.7), seaZoomStep(1 + k, (k % 5) - 2, 3, 40)]);
  const ease = [];
  for (let k = 0; k < 20; k++) ease.push([MV.spireCameraEase(k % 4 ? k * 0.2 : null, k * 0.17, 2, 0.03 * k), MV.spireShaftFacing([Math.sin(k), Math.cos(k)], k * 0.4, k % 2 === 0), MV.spireShaftEase(k * 0.03, (k % 3) * 0.2, 0.05, k % 7 === 0)]);
  return { settingsIn: SETTINGS, boat: BOAT, settings, basis, sea, ease, eotb: eotbCameraSession(), mw: mwCameraSession() };
}

export default async () => ({ cameras: cameras(), layered: layered(), billboard: billboard(), sprite: sprite(), lantern: lantern(), backShield: backShield(), holster: holster(), sheathing: sheathing() });

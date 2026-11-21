// Eye Of The Beholder, part two (src/player/eyeOfTheBeholder/): the worn-armour body (layeredArmor.js - the outfit
// code, the sprite each table draws and the vendored strips composed into pictures, hashed), the shield on its arm
// (layeredShield.js), a cast's burst (layeredSpell.js), the clips warmed (layeredWarm.js), the quiver and the flail on
// the back (eotbQuiver.js, eotbHolsterFlail.js), the hand glow's px (eotbGlow.js), the cart (eotbWagon.js) and the
// body's billboard machine driven through scripted frames (eotbBody.js).
// Read by crates/dfo-fpview/tests/eotb2.rs. Nothing here reads ARENA2: the strips are vendor/layered-armor's, and the
// paper-doll pictures are synthetic.
import { readFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { fnv } from './_util.mjs';
import { decodePng } from './jungle.mjs';
import * as LA from '../../../src/player/eyeOfTheBeholder/layeredArmor.js';
import * as LS from '../../../src/player/eyeOfTheBeholder/layeredShield.js';
import * as LP from '../../../src/player/eyeOfTheBeholder/layeredSpell.js';
import * as LW from '../../../src/player/eyeOfTheBeholder/layeredWeapon.js';
import * as WM from '../../../src/player/eyeOfTheBeholder/layeredWarm.js';
import * as QV from '../../../src/player/eyeOfTheBeholder/eotbQuiver.js';
import * as FL from '../../../src/player/eyeOfTheBeholder/eotbHolsterFlail.js';
import * as GL from '../../../src/player/eyeOfTheBeholder/eotbGlow.js';
import * as WG from '../../../src/player/eyeOfTheBeholder/eotbWagon.js';
import * as HO from '../../../src/player/eyeOfTheBeholder/eotbHolster.js';
import * as BB from '../../../src/player/eyeOfTheBeholder/eotbBillboard.js';
import { createEotbBody } from '../../../src/player/eyeOfTheBeholder/eotbBody.js';
import { getMeleeWeaponAnimTime } from '../../../src/characters/weaponStates.js';

const repo = join(dirname(fileURLToPath(import.meta.url)), '../../..');
const num = (v) => (Number.isFinite(v) ? v : null);
const LAYERED = join(repo, 'vendor/layered-armor');

/** xorshift128 on 32-bit words. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

/** A deterministic color32 picture: a slanted blade with a wider hilt, row 0 the bottom. */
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
/** A shield's color32 picture: an ellipse with a boss, row 0 the bottom. */
function shieldColor32(w, h, seed) {
  const c = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const u = (x + 0.5 - w / 2) / (w / 2), v = (y + 0.5 - h / 2) / (h / 2);
      if (u * u + v * v > 1) continue;
      const o = (y * w + x) * 4, boss = u * u + v * v < 0.08;
      c[o] = boss ? 200 : (90 + x * 3 + seed) & 255; c[o + 1] = boss ? 190 : (60 + y * 2) & 255; c[o + 2] = (40 + seed * 5) & 255; c[o + 3] = 255;
    }
  return { width: w, height: h, colors: c };
}
/** A body silhouette, RGBA top row first. */
function bodyCanvas(w, h, seed) {
  const data = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const head = Math.hypot(x - w / 2, y - h * 0.15) < h * 0.09, trunk = Math.abs(x - w / 2) < w * 0.12 && y > h * 0.22 && y < h * 0.95;
      if (!head && !trunk) continue;
      const o = (y * w + x) * 4;
      data[o] = (x * 3 + seed) & 255; data[o + 1] = (y * 2 + seed) & 255; data[o + 2] = (x + y) & 255; data[o + 3] = 255;
    }
  return { width: w, height: h, data };
}
const png = (path) => decodePng(new Uint8Array(readFileSync(path)));

// ---- layeredArmor: the codes -----------------------------------------------------------------------------------
function codes() {
  const outs = ['lll', 'p6cl', 'p0p3p6~2', 'ccc~9^k7', 'lcl^tc@0', 'p1p1p1@ls7', 'lll@ls7+ss3', 'cpl^b0@wh0!3', 'lll@ls3!12',
    'lll!1', 'p7ll', 'll', 'lllx', 'lll~', 'lll^x1', 'lll^kz', 'lll@0+ls1', 'lll@LS1', 'lll@ls1+', 'lll!5', 'lll!45', '', 'p6cl~2^k7@sb3+ls2!40'];
  const pieces = outs.map((o) => [o, LA.outfitPieces(o)]);
  const mats = [null, 0, 1, 0x100, 0x103, 0x101, 0x200, 0x201, 0x204, 0x205, 0x206, 0x207, 0x208, 0x209, 0x20a, 0x300, 2.5, -1];
  const piece = mats.map((m) => [m, LA.pieceCode(m == null ? null : { material: m })]);
  const R = rng(11), tables = [];
  for (let k = 0; k < 160; k++) {
    const slots = {};
    const pick = (xs) => xs[Math.floor(R() * xs.length)];
    for (const s of [12, 18, 23]) if (R() < 0.8) slots[s] = { material: pick(mats) };
    if (R() < 0.4) slots[pick([14, 16])] = { templateIndex: pick([154, 155, 191, 192, 100]), dye: R() < 0.3 ? undefined : pick([0, 3, 9, 10, -1, 2.5]), dyeColor: pick([4, undefined]) };
    if (R() < 0.4) slots[21] = { group: pick(['Armor', undefined, 'Weapons']), templateIndex: pick([109, 110, 111, 112, 113]), material: pick(mats) };
    tables.push({ slots: Object.fromEntries(Object.entries(slots).map(([k, v]) => [k, Object.fromEntries(Object.entries(v).map(([a, b]) => [a, b ?? null]))])), out: LA.outfitOfSlots(slots), cloak: LA.cloakOfSlots(slots), shield: LS.layeredShieldOf(slots[21]) });
  }
  const genders = [];
  for (const c of [0, 1, 2, 3, 4, null]) for (const own of ['female', 'male', null]) genders.push([c, own, LA.layeredGenderOf(c, own)]);
  const colours = [];
  const R2 = rng(5);
  for (let k = 0; k < 400; k++) {
    const r = Math.floor(R2() * 256), g = Math.floor(R2() * 256), b = Math.floor(R2() * 256), dye = k % 10;
    colours.push([r, g, b, dye, LA.dyeCloth(r, g, b, dye)]);
  }
  const over = [];
  for (const body of ['male', 'female']) for (let r = 0; r < 25; r++) for (let f = 0; f < 5; f++) over.push([body, `${r}-${f}`]);
  const shieldOf = [];
  for (const t of [108, 109, 110, 111, 112, 113]) for (const m of [null, 0, 0x100, 0x103, 0x200, 0x209, 0x20a, 0x205]) for (const g of ['Armor', null, 'Weapons'])
    shieldOf.push([t, m, g, LS.layeredShieldOf({ templateIndex: t, material: m, group: g ?? undefined })]);
  const items = ['k7', 'bl', 'rc', 't0', 'x1', 'kz', 'k', 'k10', ''].map((c) => [c, LS.shieldItemOf(c)]);
  const cuts = [];
  for (const c of ['ls3', 'ss1', 'wa2', 'sp0', 'fl4', null, '0']) for (let v = 0; v < 5; v++) cuts.push([c, v, LS.shieldCutOf(c, v)]);
  return { pieces, piece, tables, genders, colours, isCloth: colours.map(([r, g, b]) => isClothJs(r, g, b)), over: over.map(([b, rf]) => [b, rf, cloakOverJs(b, rf)]), shieldOf, items, cuts };
}
const cloakMan = JSON.parse(readFileSync(join(LAYERED, 'cloak/manifest.json'), 'utf8'));
// isCloth and cloakOver are module-private: their answers are read through dyeCloth's caller (applyCloak) and
// decodeLayered; these copies pin the Rust's public halves to the same law.
function isClothJs(r, g, b) {
  const mx = Math.max(r, g, b), mn = Math.min(r, g, b), d = mx - mn;
  if (d === 0 || mx < 31 || d / mx < 0.15) return false;
  let h;
  if (mx === r) h = (60 * (g - b)) / d;
  else if (mx === g) h = 120 + (60 * (b - r)) / d;
  else return false;
  if (h < 0) h += 360;
  return h >= 60 && h <= 165;
}
function cloakOverJs(body, rf) {
  const rec = Number(rf.split('-')[0]), m = cloakMan[body], of = m?.overFrames ?? [];
  return rec >= 20 ? of.includes(rf) : (m?.over ?? [3, 4]).includes(rec % 5) || of.includes(rf);
}

// ---- layeredArmor: the sprites ---------------------------------------------------------------------------------
const TABLES = ['Idle', 'Move', 'MoveMelee', 'MoveRanged', 'MoveSpell', 'IdleMelee', 'IdleRanged', 'IdleSpell', 'AttackMelee', 'AttackRanged', 'AttackSpell', 'Death', 'Swim'];
const LOOKS = [
  { gender: 'male', outfit: 'lll' },
  { gender: 'female', outfit: 'p6cl~2', weapon: 'ls7' },
  { gender: 'male', outfit: 'p0p3p6^k7', weapon: 'ls3' },
  { gender: 'female', outfit: 'ccc^rc', weapon: 'sb2' },
  { gender: 'male', outfit: 'cpl~4', weapon: null },
  { gender: 'male', outfit: 'lll', weapon: 'ss1', offhand: 'dg2', strike: 'L' },
  { gender: 'female', outfit: 'lcl', weapon: 'ss1', offhand: 'dg2', strike: 'R' },
  { gender: 'male', outfit: 'p6p6p6', weapon: 'tl3' },
  { gender: 'female', outfit: 'p2cl^t0', weapon: 'pt1', armedTable: 'AttackRanged' },
  { gender: 'male', outfit: 'llc', weapon: 'wa4', cast: 2, spellHand: true },
  { gender: 'female', outfit: 'lll~7', weapon: 'lb5', armedTable: 'IdleMelee', sheathed: true },
  { gender: 'male', outfit: 'ccl^bl', weapon: 'wh0', cast: 0 },
  { gender: 'male', outfit: 'xx', weapon: 'ls1' },
  { outfit: 'lll', weapon: 'fl3', cast: 4 },
  { gender: 'female', outfit: 'p5p5l^k3', weapon: 'sp2', cast: 1 },
];
function sprites() {
  const out = [];
  for (const [li, look] of LOOKS.entries())
    for (const table of TABLES)
      for (let offset = 0; offset < 5; offset++)
        for (const [frame, tf] of [[0, 6], [1, 6], [2, 6], [3, 6], [5, 6], [9, 6], [2, 4], [3, 4], [-1, 0], [4, 10]])
          for (const mirror of [false, true]) {
            if ((li + offset + frame + (mirror ? 1 : 0)) % 2) continue;
            out.push([li, table, offset, frame, tf, mirror, LA.layeredSprite(table, offset, frame, tf, look, mirror)]);
          }
  return { looks: LOOKS.map((l) => ({ ...l, has: 'weapon' in l })), out };
}

// ---- layeredArmor: the pictures -------------------------------------------------------------------------------
const heldPic = (code) => bladePicture(12 + (code.charCodeAt(0) % 5), 36 + (code.charCodeAt(1) % 9), 0.2 + (Number(code[2]) || 0) * 0.05, code.charCodeAt(0) + Number(code[2] || 0));
async function pictures(keys) {
  const files = (k) => join(LAYERED, `${k}.png`);
  const opt = (path) => (existsSync(path) ? path : undefined);
  const heldArt = async (code) => heldPic(code);
  const shieldArt = async (code) => shieldColor32(18 + (code.charCodeAt(0) % 4) * 3, 22 + (code.charCodeAt(1) % 5) * 2, code.charCodeAt(0));
  const out = [];
  for (const key of keys) {
    let r;
    try {
      const img = await LA.decodeLayered(key, null, {
        urlOf: (k) => opt(files(k)),
        cloakUrlOf: (k) => opt(join(LAYERED, 'cloak', `${k}.png`)),
        hoodFixUrlOf: (k) => opt(join(LAYERED, 'hoodfix', `${k}.png`)),
        weaponUrlOf: (k) => opt(files(k)),
        picture: async (path) => png(path),
        heldArt,
        shieldArt,
      });
      r = { w: img.width, h: img.height, data: fnv(img.data), held: img.held ? fnv(img.held) : null, shield: img.shield ? fnv(img.shield) : null, provisional: !!img.provisional };
    } catch (e) {
      r = { err: String(e.message) };
    }
    out.push([key, r]);
  }
  return out;
}
function pictureKeys(spr) {
  const keys = new Set();
  for (const [, , , , , , s] of spr.out) if (s) keys.add(s.key);
  // a few more by hand: the hood fix, a bow's loose, a cloak from behind, plate on every slot
  for (const k of ['LA:female:chain_leather_leather:15-0:cll~3', 'LA:male:leather_leather_leather:20-2:lll', 'LA:female:leather_leather_leather:22-1:lll',
    'LA:male:plate_plate_plate:8-3:p2p4p6~1@ls2', 'LA:male:chain_plate_chain:16-0:cp3c~6', 'LA:female:leather_leather_leather:21-0:lll@lb4:m', 'LA:male:nope:0-0:lll'])
    keys.add(k);
  const all = [...keys].sort();
  const R = rng(3);
  return all.filter((k, i) => i < 4 || R() < 0.35 || k.includes('~') || k.includes('^'));
}
function expected(keys) {
  const held = new Set(), shields = new Set();
  for (const k of keys) {
    const [, body, , , code] = k.split(':');
    const p = LA.outfitPieces(code);
    if (!p) continue;
    for (const c of [p.weapon, p.offhand]) if (c && c !== '0') held.add(`${body}|${c}`);
    if (p.shield) shields.add(`${body}|${p.shield}`);
  }
  return {
    held: [...held].map((x) => { const [b, c] = x.split('|'); return [b, c, LW.heldPictureExpected(c, b)]; }),
    shield: [...shields].map((x) => { const [b, c] = x.split('|'); return [b, c, LS.shieldPictureExpected(c, b)]; }),
  };
}

// ---- layeredShield, layeredSpell -------------------------------------------------------------------------------
function shields() {
  const pics = [], draws = [];
  for (const [i, code] of ['k7', 'bl', 'rc', 't0', 'b3'].entries()) {
    const img = shieldColor32(18 + i * 3, 22 + i * 2, i * 7);
    const P = LS.shieldPicture(img, code);
    pics.push([code, img.width, img.height, i * 7, { w: P.width, h: P.height, face: fnv(P.face), inside: fnv(P.inside), gx: P.gx, gy: P.gy }]);
    for (let view = 0; view < 5; view++) for (const [sh, cm] of [[[60, 50], 0.6], [[5, 10, 1], 0.9], [[118, 90, 0.5], 1.3], [[30, 4], 2]]) {
      const out = bodyCanvas(120, 100, i + view);
      const d = LS.drawLayeredShield(out, sh, P, view, cm);
      const padded = LS.padFrame({ ...out, held: new Uint8Array(120 * 100).fill(1) }, d.spill);
      draws.push([code, i, view, sh, cm, fnv(out.data), fnv(d.drawn), d.spill.length, fnv(Float64Array.from(d.spill)), padded.width, padded.height, fnv(padded.data), fnv(padded.shield ?? new Uint8Array()), padded.held ? fnv(padded.held) : null]);
    }
  }
  const polys = [[[[10, 20], [50, 25], [55, 70], [12, 60]]], [[[60, 10], [90, 12], [80, 40]], [[5, 5], [8, 5], [8, 9]]]];
  const arms = polys.map((p, i) => {
    const img = bodyCanvas(120, 100, i);
    const mask = LS.outlineMask(img, p);
    const out = bodyCanvas(120, 100, i);
    const m = LS.removeShieldArm(out, p, null);
    const donor = { img: bodyCanvas(120, 100, 9), at: [3, -2], within: i ? p : null };
    const n = LS.fillFromDonor(out, m, donor);
    const laid = LS.graftArm(out, { img: bodyCanvas(120, 100, 4), arm: mask, at: [-5, 3] });
    return [i, fnv(mask), fnv(m), n, fnv(laid), fnv(out.data)];
  });
  const colors = new Uint32Array(30 * 20).map((_, i) => (i * 2654435761) >>> 0);
  const sh = new Uint8Array(30 * 20).map((_, i) => (i % 7 === 0 ? 1 : 0));
  const without = [false, true].map((m) => fnv(LS.withoutShield(colors, sh, 30, 20, m)));
  return { pics, draws, arms, without };
}
function spells() {
  const rig = JSON.parse(readFileSync(join(LAYERED, 'weapon/manifest.json'), 'utf8'));
  const out = [];
  for (const body of ['male', 'female']) {
    const cm = LW.weaponCm(body);
    for (const rf of Object.keys(rig[body].frames)) {
      const rec = Number(rf.split('-')[0]);
      if (Math.floor(rec / 5) !== 1) continue;
      const fr = LW.weaponRigOf(body, rf, 'l');
      if (!fr) continue;
      const view = rec % 5, throwFr = LW.weaponRigOf(body, `${rec}-2`, 'l');
      for (let el = -1; el <= 5; el++) for (let stage = 0; stage < 5; stage++) {
        if ((el + stage + view) % 2) continue;
        const img = bodyCanvas(140, 110, el + stage);
        LP.drawSpellBurst(img, fr, el, stage, view, (el + 1) % 3 === 0 ? 0 : cm, stage % 2 ? throwFr : null);
        out.push([body, rf, el, stage, view, (el + 1) % 3 === 0 ? 0 : cm, stage % 2 === 1, fnv(img.data)]);
      }
    }
  }
  return out;
}

// ---- layeredWarm, quiver, flail, glow, wagon --------------------------------------------------------------------
function warm() {
  const looks = [
    {},
    { wornArmour: true, outfit: 'lll' },
    { wornArmour: true, outfit: '', weapon: 'ls1' },
    { wornArmour: false, outfit: 'lll', weapon: 'ls1' },
    { wornArmour: true, gender: 'female', outfit: 'p6cl', weapon: 'sb3', cast: 2, spellHand: true, sheathed: true, strike: 'L' },
    { wornArmour: true, gender: 'male', outfit: 'ccc', weapon: 'ss1', offhand: 'dg2' },
    { wornArmour: true, outfit: 'lll', weapon: null, cast: 0 },
  ];
  return looks.map((lk) => {
    const fr = WM.warmFramesOf(lk, BB.frameCount, 8);
    return { lk, sig: WM.warmSigOf(lk), n: fr.length, frames: fr.filter((_, i) => i % 7 === 0).map(([t, o, f, l]) => [t, o, f, l.strike ?? null, fr.indexOf(fr.find((x) => x[0] === t && x[1] === o && x[2] === f && x[3] === l))]) };
  });
}
function quiver() {
  const arrow = HO.uprightWeaponPicture(bladePicture(9, 40, 0.1, 3));
  const out = [];
  for (const [a, full] of [[arrow, true], [arrow, false], [null, true], [{ width: 0, height: 0, colors: new Uint8Array() }, true]]) {
    const p = QV.quiverPicture(a, full);
    out.push([!!a && a.width > 0, full, p.width, p.height, fnv(p.colors), fnv(p.mirror), p.w, p.h]);
  }
  return { arrow: arrow && { width: arrow.width, height: arrow.height, colors: fnv(arrow.colors) }, out, rides: [129, 130, 131, 128, null].map((t) => [t, QV.quiverRidesWith(t == null ? null : { templateIndex: t })]) };
}
function flail() {
  const out = [];
  for (const [w, h, sl, seed] of [[14, 40, 0.3, 7], [10, 50, 0.0, 2], [20, 30, -0.4, 9], [16, 60, 0.6, 1]]) {
    const p = FL.uprightFlailPicture(bladePicture(w, h, sl, seed));
    out.push([w, h, sl, seed, p && { width: p.width, height: p.height, colors: fnv(p.colors), mirror: fnv(p.mirror), w: p.w, h: p.h }]);
  }
  return out;
}
function glow() {
  const w = 17, h = 11, colors = new Uint32Array(w * h).map((_, i) => (i * 2246822519) >>> 0);
  const held = new Uint8Array(w * h).map((_, i) => i % 5 === 0 ? 1 : i % 7 === 0 ? 2 : 0);
  const out = [];
  for (const mirror of [false, true]) for (const part of [1, 2]) {
    const g = GL.heldGlowPx(colors, held, w, h, mirror, part);
    out.push([mirror, part, fnv(g.idx), fnv(g.col)]);
  }
  return { out, none: GL.heldGlowPx(colors, new Uint8Array(3), w, h) };
}
function wagon() {
  const steps = [];
  let w = WG.freshWagon();
  const R = rng(17);
  let body = [0, 1, 0], yaw = 0;
  for (let k = 0; k < 220; k++) {
    const dt = 0.016 + R() * 0.03;
    if (k % 40 < 30) { body = [body[0] + Math.sin(yaw) * 0.2, body[1] + (R() - 0.5) * 0.02, body[2] + Math.cos(yaw) * 0.2]; yaw += (R() - 0.5) * 0.3; }
    if (k === 120) body = [body[0] + 30, body[1], body[2] - 4];
    const ground = k % 3 !== 0;
    const f = { dt, showCart: k < 200, cart: k % 50 !== 49, bodyPos: [...body], bodyForward: [Math.sin(yaw), 0, Math.cos(yaw)], onExteriorPath: k % 2 === 0, hit: ground ? 1.5 + Math.sin(k) : null };
    w = WG.updateWagon(w, { ...f, raycast: () => f.hit });
    steps.push({ f, w: { ...w, pos: w.pos && [...w.pos], offsetLast: [...w.offsetLast] } });
  }
  return {
    steps,
    rolls: [0, 0.5, 1, 7.25, -3].flatMap((t) => [[t, false, WG.wobbleRoll(t, false)], [t, true, WG.wobbleRoll(t, true)]]),
    looks: [[[0, 0, 0], [1, 2, 3]], [[0, 0, 0], [0, 0, 0]], [[1, 1, 1], [1, 5, 1]], [[2, 0, -1], [-3, -1, 4]]].map(([a, b]) => [a, b, WG.lookAtEuler(a, b)]),
  };
}

// ---- eotbBody: the machine ----------------------------------------------------------------------------------
function body() {
  const runs = [];
  for (const seed of [1, 2, 3, 4]) {
    const b = createEotbBody({ count: () => 0 });
    const R = rng(seed * 31);
    const steps = [];
    let feet = [0, 0, 0], yaw = 0, swingN = 0, fp = seed === 3;
    b.toggle(true, fp);
    for (let k = 0; k < 400; k++) {
      const dt = 1 / 60 + (R() - 0.5) * 0.01;
      if (k === 200 && seed === 2) { b.toggle(false); b.toggle(true, true); fp = true; }
      const moving = R() < 0.6 && (k % 90) < 60;
      const motion = { forward: moving ? (R() < 0.8 ? 1 : -1) : 0, strafe: moving && R() < 0.3 ? (R() < 0.5 ? 1 : -1) : 0, speed: 3 + R() * 9, running: R() < 0.3, crouching: k % 70 > 60, grounded: k % 55 !== 0, swimming: seed === 4 && k > 300, levitating: k % 130 > 125, onExteriorWater: seed === 4 && k > 320, height: k % 80 === 0 ? 0 : 1.8 };
      yaw += (R() - 0.5) * 0.2;
      if (moving) feet = [feet[0] + Math.sin(yaw) * 0.05, feet[1], feet[2] + Math.cos(yaw) * 0.05];
      if (k === 150) feet = [feet[0] + 20, feet[1], feet[2]];
      const attacking = (k % 47) < 12, usingBow = seed === 2 && k < 200;
      if (k % 47 === 0) swingN++;
      const ctx = null, liveSpeed = 40 + (k % 30);
      const state = {
        motion, weaponReady: k % 100 > 20, attacking, swingN: seed === 1 ? null : swingN, usingBow, bowDrawback: usingBow && (k % 47) < 6,
        swingHeld: usingBow && (k % 47) < 4, castPlaying: k % 61 === 5, spellcasting: k % 61 < 10, transformed: seed === 3 && k > 250,
        died: seed === 4 && k > 100 && k < 160, riding: seed === 1 && k > 300, liveSpeed, animCtx: ctx,
        concealment: k % 33 === 0 ? { shade: true } : k % 41 === 0 ? { invisible: true } : null,
        feet: [...feet], yaw, cameraPos: [feet[0] - Math.sin(yaw) * 3 + (k % 13) * 0.1, feet[1] + 1.6, feet[2] - Math.cos(yaw) * 3],
      };
      b.tick(dt, state);
      const s = b.state();
      steps.push({
        dt, motion, feet: state.feet, yaw, cameraPos: state.cameraPos, weaponReady: state.weaponReady, attacking, swingN: state.swingN, usingBow, bowDrawback: state.bowDrawback,
        swingHeld: state.swingHeld, castPlaying: state.castPlaying, spellcasting: state.spellcasting, transformed: state.transformed, died: state.died, riding: state.riding,
        animTime: getMeleeWeaponAnimTime(liveSpeed, ctx), concealment: state.concealment, toggled: k === 200 && seed === 2,
        out: {
          table: s.table, frame: s.frame, orientation: s.orientation, shown: s.shown, pending: s.pending, clip: s.clip, mirrorCount: s.mirrorCount, strokeCount: s.strokeCount,
          died: s.died, animating: s.animating, currentAngle: num(s.currentAngle), orientationTimer: s.orientationTimer, orientationChosen: s.orientationChosen,
          lastMoveDirection: s.lastMoveDirection, footstep: b.footstep(), material: s.material, hasPlayedFootstep: s.hasPlayedFootstep, footstepAlt: s.footstepAlt,
          last: { stopped: s.last.stopped, sheathed: s.last.sheathed, moveSpeed: s.last.moveSpeed, height: s.last.height, floating: s.last.floating, grounded: s.last.grounded },
        },
      });
    }
    runs.push({ seed, fp: seed === 3, steps });
  }
  return { settings: createEotbBody().settings(), runs };
}

export default async function eotb2() {
  const spr = sprites();
  const keys = pictureKeys(spr);
  return { codes: codes(), sprites: spr, pictures: await pictures(keys), expected: expected(keys), shields: shields(), spells: spells(), warm: warm(), quiver: quiver(), flail: flail(), glow: glow(), wagon: wagon(), body: body() };
}

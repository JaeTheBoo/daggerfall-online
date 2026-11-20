// The body motion's carry and solve (src/characters/bodyMotion/carry.js, bodySolve.js, bodyKit.js bodyOf), the
// creature matches (src/characters/creatureBodies.js) and the small pure laws of the people's lanes, against the JS.
// The skeleton is retail's vendored one (vendor/weapon-sheathing/.../xbase_anim_sh.nif), as heldrigs.mjs reads it.
// Read by crates/dfo-mobiles/tests/bodies2.rs. No game data: every input is made here or read from the repository.
import { readFileSync } from 'node:fs';
import * as CA from '../../../src/characters/bodyMotion/carry.js';
import * as BS from '../../../src/characters/bodyMotion/bodySolve.js';
import { bodyOf } from '../../../src/characters/bodyMotion/bodyKit.js';
import { rotAxisAngle } from '../../../src/combat/climbRig.js';
import { parseNif } from '../../../src/formats/morrowind/mwNifFile.js';
import { buildSkeleton, skeletonSpaceMatrices, GRAPH_ROOT } from '../../../src/formats/morrowind/mwSkin.js';
import { RETAIL } from './heldrigs.mjs';
import * as CB from '../../../src/characters/creatureBodies.js';
import * as PB from '../../../src/characters/peopleBodies.js';
import * as RB from '../../../src/characters/rosterBodies.js';
import * as NB from '../../../src/characters/npcBodies.js';
import { ResidentWalker } from '../../../src/characters/residentWalker.js';
import { isChildNPCData } from '../../../src/characters/staticNpc.js';
import { isNpcFlat } from '../../../src/world/npcFlatArchives.js';

const arr = (a) => (a == null ? null : Array.from(a, Number));
/** xorshift128 on 32-bit words (the Rust test does not need it: every input is written out). */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}
const R = rng(41);
const r = (lo, hi) => lo + (hi - lo) * R();
const unit = () => {
  const v = [r(-1, 1), r(-1, 1), r(-1, 1)];
  const l = Math.hypot(...v) || 1;
  return v.map((x) => x / l);
};
const v3 = (s = 1) => [r(-s, s), r(-s, s), r(-s, s)];

const handJson = (h) =>
  h
    ? {
        at: arr(h.at), fingers: arr(h.fingers), palm: arr(h.palm), pole: arr(h.pole), w: h.w ?? null,
        grip: arr(h.grip), along: h.along ?? null,
        frame: h.frame ? { blade: arr(h.frame.blade), edge: arr(h.frame.edge), flat: arr(h.frame.flat) } : null,
      }
    : null;
const randHand = (full) => ({
  at: v3(30), fingers: R() < 0.9 ? unit() : undefined, palm: R() < 0.8 ? unit() : undefined, pole: R() < 0.8 ? unit() : undefined,
  w: R() < 0.7 ? r(0, 1) : undefined,
  ...(full ? { grip: v3(30), frame: { blade: unit(), edge: unit(), flat: unit() } } : {}),
});
const handIn = (h) => handJson(h);

// ---- carry, the pure laws ------------------------------------------------------------------------------------------

function carryPure() {
  const classOf = [];
  for (const mwType of [-3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])
    for (const shown of [false, true])
      for (const hands of ['single', 'dual', 'fists'])
        for (const spell of [false, true]) classOf.push([mwType, shown, hands, spell, CA.carryClassOf({ mwType, shown, hands, spell })]);
  const CLASSES = ['free', 'one', 'two', 'wide', 'spear', 'dual', 'fists', 'clip'];
  const gps = [];
  for (let i = 0; i < 40; i++) {
    const gp = {
      move: i % 7 === 0 ? 0 : r(-0.2, 1.2), run: i % 5 === 0 ? 1 : r(-0.2, 1.2), sneak: i % 6 === 0 ? 0 : r(-0.2, 1),
      arm: { swing: r(-0.6, 0.6), phase: r(0, 1), elbow: [r(0, 1), r(0, 1.5)], bias: r(-0.1, 0.2), abduct: r(0, 0.4) },
    };
    if (i === 3) gp.move = 1, gp.run = 0, gp.sneak = 0;
    if (i === 4) gp.move = 1, gp.run = 1, gp.sneak = 0;
    if (i === 8) gp.move = 1, gp.run = 0.5, gp.sneak = 0;
    gps.push(gp);
  }
  const shares = gps.map((gp) => [gp, CA.gaitShares(gp)]);
  const rows = [];
  for (const cls of CLASSES)
    for (const side of ['L', 'R'])
      for (const [, sh] of shares) {
        const o = CA.blendRow(cls, side, sh);
        rows.push([cls, side, sh, { ...o, blade: arr(o.blade), edge: arr(o.edge) }]);
      }
  const rides = [];
  for (const cls of CLASSES) for (const [, sh] of shares.slice(0, 10)) for (const w of [0, 0.5, 1]) rides.push([cls, sh, w, CA.strideRide(cls, sh, w)]);
  const arms = [];
  for (let i = 0; i < 60; i++) {
    const x = unit();
    let y = unit();
    const d = x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    y = y.map((v, k) => v - x[k] * d);
    const ly = Math.hypot(...y);
    y = y.map((v) => v / ly);
    const z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
    const F = { right: x, fwd: y, up: z };
    const S = v3(40), a = r(10, 30), b = r(10, 30);
    const row = { flex: r(-60, 90), abduct: r(-20, 40), elbow: r(-20, 130), twist: r(-70, 70) };
    const side = i % 2 ? 'L' : 'R';
    const o = CA.armByAngles(side, S, F, a, b, row);
    arms.push([side, S, F, a, b, row, { wrist: o.wrist, elbow: o.elbow, upper: o.upper, fore: o.fore, hinge: o.hinge, pole: o.pole }]);
  }
  const pushes = [];
  for (let i = 0; i < 40; i++) {
    const at = v3(20), a = v3(20), c = v3(20), fwd = unit(), clear = r(0, 10);
    pushes.push([at, a, c, fwd, clear, CA.trunkPush(at, a, c, fwd, clear)]);
  }
  const turns = [];
  for (let i = 0; i < 30; i++) {
    const h = randHand(i % 2 === 0), S = v3(20), Rm = rotAxisAngle(unit(), r(-2, 2)), C = v3(20), n = unit();
    turns.push([handIn(h), S, arr(Rm), C, n, handJson(CA.turnAbout(h, S, Rm)), handJson(CA.mirrorRequest(h, C, n))]);
  }
  const hafs = [];
  for (let i = 0; i < 40; i++) {
    const h = randHand(false);
    h.at = v3(30);
    const grip = v3(30), frame = { blade: unit(), flat: unit(), edge: unit() };
    const along = r(-1, 1.2), arm = i % 9 === 0 ? 0 : r(5, 60);
    const slide = i % 3 === 0 ? null : { shoulder: v3(30), reach: r(5, 80), range: [r(-0.6, 0.2), r(0.3, 1.2)] };
    hafs.push([handIn(h), grip, { blade: frame.blade, edge: frame.edge, flat: frame.flat }, along, arm, slide, handJson(CA.hafHand(h, grip, frame, along, arm, slide))]);
  }
  const blends = [];
  for (let i = 0; i < 50; i++) {
    const a = i % 11 === 0 ? null : randHand(i % 2 === 0);
    const b = i % 13 === 0 ? null : randHand(false);
    const t = [0, 1, -0.1, 1.2][i % 9] ?? r(0, 1);
    blends.push([handIn(a), handIn(b), t, handJson(CA.blendHand(a, b, t))]);
  }
  return { classOf, rows, rides, arms, pushes, turns, hafs, blends, gps };
}

// ---- the body measured, the solve and the carry's hands on retail's skeleton ----------------------------------------

const skeletonOf = () => buildSkeleton(parseNif(new Uint8Array(readFileSync(new URL(`../../../${RETAIL}`, import.meta.url)))));
const entryJson = (ref, e) => ({ ref, rotation: arr(e.rotation), translation: arr(e.translation), scale: e.scale ?? 1 });
const poseJson = (skeleton, pose) => [...skeleton.nodes.keys()].filter((k) => pose.has(k)).map((k) => entryJson(k, pose.get(k)));
const mul3 = (a, b) => {
  const o = new Float32Array(9);
  for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) o[i * 3 + j] = a[i * 3] * b[j] + a[i * 3 + 1] * b[3 + j] + a[i * 3 + 2] * b[6 + j];
  return o;
};

function bodySolve() {
  const sk = skeletonOf();
  const body = bodyOf(sk, GRAPH_ROOT, skeletonSpaceMatrices);
  const m3 = (m) => arr(m);
  const bodyJson = {
    leg: body.leg, arm: body.arm, legs: [body.legs.L, body.legs.R], arms: [body.arms.L, body.arms.R],
    hipWidth: body.hipWidth, shoulderWidth: body.shoulderWidth, ankle: body.ankle, hipBone: body.hipBone,
    trunk: body.trunk, chest: body.chest, hipFix: m3(body.hipFix), chestFix: m3(body.chestFix), restHip: body.restHip,
    restChestUp: body.restChestUp, ankleRest: [body.ankleRest.L, body.ankleRest.R], wb: body.wb, wbL: body.wbL,
    restRot: [...body.restRot.entries()].map(([k, m]) => [k, m3(m)]),
  };
  const named = (n) => sk.byName.get(n);
  const CLASSES = ['free', 'one', 'two', 'wide', 'spear', 'dual', 'fists', 'clip'];
  const cases = [];
  for (let i = 0; i < 48; i++) {
    // the clip's pose: a few bones turned off their rest
    const start = new Map();
    if (i % 4 !== 0)
      for (const n of ['bip01 spine1', 'bip01 r upperarm', 'bip01 l forearm', 'bip01 r thigh', 'bip01 neck']) {
        const ref = named(n);
        const rest = sk.nodes.get(ref).rest;
        start.set(ref, { rotation: mul3(rest.rotation, rotAxisAngle(unit(), r(-0.4, 0.4))), translation: rest.translation, scale: rest.scale });
      }
    const startJson = poseJson(sk, start);
    const cls = CLASSES[i % CLASSES.length];
    const gp = {
      move: r(0, 1), run: r(0, 1), sneak: i % 5 === 0 ? r(0, 1) : 0,
      arm: { swing: r(-0.6, 0.6), phase: r(0, 1), elbow: [r(0, 1), r(0, 1.5)], bias: r(-0.1, 0.2), abduct: r(0, 0.4) },
    };
    const armW = { L: i % 7 === 3 ? 0 : r(0.3, 1), R: i % 9 === 4 ? 0 : 1 };
    const steady = i % 3 === 1 ? { turn: rotAxisAngle(unit(), r(-0.3, 0.3)), ride: r(0.2, 1) } : null;
    const plan = {
      w: i % 10 === 9 ? 1 : r(0.2, 1),
      hip: i % 6 === 5 ? null : { at: [r(-5, 5), r(-5, 5), body.restHip[2] + r(-8, 2)], yaw: r(-0.4, 0.4), roll: r(-0.1, 0.1), pitch: r(-0.2, 0.3) },
      chest: i % 8 === 7 ? null : { yaw: r(-0.5, 0.5), roll: r(-0.1, 0.1), pitch: r(-0.2, 0.3) },
      head: i % 5 === 2 ? null : { yaw: r(-0.5, 0.5), roll: r(-0.1, 0.1), pitch: r(-0.3, 0.3) },
      feet: {
        L: { at: [-8 + r(-3, 3), r(-15, 15), r(0, 12)], toe: i % 4 === 1 ? undefined : unit(), up: R() < 0.5 ? undefined : unit(), w: R() < 0.5 ? undefined : r(0, 1), stance: R() < 0.5 },
        R: i % 7 === 6 ? null : { at: [8 + r(-3, 3), r(-15, 15), r(0, 12)], toe: unit(), up: unit(), stance: R() < 0.5 ? false : undefined },
      },
      armW: { L: armW.L, R: armW.R },
    };
    let hands = null;
    plan.arms = (ctx) => (hands = CA.carryHands(cls, gp, ctx, { armW, steady }));
    const pose = new Map(start);
    const rep = BS.solveBody(sk, pose, GRAPH_ROOT, skeletonSpaceMatrices, plan);
    const wb = BS.weaponFrame(rep.mats, body.wb);
    const gripRIn = { grip: v3(30), blade: unit(), edge: unit(), pole: unit(), w: 0.7 };
    const gripWIn = { wrist: v3(30), blade: [0, 0, 1], edge: [0, 0, 1] };
    const gripR = BS.gripRequest(rep.mats, body, 'R', body.wb, gripRIn);
    const gripW = BS.gripRequest(rep.mats, body, 'R', body.wb, gripWIn);
    cases.push({
      cls, gp, armW, steady: steady && { turn: arr(steady.turn), ride: steady.ride }, start: startJson,
      plan: { ...plan, arms: undefined },
      pose: poseJson(sk, pose),
      report: { hip: rep.hip, reach: [rep.reach.L, rep.reach.R], feet: [arr(rep.feet.L), arr(rep.feet.R)] },
      hands: hands && { L: handJson(hands.L), R: handJson(hands.R), grip: hands.grip ? [arr(hands.grip.L), arr(hands.grip.R)] : null },
      weapon: wb && { grip: arr(wb.grip), blade: arr(wb.blade), edge: arr(wb.edge), flat: arr(wb.flat) },
      gripR: handJson(gripR), gripRIn, gripW: handJson(gripW), gripWIn,
    });
  }
  return { body: bodyJson, cases };
}

// ---- the people's lanes -----------------------------------------------------------------------------------------------

function creatures() {
  const looks = [];
  for (let t = 0; t < 140; t++)
    for (const tr of [undefined, false, true])
      for (const a of [undefined, 268, 273, 473])
        looks.push([t, tr ?? null, a ?? null, CB.creatureLook({ mobileType: t, ...(tr === undefined ? {} : { mobile: { specialTransformationCompleted: tr } }), ...(a === undefined ? {} : { mobileArchive: a }) })]);
  const regs = [];
  const tryReg = (rows) => {
    try {
      CB.registerCreatureMatches(rows);
      return null;
    } catch (e) {
      return String(e.message);
    }
  };
  for (const rows of [
    [[50, { creature: ['rat'] }]],
    [[50, { creature: ['dup'] }]],
    [[3, { creature: ['bat'] }]],
    [[130, { creature: ['x'] }]],
    [[51, { creature: ['a'], miss: 'both of them' }]],
    [[52, { creature: ['Upper'] }]],
    [[53, { creature: [' pad'] }]],
    [[54, { miss: 'nope' }]],
    [[55, { miss: 'no such beast' }]],
    [[56, { creature: ['winged twilight'], flies: true }], [57, { creature: ['scamp'] }]],
  ])
    regs.push([rows, tryReg(rows)]);
  const after = [50, 55, 56, 57, 58].map((t) => [t, CB.creatureLook({ mobileType: t })]);
  CB._resetCreatureMatches();
  return { looks, regs, after };
}

function people() {
  const factions = [null];
  for (const type of [-1, 0, 1, 4, 6, 8, 9, 10, 11, 13, 14, 15])
    for (const sgroup of [-1, 1, 2, 3, 4, 6])
      for (const ggroup of [-1, 2, 3, 6, 9, 10, 11, 14, 17, 22, 23]) factions.push({ type, sgroup, ggroup, race: 2, region: -1 });
  const wardrobes = factions.map((f) => [f, PB.wardrobeOf(f)]);
  const persons = [];
  for (let i = 0; i < 200; i++) {
    const data = {
      questPerson: R() < 0.1,
      billboardArchiveIndex: [182, 184, 334, 357, 199, 175, 210, 1300][i % 8],
      billboardRecordIndex: i % 5,
      factionID: i % 17 === 0 ? 1 : 100 + (i % 7),
      gender: i % 2,
      nameSeed: Math.floor(r(-2e9, 2e9)),
      hash: Math.floor(r(-2e9, 2e9)),
      race: i % 10,
    };
    const f = factions[Math.floor(R() * factions.length)];
    const look = PB.personLook({}, data, f);
    persons.push([data, isChildNPCData(data), isNpcFlat(data.billboardArchiveIndex), f, look && { race: look.race, gender: look.gender, faceIndex: look.faceIndex }]);
  }
  const captions = ['Noble knight', 'good-looking man', 'walking', 'Country lass', 'overseer', 'image', 'relaxed', 'monkey', 'bodyguard',
    'blacksmith', 'Priest', 'MONKS', 'Witch doctor', 'Spear', 'Axemen', 'count', 'Countess of x', 'Thieves guild', 'scribe',
    'sages', 'sage', 'a dancer', '', 'Café owner', 'innkeeper', 'Holy man', 'holyman', 'Archer', 'Sorceress', 'Lords'];
  const roles = captions.map((c) => [c, PB.figureRole(c)]);
  const figures = [];
  const rows = { '182/0': { gender: '1', caption: 'Noble knight' }, '182/1': { gender: '?2', caption: 'Witch' }, '182/2': { gender: '0', caption: 'x' }, '184/3': { gender: '2', caption: 'a merchant' } };
  for (const [a, rr, id, race, flats] of [
    [182, 0, 'p1', 'Nord', true], [182, 1, 'p2', 3, true], [182, 2, 'p3', null, true], [184, 3, 'p4', 'Bogus', true],
    [175, 0, 'p5', null, true], [182, 0, 'p6', null, false], [184, 9, 'p7', null, true],
  ]) {
    const ctx = { flats: flats ? { getFlatData: (x, y) => rows[`${x}/${y}`] ?? null } : null, race };
    const look = PB.figureLook({ piece: { id, flat: [a, rr] } }, ctx);
    figures.push([a, rr, id, typeof race === 'number' ? (['Breton', 'Redguard', 'Nord', 'DarkElf', 'HighElf', 'WoodElf', 'Khajiit', 'Argonian'][race - 1] ?? null) : race, flats ? (rows[`${a}/${rr}`] ?? null) : 'unread', look && { race: look.race, gender: look.gender, faceIndex: look.faceIndex }]);
  }
  const turns = [];
  const pn = {};
  let feet = [0, 0, 0];
  for (let i = 0; i < 60; i++) {
    feet = i % 20 === 0 ? v3(10) : feet;
    const eye = v3(20), dt = i % 13 === 0 ? -0.1 : r(0, 0.5);
    const before = pn._mwYaw ?? null;
    PB.personActor(pn, null, feet, eye, dt);
    turns.push([before, feet, eye, dt, pn._mwYaw]);
  }
  return { wardrobes, persons, roles, figures, turns };
}

function roster() {
  // a non-finite key is none, as keyOf reads it: written as null
  const rec = {};
  const frames = [];
  const keys = [null, 1, 1, 'a', 'a', NaN, 2, null, 3.5, Infinity, 'b', 'b', 4];
  for (let i = 0; i < 40; i++) {
    const o = {
      id: 'x', look: null, feet: [0, 0, 0], yaw: i % 9 === 0 ? NaN : r(-3, 3), moving: R() < 0.5, running: R() < 0.5,
      swingKey: keys[i % keys.length], hitKey: keys[(i * 3) % keys.length], dead: [0, -1, 1.7, 3][i % 4], scale: [1, 0, -2, 3][i % 4], drawn: R() < 0.7,
    };
    const a = RB.rosterActor(rec, o);
    frames.push([{ ...o, swingKey: typeof o.swingKey === 'number' && !Number.isFinite(o.swingKey) ? null : o.swingKey, hitKey: typeof o.hitKey === 'number' && !Number.isFinite(o.hitKey) ? null : o.hitKey, look: undefined, feet: undefined }, { yaw: a.yaw, moving: a.moving, running: a.running, drawn: a.drawn, swings: a.swings, strike: a.strike, hits: a.hits, dead: a.dead, scale: a.scale }]);
  }
  const looks = [];
  for (const job of ['courtier', 'priest', 'keeper', 'merchant', 'beggar', 'smith'])
    for (const sex of ['female', 'male']) {
      const res = { id: `r${job}${sex}`, cls: null, sex, race: job === 'smith' ? undefined : 'Nord', job, archive: 357, civvies: 182, face: 3, gender: sex === 'female' ? 1 : 0 };
      const look = RB.residentLook({}, res, { still: true });
      looks.push([res, { race: look.race, gender: look.gender, faceIndex: look.faceIndex ?? null }]);
    }
  return { frames, looks };
}

function budget() {
  const b = NB.createFrameBudget();
  const steps = [];
  const sorted = (n) => Array.from({ length: n }, () => r(0, 4000)).sort((x, y) => x - y);
  for (let i = 0; i < 60; i++) {
    const op = i % 5;
    const lane = ['a', 'b', 'c', 'd'][Math.floor(R() * 4)];
    if (op < 3) {
      const d2 = sorted(Math.floor(R() * 8));
      b.report(lane, Float64Array.from(d2), d2.length);
      steps.push(['report', lane, d2]);
    } else if (op === 3) {
      const k = Math.floor(R() * 20);
      steps.push(['cut', k, b.cut(k), ['a', 'b', 'c', 'd'].map((l) => b.skins(l, 8)), b.lanes]);
    } else if (R() < 0.3) {
      b.drop(lane);
      steps.push(['drop', lane]);
    }
  }
  const shown = [];
  for (let i = 0; i < 20; i++) {
    const a = { feet: [r(-9, 9), i % 7 === 0 ? NaN : r(-9, 9), r(-9, 9)], yaw: i % 5 === 0 ? Infinity : r(-3, 3), moving: R() < 0.5, running: R() < 0.5, drawn: R() < 0.5,
      swings: r(-5, 70000), strike: i % 6, casts: i % 4 === 0 ? NaN : r(0, 9), castRange: 2, hits: r(0, 3e9), dead: [0, 1, 2.9][i % 3], look: { wolf: i % 3 === 0 } };
    shown.push([{ ...a, feet: a.feet.map((x) => (Number.isNaN(x) ? 'NaN' : x)), yaw: Number.isFinite(a.yaw) ? a.yaw : 'Inf', casts: Number.isNaN(a.casts) ? 'NaN' : a.casts }, NB.npcShown(a)]);
  }
  return { steps, shown };
}

function walkers() {
  const runs = [];
  const counts = { 0: 7, 1: 7, 2: 7, 3: 7, 4: 7, 5: 3, 15: 5 };
  for (let w = 0; w < 6; w++) {
    const archive = [357, 399, 182, 184, 1300, 334][w];
    const guard = archive === 399;
    const frameCount = (rec) => counts[rec] ?? 0;
    const p = new ResidentWalker(null, { archive, guard, frameCount });
    p.pos = v3(20);
    const steps = [];
    for (let i = 0; i < 400; i++) {
      const ev = {};
      if (i === 30 && w % 2) (p._talkSeed = Math.floor(R() * 4e9)), (ev.seed = p._talkSeed);
      if (i % 37 === 0) (p.moving = R() < 0.3), (ev.moving = p.moving);
      if (i % 53 === 0) (p.yaw = r(-3, 3)), (ev.yaw = p.yaw);
      if (i === 90) (p.attending = w === 2), (ev.attending = p.attending);
      if (i === 200 && w === 3) p.still({ archive: 1300, record: 2, frameCount: 4 }, 'priest'), (ev.still = [1300, 2, 4, 'priest']);
      if (i === 260 && w === 3) p.still(null), (ev.still = null);
      if (i === 120) (p.pace = 2), (ev.pace = 2);
      const stop = i % 97 > 90;
      const cam = [p.pos[0] + r(-10, 10), 0, p.pos[2] + r(-10, 10)];
      const dt = i % 61 === 0 ? 0 : r(0, 0.2);
      const o = p.update(dt, cam, stop);
      steps.push([ev, cam, dt, stop, o.record, o.frame, o.flip, p.stir, p.shownYaw]);
    }
    runs.push({ archive, guard, nth: w + 1, pos: p.pos, steps });
  }
  return runs;
}

export default function bodies2() {
  return {
    carry: carryPure(), solve: bodySolve(), creatures: creatures(), people: people(), roster: roster(), budget: budget(),
    walkers: walkers(),
  };
}

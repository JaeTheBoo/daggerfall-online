// The player's own rules dfo-actors holds (src/player/: lootStack, activationRace with activate.js's helpers,
// bodyClamp, seatPose, mobileEnemyActivate's door test, classSkins, travelPick, tapRay, moveAxes, enterExit's
// collider-free landings, pointerLock's gate), over scripted and seeded cases. crates/dfo-actors/tests/player.rs
// replays them.
import { part, rng } from './enc.mjs';
import { bodyStack, noteBodyStack, bodyPile, lootPile, bodyStackMark, resetBodyStack, _bodyStackStateForTests } from '../../../src/player/lootStack.js';
import { raceActivation, raceWinner } from '../../../src/player/activationRace.js';
import { answersPress, MOBILE_NPC_ACTIVATION_DISTANCE } from '../../../src/player/activate.js';
import { keepOffBodies } from '../../../src/player/bodyClamp.js';
import { seatTopByte, seatTopOf, seatRigInput, saddleRigInput } from '../../../src/player/seatPose.js';
import { youSeeEnemyText, yieldsToDoor, hostileToMe } from '../../../src/player/mobileEnemyActivate.js';
import { CLASS_SKINS, FOOT_SKIN_COUNT, classRecordScale, classSkinOf, classSkinLabel, classRecord, classFrame } from '../../../src/player/classSkins.js';
import { canvasPoint, classifyPick } from '../../../src/player/travelPick.js';
import { ndcFromScreen, rayDirFromScreen, projectToScreen } from '../../../src/player/tapRay.js';
import { multiply } from '../../../src/world/mat4.js';
import { MoveAxes, setAxisLimitsProvider } from '../../../src/player/moveAxes.js';
import * as EE from '../../../src/player/enterExit.js';
import { CAPSULE_RADIUS, CAPSULE_HEIGHT } from '../../../src/player/motor.js';
import * as PL from '../../../src/player/pointerLock.js';

const P = part('player');
const R = rng(31);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const BAD = [NaN, Infinity, -Infinity, -0, 0, 1e-9, 1e9];
const num = (lo, hi) => (R() < 0.08 ? pick(BAD) : lo + R() * (hi - lo));
const v3 = (lo, hi) => [num(lo, hi), num(lo, hi), num(lo, hi)];
// past the Iliac Bay: world metres far out from the origin
const FAR = [[0, 0], [250000, -310000], [-480000, 120000]];

// ---- lootStack.js ---------------------------------------------------------------------------------------------
// `world` is the ray's answer per key ({d, reach}, or absent when occluded); `nearest` is the ray's strict-< pick
const nearestOf = (world) => (ts) => {
  let best = null;
  for (const t of ts) {
    const w = world[t.key];
    if (!w) continue;
    if (best === null || w.d < best.distance) best = { key: t.key, distance: w.d, reach: w.reach };
  }
  return best;
};
resetBodyStack();
for (let i = 0; i < 90; i++) {
  const n = 1 + Math.floor(R() * 6);
  const targets = [];
  const world = {};
  for (let k = 0; k < n; k++) {
    const key = `t${Math.floor(R() * 8)}`;
    if (targets.some((t) => t.key === key)) continue;
    const body = R() < 0.7;
    targets.push(body ? { key, body: true } : { key });
    if (R() < 0.9) world[key] = { d: R() < 0.1 ? pick([NaN, Infinity, 3, 3]) : R() * 5, reach: R() < 0.1 ? NaN : 3 };
  }
  const near = nearestOf(world);
  const first = R() < 0.15 ? null : near(targets);
  const ret = noteBodyStack(first, targets, near);
  const describe = {};
  for (let k = 0; k < 8; k++) if (R() < 0.6) describe[`t${k}`] = { name: `B${k}`, count: Math.floor(R() * 4) };
  const keys = R() < 0.2 ? targets.map((t) => t.key) : null;
  const probe = Array.from({ length: 8 }, (_, k) => `t${k}`);
  const opened = [];
  const piles = probe.map((k) => {
    const p = lootPile(k, { keys, describe: (x) => describe[x] ?? null, open: (x) => opened.push([k, x]) });
    if (p) for (const x of probe) p.open(x);
    return p ? { bodies: p.bodies, current: p.current } : null;
  });
  P.put('loot', { targets, world, first, describe, keys, reset: i % 17 === 16 }, {
    ret,
    stack: first ? bodyStack(first, targets, near).map((h) => h.key) : [],
    seen: _bodyStackStateForTests().seen,
    piles: probe.map((k) => bodyPile(k)),
    marks: probe.map((k) => bodyStackMark(k)?.count ?? null),
    loot: piles,
    opened,
  });
  if (i % 17 === 16) resetBodyStack();
}

// ---- activationRace.js ----------------------------------------------------------------------------------------
const FAMS = ['gate', 'broker', 'camp', 'water', 'wagon', 'horseCart', 'dragon', 'boat', 'torch', 'corpse', 'pile', 'ground', 'person', 'peer', 'foe'];
const mkPick = (key) => {
  const p = { key, distance: R() < 0.25 ? pick([1, 2, 2, 3, NaN, Infinity]) : R() * 8, reach: R() < 0.1 ? NaN : pick([2, 3, 6.4]) };
  if (R() < 0.2) p.yields = true;
  if (R() < 0.15) p.ally = true;
  return p;
};
for (let i = 0; i < 200; i++) {
  const e = {};
  for (const f of FAMS) if (R() < 0.35) e[f] = mkPick(f);
  if (i % 5 === 0) e.foe = { ...mkPick('foe'), ally: true };
  const w = raceWinner(e);
  P.put('winner', e, { key: w?.key ?? null, answers: answersPress(w) });
}
const RACERS = ['corpse', 'pile', 'torch', 'wagon', 'horseCart', 'dragon', 'camp', 'water', 'gate', 'broker', 'boat', 'door'];
for (let i = 0; i < 200; i++) {
  const o = {};
  for (const f of RACERS) if (R() < 0.35) o[f] = mkPick(f);
  if (R() < 0.3) o.doorDistance = pick([1, 2.5, Infinity, NaN, R() * 6]);
  o.personDistances = Array.from({ length: Math.floor(R() * 3) }, () => (R() < 0.1 ? NaN : R() * 8));
  const r = raceActivation(o);
  P.put('race', { ...o, doorDistance: o.doorDistance ?? null }, {
    ...r,
    loot: r.loot?.key ?? null,
    drop: r.drop?.key ?? null,
    next: r.next ? { key: r.next.key, distance: r.next.distance } : null,
  });
}
P.put('npcReach', [], MOBILE_NPC_ACTIVATION_DISTANCE);

// ---- bodyClamp.js ---------------------------------------------------------------------------------------------
for (let i = 0; i < 120; i++) {
  const [ox, oz] = pick(FAR);
  const pos = [ox + num(-1, 1), num(-1, 1), oz + num(-1, 1)];
  const prev = R() < 0.3 ? pos.slice() : [pos[0] + (R() - 0.5), pos[1], pos[2] + (R() - 0.5)];
  const bodies = Array.from({ length: Math.floor(R() * 4) }, () => ({
    r: num(0.1, 1), h: num(0.2, 2), cx: ox + num(-1, 1), cy: num(-1.5, 1), cz: oz + num(-1, 1),
  }));
  if (R() < 0.1 && bodies.length) Object.assign(bodies[0], { cx: pos[0], cz: pos[2] });
  const half = R() < 0.2;
  const held = R() < 0.1;
  const m = {
    pos: pos.slice(), _prevPos: prev, height: pick([1.8, 0.9]), grounded: R() < 0.7, jumping: R() < 0.2, swimming: false, levitating: false,
    _airVelX: num(-3, 3), _airVelZ: num(-3, 3), freezeMotor: held ? 1 : 0, moves: [],
  };
  m.collider = {
    cover: { near: (_p, _r, cb) => { for (const b of bodies) cb(b, b.cx, b.cy, b.cz); } },
    move: (p, dx, dy, dz, _h, snap) => { const k = half ? 0.5 : 1; p[0] += dx * k; p[1] += dy * k; p[2] += dz * k; m.moves.push([dx, dz, snap]); },
  };
  const a = { pos, prev, height: m.height, snap: m.grounded && !m.jumping, air: [m._airVelX, m._airVelZ], bodies, radius: pick([0.35, 0.5]), half, held };
  keepOffBodies(m, a.radius);
  P.put('keepOff', a, { pos: m.pos, air: [m._airVelX, m._airVelZ], moves: m.moves });
}

// ---- seatPose.js ----------------------------------------------------------------------------------------------
for (const x of [0, -0, 0.05, 0.8, 0.825, 0.875, 1.999, 2, 2.1, 5, -1, NaN, Infinity, 1e-9, 0.025, 0.075]) P.put('seatTopByte', [x], seatTopByte(x));
for (const x of [0, 1, 2, 16, 40, 41, 1.5, -1, NaN, Infinity, -0]) P.put('seatTopOf', [x], seatTopOf(x));
for (let i = 0; i < 24; i++) {
  const [ox, oz] = pick(FAR);
  const feet = [ox + num(-5, 5), num(-5, 5), oz + num(-5, 5)];
  const yaw = R() < 0.2 ? pick([0, Math.PI, -Math.PI / 2, -0, NaN]) : num(-7, 7);
  const race = { weight: pick([1, 0.9, 1.1]), height: pick([1, 0.95, 1.08]) };
  const top = num(0.4, 1.2);
  P.put('seat', { feet, yaw, top, race }, seatRigInput(feet, yaw, top, race));
  const saddle = { seat: [feet[0] + num(-1, 1), feet[1] + num(1, 2), feet[2] + num(-1, 1)], yaw, lean: R() < 0.3 ? undefined : num(-0.5, 1.5) };
  P.put('saddle', { feet, saddle: { ...saddle, lean: saddle.lean ?? null }, race }, saddleRigInput(feet, saddle, race));
}

// ---- mobileEnemyActivate.js -----------------------------------------------------------------------------------
for (const nm of ['Orc', 'imp', 'Imp', 'Ancient Lich', '', 'Ülf', 'uthgerd', 'rat', 'Zombie', '🐀']) P.put('youSee', [nm], youSeeEnemyText(nm));
for (let i = 0; i < 80; i++) {
  const flags = { companion: R() < 0.2, puppet: R() < 0.3, pupMine: R() < 0.5, hostile: R() < 0.5 };
  const none = R() < 0.1;
  const foe = none ? null : { companion: flags.companion ? {} : undefined, puppet: flags.puppet, _pupMine: flags.pupMine, ai: { isHostile: flags.hostile } };
  const behind = pick([0, 1, 3.2, 3.2000001, 5, Infinity, NaN, R() * 4]);
  const steal = R() < 0.2;
  P.put('door', { foe: none ? null : flags, behind, steal }, { yields: yieldsToDoor(foe, behind, steal ? 'steal' : null), hostile: hostileToMe(foe) });
}

// ---- classSkins.js --------------------------------------------------------------------------------------------
P.put('skinsManifest', CLASS_SKINS, FOOT_SKIN_COUNT);
const archives = [...CLASS_SKINS.map((s) => s.archive), 0, 9999];
for (const a of archives) for (const rec of [0, 1, 5, 12, 20, 24, 25, 29, 1.5, -1, NaN]) P.put('skinScale', [a, rec], classRecordScale(a, rec));
for (const of of [-1, 0, 15, 16, 17, 16 + CLASS_SKINS.length - 1, 16 + CLASS_SKINS.length, 16.5, NaN, Infinity]) {
  const s = classSkinOf(of);
  P.put('skinOf', [of], s ? { archive: s.archive, label: classSkinLabel(s) } : null);
}
const TABLES = ['Idle', 'Move', 'Death', 'IdleMelee', 'MoveMelee', 'AttackMelee', 'IdleRanged', 'MoveRanged', 'AttackRanged', 'IdleSpell', 'MoveSpell', 'AttackSpell', 'Swim', ''];
for (let i = 0; i < 160; i++) {
  const si = Math.floor(R() * CLASS_SKINS.length);
  const skin = CLASS_SKINS[si];
  const table = pick(TABLES);
  const offset = Math.floor(R() * 5);
  const record = classRecord(skin, table, offset);
  const rec = record ?? pick([0, 3, 30, -1, 2.5]);
  const frame = R() < 0.1 ? pick([NaN, -3, 1e10, 2.7]) : Math.floor(R() * 8);
  const tf = R() < 0.1 ? pick([0, NaN, -2, 2.5]) : 1 + Math.floor(R() * 8);
  P.put('skinFrame', { si, table, offset, rec, frame, tf }, { record, frame: classFrame(skin, rec, frame, tf) });
}

// ---- travelPick.js --------------------------------------------------------------------------------------------
for (let i = 0; i < 30; i++) {
  const hit = R() < 0.2 ? null : { point: R() < 0.5 ? [1, 2, 3] : null, unbuilt: R() < 0.5 };
  const place = R() < 0.4 ? { id: 7 } : null;
  const water = R() < 0.4;
  const rect = R() < 0.3 ? null : { left: num(-50, 50), top: num(-50, 50) };
  const cx = num(-100, 900);
  const cy = num(-100, 900);
  P.put('pick', { hit: !!hit?.point, unbuilt: !!hit?.unbuilt, place: !!place, water, rect, cx, cy }, { kind: classifyPick({ hit, place, water }).kind, cp: canvasPoint(cx, cy, rect) });
}

// ---- tapRay.js ------------------------------------------------------------------------------------------------
const perspective = (fovy, aspect, near, far) => {
  const f = 1 / Math.tan(fovy / 2), nf = 1 / (near - far);
  return new Float32Array([f / aspect, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) * nf, -1, 0, 0, 2 * far * near * nf, 0]);
};
const lookView = (eye, yaw, pitch) => {
  const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch);
  const r = [cy, 0, -sy], u = [sy * sp, cp, cy * sp], b = [sy * cp, -sp, cy * cp];
  const d = (a) => -(a[0] * eye[0] + a[1] * eye[1] + a[2] * eye[2]);
  return new Float32Array([r[0], u[0], b[0], 0, r[1], u[1], b[1], 0, r[2], u[2], b[2], 0, d(r), d(u), d(b), 1]);
};
for (let i = 0; i < 80; i++) {
  const [ox, oz] = pick(FAR);
  const eye = [ox + R() * 10, R() * 5, oz + R() * 10];
  const w = pick([800, 1280, 375, 0]), h = pick([600, 720, 812]);
  const proj = i % 23 === 22 ? new Float32Array(16) : perspective(pick([1, 1.2, 0.6]), w / h, 0.1, 2000);
  const view = lookView(eye, R() * 7 - 3.5, R() * 2 - 1);
  const rect = R() < 0.5 ? null : { x: R() * 0.2, y: R() * 0.3, w: 0.5 + R() * 0.5, h: 0.5 + R() * 0.5 };
  const sx = num(-50, w + 50), sy = num(-50, h + 50);
  const p = [eye[0] + num(-30, 30), eye[1] + num(-10, 10), eye[2] + num(-30, 30)];
  const behind = R() < 0.5;
  const giveProduct = R() < 0.5;
  const pv = giveProduct ? multiply(proj, view) : null;
  P.put('tap', { sx, sy, w, h, proj, view, eye, rect, p, behind, pv: giveProduct }, {
    ndc: ndcFromScreen(sx, sy, w, h, rect),
    dir: rayDirFromScreen(sx, sy, w, h, proj, view, eye, rect),
    proj: projectToScreen(p, w, h, proj, view, rect, behind, pv),
  });
}

// ---- moveAxes.js ----------------------------------------------------------------------------------------------
for (let i = 0; i < 40; i++) {
  const ax = new MoveAxes();
  const steps = [];
  const out = [];
  for (let s = 0; s < 25; s++) {
    const held = { forwards: R() < 0.4, backwards: R() < 0.2, left: R() < 0.3, right: R() < 0.3, autorun: R() < 0.1 };
    if (R() < 0.2) held.analog = { x: num(-1.5, 1.5), y: num(-1.5, 1.5) };
    const dt = R() < 0.05 ? pick([0, 1, NaN, 0.5]) : R() * 0.05;
    const acc = i % 3 !== 0 && R() < 0.95;
    const limits = R() < 0.25 ? { negVertical: R() < 0.5 ? R() : undefined, negHorizontal: R() < 0.5 ? R() : undefined, posHorizontal: R() < 0.5 ? R() : undefined } : null;
    setAxisLimitsProvider(limits ? () => limits : null);
    const r = ax.update(dt, held, { acceleration: acc });
    steps.push({ dt, held: { ...held, analog: held.analog ? [held.analog.x, held.analog.y] : null }, acc, limits: limits && { nv: limits.negVertical ?? null, nh: limits.negHorizontal ?? null, ph: limits.posHorizontal ?? null } });
    out.push([r.forward, r.strafe, ax.horizontal, ax.vertical]);
  }
  setAxisLimitsProvider(null);
  P.put('axes', steps, out);
}

// ---- enterExit.js ---------------------------------------------------------------------------------------------
P.put('capsule', [], [CAPSULE_RADIUS, CAPSULE_HEIGHT, EE.ENTER_DOOR_OFFSET, EE.EXIT_DOOR_OFFSET, EE.MARKER_UP_OFFSET, EE.DUNGEON_EXIT_OFFSET, EE.LADDER_HALF, EE.LADDER_MODEL_ID]);
const mkDoor = (ox, oz) => {
  const a = R() * 7, s = R() < 0.1 ? 0 : 1;
  const c = Math.cos(a) * s, sn = Math.sin(a) * s;
  const matrix = new Float32Array([c, 0, -sn, 0, 0, s, 0, 0, sn, 0, c, 0, ox + num(-40, 40), num(-20, 20), oz + num(-40, 40), 1]);
  return { matrix, centre: { x: num(-2, 2), y: num(-2, 2), z: num(-2, 2) }, normal: { x: R() - 0.5, y: 0, z: R() - 0.5 }, size: { x: R() * 2, y: 2 + R(), z: R() * 0.3 } };
};
const flatDoor = (d) => ({ matrix: d.matrix, centre: [d.centre.x, d.centre.y, d.centre.z], normal: [d.normal.x, d.normal.y, d.normal.z], size: [d.size.x, d.size.y, d.size.z] });
const finite = (d) => [...d.matrix, d.centre.x, d.centre.y, d.centre.z].every(Number.isFinite);
for (let i = 0; i < 60; i++) {
  const [ox, oz] = pick(FAR);
  const doors = Array.from({ length: Math.floor(R() * 5) }, () => mkDoor(ox, oz));
  const markers = Array.from({ length: Math.floor(R() * 4) }, () => [ox + num(-40, 40), num(-20, 20), oz + num(-40, 40)]);
  const ext = [ox + num(-40, 40), num(-5, 5), oz + num(-40, 40)];
  const thr = num(-20, 20);
  // byDistance's sort is only well defined over finite distances
  const sorted = doors.every(finite) && [...markers, ext].flat().every(Number.isFinite);
  const tried = [];
  const ladderMarkers = Array.from({ length: Math.floor(R() * 4) }, () => ({ type: pick([1, 2, 3]), x: ox + num(-5, 5), y: num(-10, 10), z: oz + num(-5, 5) }));
  const ladder = R() < 0.5 ? null : new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, ox + num(-5, 5), num(-10, 10), oz + num(-5, 5), 1]);
  P.put('doors', { doors: doors.map(flatDoor), markers, ext, thr, sorted, ladderMarkers, ladder, origin: [ox, oz] }, {
    pos: doors.map(EE.doorWorldPosition),
    normal: doors.map(EE.doorWorldNormal),
    aabb: doors.map(EE.doorWorldAabb),
    interior: EE.interiorLanding(ext, markers, doors),
    stands: sorted ? EE.interiorLanding(ext, markers, doors, (at) => (tried.push(at), at[1] > thr)) : null,
    tried,
    closest: EE.closestDoorTo(ext, doors),
    lowest: EE.findLowestOuterInteriorDoor(doors, [ox, 0, oz]),
    dungeon: EE.dungeonEntranceLanding(doors),
    exterior: EE.exteriorLanding(ext, doors),
    ladder: EE.climbLadder(ext, ladderMarkers, { LADDER_TOP: 1, LADDER_BOTTOM: 2 }, ladder),
    feet: EE.repositionFeetY(pick([thr, NaN, Infinity]), ext[1], pick([1.8, 0.9])),
  });
}
for (const [t, c, h] of [[0, 1, 1.8], [NaN, 1, 1.8], [-Infinity, 0, 1.8], [Infinity, 0, 1.8], [5, 5.1, 0.9], [-0, -0, 0]]) P.put('feet', [t, c, h], EE.repositionFeetY(t, c, h));

// ---- pointerLock.js -------------------------------------------------------------------------------------------
P.put('cursorConsts', [], [PL.PAGE_RELEASE_MS, PL.ESCAPE_DELIVERY_MS, PL.REAL_ESCAPE_MS, PL.TOUCH_UNLOCK_MS, PL.INPUT_BOX_TOGGLE_REFUSAL_MS, PL.SHELL_RELOCK_MS, PL.RELOCK_GRACE_MS, PL.FREE_MOUSE_ACTION]);
{
  // one script over the module's state: each op and its answer
  const ops = [];
  const releases = [];
  let t = 0;
  for (let i = 0; i < 200; i++) {
    const k = Math.floor(R() * 6);
    t += pick([0, 50, 100, 299.9, 300, 300.1, 1000]);
    if (k === 0) { PL.noteInputBoxClosed(t); ops.push(['close', t, null]); }
    else if (k === 1) ops.push(['refused', t, PL.cursorToggleRefused(t)]);
    else if (k === 2) ops.push(['toggle', 0, PL.toggleCursorActive(null)]);
    else if (k === 3) { const b = R() < 0.5; PL.setCursorActive(b); ops.push(['set', b ? 1 : 0, PL.cursorActive()]); }
    else if (k === 4) { releases.push(PL.holdCursor()); ops.push(['hold', releases.length - 1, PL.cursorHeld()]); }
    else if (releases.length) { const j = Math.floor(R() * releases.length); ops.push(['release', j, releases[j](), PL.cursorHeld()]); }
  }
  P.put('cursor', [], ops);
}

console.log(`player: ${P.done()} cases`);

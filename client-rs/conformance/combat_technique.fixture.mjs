// The weapon techniques: drives the real roster (src/combat/technique/techniqueRoster.js), a technique's blow
// (techniqueBlow.js), the Volley's fall (volleyFall.js) and the technique key's pure laws (src/combat/techniques.js)
// with scripted inputs over three made-up worlds, and writes what they answered. crates/dfo-combat/tests/technique.rs
// builds the same worlds and compares every number bit for bit. Numbers that JSON cannot hold are written as strings
// ("NaN", "Infinity", "-Infinity", "-0").
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as R from '../../src/combat/technique/techniqueRoster.js';
import * as B from '../../src/combat/technique/techniqueBlow.js';
import * as V from '../../src/combat/technique/volleyFall.js';
import * as T from '../../src/combat/techniques.js';
import { weaponSkillUsed } from '../../src/characters/weapons.js';
import { groundHit } from '../../src/player/groundRay.js';
import { isBackFacing } from '../../src/characters/enemy/enemyMotor.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';
import { techniqueLineOf } from '../../src/systems/loot/lootRarity.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures/combat/technique');
mkdirSync(out, { recursive: true });

/** A number as JSON holds it, the ones it cannot as strings. */
const n = (x) =>
  typeof x !== 'number' ? x : Number.isNaN(x) ? 'NaN' : x === Infinity ? 'Infinity' : x === -Infinity ? '-Infinity' : Object.is(x, -0) ? '-0' : x;
/** Every number in a value, deep. */
const enc = (v) =>
  Array.isArray(v) || ArrayBuffer.isView(v)
    ? Array.from(v, enc)
    : v && typeof v === 'object'
      ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, enc(x)]))
      : n(v);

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
const rnd = rng(7);
const span = (lo, hi) => lo + (hi - lo) * rnd();
const pick = (list) => list[Math.floor(rnd() * list.length)];

// ---- the worlds: planes with bounds, and a terrain ------------------------------------------------------------------
// A plane: [axis, value, lo0, hi0, lo1, hi1] - the other two axes' bounds, in axis order.
const WORLDS = {
  outdoor: { planes: [[0, 12, -5, 6, -50, 50]], ground: (x, z) => 0.05 * x - 0.03 * z + (x > 5 ? 1 : 0) },
  indoor: { planes: [[1, 0, -50, 50, -50, 50], [1, 2.8, -50, 50, -50, 50], [0, 8, -1, 4, -50, 50], [2, 15, -50, 50, -1, 4]], ground: null },
  beam: { planes: [[1, 3, 2, 6, -50, 50]], ground: () => 0 },
};
function raycast(w, o, d, max) {
  let best = Infinity;
  for (const [a, v, l0, h0, l1, h1] of w.planes) {
    if (d[a] === 0) continue;
    const t = (v - o[a]) / d[a];
    if (!(t >= 0) || t > max) continue;
    const [b, c] = a === 0 ? [1, 2] : a === 1 ? [0, 2] : [0, 1];
    const pb = o[b] + d[b] * t, pc = o[c] + d[c] * t;
    if (pb >= l0 && pb <= h0 && pc >= l1 && pc <= h1 && t < best) best = t;
  }
  return best;
}
function collider(name) {
  const w = WORLDS[name];
  const c = {
    raycast: (o, d, max) => raycast(w, o, d, max),
    heightAt: (x, z) => (w.ground ? w.ground(x, z) : -Infinity),
  };
  if (w.ground)
    c.surfaceHit = (o, d, max) => {
      const m = raycast(w, o, d, max);
      const best = Math.min(m, groundHit(o, d, Math.min(max, m), c));
      return Number.isFinite(best) ? { dist: best } : null;
    };
  return c;
}

const fixture = {};

// ---- the roster -----------------------------------------------------------------------------------------------------
fixture.roster = R.TECHNIQUE_IDS.map((id) => ({ id, ...enc({ ...R.TECHNIQUES[id] }) }));
fixture.consts = enc({
  max: R.TECHNIQUE_MAX_SPEED,
  bands: R.TECHNIQUE_BANDS,
  perMille: R.TECHNIQUE_PER_MILLE,
  chip: R.TECH_CHIP_COLOUR,
  bodyRadius: B.TECH_BODY_RADIUS,
  reachUp: B.TECH_REACH_UP,
  pointBlank: B.TECH_POINT_BLANK,
  dashApex: T.DASH_APEX,
  drop: T.TECH_DROP_MAX,
  rise: T.TECH_RISE_MAX,
  color: T.TECH_COLOR,
  bad: T.TECH_BAD_COLOR,
  texts: [T.NO_TECHNIQUE_TEXT, T.LADDER_OFF_TEXT, T.DUEL_TEXT, T.TIRED_TEXT, T.SHEATHED_TEXT, T.NO_AMMO_TEXT, T.OUT_OF_REACH_TEXT, T.NO_FOE_TEXT, T.CANNOT_LEAP_TEXT, T.NOT_HERE_TEXT, T.BEAST_TEXT, T.noSignatureText(), T.GAUNTLETS_TEXT, T.NO_ROOM_TEXT, T.UNKNOWN_TECHNIQUE, T.CHIP_UNBOUND],
});

// every template a piece may hold, in each group: the skill it swings with and the family the roster gives it
const templates = [...Array(300).keys(), ...Array.from({ length: 50 }, (_, i) => 515 + i), 1.5, null];
fixture.families = [];
for (const group of ['Weapons', 'Armor', 'Books'])
  for (const t of templates) {
    const item = { group, templateIndex: t };
    const fam = R.techniqueFamily(item);
    fixture.families.push({ group, t, skill: Number.isInteger(t) ? weaponSkillUsed(t) : null, fam, fits: R.techniquesFor(item) });
  }

const VALUES = [-5, 0, 1, 7.9, 15, 33, 50, 100, 2 ** 31 + 5, -(2 ** 32) + 3, NaN, Infinity, 1e300];
fixture.parts = [];
for (const id of [...R.TECHNIQUE_IDS, 'nope'])
  for (const v of VALUES) fixture.parts.push(enc({ id, v, parts: R.techniqueParts(id, v), brief: R.techniqueBrief(id, v) }));
fixture.mult = [];
for (let i = 0; i < 200; i++) {
  const base = pick([0.5, 1.2, 1.8, span(0, 3)]), v = pick([...VALUES, span(-20, 120)]);
  fixture.mult.push(enc([base, v, R.techniqueMult(base, v)]));
}

// ---- the blow -------------------------------------------------------------------------------------------------------
const maybe = (p, f) => (rnd() < p ? f() : null);
const v3 = (r) => [span(-r, r), span(-1, 1), span(-r, r)];
fixture.reaches = [];
for (let i = 0; i < 700; i++) {
  const foe = { id: i % 3, ai: { feet: maybe(0.9, () => v3(6)), radius: maybe(0.2, () => span(0.3, 3)) }, radius: maybe(0.2, () => span(0.2, 1)) };
  if (foe.ai.feet && rnd() < 0.05) foe.ai.feet[1] = span(-5, 5);
  const lane = maybe(0.25, () => {
    const a = span(-4, 4);
    return { from: [span(-2, 2), span(-2, 2)], dir: [Math.sin(a), Math.cos(a)], len: span(0, 8), halfW: span(0.2, 1) };
  });
  const blow = {
    lane,
    target: maybe(0.15, () => Math.floor(rnd() * 3)),
    arc: pick(['all', 'view', span(0, 3)]),
    reach: span(0, 4),
    feet: maybe(0.85, () => v3(2)),
    yaw: span(-7, 7),
  };
  const sight = { dist: span(0, 6), inView: rnd() < 0.6, losClear: rnd() < 0.9 };
  // the JS's target is an object: a foe of the same id is the target
  const jsBlow = { ...blow, target: blow.target == null ? null : blow.target === foe.id ? foe : {} };
  fixture.reaches.push(enc({ foe, blow, sight, reaches: B.blowReaches(jsBlow, foe, sight) }));
}
fixture.mults = [];
for (let i = 0; i < 300; i++) {
  const mult = pick([1.2, NaN, span(0, 3)]), wounded = pick([0, 1, -1, span(0, 2)]);
  const share = pick([null, 0, 1, span(-0.5, 1.5)]);
  const entity = share == null ? { relayHealth: true } : { health: share * 100, maxHealth: 100 };
  const damage = pick([0, -3, 1, 7, span(0, 50), 0.2]);
  const m = B.blowMult({ mult, wounded }, { entity });
  // the share as the JS's healthShare reads it (health / maxHealth)
  fixture.mults.push(enc({ mult, wounded, share: share == null ? null : (share * 100) / 100, m, damage, scaled: B.scaleBlowDamage(damage, m) }));
}

// ---- the volley -----------------------------------------------------------------------------------------------------
fixture.points = [];
for (let n = 0; n < 9; n++)
  for (const turn of [0, 0.25, span(0, 1)]) fixture.points.push(enc({ n, turn, radius: 3.5, centre: [1, 2, 3], pts: V.volleyPoints([1, 2, 3], 3.5, n, turn) }));
fixture.shafts = [];
for (let i = 0; i < 120; i++) {
  const world = pick(Object.keys(WORLDS));
  const centre = [span(-10, 10), world === 'indoor' ? 0 : span(-1, 1), span(-10, 10)];
  const feet = rnd() < 0.1 ? [...centre] : [span(-15, 15), 0, span(-15, 15)];
  const count = Math.floor(span(1, 7)), turn = rnd();
  fixture.shafts.push(enc({ world, centre, feet, count, turn, fall: V.volleyShafts(R.TECHNIQUES.volley, centre, feet, count, turn, collider(world)) }));
}

// ---- the aim --------------------------------------------------------------------------------------------------------
fixture.launches = [];
for (let i = 0; i < 400; i++) {
  const from = v3(5), to = [span(-12, 12), span(-5, 5), span(-12, 12)];
  if (rnd() < 0.05) to[0] = from[0], to[2] = from[2];
  const apex = pick([0.25, 1.2, 1.6, span(0, 3)]), max = pick([12, span(1, 20)]);
  fixture.launches.push(enc({ from, to, apex, max, fl: T.launchTo(from, to, apex, max) }));
}
const foeList = () =>
  Array.from({ length: Math.floor(span(0, 6)) }, (_, k) => ({
    id: k,
    dead: rnd() < 0.1,
    duel: rnd() < 0.05,
    ai: { feet: maybe(0.95, () => [span(-12, 12), span(-0.5, 1.5), span(-12, 12)]), yaw: maybe(0.9, () => span(-4, 4)), height: maybe(0.3, () => span(1, 3)), radius: maybe(0.1, () => span(0.3, 2)) },
  }));
const foeRec = (f) => ({ id: f.id, dead: f.dead, feet: f.ai.feet, yaw: f.ai.yaw, height: f.ai.height, aiRadius: f.ai.radius, playerBody: !!f.duel });
fixture.aims = [];
const aimIds = R.TECHNIQUE_IDS.filter((id) => R.TECHNIQUES[id].aim);
for (let i = 0; i < 400; i++) {
  const world = pick(Object.keys(WORLDS));
  const c = collider(world);
  const feet = [span(-6, 6), world === 'outdoor' ? 0 : 0, span(-6, 6)];
  if (world === 'outdoor') feet[1] = 0.05 * feet[0] - 0.03 * feet[2] + (feet[0] > 5 ? 1 : 0);
  const cam = { pos: maybe(0.97, () => [feet[0], feet[1] + 1.6, feet[2]]), feet: maybe(0.97, () => feet), yaw: maybe(0.95, () => span(-4, 4)), pitch: maybe(0.95, () => span(-0.9, 0.4)) };
  const foes = foeList();
  const id = pick(aimIds);
  const target = T.aimFor(R.TECHNIQUES[id], cam, c, foes);
  const look = [Math.sin(cam.yaw ?? 0) * Math.cos(cam.pitch ?? 0), Math.sin(cam.pitch ?? 0), Math.cos(cam.yaw ?? 0) * Math.cos(cam.pitch ?? 0)];
  const eye = cam.pos ?? [0, 1.6, 0];
  const under = T.foeUnderLook(eye, look, 9, c, foes);
  const p = [span(-10, 10), span(-1, 4), span(-10, 10)];
  fixture.aims.push(
    enc({
      world,
      cam,
      feet,
      foes: foes.map(foeRec),
      id,
      target: { ...target, foe: target.foe ? foes.indexOf(target.foe) : null },
      under: under ? foes.indexOf(under) : null,
      floor: T.floorUnder(p, c),
      p,
      ground: T.groundAim(eye, look, feet, c, 9),
      apex: T.flightApex(feet, p, 1.6, 1.75, c),
      blow: T.swingBlow(id, 20, cam),
      backs: (() => { const s = T.backsAt(cam.feet, foes); return s ? foes.filter((f) => s.has(f)).map((f) => foes.indexOf(f)) : null; })(),
    }),
  );
}
fixture.blows = R.TECHNIQUE_IDS.map((id) => enc({ id, blow: T.swingBlow(id, 25, { feet: [1, 2, 3], yaw: 0.5 }) }));
fixture.backFacing = [];
for (let i = 0; i < 800; i++) {
  const yaw = pick([0, Math.PI, span(-20, 20)]), feet = v3(5), viewer = rnd() < 0.05 ? [...feet] : v3(5);
  fixture.backFacing.push(enc([yaw, feet, viewer, isBackFacing(yaw, feet, viewer)]));
}

// ---- the key: prices and refusals -----------------------------------------------------------------------------------
fixture.fatigue = [0, 4, 5, 6, 0.3, -2, NaN, 1e-3].map((f) => enc([f, T.techniqueFatigue({ fatigue: f })]));
fixture.texts = [['Volley', 3], ['Cleave', 11]].map(([name, s]) => [T.notReadyText(name, s), T.readyAgainText(name)]);
const BOW = { group: 'Weapons', templateIndex: 120 };
fixture.refusals = [];
for (let i = 0; i < 600; i++) {
  const id = pick(R.TECHNIQUE_IDS);
  const tech = R.TECHNIQUES[id];
  const known = rnd() < 0.8;
  const signature = rnd() < 0.3 ? 'ranger' : undefined;
  const hand = rnd() < 0.1 ? null : { id, value: 10, tech, item: BOW, known, ...(signature ? { signature } : {}) };
  const key = rnd() < 0.15 ? 2 : 1;
  const ladder = rnd() < 0.85;
  setPref('lootRarity', ladder);
  const claws = rnd() < 0.03;
  const weaponIn = rnd() < 0.7;
  const glovesLine = rnd() < 0.3;
  const sheathed = rnd() < 0.05;
  const ready = rnd() < 0.92;
  const gunBusy = rnd() < 0.03;
  const fatigue = pick([0, 300, 392, 393, 1000, span(0, 800)]);
  const canFire = rnd() < 0.9;
  const ammo = pick([0, 1, 5]);
  const motor = maybe(0.9, () => ({
    climbing: rnd() < 0.05, onWall: rnd() < 0.03, parkour: rnd() < 0.03, swimming: rnd() < 0.03, onExteriorWater: rnd() < 0.03,
    playerSwimming: rnd() < 0.03, levitating: rnd() < 0.03, slowFalling: rnd() < 0.1, grounded: rnd() < 0.8, riding: rnd() < 0.03, down: rnd() < 0.03,
  }));
  const weapon = claws ? { werecreatureClaws: true } : weaponIn ? BOW : null;
  const gloves = glovesLine ? { group: 'Armor', templateIndex: 103, affixes: [{ id: 'technique', param: 'kick', value: 10 }] } : null;
  const ctx = {
    entity: { fatigue, equip: { slots: { [EQUIP_SLOTS.Gloves]: gloves } }, items: ammo ? [{ templateIndex: ARROW_TEMPLATE, stackCount: ammo }] : [] },
    pw: { weapon, sheathed, machine: gunBusy ? { ranged: true, isBow: false, state: 'StrikeDown', now: 0, cooldownUntil: 0 } : { ranged: false, state: 'Idle' } },
    ready,
    door: {
      ...(canFire ? { fireArrow: () => {} } : {}),
      ...(motor
        ? { motor: () => ({ climb: { isClimbing: motor.climbing }, _wall: motor.onWall, _pkMove: motor.parkour, swimming: motor.swimming, onExteriorWater: motor.onExteriorWater, isPlayerSwimming: motor.playerSwimming, levitating: motor.levitating, slowFalling: motor.slowFalling, grounded: motor.grounded, riding: motor.riding, isDown: () => motor.down }) }
        : {}),
    },
  };
  const why = T.refusal(hand, ctx, key);
  fixture.refusals.push(
    enc({ id, hasHand: !!hand, known, signature: signature ?? null, key, ladder, claws, weaponIn: weaponIn && !claws, glovesLine: !!techniqueLineOf(gloves), sheathed, ready, gunBusy, fatigue, canFire, ammo, motor, why: why === true ? true : (why ?? null) }),
  );
}
setPref('lootRarity', true);

writeFileSync(join(out, 'technique.json'), JSON.stringify(fixture));

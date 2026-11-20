// The neutral rig (dfo_mobiles::rig) against src/characters: neutralBody.js (default, a build, cloth and armour
// zones), pieces/hair.js (every style and race), pieces/tail.js, pieces/bodyScales.js, raceCharacter.js, palettes.js
// and animate.js (the context, combinePose and animateTarget over gaits, poses and clip deltas). Faces are written
// whole (corners, normal, colour, group, intensity). Read by crates/dfo-mobiles/tests/rig.rs.
import { buildNeutralBody, ARM_X, WRIST_JUNCTION_Y, NECK_PIVOT_Y } from '../../../src/characters/neutralBody.js';
import { buildHair, HAIR_RAMPS } from '../../../src/characters/pieces/hair.js';
import { buildTail } from '../../../src/characters/pieces/tail.js';
import { buildBodyScales, buildBodyFur } from '../../../src/characters/pieces/bodyScales.js';
import { buildRaceCharacter, raceOfArchive } from '../../../src/characters/raceCharacter.js';
import { PALETTES } from '../../../src/characters/palettes.js';
import * as AN from '../../../src/characters/animate.js';
import { ATTACKS_1H, REACTIONS, ATTACKS_2H, sampleClip } from '../../../src/characters/anims.js';

const SKIN = [[60, 40, 30], [90, 64, 48], [120, 88, 66], [150, 112, 86], [180, 138, 110], [210, 170, 140]];
const BOOT = [[30, 24, 18], [52, 42, 32], [76, 62, 48], [100, 84, 66]];
const RAMPS = { skin: SKIN, boot: BOOT };
const MATS = { steel: [[1, 2, 3], [4, 5, 6], [7, 8, 9]], mail: [[11, 12, 13], [14, 15, 16]] };
const face = (f) => [f.p, f.n, f.c, f.g, f._i ?? null, f._mat ?? null];
const GROUPS = { body: 0, head: 1, armL: 2, armR: 3, legL: 4, legR: 5 };

function bodies() {
  const out = [];
  out.push({ name: 'default', faces: buildNeutralBody(RAMPS).map(face) });
  const build = { torso: 1.3, shoulder: 0.5, arm: 1.1, hand: 2, neck: NaN, skull: 1.2, jaw: 1.45, leg: 0.9 };
  out.push({ name: 'build', build, faces: buildNeutralBody(RAMPS, { build }).map(face) });
  const clothZones = [
    { groups: ['body'], yLo: 1.0, yHi: 1.6 },
    { groups: ['legL', 'legR'], yLo: 0.2, yHi: 0.9, leg: true, mat: 'wool', th: 0.01 },
    { groups: ['head'], yLo: 1.75, yHi: 2.1, zLo: -1, zHi: 0.02, mat: 'hood' },
  ];
  const armorZones = [
    { groups: ['body'], yLo: 1.1, yHi: 1.5, zScale: 1.2 },
    { groups: ['armL', 'armR'], yLo: 0.8, yHi: 1.2, arm: true, mat: 'mail' },
    { groups: ['legL', 'legR'], yLo: 0, yHi: 0.15, leg: true, mat: 'leather', th: 0.03 },
  ];
  const opts = { clothZones, armorZones, mats: MATS, cloth: [[200, 0, 0], [220, 0, 0]] };
  out.push({ name: 'zones', clothZones, armorZones, faces: buildNeutralBody(RAMPS, opts).map(face) });
  return out;
}

function pieces() {
  const hair = [];
  for (const race of ['Human', 'Elf', 'Khajiit', 'Argonian'])
    for (const style of ['short', 'buzz', 'medium', 'long', 'ponytail', 'topknot', 'mohawk', 'bald', 'odd'])
      if (race === 'Human' || style === 'short' || style === 'bald')
        hair.push({ race, style, faces: buildHair(HAIR_RAMPS.blonde, race, race === 'Human' ? null : SKIN, style).map(face) });
  const tail = ['khajiit', 'argonian'].map((kind) => ({ kind, faces: buildTail(SKIN, kind).map(face) }));
  const body = buildNeutralBody(RAMPS);
  const scales = buildBodyScales(body, SKIN).map(face);
  const fur = ['all', 'coat', 'belly'].map((region) => ({ region, faces: buildBodyFur(body, undefined, undefined, region).map(face) }));
  return { hair, tail, scales, fur };
}

function races() {
  const out = [];
  for (const race of ['Human', 'Elf', 'Khajiit', 'Argonian'])
    for (const [tone, hairStyle, hairTone] of [[0, undefined, undefined], [7, 'long', 2], [3, 'mohawk', 4]]) {
      const faces = buildRaceCharacter(race, { boot: BOOT }, { tone, hairStyle, hairTone });
      // the body's faces are checked above; here the whole list's count and a digest of every number
      let sum = 0;
      faces.forEach((f, i) => f.p.forEach((v, k) => (sum += v * (((i * 13 + k) % 7) + 1))));
      out.push({ race, tone, hairStyle: hairStyle ?? null, hairTone: hairTone ?? null, n: faces.length, sum, last: face(faces[faces.length - 1]) });
    }
  const arch = [-5, -1, 0, 1, 2, 3, 7, 101].map((a) => [a, raceOfArchive(a)]);
  return { out, arch };
}

function pack(faces) {
  let count = 0;
  for (const f of faces) count += (f.p.length / 3 - 2) * 3;
  const base = new Float32Array(count * 3);
  const vgrp = new Uint8Array(count);
  let v = 0;
  for (const f of faces) {
    const g = GROUPS[f.g] ?? 0;
    for (let i = 1; i < f.p.length / 3 - 1; i++)
      for (const k of [0, i, i + 1]) {
        base[v * 3] = f.p[k * 3];
        base[v * 3 + 1] = f.p[k * 3 + 1];
        base[v * 3 + 2] = f.p[k * 3 + 2];
        vgrp[v++] = g;
      }
  }
  return { base, vgrp };
}

const flatPose = (p) => p && JSON.parse(JSON.stringify(p));

function animate() {
  const faces = buildRaceCharacter('Khajiit', { boot: BOOT }, {});
  const { base, vgrp } = pack(faces);
  const ctx = AN.createAnimContext({ basePos: base, vgrp, armX: ARM_X, wristY: WRIST_JUNCTION_Y * 0.9, neckY: NECK_PIVOT_Y * 0.9 });
  const frames = [];
  const poseA = { lean: 0.1, armL: { sw: 0.3, bd: 0.5, spread: 0.1, handRoll: 0.2, handPitch: -0.3, handYaw: 0.15, roll: 0.25 }, armR: { sw: -0.2, bd: 0.8 }, legL: { sw: 0.1, bd: 0.2 }, gaitArm: 0.4, gaitElbow: 0.5, runElbow: 0.3 };
  const cases = [
    ['IDLE', null, false, 0.7, 0.003, false],
    ['WALK', null, true, 2.1, 0.01, false],
    ['RUN', null, true, 5.3, -0.02, false],
    ['POSE_L', poseA, false, 0, 0, false],
    ['WALK', poseA, true, 1.3, 0.004, false],
    ['RUN', poseA, true, 4.4, 0.0, true],
  ];
  const clips = [[ATTACKS_1H.StrikeDown, 0.3], [ATTACKS_1H.StrikeLeft, 0.25], [REACTIONS.HurtFront, 0.1], [ATTACKS_2H.StrikeUp, 0.4]];
  for (const [clip, t] of clips) cases.push(['POSE_L', AN.combinePose(poseA, sampleClip(clip, t)), false, 0, 0, false]);
  for (const [clip, t] of clips) cases.push(['WALK', AN.combinePose(null, sampleClip(clip, t)), true, 3.3, 0.01, false]);
  const combos = [];
  for (const [clip, t] of clips) {
    const d = sampleClip(clip, t);
    combos.push({ d: Object.entries(d).flatMap(([k, v]) => (typeof v === 'number' ? [[k, v]] : Object.entries(v).map(([c, w]) => [`${k}.${c}`, w]))), withBase: flatPose(AN.combinePose(poseA, d)), noBase: flatPose(AN.combinePose(null, d)) });
  }
  for (const [loco, pose, moving, wt, bob, held] of cases) {
    const T = { pos: base.slice(), base, vgrp, held, dirty: false };
    AN.animateTarget(ctx, T, wt, AN[loco], bob, pose, moving);
    frames.push({ loco, pose: flatPose(pose), moving, wt, bob, held, pos: Array.from(T.pos).filter((_, i) => Math.floor(i / 3) % 5 === 0) });
  }
  return { ctx: { ...ctx, armRootX: [ctx.armRootX[2], ctx.armRootX[3]] }, poseA, combos, frames };
}

export default function rig() {
  return { palettes: PALETTES, bodies: bodies(), pieces: pieces(), races: races(), animate: animate() };
}

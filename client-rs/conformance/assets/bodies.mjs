// The bodies against the JS: the gait (src/characters/bodyMotion/gait.js) stepped frame by frame over scripted
// inputs on a measured body, its pose read each frame; bodyKit.js's turns and families; the static poses
// (characters/poses.js); the lofted and shaded pieces (characters/pieces/pieceLoft.js); Shadow Fang's skin over
// made-up texels (characters/werewolfSkin.js); the classic ramps and the rig's vertex walk (characters/engineRig.js);
// the foes' and the walkers' seeds and draws (characters/foeBodies.js, folkBodies.js) and the ghost law
// (characters/enemy/foeLook.js). Read by crates/dfo-mobiles/tests/bodies.rs. No game data: every input is made here.
import { fnv } from './_util.mjs';

const gait = await import('../../../src/characters/bodyMotion/gait.js');
const kit = await import('../../../src/characters/bodyMotion/bodyKit.js');
const { POSES } = await import('../../../src/characters/poses.js');
const loft = await import('../../../src/characters/pieces/pieceLoft.js');
const wolf = await import('../../../src/characters/werewolfSkin.js');
const { deriveClassicRamps, createCharacterRig } = await import('../../../src/characters/engineRig.js');
const foe = await import('../../../src/characters/foeBodies.js');
const folk = await import('../../../src/characters/folkBodies.js');
const look = await import('../../../src/characters/enemy/foeLook.js');

const UNITS = 69.99125109; // MW_UNITS_PER_METER
const BODY = { leg: 82, legs: { L: 82, R: 81.4 }, hipWidth: 19, restHip: [0.4, -0.6, 84], ankle: 7.5 };

/** A frame's numbers, in the order the Rust test reads them. */
function flat(s, p) {
  const out = [s.phase, s.move, s.run, s.sneak, s.speed, s.th, s.psi, s.back ? 1 : 0, s.backShare, s.along, s.lean,
    s.bank, s.yawRate, s.lag, s.shown, s.slope[0], s.slope[1], s.dPhase];
  for (const side of ['L', 'R']) {
    const c = s.feet[side]?.cur;
    out.push(...c.p, c.yaw, c.pitch, c.lift, c.sp, c.grade, c.planted ? 1 : 0);
  }
  const h = p.hip;
  out.push(...h.at, h.yaw, h.roll, h.pitch, h.limits.planned, p.chest.yaw, p.chest.roll, p.chest.pitch, p.chest.breath,
    p.arm.swing, p.arm.bias, p.duty, p.stride, p.frShare, p.run, p.sneak);
  for (const side of ['L', 'R']) out.push(...p.feet[side].at, ...p.feet[side].toe, ...p.feet[side].up);
  return out;
}

/** The scripted runs: each a list of [frames, dt, input] legs. Travel runs carry their own cumulative ground. */
const RUNS = {
  walk: { kind: 'male', legs: [[90, 1 / 60, { speed: 3.7, forward: 1 }], [40, 1 / 60, {}]] },
  run: { kind: 'male', legs: [[20, 1 / 60, {}], [80, 1 / 60, { speed: 6.3, forward: 1, running: true }], [50, 1 / 30, {}]] },
  sneak: { kind: 'female', legs: [[70, 1 / 50, { speed: 1.6, forward: 1, sneaking: true }], [40, 1 / 50, { sneaking: true }]] },
  strafe: { kind: 'beast', legs: [[50, 1 / 60, { speed: 3.7, strafe: 1 }], [50, 1 / 60, { speed: 3.7, strafe: -1 }], [30, 1 / 60, {}]] },
  reverse: { kind: 'male', legs: [[60, 1 / 60, { speed: 4.5, forward: 1, running: true }], [70, 1 / 60, { speed: 3.2, forward: -1 }]] },
  turn: { kind: 'male', turn: 1.6, legs: [[90, 1 / 60, { speed: 5, forward: 1, running: true }], [40, 1 / 60, {}]] },
  spin: { kind: 'female', turn: -2.2, legs: [[80, 1 / 60, {}]] },
  odd: { kind: 'male', legs: [[30, 0.0371, { speed: 3.7, forward: 0.7, strafe: 0.7 }], [3, NaN, { speed: 3 }], [30, 0.11, { speed: 8, forward: 1, running: true }]] },
  stance: { kind: 'male', stance: { feet: { L: [-0.05, 0.12], R: [0.04, -0.1] }, toe: { L: -12, R: 20 }, hipYaw: 15, lean: 4, hipShift: [0.02, 0.01] }, stepTime: 0.16, legs: [[60, 1 / 60, {}], [40, 1 / 60, { speed: 3, forward: 1 }]] },
};
const TRAVEL = {
  hill: { kind: 'male', legs: [[100, 1 / 60, { v: [0, 0.35, 3.6] }], [50, 1 / 60, { v: [2.5, -0.6, 2.5] }], [30, 1 / 60, { v: [0, 0, 0] }]] },
  jump: { kind: 'beast', legs: [[40, 1 / 60, { v: [0, 0, 4] }], [1, 1 / 60, { v: [0, 0, 900] }], [10, 1 / 60, { v: [0, 0, 4], grounded: false }], [40, 1 / 60, { v: [-4, 0, 0] }]] },
};

function trace(run, travelled) {
  const s = gait.createGaitState();
  const frames = [];
  let yaw = 0.3,
    t = [10, 2, -5],
    carried = 0;
  for (const [n, dt, word] of run.legs) {
    for (let i = 0; i < n; i++) {
      yaw += (run.turn ?? 0) * (Number.isFinite(dt) ? dt : 0);
      if (travelled) {
        const step = Number.isFinite(dt) ? dt : 0;
        const [vx, vy, vz] = word.v;
        // a world velocity [right, up, forward] in the body's yaw at the frame
        t = [t[0] + (vx * Math.cos(yaw) + vz * Math.sin(yaw)) * step, t[1] + vy * step,
          t[2] + (-vx * Math.sin(yaw) + vz * Math.cos(yaw)) * step];
        if (word.v[2] === 900) t = [t[0] + 30, t[1], t[2]];
        carried += 0.001;
      }
      const input = {
        ...word,
        yaw,
        travel: travelled ? t : null,
        carriedYaw: travelled ? carried : undefined,
        legM: 0.93,
        unitsPerM: UNITS,
        unitsPerMz: UNITS * 0.98,
        kind: run.kind,
        stance: run.stance ?? null,
        stepTime: run.stepTime,
      };
      gait.stepGait(s, input, BODY, dt);
      frames.push(flat(s, gait.gaitPose(s, input, BODY)));
    }
  }
  return frames;
}

function gaitPart() {
  const runs = {};
  for (const [k, run] of Object.entries(RUNS)) runs[k] = trace(run, false);
  for (const [k, run] of Object.entries(TRAVEL)) runs[k] = trace(run, true);
  const laws = [];
  for (const v of [0, 0.5, 1.4, 3.7, 6.3, 9])
    for (const h of [0.8, 0.93, 1.1])
      laws.push([v, h, gait.strideLength(v, h, gait.GAIT_STYLES.walk), gait.dutyFactor(v, h, gait.GAIT_STYLES.run)]);
  const shapes = [];
  for (let s = -0.1; s <= 1.1; s += 0.05) shapes.push([s, gait.liftProfile(s), gait.minJerk(s), gait.flightPath(s, 0.2)]);
  const blends = [];
  for (const kind of ['male', 'female', 'beast', null])
    for (const [r, k] of [[0, 0], [1, 0], [0.4, 0.3], [0, 1]]) {
      const P = gait.blendStyle(r, k, kind);
      blends.push([P.strideMax, P.height, P.bob, P.width, P.hipYaw, P.lean, P.arm.swing, P.arm.abduct, P.footBias, P.run, P.sneak]);
    }
  return { body: BODY, units: UNITS, runs, laws, shapes, blends };
}

function kitPart() {
  const turns = [];
  for (const [y, r, p] of [[0, 0, 0], [0.4, -0.2, 0.1], [-2.9, 1.1, -0.7], [3.1, 0.05, 1.4]])
    turns.push(Array.from(kit.bodyTurn(y, r, p)));
  const paths = ['meshes/base_anim.nif', 'meshes/base_anim_female.nif', 'meshes/base_animkna.nif', 'meshes/wolf/base_anim.nif', 'meshes/xbase_anim.1st.nif', 'r/creature.nif', ''];
  return { turns, kinds: paths.map((p) => [p, kit.bodyKindOf(p)]), wraps: [-7, -3.2, 0, 3.1416, 9.5, 1e6].map((a) => [a, kit.wrapAngle(a)]) };
}

function loftPart() {
  const faces = [];
  loft.loftPiece(faces, [{ y: 0.1, rx: 0.12, rz: 0.1 }, { y: 0.5, rx: 0.15, rz: 0.11, p: 0.6, cz: 0.02 }, { y: 0.8, rx: 0.08, rz: 0.07 }], { cx: 0.2, seg: 12, group: 'body' });
  loft.loftPiece(faces, [{ y: 0.3, rx: 0.1, rz: 0.1 }, { y: 0.31, rx: 0.1, rz: 0.1 }, { y: 0.3, rx: 0.2, rz: 0.2 }], { seg: 8, group: 'armL', arc: [0.2, 2.1] });
  loft.loftPiece(faces, loft.TWO_HAND_GRIP_ROWS, { cx: loft.LEFT_FIST_X, group: 'armL' });
  const box = [];
  loft.boxer({ side: 0.7 })(loft.quadder(box, loft.MAIL_RAMP, 'legL'), -0.1, 0, -0.05, 0.1, 0.3, 0.06);
  loft.pushQuad(box, [0, 0, 0], [1, 0, 0], [1, 1, 0], [1, 1, 0], 'head');
  loft.shadePiece(faces, loft.STEEL_RAMP);
  loft.shadePiece(box, loft.CLOTH_RAMP, 0.1, 0.2);
  loft.pitchAbout(faces, loft.GRIP_Y, loft.SEAT_PITCH);
  loft.compress(faces);
  const nums = (fs) => fs.flatMap((f) => [...f.p, ...f.n, ...(f.c ?? []), f._i ?? -1]);
  return { faces: faces.length, box: box.length, groups: [...faces, ...box].map((f) => f.g).join(','), faceNums: fnv(new Float64Array(nums(faces))), boxNums: fnv(new Float64Array(nums(box))), first: nums(faces.slice(0, 3)) };
}

/** A made-up fur: a striped, speckled RGBA picture with holes, a pair of bright eyes and a gold patch. */
function fur(w, h, seed) {
  let s = seed >>> 0;
  const rnd = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  const px = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const o = (y * w + x) * 4;
      const stripe = (x + y * 2) % 7 < 2 ? 60 : 0;
      px[o] = 90 + stripe + ((rnd() * 40) | 0);
      px[o + 1] = 70 + stripe + ((rnd() * 30) | 0);
      px[o + 2] = 50 + ((rnd() * 20) | 0);
      px[o + 3] = (x * 3 + y * 5) % 23 === 0 ? 0 : (x + y) % 11 === 0 ? 100 : 255;
    }
  const spot = (cx, cy, r, c) => {
    for (let y = cy - r; y <= cy + r; y++)
      for (let x = cx - r; x <= cx + r; x++) {
        const o = (y * w + x) * 4;
        px[o] = c[0];
        px[o + 1] = c[1];
        px[o + 2] = c[2];
        px[o + 3] = 255;
      }
  };
  spot(10, 12, 1, [250, 230, 40]);
  spot(22, 12, 1, [60, 240, 250]);
  for (let y = 40; y < 56; y++) for (let x = 30; x < 60; x++) {
    const o = (y * w + x) * 4;
    px[o] = 220; px[o + 1] = 180; px[o + 2] = 60;
  }
  return px;
}

function wolfPart() {
  const w = 64,
    h = 64;
  const top = fur(w, h, 7);
  const cases = [];
  for (const opts of [{}, { eyes: 'all' }, { eyes: 'colour' }, { eyes: 'colour', cut: false, wrapS: false }, { wrapT: false }]) {
    cases.push({ opts, hash: fnv(wolf.shadowFangPixels(top, w, h, opts)) });
  }
  const mips = [{ width: 64, height: 64, rgba: top }, { width: 32, height: 32, rgba: fur(32, 32, 9) }, { width: 13, height: 7, rgba: fur(13, 7, 3) }];
  const skinned = wolf.skinMips(mips, 'shadowfang', { file: 'tx_wolf_head.dds', eyes: 'colour', cut: true, clamp: 2 });
  const eyesTex = wolf.skinMips(mips, 'shadowfang', 'tx_WOLF_eye.dds');
  const looks = [];
  for (let r = 0; r < 256; r += 37) for (let g = 0; g < 256; g += 41) for (let b = 0; b < 256; b += 43) looks.push(wolf.looksLikeEye(r, g, b) ? 1 : 0);
  const uses = [
    [{ slot: 'head', material: { alphaTest: true, clampMode: 1 } }, 'tx_fur.dds'],
    [{ slot: 'Head (werewolfrobe)', shape: 'Tri eye 01' }, ''],
    [{ slot: 'chest', batch: { name: 'body' }, material: { alphaTest: false } }, 'x.dds'],
    [null, 'tx_Eye.tga'],
  ].map(([p, f]) => {
    const u = wolf.skinUseOf(p, f);
    return [u.eyes, u.cut, u.clamp, wolf.skinUseKey('shadowfang', u)];
  });
  return {
    cases,
    mips: skinned.map((m) => fnv(m.rgba)),
    eyeMips: eyesTex.map((m) => fnv(m.rgba)),
    down: fnv(wolf.downsampleLevel(top, 64, 64, 21, 10)),
    looks: looks.join(''),
    uses,
    skins: [wolf.werewolfSkinOf(['x', 'shadowfang']), wolf.werewolfSkinOf([]), wolf.werewolfSkinOf(null)],
  };
}

function rampPart() {
  // a made-up palette and body picture: the ramps sort by luminance, so ties and keep-rules matter
  const pal = { get: (i) => ({ r: (i * 37) & 255, g: (i * 91) & 255, b: (i * 53) & 255 }) };
  const W = 40,
    data = new Uint8Array(W * 150);
  for (let y = 0; y < 150; y++) for (let x = 0; x < W; x++) data[y * W + x] = (x * 7 + y * 3) % 29 === 0 ? 0 : ((x * 13 + y * 5) % 40) + 1;
  const ramps = deriveClassicRamps(pal, { width: W, height: 150, data });
  // the rig's vertex walk over a face list: fans of triangles, each vertex its face's group
  const faces = [];
  loft.loftPiece(faces, [{ y: -0.2, rx: 0.1, rz: 0.1 }, { y: 1.5, rx: 0.2, rz: 0.15 }], { seg: 6, group: 'legR' });
  faces.push({ p: [0, 2, 0, 0.3, 2.1, 0, 0.4, 2.4, 0.1, 0.1, 2.6, 0, -0.2, 2.3, 0.05], n: [0, 0, 1], g: 'head' });
  faces.push({ p: [0.1, 1, 0, 0.2, 1, 0, 0.2, 1.1, 0], n: [0, 0, 1], g: 'cape' });
  for (const f of faces) f.c = [1, 2, 3];
  const stub = { createCharacterMesh: () => ({}), updateCharacterMesh: () => {} };
  const rig = createCharacterRig(stub, faces);
  return { ramps, rig: { faces: faces.map((f) => ({ p: f.p, g: f.g })), base: fnv(rig.T.base), vgrp: Array.from(rig.T.vgrp).join(''), count: rig.T.vgrp.length, scale: rig.scale, footY: rig.footY } };
}

async function seedPart() {
  const foes = [
    { mobileType: 128 + 2, marker: [10.25, 0, -3.5] },
    { mobileType: 7, seq: 12, ai: { feet: [1.04, 0, 2.96] } },
    { mobileType: 145, id: 4 },
    { mobileType: 3, _mwSeedWire: 991 },
    { mobileType: 3, person: 1234567 },
    { mobileType: 3, entity: { revenant: { person: 77 } } },
  ];
  const walkers = [];
  for (const person of [
    { archive: 385, gender: 0, personFaceRecordId: 3, nameNPC: 'Ava' },
    { archive: 390, gender: 1, personFaceRecordId: 0, nameNPC: 'Brin' },
    { archive: 399, gender: 0, guard: true },
    { archive: 1234, gender: 0 },
  ])
  {
    folk.folkLook(person, 'Redguard');
    walkers.push([person.archive, folk.folkVariant(person.archive, 'Redguard'), folk.spriteSex(person.archive),
      person.personFaceRecordId ?? 0, person.nameNPC ?? '', person.gender ?? 0, person._mwShell, person._mwFolk.seed]);
  }
  const { folkRace } = await import('../../../src/characters/provinceFolk.js');
  const people = [['Dunmer', 50], ['Nord', 20], ['Argonian', 7]];
  const races = [0, 1, 99, 0xfffffff, 0xdeadbeef].map((h) => folkRace(people, h));
  const ghosts = [],
    shadows = [];
  for (let m = 0; m < 300; m++) {
    ghosts.push(look.foeWearsGhost(m) ? 1 : 0);
    shadows.push(look.setupFoeLook({}, m).noShadow ? 1 : 0);
  }
  return { foes: foes.map((f) => foe.foeSeed(f)), walkers, races, ghosts: ghosts.join(''), shadows: shadows.join('') };
}

async function wordPart() {
  const bm = await import('../../../src/characters/bodyMotion/bodyMotion.js');
  const rig = { settingsSkeleton: 'meshes/base_anim_female.nif', ok: true };
  const bags = [
    { third: true, rig, cam: { yaw: 1.2, move: { speed: 3, forward: 1, running: true, bodyYawOff: 0.1 } } },
    { third: true, rig, cam: { move: { bodyYaw: -0.4, travel: [1, 2, 3], carriedYaw: 0.5, grounded: false } }, upper: 'AttackRelease', attackType: 'slash', hand: 'L', progress: 0.4, strength: 0.7, guard: { L: 0.3, R: 0 } },
    { third: true, rig: { ...rig, settingsSkeleton: 'meshes/wolf/base_anim.nif' }, dead: true, upper: 'AttackWindUp' },
    { third: false, rig, hit: true, built: { raceScale: { height: 1.06, weight: 0.9 } }, guard: { L: 0, R: 0 } },
    { third: true, rig, climb: 0.5, upper: 'AttackEnd', attackType: 'thrust', reversed: true, cam: { sneaking: true, seat: true } },
    { third: true, rig, built: { werewolf: true }, cam: { saddle: true } },
  ];
  return bags.map((b) => {
    const w = bm.motionWord(b);
    return [w.on, w.kind, w.busy, w.yaw, w.speed, w.running, w.sneaking, w.grounded, w.carriedYaw, w.height, w.weight,
      w.blow ? [w.blow.type, w.blow.section, w.blow.hand, w.blow.progress, w.blow.strength, w.blow.reversed] : null, w.guard];
  });
}

export default async function () {
  return { gait: gaitPart(), kit: kitPart(), poses: POSES, loft: loftPart(), wolf: wolfPart(), ramps: rampPart(), seeds: await seedPart(), words: await wordPart() };
}

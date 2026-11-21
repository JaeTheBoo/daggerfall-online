// The mobile sprite pick (src/characters/mobile/mobileUnit.js, mobilePerson.js; sizes from world/rmbFlats.js and
// characters/enemy/enemyAnchor.js) for every vanilla EnemyBasics row, both genders' archives, every animation, eight
// camera angles and a run of sample times. Frame counts and record sizes come from the real TEXTURE.### files, so the
// fixture holds only record numbers, frame numbers, flips and sizes. crates/dfo-mobiles/tests/mobiles.rs replays it.
import { TextureFile } from '../../../src/formats/textureFile.js';
import { VANILLA_ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { MobileUnit } from '../../../src/characters/mobile/mobileUnit.js';
import { MobilePerson, PERSON_TEXTURES, GUARD_TEXTURE } from '../../../src/characters/mobile/mobilePerson.js';
import { scaledBillboardSize } from '../../../src/world/rmbFlats.js';
import { spriteOriginY } from '../../../src/characters/enemy/enemyAnchor.js';
import { readArena2 } from './_util.mjs';
import { palette } from './_image.mjs';

/** The row fields the sprite pick reads; every other field is a game rule the server owns. */
const SPRITE_FIELDS = [
  'maleTexture', 'femaleTexture', 'behaviour', 'affinity', 'corpseTexture', 'hasIdle', 'hasSpellAnimation',
  'hasRangedAttack1', 'hasRangedAttack2', 'hasSeducerTransform1', 'hasSeducerTransform2',
  'primaryAttackAnimFrames', 'primaryAttackAnimFrames2', 'primaryAttackAnimFrames3', 'primaryAttackAnimFrames4',
  'primaryAttackAnimFrames5', 'chanceForAttack2', 'chanceForAttack3', 'chanceForAttack4', 'chanceForAttack5',
  'spellAnimFrames', 'rangedAttackAnimFrames', 'seducerTransform1Frames', 'seducerTransform2Frames', 'noShadow',
  // the fight's and the loot's: a weapon's choice, a parry's ring, the blood, the team, the loot table and map
  'minDamage', 'maxDamage', 'parrySounds', 'bloodIndex', 'team', 'lootTableKey', 'mapChance', 'soulPts',
];

/** Every vanilla row's sprite fields, keyed by mobile id (absent fields left out, as the JS rows leave them). */
export function spriteBasics() {
  const out = {};
  for (const [id, row] of Object.entries(VANILLA_ENEMY_BASICS)) {
    const r = {};
    for (const f of SPRITE_FIELDS) if (row[f] !== undefined) r[f] = row[f];
    out[id] = r;
  }
  return out;
}

const DT = 0.061; // off any fps period, so step boundaries land between frames
const STEPS = 60; // 3.66 s: long enough for both Seducer transforms and the winged form after
const FEET = [1, 0.5, 2];
const YAW = 0.3;
/** Camera eight ways round the feet, 7 degrees off each 45 so no angle sits on a rounding edge. */
const cam = (k) => {
  const a = ((k * 45 + 7) * Math.PI) / 180;
  return [FEET[0] + 5 * Math.sin(a), 1.7, FEET[2] + 5 * Math.cos(a)];
};

/** One scenario: an opening intent at dt 0, then STEPS steps of DT; halfway the camera swings three slots. Each step
 *  records [record, frame, flip, state] after the update. `rolls` is fed one known value per strike. */
function run(unit, k, opening, held, roll100, div) {
  if (div) unit.frameSpeedDivisor = div;
  unit.rolls = () => (roll100 - 1) / 100 + 0.001;
  const steps = [];
  const one = (dt, intent, c) => {
    const o = unit.update(dt, intent, YAW, FEET, c);
    steps.push([o.record, o.frame, o.flip ? 1 : 0, unit.state]);
  };
  if (opening === 'transform') {
    unit.startTransformation();
    one(0, {}, cam(k));
  } else one(0, { [opening]: true, ...held }, cam(k));
  for (let i = 0; i < STEPS; i++) one(DT, held, cam(i < STEPS / 2 ? k : k + 3));
  return steps;
}

/** The mixed run: intents land mid-state (a hurt during a swing, a strike over a hurt, a hurt over a cast), moving
 *  toggles so idle and move swap mid-cycle, and dt 0.17 steps the clock several frames an update. Each step also
 *  records the drawn size and the quad's base height as drawFoes takes them (feet at y 10). */
const MIX = { 0: { striking: true }, 3: { hurting: true }, 12: { hurting: true }, 14: { striking: true }, 20: { casting: true }, 22: { hurting: true }, 45: { rangedStriking: true } };
const MIX_DT = 0.17;
function runMix(unit, k, archive, recs, roll100) {
  unit.frameSpeedDivisor = 2;
  unit.rolls = () => (roll100 - 1) / 100 + 0.001;
  const idleH = recs[0].h;
  const steps = [];
  for (let i = 0; i <= STEPS; i++) {
    const intent = { moving: i >= 30 && i < 40, ...(MIX[i] ?? {}) };
    const o = unit.update(i ? MIX_DT : 0, intent, YAW, FEET, cam(i < STEPS / 2 ? k : k + 5));
    const r = recs[o.record] ?? { w: 0, h: 0 };
    const kk = archive === 475 && o.record >= 20 && o.record <= 24 ? 1.35 : 1;
    const w = r.w * kk, h = r.h * kk;
    steps.push([o.record, o.frame, o.flip ? 1 : 0, unit.state, w, h, spriteOriginY(10, idleH, h, unit.basics.behaviour ?? 'General')]);
  }
  return steps;
}

export default function (arena2) {
  const pal = palette(arena2, 'ART_PAL.COL');
  const textures = new Map();
  const tex = (archive) => {
    if (!textures.has(archive)) {
      const t = new TextureFile();
      const name = `TEXTURE.${String(archive).padStart(3, '0')}`;
      t.load(readArena2(arena2, name), name, pal);
      textures.set(archive, t);
    }
    return textures.get(archive);
  };
  const recordsOf = (t) => {
    const recs = [];
    for (let r = 0; r < t.recordCount; r++) {
      const s = scaledBillboardSize(t.getSize(r), t.getScale(r));
      recs.push({ frames: t.getFrameCount(r), w: s.w, h: s.h });
    }
    return recs;
  };

  const basics = spriteBasics();
  const archives = {};
  const mobiles = [];
  const mixes = [];
  const openings = [
    ['idle', 'none', {}],
    ['move', 'moving', { moving: true }],
    ['attack', 'striking', {}],
    ['hurt', 'hurting', {}],
    ['spell', 'casting', {}],
    ['ranged', 'rangedStriking', {}],
    ['transform', 'transform', {}],
  ];
  for (const [id, row] of Object.entries(VANILLA_ENEMY_BASICS)) {
    if (!row.maleTexture) continue; // Horse_Invalid: no sprite (dungeonContext canStandFoe)
    for (const gender of ['male', 'female']) {
      const archive = gender === 'female' ? row.femaleTexture : row.maleTexture;
      const t = tex(archive);
      archives[archive] ??= recordsOf(t);
      const fc = (rec) => t.getFrameCount(rec);
      for (const [name, opening, held] of openings) {
        for (let k = 0; k < 8; k++) {
          const roll100 = 1 + ((Number(id) * 7 + k * 13) % 100);
          const div = k === 5 ? 3 : 0; // one angle runs a drained-speed clock
          const unit = new MobileUnit(Number(id), row, fc, Math.random, gender);
          const steps = run(unit, k, opening, held, roll100, div);
          mobiles.push({ id: Number(id), gender, anim: name, k, roll100, div, steps });
        }
      }
      for (let k = 0; k < 8; k += 3) {
        const roll100 = 1 + ((Number(id) * 11 + k * 29) % 100);
        const unit = new MobileUnit(Number(id), row, fc, Math.random, gender);
        mixes.push({ id: Number(id), gender, archive, k, roll100, steps: runMix(unit, k, archive, archives[archive], roll100) });
      }
    }
  }

  // The size and the foot offset: for each archive's records, as the dungeon's drawFoes takes them.
  const offsets = [];
  for (const [id, row] of Object.entries(VANILLA_ENEMY_BASICS)) {
    if (!row.maleTexture) continue;
    const recs = archives[row.maleTexture];
    const idleH = recs[0].h;
    for (let r = 0; r < recs.length; r++)
      offsets.push([Number(id), r, spriteOriginY(10, idleH, recs[r].h, row.behaviour ?? 'General') - 10]);
  }

  // Townsfolk: every race/gender/variant archive and the guard, idle and walking, eight angles.
  const nav = {
    weightAt: () => 0, occupied: () => true, navToWorld: () => [FEET[0], FEET[2]], worldToNav: () => [0, 0],
    clearOccupied() {}, setOccupied() {},
  };
  const people = [];
  const personArchives = [...new Set([...Object.values(PERSON_TEXTURES).flatMap((r) => [...r.male, ...r.female]), GUARD_TEXTURE])];
  for (const archive of personArchives) {
    const t = tex(archive);
    archives[archive] ??= recordsOf(t);
    for (const idle of [false, true, 'toggle']) {
      for (let k = 0; k < 8; k++) {
        const dir = k % 4;
        const p = new MobilePerson(nav, { archive, guard: archive === GUARD_TEXTURE, frameCount: (rec, a) => tex(a).getFrameCount(rec), rand: () => (dir + 0.5) / 4 });
        p.place(0, 0);
        const steps = [];
        for (let i = 0; i < STEPS; i++) {
          const o = p.update(i ? DT * 3 : 0, cam(i < STEPS / 2 ? k : k + 3), idle === 'toggle' ? i % 10 < 4 : idle);
          steps.push([o.record, o.frame, o.flip ? 1 : 0]);
        }
        people.push({ archive, idle, k, dir: p.dir, steps });
      }
    }
  }
  return { basics, personTextures: PERSON_TEXTURES, archives, mobiles, mixes, mixDt: MIX_DT, offsets, people, dt: DT, steps: STEPS, feet: FEET, yaw: YAW };
}

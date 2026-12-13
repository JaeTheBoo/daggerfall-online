// A room of the cemetery's foes in a walled room, a seat that casts in it, and the client's cast engine, for the
// tests of the server's spells. Each foe used stands where the test puts it, made tough so no spell kills it.
import { existsSync } from 'node:fs';
import { readGsCast, spellKey } from '../../src/net/gsWire.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';
import { createGsMagicHost } from '../../src/scenes/gsMagicHost.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { stockSheet } from '../../game-server/src/character.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

export const ARENA2 = process.env.ARENA2_PATH;
export const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
export const files = skip ? null : loadGameFiles(ARENA2);
export const CEMETERY = 'dungeon:m131233';
export const EYE = 1.7;

/** The same rolls every run. */
export function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/** A floor 40 m square at y 0 and a wall across x = 3. */
export function walled() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const back = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room: CEMETERY, buckets: [{ key: 'floor', tris: floor }, { key: 'wall', tris: [...wall, ...back] }] });
}

/** The cemetery's foes at level 5, moved into the walled room: `at` the feet of each foe used, the rest dead. The ones
 *  used are made tough, so no spell kills one between a test's casts. */
export async function room(at, rolls = seeded()) {
  const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls });
  await foes.stand(5);
  const collider = walled();
  foes.level = { ...foes.level, collider };
  foes.foes.forEach((f, i) => {
    if (i >= at.length) return void (f.dead = true);
    f.ai.collider = collider;
    f.ai.feet[0] = at[i][0];
    f.ai.feet[1] = at[i][1];
    f.ai.feet[2] = at[i][2];
    f.trailN = 0;
    f.entity.health = f.entity.maxHealth = 500;
  });
  return { foes, used: foes.foes.slice(0, at.length), book: foes.spells.book };
}

/** A seat standing at `pos` whose record's book holds `spells`, every frame it is sent kept in `sent`. */
export function caster(pos, spells, rid = 'seat0001') {
  const sheet = stockSheet();
  sheet.level = 5;
  sheet.magicka = 300;
  sheet.maxMagicka = 300;
  sheet.spells = [...spells];
  const sent = [];
  return { rid, name: rid, sheet, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [...pos] } } };
}

/** A cast frame, as readGsCast hands it on, of `spell` from the seat's eye at the middle of foe `f` (or down `dir`). */
export function castOf(seat, spell, f, n = 1, dir = null) {
  const p = seat.shadow.motor.pos;
  const eye = [p[0], p[1] + EYE, p[2]];
  const d = dir ?? [f.ai.feet[0] - eye[0], f.ai.feet[1] + f.ai.height / 2 - eye[1], f.ai.feet[2] - eye[2]];
  return readGsCast({ t: 'cast', n, k: seat.sheet.spells.indexOf(spell), h: spellKey(spell), e: eye, d: unit(d) });
}

export const unit = (v) => {
  const l = Math.hypot(v[0], v[1], v[2]);
  return [v[0] / l, v[1] / l, v[2] / l];
};
export const fx = (type, subType, o = {}) => ({
  type, subType, durationBase: 3, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: 4, magnitudeBaseHigh: 4, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1, ...o,
});
/** A made spell that burns its target by touch for 5 rounds: 4 as it lands and 4 on each of the 4 rounds after. */
export const ROT = { name: 'Rot', element: 4, rangeType: 1, custom: true, effects: [fx(1, 0, { durationBase: 5 })] };
/** A made paralysis by touch that always takes, for 5 rounds. */
export const HOLD = { name: 'Hold', element: 4, rangeType: 1, custom: true, effects: [fx(0, -1, { durationBase: 5 })] };

/** The client's cast engine, as the dungeon hands it a foe the game server streams. `given` is what its sinks gave the
 *  player and `took` what they took, `lines` what was said, and `rolled()` the rolls its dice made. Its dice roll
 *  `roll`, high unless a test asks for a roll that passes a chance. */
export function clientRig({ live, startCastAnim = null, roll = 0.99 }) {
  const player = {
    isPlayer: true, level: 5, health: 50, maxHealth: 50, magicka: 200, maxMagicka: 200, skills: new Array(40).fill(50), skillUses: new Array(40).fill(0),
    stats: { intelligence: 50, willpower: 50, endurance: 50, strength: 50, agility: 50, speed: 50, personality: 50, luck: 50 }, career: {}, activeEffects: [], items: [],
  };
  const touch = { name: 'Touch', index: 8, element: 4, rangeType: 1, effects: [fx(4, 0, { durationBase: 0 })] };
  player.spells = [touch];
  const puppet = { dead: false, ai: { feet: [0, 0, 1.5], height: 1.8 }, entity: { level: 1, health: 40, maxHealth: 40, magicka: 0, maxMagicka: 0, skills: new Array(40).fill(30), stats: { willpower: 30 }, career: {}, activeEffects: [] } };
  const hurt = [];
  const sent = [];
  const given = [];
  const took = [];
  const lines = [];
  let rolled = 0;
  const modes = { mode: 'dungeon' };
  const host = createGsMagicHost(modes, { live, send: (f) => sent.push(f) > 0, entity: player });
  const magic = createPlayerMagic({
    renderer: { createBillboardBatch: () => ({ origin: null }), destroyBillboardBatch: () => {} },
    audio: { playOneShot() {}, play3d() {}, playOneShotId() {}, play3dId() {} },
    getTexture: async () => ({ getSize: () => [16, 16], getScale: () => [0, 0] }),
    uploadRecord() {}, uploadRecordFrame() {},
    collider: { raycast: () => Infinity },
    playerEntity: player,
    playerSinks: {
      hurt: (n) => took.push(['health', n]), heal: (n) => given.push(['health', n]), drainMagicka: (n) => took.push(['magicka', n]), restoreMagicka: (n) => given.push(["magicka", n]),
      drainFatigue: (n) => took.push(['fatigue', n]), restoreFatigue: (n) => given.push(['fatigue', n]), say: (line) => lines.push(line),
    },
    say: (line) => lines.push(line), surfacePlayer() {},
    foes: () => [puppet],
    isPuppet: (f) => f === puppet,
    foeSinks: () => ({ hurt: (n) => hurt.push(n), heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} }),
    absorbCtx: () => ({ inside: true, day: false }),
    rolls: () => (rolled++, roll),
    // the hands' animation: with one, the spell leaves them when it calls back, some frames after the spend
    startCastAnim,
  });
  return { player, touch, puppet, hurt, sent, given, took, lines, rolled: () => rolled, host, magic, modes };
}

/** The room's flights stepped at its own tick until none is in the air, against the seats' `bodies`. Answers the ticks. */
export function fly(foes, bodies = [], most = 200) {
  let n = 0;
  while (foes.shots.flights.size && n++ < most) foes.shots.step(0.05, bodies);
  return n;
}

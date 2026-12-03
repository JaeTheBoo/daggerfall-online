// A character's own top speeds, as the judge answers them for the relay's step watch (game-server/src/actVerdict.js
// PACE_KIND, character.js recordPace): the game's speed formulas on the record restored as a seat's is. A table of
// what moves them: the Speed attribute, the Running skill, an effect, a piece worn, the Firmament.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { runSpeed, JUMP_SPEED } from '../../src/player/motor.js';
import { DF_RIDE_BASE } from '../../src/systems/transport.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem } from '../../src/systems/equip.js';
import { FIRM_NODES, START_KEYS } from '../../src/net/firmament/firmamentTree.js';
import { packTree, unpackTree, treeStats } from '../../src/net/firmament/firmamentLaw.js';
import { PACE_KIND, paceOk } from '../../src/net/realm/stepLaw.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';

const ctx = await judgeSetup();
const lcg = (/** @type {number} */ seed) => () => {
  seed = (seed * 1103515245 + 12345) & 0x7fffffff;
  return (seed >>> 8) / 0x800000;
};
/** A save a page writes, of a character with this Speed and Running, and whatever `more` does to it first. */
function saveOf({ speed = 50, running = 30, more = null } = {}) {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  e.stats.speed = speed;
  e.skills = new Array(Math.max(...Object.values(SKILLS)) + 1).fill(30);
  e.skills[SKILLS.Running] = running;
  if (more) more(e);
  return snapshotPlayer(e);
}
const pace = (/** @type {any} */ save, /** @type {any} */ firm = undefined) =>
  judgeBody(new TextEncoder().encode(JSON.stringify({ id: 'r1', k: PACE_KIND, ...(firm !== undefined ? { firm } : {}), save })), ctx).body;
/** A rare blade whose one line is Speed, held in the hand or only carried. */
const blade = (/** @type {boolean} */ worn) =>
  saveOf({
    more: (/** @type {any} */ e) => {
      const it = Object.assign(LR.applyRarity(createWeapon(120, 1), 'rare', lcg(1)), { isIdentified: true });
      it.affixes = [{ id: 'stat', param: 'speed', value: 8 }];
      e.items = [it];
      if (worn) equipItem(e, it);
    },
  });
/** A character at Speed 100 who mastered Running and Jumping, each raised to the value given. */
const master = (/** @type {number} */ running, /** @type {number} */ jumping) =>
  saveOf({
    speed: 100,
    running,
    more: (/** @type {any} */ e) => {
      e.skills[SKILLS.Jumping] = jumping;
      e.masteredSkills = [SKILLS.Running, SKILLS.Jumping];
      e.career = { ...(e.career ?? {}), primarySkills: [SKILLS.Running, SKILLS.Jumping, SKILLS.LongBlade] };
    },
  });
/** The sign whose whole tree gives the most to Speed and Running, packed as the account service keeps a tree. */
function swiftSky() {
  let best = { packed: '', gain: 0 };
  for (const start of START_KEYS) {
    const sign = start.split('.')[0];
    const packed = packTree({ start, keys: [...FIRM_NODES.keys()].filter((k) => k !== start && k.startsWith(`${sign}.`)) });
    const st = treeStats(unpackTree(packed));
    const gain = (st.speed ?? 0) + (st['pct.speed'] ?? 0) + (st['skill.Running'] ?? 0) + (st['skillPct.Running'] ?? 0);
    if (gain > best.gain) best = { packed, gain };
  }
  return best.packed;
}

test('pace: the judge answers a character\'s own top speeds by the game\'s formulas, and each thing that makes it faster raises them', () => {
  const base = pace(saveOf());
  assert.equal(paceOk(base), true);
  // the run on foot, and the gallop on the best horse there is
  assert.equal(base.foot, Math.round(runSpeed(50, 30) * 100) / 100);
  assert.equal(base.ride, Math.round(runSpeed(50, 30, false, DF_RIDE_BASE) * 1.15 * 100) / 100);
  /** @type {[string, any, any][]} name, the faster save, the save it is faster than */
  const rows = [
    ['the Speed attribute', pace(saveOf({ speed: 100 })), base],
    ['the Running skill', pace(saveOf({ running: 100 })), base],
    ['a Fortify Speed on it', pace(saveOf({ more: (/** @type {any} */ e) => (e.activeEffects = [{ kind: 'fortifyAttribute', stat: 'speed', magnitude: 30, roundsRemaining: 500 }]) })), base],
    ['a piece worn that gives Speed', pace(blade(true)), pace(blade(false))],
    ['its Firmament', pace(saveOf({ speed: 60, running: 50 }), swiftSky()), pace(saveOf({ speed: 60, running: 50 }))],
    ['Running mastered past 100', pace(master(600, 100)), pace(saveOf({ speed: 100, running: 100 }))],
  ];
  for (const [name, fast, slow] of rows) {
    assert.equal(paceOk(fast) && paceOk(slow), true, name);
    assert.ok(fast.foot > slow.foot && fast.ride > slow.ride, `${name}: ${JSON.stringify(fast)} against ${JSON.stringify(slow)}`);
  }
  assert.deepEqual(pace(blade(false)), base, 'a piece only carried gives nothing');
  // the jump: the speed it leaves the ground at, which Jumping raises, mastered past 100 too
  assert.equal(base.jump, Math.round(JUMP_SPEED * (1 + (30 * 0.5) / 100) * 100) / 100);
  const high = pace(master(100, 500));
  assert.ok(high.jump > pace(master(100, 100)).jump && pace(master(100, 100)).jump > base.jump, JSON.stringify(high));
  // a skill written past 100 that the character never mastered counts as 100
  assert.deepEqual(pace(saveOf({ speed: 100, running: 600 })), pace(saveOf({ speed: 100, running: 100 })));
});

test('pace: a sky that is no tree gives nothing, and a body with no save is refused', () => {
  const plain = pace(saveOf({ speed: 60, running: 50 }));
  for (const firm of ['nonsense|a,b', '', 7, null]) assert.deepEqual(pace(saveOf({ speed: 60, running: 50 }), firm), plain, JSON.stringify(firm));
  assert.deepEqual(pace(null), { ok: false, why: 'shape' });
  assert.deepEqual(pace({ junk: 1 }), { ok: false, why: 'save' });
});

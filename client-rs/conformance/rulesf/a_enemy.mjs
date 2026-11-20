// enemyEntity.js (makeEnemyEntity, rollEnemyClassMaxHealth, applyProgressionScaling) and enemyCasting.js
// castEnemySpell against the Rust (crates/dfo-rulesf characters::enemy).
import { makeEnemyEntity, rollEnemyClassMaxHealth, applyProgressionScaling } from '../../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { castEnemySpell } from '../../../src/characters/enemy/enemyCasting.js';
import { rulesfCases, recorder } from './cases.mjs';

const { add, write } = rulesfCases();

for (const [level, hp] of [[0, 8], [1, 8], [5, 12], [17, 3], [40, 30], [2.5, 7]]) {
  const r = recorder(level * 100 + hp);
  const got = rollEnemyClassMaxHealth(level, hp, r.roll);
  add('rollEnemyClassMaxHealth', [level, hp, r.rolls], got);
}

const career = (name, extra = {}) => ({
  name, strength: 61, intelligence: 40, willpower: 45, agility: 55, endurance: 70, personality: 30, speed: 52, luck: 48,
  hitPointsPerLevel: 14, attackModifierFlags: 3, ...extra,
});
const mons = [0, 3, 7, 11, 21, 30, 42].filter((id) => ENEMY_BASICS[id]);
const cases = [
  ...mons.map((id) => [id, structuredClone(ENEMY_BASICS[id]), career(`m${id}`), 12, false]),
  ...mons.slice(0, 3).map((id) => [id, structuredClone(ENEMY_BASICS[id]), null, 12, false]),
  [3, { level: 4, minHealth: 10, maxHealth: 20 }, null, 3, false],
  [5, { level: 9, minHealth: 30, maxHealth: 30, armorValue: 6, team: null, affinity: 2, minMetalToHit: 1 }, career('x', { attackModifierFlags: undefined }), 7, false],
  [128, structuredClone(ENEMY_BASICS[128] ?? { level: 1, minHealth: 1, maxHealth: 1 }), career('Mage'), 9, false],
  [140, { level: 1, minHealth: 1, maxHealth: 1, team: 'Undead' }, career('Barbarian', { hitPointsPerLevel: 20 }), 30, false],
  [146, structuredClone(ENEMY_BASICS[146] ?? { level: 1, minHealth: 1, maxHealth: 1 }), career('Knight'), 9, false],
  [146, { level: 1, minHealth: 1, maxHealth: 1 }, career('Knight'), 9, true],
];
cases.forEach(([id, basics, car, lvl, exact], i) => {
  const r = recorder(1000 + i);
  const e = makeEnemyEntity(id, structuredClone(basics), car, lvl, r.roll, { exactLevel: exact });
  // the row as the mint edited it (Meaner Monsters, PCAAO, the editors): the Rust takes the edited row
  add('makeEnemyEntity', [id, e?.basics ?? basics, car, lvl, exact, r.rolls], e);
});

const ents = [
  { skills: 60, maxHealth: 100, level: 10 },
  { skills: 95, maxHealth: 40, level: 3, damageScale: 2, healthMult: 1.5 },
  { skills: 'x', maxHealth: 7 },
  { skills: 100, maxHealth: 300, level: 20, damageScale: null },
];
const scales = [
  { skillGain: 10, healthMult: 1.25, heroHealth: 1, damageMult: 1.1, challengeLevels: 2, share: 0.5, veteran: 0.2, edge: 1, heroDamage: 1.3 },
  { skillGain: 40, healthMult: 0.001, heroHealth: 2, damageMult: 1, challengeLevels: 0, share: 1, veteran: 0, place: 3, edge: 0 },
  { skillGain: 0, healthMult: 3, damageMult: 2, challengeLevels: 5 },
  // no skill gain nor health share: JS Math.max keeps the NaN
  { damageMult: 1, challengeLevels: 0 },
];
for (const e of ents)
  for (const s of scales) add('applyProgressionScaling', [e, s], applyProgressionScaling(structuredClone(e), s));
add('applyProgressionScaling', [null, scales[0]], applyProgressionScaling(null, scales[0]));
add('applyProgressionScaling', [ents[0], null], applyProgressionScaling(structuredClone(ents[0]), null));

// castEnemySpell: every arm recorded through stub engines
for (const free of [false, true])
  for (const silenced of [false, true])
    for (const rangeType of [0, 1, 2, 3, 4])
      for (const ai of [{ feet: [1, 2, 3] }, { feet: [4, 5, 6], centreOffset: 0.7 }, { feet: [0, -1, 2], height: 3 }])
        for (const magicka of [undefined, 3, 50]) {
          const log = [];
          const f = { entity: { magicka, level: 4 }, ai };
          const ok = castEnemySpell(f, { element: 1, rangeType }, {
            noSpellPointCost: free,
            playerEntity: {},
            applySpell: () => log.push(['self']),
            foeSinks: () => ({}),
            calculateCastCost: () => ({ sp: 12 }),
            silenceBlocksCast: () => silenced,
            playCastSound: (el, from) => log.push(['sound', from]),
            explodeAt: (at) => log.push(['blast', at]),
            fireMissile: (from) => log.push(['missile', from]),
            hitEffects: { showMagicSparkles: () => log.push(['sparkles']) },
          });
          add('castEnemySpell', [free, silenced, rangeType, ai, magicka ?? null, 12], { ok, magicka: f.entity.magicka ?? null, log });
        }

console.log(`rulesf a_enemy: ${write('a_enemy.json')} cases`);

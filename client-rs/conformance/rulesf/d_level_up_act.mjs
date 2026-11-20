// levelUpAct.js's Oghma act, settles and words against the Rust (crates/dfo-rulesf systems::level_up_act).
import { holdsOghma, oghmaRefusal, oghmaAct, settleRefusal, settleTold, levelNowText, levelTakenText } from '../../../src/systems/levelUpAct.js';
import { oghmaReadBefore } from '../../../src/systems/artifactEffects.js';
import { defineLiveMaxHealth, defineLiveMaxMagicka } from '../../../src/systems/chargen.js';
import { levelUpSkillSum } from '../../../src/systems/skills.js';
import { STAT_KEYS_ORDER } from '../../../src/systems/statMods.js';
import { lowestSpread } from '../../../src/systems/statSpread.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(4242);
const int = (lo, hi) => lo + Math.floor(rng() * (hi + 1 - lo));
const pick = (a) => a[Math.floor(rng() * a.length)];
const chance = (p) => rng() < p;

const BOOK = { name: 'Oghma Infinium', enchantments: [{ type: 26, param: 5 }] };
const ITEMS = [BOOK, { name: 'ring', enchantments: [{ type: 26, param: 3 }] }, { name: 'odd', enchantments: [{ type: '26', param: 5 }] },
  { name: 'flat', enchantments: { type: 26, param: 5 } }, { name: 'plain' }, null];
const READS = [undefined, null, 0, 0, 1, 2, '1', 1.5, -1, 2 ** 60];

function career() {
  const ids = [...Array(35).keys()].sort(() => rng() - 0.5);
  return { hitPointsPerLevel: pick([8, 12, 20, 30, 3, 31, 7.5]), primarySkills: ids.slice(0, 3), majorSkills: ids.slice(3, 6), minorSkills: ids.slice(6, 12) };
}

function entity() {
  const e = { characterId: `c${int(0, 1e6)}`, isPlayer: true, level: int(1, 46), _online: chance(0.7) };
  e.career = career();
  e.stats = {};
  for (const k of STAT_KEYS_ORDER) e.stats[k] = chance(0.1) ? 100 : int(20, 95);
  e.skills = [...Array(35)].map(() => int(5, 100));
  const sum = levelUpSkillSum(e);
  e.startingLevelUpSkillSum = sum - int(0, 400);
  e.currentLevelUpSkillSum = sum - int(-20, 30);
  e.maxHealth = int(20, 600);
  e.health = int(1, e.maxHealth);
  e.maxMagicka = int(0, 300);
  if (chance(0.4)) e.readyToLevelUp = chance(0.6);
  if (chance(0.3)) e.pendingLevel = e.level + 1;
  if (chance(0.2)) e.pendingBonusPool = int(4, 6);
  if (chance(0.4)) e.oghmaLevelUp = chance(0.7);
  if (chance(0.1)) e.levelingSystem = 'virtue';
  if (chance(0.9)) e.items = [...Array(int(0, 4))].map(() => structuredClone(pick(ITEMS)));
  if (chance(0.5)) e.items?.push(structuredClone(BOOK));
  if (chance(0.15)) e.items?.push(structuredClone(BOOK));
  const read = pick(READS);
  if (read !== undefined) e.oghmaRead = read;
  return e;
}

const live = (e) => {
  const c = structuredClone(e);
  defineLiveMaxHealth(c);
  defineLiveMaxMagicka(c);
  return c;
};
const snap = (c) => ({
  level: c.level ?? null, stats: STAT_KEYS_ORDER.map((k) => c.stats?.[k] ?? null), ready: c.readyToLevelUp ?? null,
  pending: c.pendingLevel ?? null, pool: c.pendingBonusPool ?? null, oghma: !!c.oghmaLevelUp, items: c.items ?? null,
  read: c.oghmaRead ?? null,
});

add('words', [], [levelNowText({ level: 7 }), levelTakenText(3, 4, 12), levelTakenText(1.5, 2, -0.25)]);
for (let n = 0; n < 160; n++) {
  const e = entity();
  const spreads = [lowestSpread(e.stats, 30), [30, 0, 0, 0, 0, 0, 0, 0], [5, 5, 5, 5, 5, 5, 0, 0], [1, 1], null, [10, 10, 10, 0, 0, 0, 0, 0]];
  const s = pick(spreads);
  const acted = live(e);
  const answer = oghmaAct(acted, { s });
  const settled = [false, true].map((o) => {
    const c = live(e);
    return [settleRefusal(c, o), snap(c)];
  });
  const told = [0, 1].map((before) => {
    const c = live(e);
    settleTold(c, before);
    return snap(c);
  });
  add('entity', [e, s], {
    holds: holdsOghma(e), readBefore: oghmaReadBefore(e), refusals: spreads.map((x) => oghmaRefusal(e, { s: x })),
    act: [answer, snap(acted)], settled, told,
  });
}
console.log('d_level_up_act', write('d_level_up_act.json'));

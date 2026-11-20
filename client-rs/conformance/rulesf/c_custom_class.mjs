// customClass.js against the Rust (crates/dfo-rulesf systems::custom_class): the difficulty tally, the pickers' list,
// the career, the affinity, the reputation window, the special windows' gates and the class file both ways.
import * as C from '../../../src/systems/customClass.js';
import * as S from '../../../src/systems/specialAdvantages.js';
import { SKILL_NAMES } from '../../../src/systems/skills.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(7321);
const int = (a, b) => a + Math.floor(rng() * (b - a + 1));
const pick = (l) => l[Math.floor(rng() * l.length)];

for (let hp = 0; hp <= 34; hp++) {
  const a = int(0, 20), d = -int(0, 20);
  const p = C.difficultyPoints(hp, a, d);
  add('difficulty', [hp, a, d], [p, C.advancementMultiplier(p), C.daggerFraction(p)]);
}
for (let p = -30; p <= 60; p += 0.5) add('daggerFraction', [p], [C.daggerFraction(p), C.advancementMultiplier(p)]);

const skillsRow = () => {
  const ids = [...Array(35).keys()].sort(() => rng() - 0.5).slice(0, 12);
  return ids.map((id) => (rng() < 0.1 ? null : id));
};
for (let i = 0; i < 30; i++) {
  const s = i === 0 ? [] : skillsRow().slice(0, int(0, 12));
  add('availableSkills', [s], C.availableSkills(s));
}
for (let i = 0; i < 20; i++) {
  const stats = Object.fromEntries(['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'].map((k) => [k, int(10, 75)]));
  const s = skillsRow().slice(0, i < 3 ? int(0, 11) : 12);
  const points = rng() < 0.5 ? null : int(-12, 40);
  const hp = int(4, 30);
  add('buildCustomCareer', ['Spellblade', hp, s, Object.values(stats), points], C.buildCustomCareer({ name: 'Spellblade', hp, skills: s, stats, points }));
}
for (let i = 0; i < 30; i++) {
  const careers = Array.from({ length: int(0, 8) }, () => skillsRow().map((x) => x ?? 0));
  const custom = skillsRow();
  const wrapped = careers.map((c) => (rng() < 0.5 ? { career: { primarySkills: c.slice(0, 3), majorSkills: c.slice(3, 6), minorSkills: c.slice(6) } } : { primarySkills: c.slice(0, 3), majorSkills: c.slice(3, 6), minorSkills: c.slice(6) }));
  add('classAffinityIndex', [custom, careers], C.classAffinityIndex(custom, wrapped));
}
add('HELP_TOPICS', [], C.HELP_TOPICS.map((t) => [t[0], t[1]]));

// The reputation window.
for (let i = 0; i < 60; i++) {
  const reps = Object.fromEntries(C.REP_GROUPS.map((g) => [g, int(-10, 10)]));
  const g = rng() < 0.1 ? 'guards' : pick(C.REP_GROUPS);
  const dir = pick([-1, 1, 0, -0.5]);
  add('rep', [C.REP_GROUPS.map((k) => reps[k]), g, dir], [C.repStep(reps, g, dir), C.repPointsToDistribute(reps)]);
}
for (let n = -3; n <= 70; n += 0.5) add('roundNearestBarHeight', [n], C.roundNearestBarHeight(n));
for (let i = 0; i < 120; i++) {
  const x = rng() * 180, y = i < 6 ? [23.9, 24, 76, 76.5, 128, 128.1][i] : rng() * 150;
  add('repClick', [x, y], C.repClick(x, y));
}

// The special windows' gates.
for (const p of [...S.ADVANTAGE_KEYS, ...S.DISADVANTAGE_KEYS, 'nope'])
  for (const s of [...(S.secondaryListFor(p) ?? []), '', 'x'])
    add('adv', [p, s], [S.secondaryListFor(p), S.advDisAdjustment(p, s)]);
const anyPick = (keys) => {
  const primary = rng() < 0.05 ? 'nope' : pick(keys);
  const second = S.secondaryListFor(primary);
  const secondary = second ? (rng() < 0.05 ? 'x' : pick(second)) : rng() < 0.05 ? 'toFire' : '';
  return { primary, secondary };
};
for (let i = 0; i < 80; i++) {
  const list = Array.from({ length: int(0, 4) }, () => anyPick(S.ADVANTAGE_KEYS));
  const other = Array.from({ length: int(0, 4) }, () => anyPick(S.DISADVANTAGE_KEYS));
  const cand = anyPick(rng() < 0.5 ? S.ADVANTAGE_KEYS : S.DISADVANTAGE_KEYS);
  add('cannotAdd', [cand, list, other], S.cannotAdd(cand, list, other));
}

// The class file.
const withDiff = (l) => l.map((p) => ({ ...p, difficulty: S.advDisAdjustment(p.primary, p.secondary) }));
for (let i = 0; i < 40; i++) {
  const c = {
    className: pick(['Spellblade', 'Rogue', '']),
    hp: int(4, 30),
    skills: skillsRow(),
    stats: Object.fromEntries(['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'].map((k) => [k, int(10, 75)])),
    advantages: withDiff(Array.from({ length: int(0, 3) }, () => anyPick(S.ADVANTAGE_KEYS))),
    disadvantages: withDiff(Array.from({ length: int(0, 3) }, () => anyPick(S.DISADVANTAGE_KEYS))),
    reps: Object.fromEntries(C.REP_GROUPS.map((g) => [g, int(-10, 10)])),
  };
  const doc = C.customClassDoc(c);
  add('customClassDoc', [c.className, c.hp, c.skills, Object.values(c.stats), C.REP_GROUPS.map((g) => c.reps[g]), c.advantages, c.disadvantages], doc);
  add('parse', [doc], C.parseCustomClassDoc(doc));
  add('parse', [JSON.stringify(doc)], C.parseCustomClassDoc(JSON.stringify(doc)));
  // the same file broken one way at a time
  const bad = structuredClone(doc);
  const k = int(0, 16);
  if (k === 0) bad.format = 'x';
  if (k === 1) bad.version = pick([0, 2, 1.5, '1', null]);
  if (k === 2) bad.hitPointsPerLevel = pick([3, 31, 8.5, '8']);
  if (k === 3) bad.skills.primary = bad.skills.primary.slice(0, 2);
  if (k === 4) bad.skills.major[0] = pick(['Nope', 99, 1.5, true, [1, null], { a: 1 }, -1]);
  if (k === 5) bad.skills.minor[0] = bad.skills.primary[0] ?? 'Medical';
  if (k === 6) bad.attributes[pick(Object.keys(bad.attributes))] = pick([9, 76, 50.5, null]);
  if (k === 7) bad.reputations[pick(C.REP_GROUPS)] = pick([11, -11, 1.5, null]);
  if (k === 8) bad.name = 'Bad‮name\n\u0007 ';
  if (k === 9) bad.skills.minor = bad.skills.minor.map((s) => (typeof s === 'string' ? `  ${s.toUpperCase()} ` : s));
  if (k === 10) bad.advantages.push(...Array.from({ length: 8 }, () => anyPick(S.ADVANTAGE_KEYS)), null, 'x', { primary: 'increasedMagery', secondary: 'intInSpellPoints' });
  if (k === 11) bad.disadvantages = 'x';
  if (k === 12) delete bad.reputations;
  if (k === 13) bad.skills = [1, 2];
  if (k === 14) bad.name = 42;
  if (k === 15) bad.skills.minor[1] = int(0, 34);
  if (k === 16) bad.advantages.push({ primary: 'immunity', secondary: 'toFire' }, { primary: 'resistance', secondary: 'toFire' }, { primary: 'acuteHearing', secondary: 5 });
  add('parse', [bad], C.parseCustomClassDoc(bad));
}
for (const s of ['', 'nope', '{', '[]', 'null', '"x"', '42', JSON.stringify({ format: C.CLASS_FILE_FORMAT })])
  add('parse', [s], C.parseCustomClassDoc(s));

console.log(`c_custom_class: ${write('c_custom_class.json')} cases`);

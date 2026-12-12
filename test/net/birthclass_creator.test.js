// EVERY CHARACTER THE CREATOR MAKES PASSES THE BIRTH LAW (src/net/realm/birthClass.js). The creator itself is driven
// (ui/chargen.js ChargenFlow): each stock class with each race, the class questions, the class builder through its own
// windows (every pick of every kind, the picks that write over each other, every hit point value, attributes at their
// bounds and the hidden pool reset, the import door), every roll, spread, reroll and a roll loaded under another
// class, and a Project Legacy heir's roll and blood. Each character is saved as the game saves one online, its
// spellbook the one creation hands (src/net/realm/birthBook.js), and neither law refuses it. A class the builder itself
// refuses (its dagger past the bounds) the law refuses too.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { birthClassRefusal } from '../../src/net/realm/birthClass.js';
import { birthBookRefusal } from '../../src/net/realm/birthBook.js';
import { serviceBirthRefusal } from '../../src/net/realm/birthMakeup.js';
import { applyCreationExtras } from '../../src/systems/chargenSession.js';
import { installRoleplayRealismModules } from '../../src/systems/roleplayRealismItems/rriInstall.js';
import { STOCK_CAREERS } from '../../src/net/realm/stockClassTable.js';
import { ChargenFlow } from '../../src/ui/chargen.js';
import { applyCharacter, rollStats, spendPoolLowest, STAT_KEYS_ORDER } from '../../src/systems/chargen.js';
import {
  ADVANTAGE_KEYS, DISADVANTAGE_KEYS, MAX_ITEMS, parseCareerData, secondaryListFor, MAGERY_NEEDS_INCREASED,
  advDisAdjustment, totalAdjust,
} from '../../src/systems/specialAdvantages.js';
import {
  HP_MIN, HP_MAX, DIFFICULTY_MIN, DIFFICULTY_MAX, FREE_EDIT_MIN, FREE_EDIT_MAX, CLASS_FILE_FORMAT, CLASS_FILE_VERSION,
  buildCustomCareer, classAffinityIndex,
} from '../../src/systems/customClass.js';
import { RACE_TEMPLATES } from '../../src/systems/races.js';
import { initVirtueLeveling, newCharacterLevelingSystem } from '../../src/systems/oblivionLeveling.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { bornValues, familyRng } from '../../src/systems/legacy/family.js';
import { BLOOD_MAX } from '../../src/systems/legacy/legacyLaw.js';
import { SKILL_COUNT, SKILLS } from '../../src/systems/skills.js';

const CAREERS = STOCK_CAREERS.map((c) => ({ name: c.name, career: JSON.parse(JSON.stringify(c)) }));
const CUSTOM_ROW = CAREERS.length;
const pick = (rand, n) => Math.floor(rand() * n);
/** A stand-in for each SPELLS.STD record the mod's spellbook may hand out at creation. */
const STOCK = new Map(
  [1, 2, 38, 44, 94, 97].map((index) => [
    index,
    { index, name: `Stock ${index}`, icon: 1, rangeType: 0, element: 4, cost: 10, effects: [{ type: 10, subType: 8 }] },
  ]),
);
installRoleplayRealismModules();

/** Runs `fn` on an online page, where creation hands the mod's spellbook. */
function online(fn) {
  const was = globalThis.location;
  globalThis.location = { search: '?online=1' };
  try {
    return fn();
  } finally {
    globalThis.location = was;
  }
}

/** The character the flow made, saved as the game saves a new one online: applyCharacter, creation's book and kit
 *  (applyCreationExtras), the online leveling, the save's own snapshot. */
function savedAs(f, { race = 0, stats = f.stats } = {}) {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  const r = RACE_TEMPLATES[race];
  applyCharacter(entity, f.career, f.classIndex, {
    name: 'Newborn', race: r.key, raceId: r.id, stats: { ...stats }, skills: new Array(SKILL_COUNT).fill(3),
  });
  const made = { careerIndex: f.classIndex, career: f.career, isCustom: f.isCustom };
  online(() => applyCreationExtras(entity, made, STOCK, { rolls: () => 0.5 }));
  initVirtueLeveling(entity, newCharacterLevelingSystem(undefined, { online: true }));
  return JSON.parse(JSON.stringify(snapshotPlayer(entity)));
}

/** The stats screen and the summary as a player uses them: the roll, the whole pool spent where the dice say, some
 *  taken back and spent again, and on the summary some moved and some lost (its own quirk). */
function rollAndSpread(f, rand, { reroll = 0 } = {}) {
  f._enterStats();
  f.state = 'stats';
  for (let i = 0; i < reroll; i++) f.reroll();
  const spendAll = () => {
    while (f.statPool > 0) {
      f.statCursor = pick(rand, 8);
      f.spendStat(+1);
    }
  };
  spendAll();
  for (let i = 0; i < 5; i++) {
    f.statCursor = pick(rand, 8);
    f.spendStat(-1);
  }
  spendAll();
  f._enterSummary();
  for (let i = 0; i < 10; i++) {
    f.sumStatCursor = pick(rand, 8);
    f.spendStat(rand() < 0.6 ? -1 : +1);
  }
}

/** The class law, the book law and the services' law all take the save. */
const lawful = (save, why) => {
  assert.equal(birthClassRefusal(save), null, why);
  assert.equal(birthBookRefusal(save), null, why);
  assert.equal(serviceBirthRefusal(save), null, why);
};

/** A builder open on the Custom row, with a name and twelve skills (the dice's, when given). */
function builder(rand = null, careers = CAREERS) {
  const f = new ChargenFlow(careers, rand ?? familyRng(7));
  f.state = 'class';
  f.classListIndex = CUSTOM_ROW;
  f.useClass();
  const c = f.custom;
  c.className = 'Wayfarer';
  const ids = [...Array(SKILL_COUNT).keys()];
  if (rand) for (let i = ids.length - 1; i > 0; i--) { const j = pick(rand, i + 1); [ids[i], ids[j]] = [ids[j], ids[i]]; }
  ids.slice(0, 12).forEach((id, i) => { c.skills[i] = id; });
  return f;
}

/** One pick through its window: the primary, then its secondary. */
function choose(f, kind, primary, secondary = '') {
  const keys = kind === 'advantage' ? ADVANTAGE_KEYS : DISADVANTAGE_KEYS;
  f._openSpecialAdv(kind);
  f.advAdd();
  f.advPick(keys.indexOf(primary));
  if (f.custom.pickList) f.advPick(f.custom.pickList.indexOf(secondary));
  f.advExit();
}

/** The class the builder holds at its gate, built as its exit would build it, its stats at its attributes. */
function heldClass(f) {
  const c = f.custom;
  const stats = { ...c.stats };
  const career = parseCareerData(
    buildCustomCareer({ name: c.className, hp: c.hp, skills: c.skills, stats, points: f.customDifficulty() }),
    [...c.advantages, ...c.disadvantages],
  );
  return { careerIndex: classAffinityIndex(c.skills, CAREERS), career, stats, maxHealth: 25 + c.hp };
}

const setHp = (f, hp) => {
  while (f.custom.hp < hp) f.customHp(+1);
  while (f.custom.hp > hp) f.customHp(-1);
};
const ctrlU = (f) => f.input('char:u', { key: 'u', ctrlKey: true });
const leftBuilder = (f) => f.state !== 'customClass';

test('each stock class with each race, rolled, spread and rerolled, is lawful, its book among them', () => {
  const rand = familyRng(1);
  let books = 0;
  for (let race = 0; race < RACE_TEMPLATES.length; race++) {
    for (let i = 0; i < CAREERS.length; i++) {
      const f = new ChargenFlow(CAREERS, rand);
      f.raceIndex = race;
      f.state = 'class';
      f.classListIndex = i;
      f.useClass();
      assert.equal(f.classIndex, i);
      rollAndSpread(f, rand, { reroll: pick(rand, 3) });
      const save = savedAs(f, { race });
      lawful(save, `${RACE_TEMPLATES[race].key} ${CAREERS[i].name}`);
      if (save.spells.length) books++;
    }
  }
  assert.equal(books, 7 * RACE_TEMPLATES.length, 'the seven classes with a school among their six start with a book');
});

test('a class the questions pick is lawful', () => {
  const rand = familyRng(2);
  for (let i = 0; i < CAREERS.length; i++) {
    const f = new ChargenFlow(CAREERS, rand);
    f.qClassIndex = i;
    f._acceptQuestionClass();
    rollAndSpread(f, rand);
    lawful(savedAs(f), CAREERS[i].name);
  }
});

test('every pick of every kind, each through its window, is lawful', () => {
  const rand = familyRng(3);
  let n = 0;
  for (const [kind, keys] of [['advantage', ADVANTAGE_KEYS], ['disadvantage', DISADVANTAGE_KEYS]]) {
    for (const primary of keys) {
      for (const secondary of secondaryListFor(primary) ?? ['']) {
        const f = builder();
        setHp(f, 20);
        // a magery disadvantage is taken only beside Increased Magery
        if (MAGERY_NEEDS_INCREASED.includes(primary)) choose(f, 'advantage', 'increasedMagery', 'intInSpellPoints2');
        choose(f, kind, primary, secondary);
        assert.equal(f.custom[kind === 'advantage' ? 'advantages' : 'disadvantages'].length, 1, `${primary} ${secondary}`);
        f.customExit();
        assert.ok(leftBuilder(f), `the builder takes ${primary} ${secondary}`);
        rollAndSpread(f, rand);
        lawful(savedAs(f), `${primary} ${secondary}`);
        n++;
      }
    }
  }
  assert.ok(n > 80, `every pick (${n})`);
});

test('a magery disadvantage: the window refuses it without Increased Magery, removing Increased Magery takes it away, and the birth law refuses a class forged with it alone', () => {
  const f = builder();
  setHp(f, 20);
  choose(f, 'disadvantage', 'lightPoweredMagery', 'unableToUseMagicInDarkness');
  assert.equal(f.custom.disadvantages.length, 0, 'refused alone');
  choose(f, 'advantage', 'increasedMagery', 'intInSpellPoints3');
  choose(f, 'disadvantage', 'lightPoweredMagery', 'unableToUseMagicInDarkness');
  assert.equal(f.custom.disadvantages.length, 1, 'taken beside Increased Magery');
  f._openSpecialAdv('advantage');
  f.advRemove(0);
  f.advExit();
  assert.deepEqual([f.custom.advantages.length, f.custom.disadvantages.length], [0, 0], 'gone with it');
  assert.equal(f.custom.disadvantageAdjust, 0);
  const g = builder();
  setHp(g, 20);
  choose(g, 'advantage', 'increasedMagery', 'intInSpellPoints3');
  choose(g, 'disadvantage', 'lightPoweredMagery', 'unableToUseMagicInDarkness');
  g.customExit();
  rollAndSpread(g, familyRng(5));
  const save = savedAs(g);
  lawful(save, 'beside Increased Magery');
  // a builder that skipped its window's gate: the class is whole but for the rule
  const h = builder();
  setHp(h, 20);
  const alone = { primary: 'lightPoweredMagery', secondary: 'unableToUseMagicInDarkness' };
  h.custom.disadvantages.push({ ...alone, difficulty: advDisAdjustment(alone.primary, alone.secondary) });
  h.custom.disadvantageAdjust = totalAdjust(h.custom.disadvantages);
  h.customExit();
  rollAndSpread(h, familyRng(6));
  assert.equal(birthClassRefusal(savedAs(h)), 'class', 'the magery alone is refused');
});

test('the picks that write over each other are lawful in every order, beside other picks up to seven', () => {
  const rand = familyRng(4);
  for (const primary of ['rapidHealing', 'spellAbsorption', 'regenerateHealth']) {
    const all = secondaryListFor(primary);
    const orders = (left) => (left.length ? left.flatMap((s) => [[s], ...orders(left.filter((x) => x !== s)).map((o) => [s, ...o])]) : []);
    for (const order of orders(all).filter((o) => o.length >= 2)) {
      const f = builder();
      setHp(f, 4);
      for (const s of order) choose(f, 'advantage', primary, s);
      for (const extra of ['acuteHearing', 'athleticism', 'adrenalineRush'].slice(0, MAX_ITEMS - order.length))
        choose(f, 'advantage', extra);
      f.customExit();
      if (!leftBuilder(f)) {
        assert.ok(f.customDifficulty() > DIFFICULTY_MAX, `${order} is refused only by the dagger`);
        continue;
      }
      rollAndSpread(f, rand);
      lawful(savedAs(f), `${primary}: ${order.join(', ')}`);
    }
  }
});

test('every hit point value, 4 to 30, is lawful', () => {
  const rand = familyRng(5);
  for (let hp = HP_MIN; hp <= HP_MAX; hp++) {
    const f = builder();
    setHp(f, hp);
    f.customExit();
    assert.ok(leftBuilder(f), `${hp} hit points`);
    rollAndSpread(f, rand);
    lawful(savedAs(f), `${hp} hit points`);
  }
  const f = builder();
  for (let i = 0; i < 40; i++) f.customHp(+1);
  assert.equal(f.custom.hp, HP_MAX, 'the spinner stops at 30');
  for (let i = 0; i < 40; i++) f.customHp(-1);
  assert.equal(f.custom.hp, HP_MIN, 'and at 4');
});

test('attributes at 10 and 75 in any sum: the hidden pool reset lets the class out, and the law takes it', () => {
  const rand = familyRng(6);
  for (const target of [FREE_EDIT_MAX, FREE_EDIT_MIN, null]) {
    const f = builder(familyRng(60));
    for (let k = 0; k < 8; k++) {
      f.custom.statCursor = k;
      const want = target ?? (k % 2 ? FREE_EDIT_MAX : FREE_EDIT_MIN + k);
      for (let i = 0; i < 80; i++) f.customSpendStat(want > f.custom.stats[STAT_KEYS_ORDER[k]] ? +1 : -1);
    }
    f.customExit();
    assert.equal(leftBuilder(f), false, 'an unbalanced pool is held at the gate');
    f.custom.box = null;
    ctrlU(f);
    f.customExit();
    assert.ok(leftBuilder(f), 'and the reset lets it out');
    rollAndSpread(f, rand);
    lawful(savedAs(f), `attributes at ${target ?? 'mixed'}`);
  }
});

test("the dagger's bounds: -12 and 40 are lawful; past them the builder refuses, and the law refuses the same class", () => {
  const rand = familyRng(8);
  const top = (f) => {
    setHp(f, HP_MAX);
    choose(f, 'advantage', 'increasedMagery', 'intInSpellPoints3');
    choose(f, 'advantage', 'adrenalineRush');
    choose(f, 'advantage', 'athleticism');
  };
  const bottom = (f) => {
    setHp(f, HP_MIN);
    choose(f, 'disadvantage', 'forbiddenWeaponry', 'shortBlade');
    choose(f, 'disadvantage', 'forbiddenArmorType', 'chain');
  };
  for (const [edge, past] of [[top, ['advantage', 'acuteHearing', '']], [bottom, ['disadvantage', 'forbiddenMaterial', 'iron']]]) {
    const f = builder();
    edge(f);
    assert.ok([DIFFICULTY_MIN, DIFFICULTY_MAX].includes(f.customDifficulty()));
    f.customExit();
    assert.ok(leftBuilder(f));
    rollAndSpread(f, rand);
    lawful(savedAs(f));
    const g = builder();
    edge(g);
    choose(g, ...past);
    g.customExit();
    assert.equal(leftBuilder(g), false, 'the builder holds a dagger in the red');
    const forged = heldClass(g);
    for (let i = 0; i < CAREERS.length; i++) assert.equal(birthClassRefusal({ ...forged, careerIndex: i }), 'class');
  }
});

test('builder sessions the dice play - picks taken and put back, hit points, attributes, the reset - are lawful', () => {
  let made = 0;
  let held = 0;
  for (let seed = 100; seed < 360; seed++) {
    const rand = familyRng(seed);
    const f = builder(rand);
    for (let step = 0; step < 40; step++) {
      const r = rand();
      if (r < 0.15) f.customHp(rand() < 0.5 ? -1 : +1);
      else if (r < 0.4) {
        f.custom.statCursor = pick(rand, 8);
        for (let i = pick(rand, 12); i > 0; i--) f.customSpendStat(rand() < 0.5 ? -1 : +1);
      } else if (r < 0.75) {
        const kind = rand() < 0.5 ? 'advantage' : 'disadvantage';
        const keys = kind === 'advantage' ? ADVANTAGE_KEYS : DISADVANTAGE_KEYS;
        const primary = keys[pick(rand, keys.length)];
        const seconds = secondaryListFor(primary);
        choose(f, kind, primary, seconds ? seconds[pick(rand, seconds.length)] : '');
      } else if (r < 0.85) {
        const kind = rand() < 0.5 ? 'advantage' : 'disadvantage';
        f._openSpecialAdv(kind);
        f.advRemove(pick(rand, MAX_ITEMS));
        f.advExit();
      } else if (r < 0.9) ctrlU(f);
    }
    if (f.custom.statPool !== 0) ctrlU(f);
    f.custom.className = 'x'.repeat(1 + pick(rand, 31));
    f.customExit();
    if (!leftBuilder(f)) {
      held++;
      assert.ok(f.customDifficulty() < DIFFICULTY_MIN || f.customDifficulty() > DIFFICULTY_MAX, `seed ${seed}: held by the dagger alone`);
      assert.equal(birthClassRefusal(heldClass(f)), 'class', `seed ${seed}: the law refuses what the builder holds`);
      continue;
    }
    rollAndSpread(f, rand, { reroll: pick(rand, 2) });
    lawful(savedAs(f, { race: pick(rand, RACE_TEMPLATES.length) }), `seed ${seed}`);
    made++;
  }
  assert.ok(made > 120 && held > 20, `most sessions make a class (${made} made, ${held} held by the dagger)`);
});

test("a name typed to the box's end, its last character two units wide, is lawful", () => {
  const f = builder();
  f.custom.className = '';
  for (let i = 0; i < 40; i++) f.input(`char:${i === 30 ? '\u{1F409}' : 'a'}`);
  assert.equal(f.custom.className.length, 32);
  f.customExit();
  assert.ok(leftBuilder(f));
  rollAndSpread(f, familyRng(9));
  lawful(savedAs(f));
});

test('a class brought in through the import door, then let out by the reset, is lawful', () => {
  const f = builder();
  const doc = {
    format: CLASS_FILE_FORMAT, version: CLASS_FILE_VERSION, name: 'Imported', hitPointsPerLevel: 17,
    skills: { primary: [20, 21, 22], major: [23, 24, 25], minor: [26, 27, 28, 29, 30, 31] },
    attributes: Object.fromEntries(STAT_KEYS_ORDER.map((k, i) => [k, i % 2 ? FREE_EDIT_MAX : FREE_EDIT_MIN])),
    advantages: [{ primary: 'rapidHealing', secondary: 'general' }, { primary: 'rapidHealing', secondary: 'inLight' }],
    disadvantages: [{ primary: 'phobia', secondary: 'undead' }],
  };
  assert.equal(f.customImport(doc).ok, true);
  ctrlU(f);
  f.customExit();
  assert.ok(leftBuilder(f));
  rollAndSpread(f, familyRng(10));
  lawful(savedAs(f));
});

test('a roll saved under one class and loaded under another (the stats screen\'s Save Roll and Load Roll) is lawful', () => {
  const rand = familyRng(11);
  // a custom class of every attribute at 75, its roll saved; then the Mage, the saved roll loaded
  const f = builder();
  for (let k = 0; k < 8; k++) {
    f.custom.statCursor = k;
    for (let i = 0; i < 30; i++) f.customSpendStat(+1);
  }
  ctrlU(f);
  f.customExit();
  f._enterStats();
  f.state = 'stats';
  while (f.statPool > 0) { f.statCursor = 0; f.spendStat(+1); }
  f.saveRoll();
  f.state = 'class';
  f.classListIndex = 0;
  f.useClass();
  assert.equal(f.classIndex, 0);
  f._enterStats();
  f.state = 'stats';
  f.loadRoll();
  assert.ok(f.stats.strength > STOCK_CAREERS[0].strength + 10 + 14, "the Mage holds a roll past its own reach");
  lawful(savedAs(f), 'a Mage with the saved roll');
  // and the other way: the Barbarian's roll on a custom class of every attribute at 10
  const g = new ChargenFlow(CAREERS, rand);
  g.state = 'class';
  g.classListIndex = 15;
  g.useClass();
  g._enterStats();
  g.saveRoll();
  g.state = 'class';
  g.classListIndex = CUSTOM_ROW;
  g.useClass();
  g.custom.className = 'Low';
  [...Array(12).keys()].forEach((id, i) => { g.custom.skills[i] = id; });
  for (let k = 0; k < 8; k++) {
    g.custom.statCursor = k;
    for (let i = 0; i < 40; i++) g.customSpendStat(-1);
  }
  ctrlU(g);
  g.customExit();
  g._enterStats();
  g.state = 'stats';
  g.loadRoll();
  while (g.statPool > 0) { g.statCursor = 3; g.spendStat(+1); }
  lawful(savedAs(g), 'a custom class with the Barbarian\'s roll');
});

test("a Project Legacy heir's roll, its pool spent lowest-first, and its blood are lawful for a born heir alone", () => {
  const rand = familyRng(12);
  const blood = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, BLOOD_MAX]));
  const highBorn = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, 80]));   // a parent whose stats hand down that blood
  for (let i = 0; i < CAREERS.length; i++) {
    const f = new ChargenFlow(CAREERS, rand);
    f.state = 'class';
    f.classListIndex = i;
    f.useClass();
    const { stats, bonusPool } = rollStats(f.career, rand);
    spendPoolLowest(stats, STAT_KEYS_ORDER, bonusPool);
    const values = bornValues({ blood, hearth: {} }, { stats, skills: new Array(SKILL_COUNT).fill(3) });
    const save = savedAs(f, { stats: values.stats });
    const parent = { career: structuredClone(save.career), careerIndex: i, stats: highBorn };
    assert.equal(birthClassRefusal(save, { heir: parent }), null, CAREERS[i].name);
    assert.equal(birthBookRefusal(save), null, CAREERS[i].name);
    assert.equal(serviceBirthRefusal(save), null, `${CAREERS[i].name}: an heir is born with no room, prince or book`);
  }
  // the heir of a custom class, its skills swapped
  const f = builder();
  setHp(f, 12);
  choose(f, 'advantage', 'spellAbsorption', 'inLight');
  f.customExit();
  const career = { ...f.career, majorSkills: [30, 31, 32], swapped: true };
  const g = { ...f, career, classIndex: 9, stats: f.stats };
  f._enterStats();
  const save = savedAs({ ...g, stats: f.stats });
  const parent = { career: structuredClone(save.career), careerIndex: 9, stats: highBorn };
  assert.equal(birthClassRefusal(save, { heir: parent }), null, 'an inherited custom class');
  assert.equal(birthBookRefusal(save), null, 'and its book');
  // an heir whose swapped six hold a school starts with the school's book, which the law takes
  const schooled = savedAs({ ...g, career: { ...career, majorSkills: [SKILLS.Thaumaturgy, 31, 32] }, stats: f.stats });
  assert.deepEqual(schooled.spells, [2], 'Buoyancy, for Thaumaturgy among the major skills');
  assert.equal(birthBookRefusal(schooled), null, 'a schooled heir\'s book');
  assert.equal(birthClassRefusal(save), 'class', 'and no one else carries a swapped class');
});

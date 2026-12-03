// The owned copy (src/net/realm/ownedFields.js): what of a save the server keeps for itself, how the game server's
// events and a lent act move it, and where a page's save differs from it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  ownOf,
  ownValid,
  ownEventValid,
  applyOwn,
  ownShift,
  ownDiff,
  OWN_UNMEASURED_USES,
  ownModesOf,
  ownModeRefusal,
  ownGroupsApart,
  pieceKeyOf,
  OWN_GROUPS,
  OWN_DIFF_MAX,
  OWN_SKILL_SLOTS,
  OWN_USES_MAX,
} from '../../src/net/realm/ownedFields.js';
import { SKILL_COUNT, SKILLS } from '../../src/systems/skills.js';

const UID = '0123456789abcdef';
const sword = () => ({ templateIndex: 120, material: 2, magic: true, uid: UID });
const arrows = (n) => ({ templateIndex: 131, material: 1, stackCount: n });

/** A save with something in each group. */
const saveOf = (o = {}) => ({
  goldPieces: 150,
  bankAccounts: [{ accountGold: 1000 }, { accountGold: 25 }],
  items: [sword(), arrows(30)],
  wagonItems: [arrows(5)],
  skills: Array.from({ length: SKILL_COUNT }, (_, i) => 10 + i),
  skillUses: Array.from({ length: SKILL_COUNT }, () => 3),
  level: 4,
  maxHealth: 60,
  stats: { strength: 55, intelligence: 40, willpower: 41, agility: 50, endurance: 52, personality: 38, speed: 47, luck: 50 },
  spells: [3, 7, { name: 'Frostbite', effects: [{ key: 'Damage-Health' }] }],
  factionRep: { ids: [21, 40], rep: [5, -3], flags: [0, 0], power: [1, 1] },
  ...o,
});

test('owned copy: a save read group by group', () => {
  const own = ownOf(saveOf());
  assert.ok(ownValid(own));
  assert.deepEqual(own.gold, { c: 150, p: 0 }, "coin and paper; the accounts are the server's act field");
  assert.deepEqual(ownOf(saveOf({ items: [{ templateIndex: 275, value: 400 }] })).gold, { c: 150, p: 400 }, 'a letter is paper');
  assert.equal(own.items[UID], 1, 'a keyed piece by its uid');
  assert.equal(own.items['t131:1'], 35, 'plain pieces of a kind counted together, pack and wagon');
  assert.equal(own.skills.val[SKILLS.LongBlade], 10 + SKILLS.LongBlade);
  assert.equal(own.skills.uses.length, SKILL_COUNT);
  assert.deepEqual([own.level.level, own.level.hp, own.level.stats.strength], [4, 60, 55]);
  assert.equal(own.spells.length, 3);
  assert.ok(own.spells.includes('i3') && own.spells.some((k) => k.startsWith('c')));
  assert.deepEqual(own.standing, { f21: 5, f40: -3 });
  assert.deepEqual(own.seen, { kills: 0, deaths: 0 });
  assert.deepEqual(Object.keys(own).filter((k) => OWN_GROUPS.includes(k)), OWN_GROUPS);
  assert.equal(OWN_SKILL_SLOTS, SKILL_COUNT, 'the copy reads every skill a save keeps');
});

test('owned copy: a save that is no save reads as nothing, and a stored copy that is no copy is not taken', () => {
  for (const junk of [null, 7, 'x', [], { goldPieces: 'lots', items: 'many', skills: {} }]) {
    const own = ownOf(junk);
    assert.ok(ownValid(own));
    assert.deepEqual(own.gold, { c: 0, p: 0 });
    assert.deepEqual(own.items, {});
  }
  assert.equal(ownValid(null), false);
  assert.equal(ownValid({ ...ownOf(saveOf()), v: 99 }), false);
  assert.equal(ownValid({ ...ownOf(saveOf()), items: [] }), false);
});

test('owned copy: the game server\'s events move gold, pieces and uses; a kill and a death are counted apart', () => {
  const own = ownOf(saveOf());
  assert.deepEqual(applyOwn(own, { k: 'loot', gold: 40 }), ['gold']);
  assert.equal(own.gold.c, 190);
  assert.deepEqual(applyOwn(own, { k: 'loot', gold: 0, item: arrows(12) }), ['items']);
  assert.equal(own.items['t131:1'], 47);
  const ring = { templateIndex: 133, material: 0, magic: true, uid: 'fedcba9876543210' };
  applyOwn(own, { k: 'loot', gold: 0, item: ring });
  assert.equal(own.items[pieceKeyOf(ring)], 1);
  assert.deepEqual(applyOwn(own, { k: 'use', u: { [SKILLS.LongBlade]: 4, [SKILLS.CriticalStrike]: 4 } }), ['skills']);
  assert.equal(own.skills.uses[SKILLS.LongBlade], 7);
  assert.deepEqual(applyOwn(own, { k: 'kill', t: 7, l: 3 }), []);
  assert.deepEqual(applyOwn(own, { k: 'death' }), []);
  assert.deepEqual(own.seen, { kills: 1, deaths: 1 });
});

test('owned copy: an event that is none changes nothing', () => {
  const own = ownOf(saveOf());
  const before = JSON.stringify(own);
  for (const ev of [
    null,
    { k: 'gift', gold: 5 },
    { k: 'loot' },
    { k: 'loot', gold: -5 },
    { k: 'loot', gold: 5, item: arrows(1) },
    { k: 'use', u: {} },
    { k: 'use', u: { 99: 1 } },
    { k: 'use', u: { 3: 0 } },
    { k: 'use', u: { 3: OWN_USES_MAX + 1 } },
    { k: 'use', u: { '-1': 2 } },
    { k: 'kill', t: -1, l: 2 },
  ]) {
    assert.equal(ownEventValid(ev), false, JSON.stringify(ev));
    assert.deepEqual(applyOwn(own, ev), []);
  }
  assert.equal(JSON.stringify(own), before);
});

test('owned copy: a save that agrees with the copy shows no difference; each one the page made is named', () => {
  const save = saveOf();
  const own = ownOf(save);
  assert.deepEqual(ownDiff(own, save), { diffs: [], more: {} });
  const page = saveOf({
    goldPieces: 5150,
    items: [sword(), arrows(30), { templateIndex: 140, material: 4, magic: true, uid: 'aaaaaaaaaaaaaaaa' }],
    skillUses: Array.from({ length: SKILL_COUNT }, (_, i) => (i === SKILLS.Archery ? 900 : 3)),
    level: 9,
    spells: [3, 7, 12, { name: 'Frostbite', effects: [{ key: 'Damage-Health' }] }],
    factionRep: { ids: [21, 40], rep: [60, -3] },
  });
  const { diffs, more } = ownDiff(own, page);
  const by = (g, k) => diffs.find((d) => d.g === g && d.k === k);
  assert.deepEqual(by('gold', 'c'), { g: 'gold', k: 'c', own: 150, page: 5150 });
  assert.deepEqual(by('items', 'aaaaaaaaaaaaaaaa'), { g: 'items', k: 'aaaaaaaaaaaaaaaa', own: 0, page: 1 });
  assert.deepEqual(by('skills', `u${SKILLS.Archery}`), { g: 'skills', k: `u${SKILLS.Archery}`, own: 3, page: 900 });
  assert.deepEqual(by('level', 'level'), { g: 'level', k: 'level', own: 4, page: 9 });
  assert.deepEqual(by('spells', 'i12'), { g: 'spells', k: 'i12', own: 0, page: 1 });
  assert.deepEqual(by('standing', 'f21'), { g: 'standing', k: 'f21', own: 5, page: 60 });
  assert.equal(diffs.length, 6, 'nothing else');
  assert.deepEqual(more, {});
  assert.deepEqual(
    diffs.map((d) => d.g),
    ['gold', 'items', 'skills', 'level', 'spells', 'standing'],
    'said in the groups\' order',
  );
});

test('owned copy: the page\'s loot agrees once the game server\'s event for it has come', () => {
  const save = saveOf();
  const own = ownOf(save);
  const ring = { templateIndex: 133, material: 0, magic: true, uid: 'fedcba9876543210' };
  const page = saveOf({ goldPieces: 190, items: [...saveOf().items, ring] });
  assert.equal(ownDiff(own, page).diffs.length, 2, 'the page took them first');
  applyOwn(own, { k: 'loot', gold: 40 });
  applyOwn(own, { k: 'loot', gold: 0, item: ring });
  assert.deepEqual(ownDiff(own, page).diffs, []);
});

test('owned copy: a group lists OWN_DIFF_MAX differences at most and counts the rest', () => {
  const own = ownOf(saveOf());
  const items = Array.from({ length: OWN_DIFF_MAX + 5 }, (_, i) => ({ templateIndex: 300 + i, material: 0 }));
  const { diffs, more } = ownDiff(own, saveOf({ items: [...saveOf().items, ...items] }));
  assert.equal(diffs.filter((d) => d.g === 'items').length, OWN_DIFF_MAX);
  assert.deepEqual(more, { items: 5 });
});

test('owned copy: what a lent act changed on the record moves the copy by as much', () => {
  const before = saveOf();
  const own = ownOf(before);
  applyOwn(own, { k: 'loot', gold: 40 });
  // the act sold the sword for 300 and put 500 in the bank, which the copy does not count
  const after = saveOf({ goldPieces: 450, bankAccounts: [{ accountGold: 1500 }, { accountGold: 25 }], items: [arrows(30)] });
  ownShift(own, ownOf(before), ownOf(after));
  assert.deepEqual(own.gold, { c: 490, p: 0 }, 'the act\'s change on top of the event');
  assert.equal(own.items[UID], undefined, 'the sold piece is gone');
  assert.equal(own.items['t131:1'], 35);
  const spells = ownOf(saveOf());
  ownShift(spells, ownOf(saveOf()), ownOf(saveOf({ spells: [7, 12] })));
  assert.deepEqual(spells.spells, ['i12', 'i7']);
});

test('owned copy: each group\'s mode read from the relay\'s setting, page wherever it says nothing it knows', () => {
  const all = (m) => Object.fromEntries(OWN_GROUPS.map((g) => [g, m]));
  assert.deepEqual(ownModesOf(undefined), all('page'));
  assert.deepEqual(ownModesOf(''), all('page'));
  assert.deepEqual(ownModesOf('measure'), all('measure'));
  assert.deepEqual(ownModesOf('gold:measure, items:measure'), { ...all('page'), gold: 'measure', items: 'measure' });
  assert.deepEqual(ownModesOf('measure,spells:page'), { ...all('measure'), spells: 'page' });
  assert.deepEqual(ownModesOf('enforce'), all('page'), 'enforce comes with the page\'s reconcile');
  assert.deepEqual(ownModesOf('purse:measure,gold:loud'), all('page'));
});

test('owned copy: the hub takes only a setting the homes read in full, and says what one is', () => {
  for (const ok of ['page', 'measure', 'gold:measure', 'gold:measure, items:measure', 'measure,spells:page'])
    assert.equal(ownModeRefusal(ok), null, ok);
  for (const bad of ['', 'enforce', 'gold', 'purse:measure', 'gold:loud', 'gold:measure:page', 'measure,', null])
    assert.match(String(ownModeRefusal(bad)), /^ownMode is page or measure or server, or group:mode pairs between commas \(gold, items/, String(bad));
});

test("ownGroupsApart: the value groups two saves differ in, in the groups' order; a field outside them is none", () => {
  const held = { goldPieces: 10, level: 2, spells: [3], items: [{ templateIndex: 4, material: 1 }] };
  assert.deepEqual(ownGroupsApart(held, { ...held, place: 'Wayrest', position: [1, 2, 3] }), []);
  assert.deepEqual(ownGroupsApart(held, { ...held, spells: [3, 4], goldPieces: 11 }), ['gold', 'spells']);
  assert.deepEqual(ownGroupsApart(held, { ...held, items: [], level: 3 }), ['items', 'level']);
});

test('owned copy: the measure leaves out Stealth and the languages, which only the game server counts in a served room, and compares every other use', () => {
  assert.deepEqual(
    [...OWN_UNMEASURED_USES].sort((a, b) => a - b),
    [SKILLS.Etiquette, SKILLS.Streetwise, SKILLS.Orcish, SKILLS.Harpy, SKILLS.Giantish, SKILLS.Dragonish, SKILLS.Nymph, SKILLS.Daedric, SKILLS.Spriggan, SKILLS.Centaurian, SKILLS.Impish, SKILLS.Stealth].sort((a, b) => a - b),
  );
  const save = saveOf();
  const own = ownOf(save);
  applyOwn(own, { k: 'use', u: { [SKILLS.Stealth]: 4, [SKILLS.Orcish]: 3, [SKILLS.Etiquette]: 3, [SKILLS.LongBlade]: 2 } });
  assert.deepEqual(
    ownDiff(own, save).diffs.map((d) => d.k),
    [`u${SKILLS.LongBlade}`],
    'the served-only skills agree by construction; a blow the page did not count is a difference',
  );
});

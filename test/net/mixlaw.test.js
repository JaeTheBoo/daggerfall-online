// Alchemy's mixing law (src/net/mixLaw.js) and its tables (src/net/mixTables.js): the shared effects, the numbers
// Morrowind's formulas give at three alchemists, the apparatus, success, worth, XP, the choices, and a mixed potion's
// own record - its check, its name, its picture and its bundle drunk through the effect engine.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  MIX_EFFECTS_MOST,
  MIX_FACTOR_MOST,
  MIX_NAME_MAX,
  MIX_STATION_MORTAR,
  FRUGAL,
  mixSharedEffects,
  mixFactor,
  mixSuccessPct,
  mixQualityPct,
  mixStrength,
  mixEffectAt,
  mixPotion,
  mixToolsOf,
  mixCounterOnly,
  mixDoublePct,
  mixKeepPct,
  mixValue,
  mixXp,
  mixMostOf,
  mixNameOk,
  mixRecordOk,
  mixNameOf,
  mixPictureOf,
  mixBundle,
  mixShownEffects,
  mixEffectById,
  mixIngredientOf,
} from '../../src/net/mixLaw.js';
import { MIX_EFFECTS, MIX_INGREDIENTS, MIX_APPARATUS } from '../../src/net/mixTables.js';
import { BREWER, DISTILLER, MASTER_ALCHEMIST } from '../../src/net/alchemyLaw.js';
import { HIDES, ORES, REAGENTS, RESIN } from '../../src/net/professionLaw.js';
import { alchemyDiscoveryXp } from '../../src/net/alchemyRanks.js';
import { SPELL_NAME_MAX } from '../../src/net/realm/actKinds.js';
import { POTION_DEFAULT_TEXTURE_RECORD } from '../../src/systems/potionRecipes.js';
import { applySpell } from '../../src/systems/effects.js';
import { defineLiveMaxHealth, defineLiveMaxMagicka } from '../../src/systems/chargen.js';
import { maxFatigue } from '../../src/systems/statMods.js';
import { POTION_EFFECT_KEYS } from '../../src/systems/spell/potionEffects.js';
import TEMPLATES_JSON from '../../src/characters/itemTemplates.json' with { type: 'json' };

const GM = 1.5;
const ALL = (q) => ({ mortar: q, alembic: q, retort: q, calcinator: q });
/** The design's three alchemists, and a Master with Intelligence and Luck at 100. */
const NOVICE = {
  strength: mixStrength(mixFactor({ rank: 10, intelligence: 50, luck: 50 }), 0.5),
  tools: { mortar: 0.5 },
};
const JOURNEYMAN = { strength: mixStrength(mixFactor({ rank: 50, intelligence: 60, luck: 50 }), 1), tools: ALL(1) };
const masterPct = mixQualityPct(DISTILLER, MASTER_ALCHEMIST);
const MASTER = {
  strength: mixStrength(mixFactor({ rank: 100, intelligence: 80, luck: 60 }), GM, masterPct),
  tools: ALL(GM),
};
const TOP = {
  strength: mixStrength(mixFactor({ rank: 100, intelligence: 100, luck: 100 }), GM, masterPct),
  tools: ALL(GM),
};
const at = (id, who) => {
  const x = mixEffectAt(id, who.strength, who.tools);
  return x ? [x.magnitude, x.seconds] : null;
};

test("the tables: 76 effects, 74 a potion carries; 179 ingredients on their own templates, DFU's and the game's named as the game names them, each of 3 or 4 table effects; every potion effect on two or more; the apparatus 700 to 715 (mutants: none - the rows are data)", () => {
  assert.equal(MIX_EFFECTS.length, 76);
  assert.equal(new Set(MIX_EFFECTS.map((e) => e.id)).size, 76);
  assert.deepEqual(
    MIX_EFFECTS.filter((e) => !e.potion).map((e) => e.id),
    ['damageIntelligence', 'vampirism'],
  );
  assert.equal(MIX_INGREDIENTS.length, 179);
  assert.equal(new Set(MIX_INGREDIENTS.map((g) => g.template)).size, 179);
  const kinds = {};
  for (const g of MIX_INGREDIENTS) kinds[g.kind] = (kinds[g.kind] ?? 0) + 1;
  assert.deepEqual(kinds, { dfu: 78, game: 8, morrowind: 59, signature: 7, tamriel: 27 });
  const carried = new Map();
  for (const g of MIX_INGREDIENTS) {
    assert.ok(g.effects.length === 3 || g.effects.length === 4, g.name);
    assert.equal(new Set(g.effects).size, g.effects.length, `${g.name} carries an effect once`);
    assert.ok(g.tier >= 1 && g.tier <= 5, g.name);
    for (const id of g.effects) {
      assert.ok(mixEffectById(id), `${g.name}: ${id}`);
      carried.set(id, (carried.get(id) ?? 0) + 1);
    }
  }
  for (const e of MIX_EFFECTS)
    assert.ok(e.potion ? carried.get(e.id) >= 2 : carried.get(e.id) === 1, `${e.id} on ${carried.get(e.id)}`);
  assert.deepEqual(
    [carried.get('restoreHealth'), carried.get('fortifyAttack'), carried.get('paralyze'), carried.get('recall')],
    [23, 4, 19, 2],
    "the design's counts",
  );
  const dfu = new Map(TEMPLATES_JSON.map((t) => [t.index, t]));
  for (const g of MIX_INGREDIENTS.filter((x) => x.kind === 'dfu')) {
    assert.equal(dfu.get(g.template)?.name, g.name, `DFU's template ${g.template}`);
    assert.equal(dfu.get(g.template)?.isIngredient, true);
  }
  const game = [...HIDES, ...ORES, RESIN];
  for (const g of MIX_INGREDIENTS.filter((x) => x.kind === 'game'))
    assert.equal(game.find((m) => m.templateIndex === g.template)?.name, g.name);
  assert.ok(
    MIX_INGREDIENTS.filter((g) => g.kind !== 'dfu' && g.kind !== 'game').every(
      (g) => g.template >= 720 && g.template <= 813,
    ),
  );
  const same = (a, b) =>
    assert.deepEqual([...mixIngredientOf(a).effects].sort(), [...mixIngredientOf(b).effects].sort());
  same(771, 772); // Meadow Rye and Nirthfly Stalks
  same(737, 779); // Bittergreen and Wolfsbane Petals
  assert.deepEqual(
    MIX_APPARATUS.map((t) => t.template),
    Array.from({ length: 16 }, (_, i) => 700 + i),
  );
  assert.deepEqual(
    MIX_APPARATUS.filter((t) => t.kind === 'retort').map((t) => [t.tier, t.quality]),
    [
      ['apprentice', 0.5],
      ['journeyman', 1],
      ['master', 1.2],
      ['grandmaster', 1.5],
    ],
  );
});

test("the effects two to four ingredients share, in the table's order whatever the slots' - and why none: a count past the law, an ingredient twice, one that is no ingredient, nothing shared (mutants: one carrier enough; the slots' order; the twice unread; a fifth ingredient)", () => {
  // Giant's Blood, Root Bulb, Troll's Blood, Red Berries
  assert.deepEqual(mixSharedEffects([50, 13, 42, 16]), { effects: ['restoreHealth', 'fortifyHealth', 'drainAgility'] });
  assert.deepEqual(mixSharedEffects([16, 42, 13, 50]), { effects: ['restoreHealth', 'fortifyHealth', 'drainAgility'] });
  assert.deepEqual(mixSharedEffects([16, 42]), { effects: ['restoreHealth'] });
  assert.deepEqual(mixSharedEffects([16]), { error: 'count' });
  assert.deepEqual(mixSharedEffects([16, 42, 13, 50, 62]), { error: 'count' });
  assert.deepEqual(mixSharedEffects('16,42'), { error: 'count' });
  assert.deepEqual(mixSharedEffects([16, 16]), { error: 'same' });
  assert.deepEqual(mixSharedEffects([16, 9999]), { error: 'unknown' });
  assert.deepEqual(mixSharedEffects([16, '42']), { error: 'unknown' });
  assert.deepEqual(mixSharedEffects([0, 2]), { error: 'none' }, 'Ruby and Sapphire share nothing');
});

test("THE NUMBERS: Morrowind's formulas at the design's Novice, Journeyman and Master, and the Master with Intelligence and Luck at 100 - an instant x20, a duration x2 in seconds, the game's cost for strength and the lower for time, the apparatus, the ceilings and the too-weak drop (mutants: no x20; no x2; the game's cost for time; the strength mult; the quality choices; a rounding moved; the ceiling dropped; the drop rule)", () => {
  const rows = {
    restoreHealth: [
      [13, 0],
      [141, 0],
      [409, 0],
      [426, 0],
    ],
    restoreMagicka: [
      [7, 0],
      [101, 0],
      [250, 0],
      [258, 0],
    ],
    restoreFatigue: [
      [17, 0],
      [162, 0],
      [489, 0],
      [510, 0],
    ],
    fortifyHealth: [
      [1, 20],
      [8, 128],
      [24, 488],
      [25, 513],
    ],
    fortifyStrength: [
      [1, 20],
      [10, 128],
      [31, 488],
      [33, 513],
    ],
    fortifyAttack: [
      [1, 20],
      [8, 128],
      [24, 488],
      [25, 513],
    ],
    fortifyFatigue: [
      [2, 40],
      [15, 250],
      [50, 967],
      [52, 1017],
    ],
    fortifyMaximumMagicka: [
      [2, 11],
      [15, 76],
      [50, 283],
      [52, 297],
    ],
    resistFire: [
      [2, 10],
      [13, 67],
      [44, 248],
      [46, 261],
    ],
    fireShield: [
      [1, 7],
      [10, 47],
      [31, 169],
      [33, 177],
    ],
    reflect: [null, [5, 18], [12, 57], [13, 59]],
    levitate: [
      [0, 7],
      [0, 44],
      [0, 165],
      [0, 173],
    ],
    invisibility: [
      [0, 4],
      [0, 28],
      [0, 101],
      [0, 106],
    ],
    nightEye: [
      [0, 100],
      [0, 614],
      [0, 2399],
      [0, 2525],
    ],
    swiftSwim: [
      [2, 10],
      [13, 67],
      [44, 248],
      [46, 261],
    ],
    poison: [null, null, [1, 7], [1, 7]],
    damageHealth: [
      [8, 0],
      [10, 0],
      [27, 0],
      [28, 0],
    ],
    drainStrength: [
      [3, 20],
      [4, 24],
      [11, 64],
      [11, 67],
    ],
    paralyze: [
      [0, 1],
      [0, 1],
      [0, 2],
      [0, 2],
    ],
    curePoison: [
      [0, 0],
      [0, 0],
      [0, 0],
      [0, 0],
    ],
  };
  for (const [id, want] of Object.entries(rows))
    assert.deepEqual(
      [NOVICE, JOURNEYMAN, MASTER, TOP].map((who) => at(id, who)),
      want,
      id,
    );
  assert.equal(
    mixEffectAt('fortifyHealth', MASTER.strength, MASTER.tools).rounds,
    98,
    '488 s in 5-second rounds, rounded up',
  );
  assert.equal(mixEffectAt('fireShield', NOVICE.strength, NOVICE.tools).rounds, 2, '7 s: two rounds');
  assert.deepEqual(
    at('blind', { strength: MASTER.strength, tools: { mortar: GM } }),
    [50, 479],
    'Blind stops at its ceiling of 50',
  );
  assert.equal(mixEffectAt('vampirism', MASTER.strength, MASTER.tools), null, 'no mix makes it');
  assert.equal(mixEffectAt('damageIntelligence', MASTER.strength, MASTER.tools), null);
});

test("the apparatus as Morrowind's applyTools: a Retort adds to a helpful effect, an Alembic divides a harmful one, a Calcinator alone adds to both, the two together their own shares, a duration-only effect the +0.5 shares (mutants: each share's sum; the Alembic's 1 +; the Calcinator alone dividing)", () => {
  const s = 30; // a Restore Fatigue's magnitude is s / 1.5 / 4 = 5 before the apparatus
  const m = (id, tools) => mixEffectAt(id, s, { mortar: 1, ...tools });
  assert.equal(m('restoreFatigue', {}).magnitude, 100);
  assert.equal(m('restoreFatigue', { retort: 1 }).magnitude, 120, '+1');
  assert.equal(m('restoreFatigue', { calcinator: 1 }).magnitude, 120, '+1');
  assert.equal(m('restoreFatigue', { retort: 1, calcinator: 1 }).magnitude, 160, '+2 x 1 + 1');
  assert.equal(m('restoreFatigue', { alembic: 1 }).magnitude, 100, 'an Alembic does nothing for a helpful effect');
  // Drain Fatigue (cost 2): 30 / 1.5 / 2 = 10, its time 30 / 0.5 / 2 = 30 x 2 s
  assert.deepEqual([m('drainFatigue', {}).magnitude, m('drainFatigue', {}).seconds], [10, 60]);
  assert.deepEqual(
    [m('drainFatigue', { alembic: 1 }).magnitude, m('drainFatigue', { alembic: 1 }).seconds],
    [5, 30],
    '/ (1 + 1)',
  );
  assert.deepEqual(
    [
      m('drainFatigue', { alembic: 1, calcinator: 1 }).magnitude,
      m('drainFatigue', { alembic: 1, calcinator: 1 }).seconds,
    ],
    [2, 12],
    '/ (2 + 3)',
  );
  assert.deepEqual(
    [m('drainFatigue', { calcinator: 1 }).magnitude, m('drainFatigue', { calcinator: 1 }).seconds],
    [11, 62],
    'a Calcinator alone makes it stronger',
  );
  assert.equal(m('drainFatigue', { retort: 1 }).magnitude, 10, 'a Retort does nothing for a harmful effect');
  // Levitate (cost 3, duration only): 30 / 0.5 / 3 = 20
  assert.equal(m('levitate', {}).seconds, 40);
  assert.equal(m('levitate', { retort: 1 }).seconds, 43, '+ 1 + 0.5');
  assert.equal(m('levitate', { calcinator: 1 }).seconds, 43, '+ 1 + 0.5');
  assert.equal(m('levitate', { retort: 1, calcinator: 1 }).seconds, 44, '+ 2/3 x 2 + 0.5');
});

test('the mixer: the factor counts Intelligence and Luck by a tenth to its most, success is 25 + it to 100, the quality choices add, and a mix answers its record or why not - no Mortar and Pestle, every effect too weak (mutants: the factor uncapped; the floor; the choices unread; the mortar unasked)', () => {
  assert.equal(mixFactor({ rank: 50, intelligence: 60, luck: 50 }), 61);
  assert.equal(mixFactor({ rank: 100, intelligence: 900, luck: 900 }), MIX_FACTOR_MOST);
  assert.equal(mixFactor({ rank: -5, intelligence: NaN }), 0);
  assert.deepEqual([mixSuccessPct(0), mixSuccessPct(20), mixSuccessPct(61), mixSuccessPct(114)], [25, 45, 86, 100]);
  assert.deepEqual(
    [
      mixQualityPct(null, null),
      mixQualityPct(DISTILLER, null),
      mixQualityPct(null, MASTER_ALCHEMIST),
      masterPct,
      mixQualityPct(BREWER, FRUGAL),
    ],
    [0, 15, 25, 40, 0],
  );
  const mix = { templates: [16, 42], tools: { mortar: 1 }, rank: 50, intelligence: 60, luck: 50 };
  const made = mixPotion(mix);
  assert.deepEqual(made.record, { e: [['restoreHealth', 81, 0]] });
  assert.deepEqual([made.factor, made.successPct], [61, 86]);
  assert.ok(mixPotion({ ...mix, spec50: DISTILLER }).record.e[0][1] > 81, 'the Distiller makes it stronger');
  assert.deepEqual(mixPotion({ ...mix, tools: null }), { error: 'mortar' });
  assert.deepEqual(mixPotion({ ...mix, tools: { mortar: 0, retort: 1 } }), { error: 'mortar' });
  assert.deepEqual(mixPotion({ ...mix, templates: [16, 16] }), { error: 'same' });
  // Spider's Venom and Gorgon Snake share Paralyze and Blind; a rank-0 mixer with an Apprentice Mortar makes neither
  assert.deepEqual(mixPotion({ templates: [41, 44], tools: { mortar: 0.5 } }), { error: 'weak' });
});

test("the apparatus held: the best of each kind, and a station's Apprentice Mortar and Pestle for one with none (mutants: the first not the best; the station unread)", () => {
  assert.deepEqual(mixToolsOf([700, 703, 701, 709, 712, 'x', 5]), {
    mortar: GM,
    alembic: 0,
    retort: 1,
    calcinator: 0.5,
  });
  assert.deepEqual(mixToolsOf([], true), { mortar: MIX_STATION_MORTAR, alembic: 0, retort: 0, calcinator: 0 });
  assert.equal(mixToolsOf([702], true).mortar, 1.2, "one held better than the station's");
  assert.equal(mixToolsOf([]).mortar, 0);
});

test("the counter's goods: the Apothecaries' reagents alone - no Brewer, no Frugal, worth what they cost, a quarter of the XP and no discovery (mutants: the counter unread in each)", () => {
  assert.equal(REAGENTS.length, 17);
  const counter = REAGENTS.map((r) => r.templateIndex);
  assert.equal(mixCounterOnly(counter.slice(0, 2)), true);
  assert.equal(
    mixCounterOnly([counter[0], 16]),
    false,
    "one herb of the world's and it is no longer the counter's alone",
  );
  assert.equal(mixCounterOnly([]), false);
  assert.deepEqual([mixDoublePct(BREWER), mixDoublePct(BREWER, true), mixDoublePct(DISTILLER)], [15, 0, 0]);
  assert.deepEqual([mixKeepPct(FRUGAL), mixKeepPct(FRUGAL, true), mixKeepPct(MASTER_ALCHEMIST)], [20, 0, 0]);
});

test("worth and XP: factor x Mortar, never past twice the ingredients' worth, the counter's goods at their cost; 10 an effect and 5 a tier, a quarter for tier-1 goods past rank 40 or the counter's, half a rank for each effect found (mutants: the twice; the counter's worth; the tier; the rank 40; the discovery per effect)", () => {
  assert.equal(mixValue(114, GM, 500), 171);
  assert.equal(mixValue(114, GM, 40), 80, "twice the ingredients' 40");
  assert.equal(mixValue(114, GM, 40, true), 40);
  assert.equal(mixValue(114, GM, NaN), 0);
  assert.equal(mixXp({ effects: 1, templates: [8, 9], rank: 10 }), 15, 'one effect of common goods');
  assert.equal(mixXp({ effects: 4, templates: [8, 45], rank: 10 }), 65, 'four effects and Lich Dust, tier 5');
  assert.equal(mixXp({ effects: 1, templates: [8, 9], rank: 40 }), 15, 'rank 40 is not past it');
  assert.equal(mixXp({ effects: 1, templates: [8, 9], rank: 41 }), 3, 'tier-1 goods past rank 40: a quarter');
  assert.equal(mixXp({ effects: 1, templates: [8, 19], rank: 41 }), 20, 'a tier-2 among them: whole');
  const counter = REAGENTS.map((r) => r.templateIndex)
    .filter((t) => mixIngredientOf(t)?.tier === 2)
    .slice(0, 2);
  assert.equal(
    mixXp({ effects: 1, templates: counter, rank: 10, newEffects: 1 }),
    Math.floor(20 / 4),
    "the counter's: a quarter, no discovery",
  );
  assert.equal(mixXp({ effects: 2, templates: [8, 9], rank: 30, newEffects: 2 }), 25 + 2 * alchemyDiscoveryXp(30));
  assert.equal(
    mixXp({ effects: 2, templates: [8, 9], rank: 50, newEffects: 1 }),
    6 + alchemyDiscoveryXp(50),
    "the quarter is the potion's, not the find's",
  );
});

test('an ingredient shows one effect from Alchemy 0, two from 50, three from 75, all four from 90 (mutant: a step moved)', () => {
  assert.deepEqual([0, 49, 50, 74, 75, 89, 90, 100].map(mixShownEffects), [1, 1, 2, 2, 3, 3, 4, 4]);
});

test("THE RECORD'S CHECK: a mix's record passes, and the most a mix reaches does too - one past it, an effect no mix makes, out of order or twice, a magnitude or rounds where its kind has none, a name past the maker's, a field more, nine effects - none passes (mutants: each test of the check)", () => {
  const made = mixPotion({ templates: [50, 13, 42, 16], tools: ALL(1), rank: 50, intelligence: 60, luck: 50 });
  assert.ok(mixRecordOk(made.record));
  assert.ok(mixRecordOk({ e: [['curePoison', 0, 0]] }), 'a cure has neither');
  assert.ok(mixRecordOk({ ...made.record, n: 'Troll Tonic' }));
  const most = mixMostOf('fortifyHealth');
  assert.ok(most.magnitude >= 25 && most.rounds >= 98, "the most is past the design's Master");
  assert.ok(mixRecordOk({ e: [['fortifyHealth', most.magnitude, most.rounds]] }));
  const bad = [
    { e: [['fortifyHealth', most.magnitude + 1, 10]] },
    { e: [['fortifyHealth', 10, most.rounds + 1]] },
    { e: [['restoreHealth', mixMostOf('restoreHealth').magnitude + 1, 0]] },
    { e: [['restoreHealth', 50, 3]] },
    { e: [['restoreHealth', 0, 0]] },
    { e: [['levitate', 5, 10]] },
    { e: [['levitate', 0, 0]] },
    { e: [['curePoison', 1, 0]] },
    { e: [['curePoison', 0, 1]] },
    { e: [['vampirism', 0, 0]] },
    { e: [['damageIntelligence', 5, 0]] },
    { e: [['nothing', 5, 5]] },
    {
      e: [
        ['fortifyHealth', 10, 10],
        ['restoreHealth', 50, 0],
      ],
    },
    {
      e: [
        ['restoreHealth', 50, 0],
        ['restoreHealth', 50, 0],
      ],
    },
    { e: [['restoreHealth', 50.5, 0]] },
    { e: [['restoreHealth', 50]] },
    { e: [] },
    {
      e: MIX_EFFECTS.filter((e) => e.lands === 'instant' && e.potion)
        .slice(0, MIX_EFFECTS_MOST + 1)
        .map((e) => [e.id, 1, 0]),
    },
    { ...made.record, n: 'x'.repeat(MIX_NAME_MAX + 1) },
    { ...made.record, n: '' },
    { ...made.record, n: ' Spaced' },
    { ...made.record, n: 'Line\nbreak' },
    { ...made.record, s: 'signed?' },
    null,
    'restoreHealth',
  ];
  for (const r of bad) assert.equal(mixRecordOk(r), false, JSON.stringify(r));
  assert.ok(
    mixRecordOk({
      e: MIX_EFFECTS.filter((e) => e.lands === 'instant' && e.potion)
        .slice(0, MIX_EFFECTS_MOST)
        .map((e) => [e.id, 1, 0]),
    }),
    'eight is the most',
  );
});

test("a mixed potion's name is its maker's, within the spell maker's 31 characters, else \"Potion of\" its first effect; its picture DFU's own bottle for its first effect, else DFU's default (mutants: the default name's effect; the limit; the picture's fallback)", () => {
  assert.equal(MIX_NAME_MAX, SPELL_NAME_MAX);
  assert.equal(mixNameOk('x'.repeat(31)), true);
  assert.equal(mixNameOk('x'.repeat(32)), false);
  assert.equal(
    mixNameOf({
      e: [
        ['restoreHealth', 50, 0],
        ['fortifyHealth', 5, 5],
      ],
    }),
    'Potion of Restore Health',
  );
  assert.equal(mixNameOf({ e: [['restoreHealth', 50, 0]], n: 'Second Wind' }), 'Second Wind');
  assert.equal(mixPictureOf({ e: [['restoreHealth', 50, 0]] }), 15, "DFU's Healing bottle");
  assert.equal(mixPictureOf({ e: [['fortifyHealth', 5, 5]] }), POTION_DEFAULT_TEXTURE_RECORD);
});

const body = (level) => {
  const e = {
    isPlayer: true,
    level,
    maxHealth: 100,
    health: 100,
    maxMagicka: 0,
    magicka: 0,
    fatigue: 0,
    career: { abilityFlagsAndSpellPointsBitfield: 0x1000 },
    stats: {
      strength: 50,
      intelligence: 50,
      willpower: 50,
      agility: 50,
      endurance: 50,
      personality: 50,
      speed: 50,
      luck: 50,
    },
    activeEffects: [],
    spells: [],
    items: [],
  };
  defineLiveMaxHealth(e);
  defineLiveMaxMagicka(e);
  e.magicka = e.maxMagicka;
  e.fatigue = maxFatigue(e);
  e.health = 1;
  return e;
};
const sinksOf = (e) => ({
  heal: (n) => {
    e.health = Math.min(e.maxHealth, e.health + n);
  },
  restoreFatigue: (n) => {
    e.fatigue = Math.min(maxFatigue(e), e.fatigue + n);
  },
  restoreMagicka: (n) => {
    e.magicka = Math.min(e.maxMagicka, e.magicka + n);
  },
});

test('THE BUNDLE, DRUNK: a mixed record lands through the effect engine at its own magnitude and rounds, the same at level 1 and level 30, with no chance roll to fail it - and a record no mix makes has no bundle (mutants: a per-level part; the chance; the rounds; the key of a keyed effect)', () => {
  const record = {
    e: [
      ['restoreHealth', 37, 0],
      ['fortifyStrength', 6, 9],
      ['fortifyHealth', 7, 11],
    ],
    n: 'Field Kit',
  };
  const bundle = mixBundle(record);
  assert.deepEqual([bundle.name, bundle.rangeType, bundle.element, bundle.bundleType], ['Field Kit', 0, 4, 'potion']);
  assert.deepEqual(
    bundle.effects.map((x) => [x.type, x.subType, x.key ?? null]),
    [
      [10, 8, null],
      [9, 0, null],
      [-1, -1, POTION_EFFECT_KEYS.fortifyHealth],
    ],
  );
  const drunk = [1, 30].map((level) => {
    const e = body(level);
    applySpell(bundle, level, e, sinksOf(e), () => 0.99, null, { bypassSavingThrows: true });
    const live = (kind) => e.activeEffects.find((a) => a.kind === kind && !a.ended);
    return {
      healed: e.health - 1,
      strength: [live('fortifyAttribute')?.magnitude, live('fortifyAttribute')?.roundsRemaining],
      health: [live('fortifyPool')?.magnitude, live('fortifyPool')?.roundsRemaining],
    };
  });
  assert.deepEqual(drunk[0], drunk[1], "the drinker's level changes nothing");
  assert.equal(drunk[0].healed, 37 + 7, 'healed 37, and Fortify Health lifts the health it raises');
  assert.deepEqual(drunk[0].strength, [6, 9 - 1], 'nine rounds, the first run as it lands');
  assert.deepEqual(drunk[0].health, [7, 11 - 1], 'eleven rounds, the first run as it lands');
  const held = body(1);
  applySpell(mixBundle({ e: [['paralyze', 0, 2]] }), 1, held, sinksOf(held), () => 0.99, null, {
    bypassSavingThrows: true,
  });
  assert.ok(
    held.activeEffects.some((a) => a.kind === 'paralyze' && !a.ended),
    'Paralyze rolls its chance, and lands at the worst roll',
  );
  assert.equal(mixBundle({ e: [['vampirism', 0, 0]] }), null);
  assert.equal(mixBundle(null), null);
});

// The road's own tables the home holds the watched words to (src/net/realm/roadLaw.js), each the page's own number:
// an escort's most, a caravan counter's shelf (its groups, stacks, metals, mint and magic) and a site's terms. Every
// piece honest counters stock passes; the numbers move with the page's or this fails.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';

const R = await import('../../src/net/realm/roadLaw.js');
const { SITE_ROBBED_MAX, SITE_QUALITY, SITE_CLASSES } = await import('../../src/net/realm/siteTerms.js');
const CD = await import('../../src/systems/livingWorld/caravanDoor.js');
const { CYCLE_DAYS, CALENDAR_MPM } = await import('../../src/systems/livingWorld/trips.js');
const { FOES_MAX } = await import('../../src/systems/livingWorld/trouble.js');
const { TAKE_GOODS, TAKE_GOODS_MAX } = await import('../../src/systems/livingWorld/outlaws.js');
const census = await import('../../src/systems/livingWorld/census.js');
const { PERSON_MOVE_SPEED } = await import('../../src/characters/mobile/mobilePerson.js');
const { randomMaterial } = await import('../../src/combat/enemyEquipment.js');
const { mintHealingPotion } = await import('../../src/systems/healingSupply.js');
const { stockShopShelf } = await import('../../src/systems/shopStock.js');
const { BUILDING_TYPES: B } = await import('../../src/world/buildingNames.js');
const { lwRng } = await import('../../src/systems/livingWorld/seed.js');
const { loadMagicRegistries } = await import('../../src/scenes/shared.js');
const LOOT = await import('../../src/systems/loot/loot.js');
const { skyMinutesPerMsAt } = await import('../../src/net/skyLaw.js');

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

test('the escort\'s most is the page\'s pay at its longest: a merchant\'s whole cycle walked at the level\'s rate and a fight\'s most foes, never less than any pay (mutants: the escort\'s terms moved; the cycle unread)', () => {
  assert.deepEqual(
    [R.ROAD_ESCORT.day, R.ROAD_ESCORT.level, R.ROAD_ESCORT.fight, R.ROAD_ESCORT.foes, R.ROAD_ESCORT.cycleDays, R.ROAD_ESCORT.calendarMpm, R.ROAD_ESCORT.walkMpm],
    [CD.ESCORT_GOLD_DAY, CD.ESCORT_GOLD_LEVEL, CD.ESCORT_FIGHT, FOES_MAX, CYCLE_DAYS.merchant, CALENDAR_MPM, PERSON_MOVE_SPEED],
  );
  const mpm = PERSON_MOVE_SPEED / (skyMinutesPerMsAt(Date.now()) * 1000);
  const days = Math.max(2, Math.round(CYCLE_DAYS.merchant * Math.max(1, CALENDAR_MPM / mpm)));
  for (const level of [1, 10, 30]) {
    // a walk out the whole cycle long, the most foes beaten: the page's own pay
    const trip = { way: { len: days * 12 * 60 }, trim0: 0, trim1: 0, pace: 1 };
    assert.equal(CD.escortPay(trip, level, FOES_MAX), R.escortMost(level), `level ${level}`);
    assert.ok(CD.escortPay({ ...trip, way: { len: 3 * 12 * 60 } }, level, 2) < R.escortMost(level));
  }
});

test('a caravan counter\'s tables are the shelf\'s: the purse, the potion\'s worth, the groups and the metals by level (mutants: a table moved)', () => {
  assert.equal(R.COUNTER_PURSE_MOST, CD.purseOf(20));
  assert.equal(R.COUNTER_POTION_WORTH, mintHealingPotion().value);
  for (const level of [...Array.from({ length: 20 }, (_, i) => i + 1), 30, 45, 60]) {
    let most = 0;
    for (let r = 0; r < 256; r++) most = Math.max(most, randomMaterial(level, () => r / 256));
    assert.equal(R.metalMost(level), most, `level ${level}`);
  }
  assert.equal(R.metalMost(45), 8, 'a shelf never stocks Daedric: Orcish is the best a high level\'s counter holds');
  assert.equal(R.counterRefusal({ group: 'Weapons', templateIndex: 120, material: 9 }, 45), 'metal', 'a Daedric piece claimed off a counter is refused');
  assert.deepEqual([SITE_ROBBED_MAX, SITE_QUALITY[0], SITE_QUALITY[1]], [TAKE_GOODS_MAX / TAKE_GOODS, CD.CARAVAN_QUALITY({ from: { blocks: 0 } }), CD.CARAVAN_QUALITY({ from: { blocks: 1e6 } })]);
  const classes = [...new Set([...census.ADVENTURER_CLASSES, ...census.MERCENARY_CLASSES, ...census.COURIER_CLASSES, ...census.HUNTER_CLASSES, ...census.RETAINER_CLASSES])].sort((a, b) => a - b);
  assert.deepEqual([classes[0], classes.at(-1), classes.length], [SITE_CLASSES[0], SITE_CLASSES[1], SITE_CLASSES[1] - SITE_CLASSES[0] + 1]);
});

test('a piece no caravan counter stocks is refused by its reason, and a counter\'s stack is held to its group\'s most (mutants: each check of the law dropped; the stack unbounded)', async () => {
  const shelf = stockShopShelf({ buildingType: B.PawnShop, quality: 20 }, { level: 30 }, { rolls: lwRng(5, 0x77617265) });
  const blade = shelf.find((it) => it.group === 'Weapons' && !it.magic && it.templateIndex !== 131 && it.material > 0);
  const plate = { group: 'Armor', templateIndex: 102, material: 0x0209, variant: 0 };
  assert.ok(blade);
  assert.equal(R.counterRefusal(blade, 30), null);
  const cases = [
    [{ ...blade, group: 'Artifacts' }, 30, 'group'],
    [{ ...blade, affixes: [{ id: 'damage', value: 10 }] }, 30, 'field'],
    [{ ...blade, stackCount: 2 }, 30, 'stack'],
    [{ ...blade, material: 9 }, 1, 'metal'],
    [{ ...plate }, 1, 'metal'],
    [{ ...blade, minDamage: blade.minDamage + 1 }, 30, 'mint'],
    [{ ...blade, maxCondition: blade.maxCondition * 9 }, 30, 'mint'],
    [{ ...blade, currentCondition: blade.maxCondition * 9 }, 30, 'mint'],
    [{ ...blade, value: blade.value + 1 }, 30, 'worth'],
    [{ ...blade, magic: true, enchantments: [{ type: 0, param: 23 }], maxCondition: R.COUNTER_MAGIC_USES, currentCondition: 1, value: 1 }, 30, 'magic'],
  ];
  for (const [it, level, why] of cases) assert.equal(R.counterRefusal(it, /** @type {number} */ (level)), why, `${why}: ${JSON.stringify(it).slice(0, 160)}`);
  assert.equal(R.counterRefusal({ ...blade, magic: true, enchantments: [{ type: 0, param: 23 }], maxCondition: R.COUNTER_MAGIC_USES, currentCondition: 1, value: 1530 }, 30), null, 'a regular magic item at its worth');
  const { counterProver } = await import('../../server/src/homeWatched.js');
  const at = /** @type {any} */ ({ id: 'c', mode: 'on', level: 12, rooms: [] });
  const arrow = shelf.find((it) => it.templateIndex === 131) ?? { group: 'Weapons', templateIndex: 131, material: 0, flags: 0, stackCount: 1 };
  const got = counterProver.piece(at, { i: 'a1', k: 'counter', pf: { t: 'trip-1', n: 500 }, it: { ...arrow, stackCount: 1 }, n: 500 });
  assert.equal(/** @type {any} */ (got).n, R.COUNTER_STACK_MOST.Weapons, JSON.stringify(got));
});

test('every piece honest caravan counters stock passes the counter\'s law, magic and all, and its magic table is MAGIC.DEF\'s (mutants: the law too tight; a power\'s worth moved)', { skip }, async () => {
  await loadMagicRegistries(async (/** @type {string} */ name) => new Uint8Array(readFileSync(`${ARENA2}/${name}`)));
  const t = LOOT.getMagicItemTemplates();
  const regular = t.filter((/** @type {any} */ x) => x.type === 0);
  const table = {};
  for (let i = 0; i < regular.length; i++) {
    const it = LOOT.createRegularMagicItem(t, 10, 'male', () => 0.5, i);
    assert.equal(it.maxCondition, R.COUNTER_MAGIC_USES);
    Object.assign(table, { [it.enchantments.map((/** @type {any} */ e) => `${e.type}.${e.param}`).join(' ')]: it.value });
  }
  // every power the game's files give is the table's, at its worth; the table may hold a power another copy of the
  // files gives (the Steam copy and the server's differ by one)
  for (const [k, worth] of Object.entries(table)) assert.equal(R.COUNTER_MAGIC[k], worth, `the power ${k}`);
  assert.ok(Object.keys(table).length >= Object.keys(R.COUNTER_MAGIC).length - 1, 'and the table holds no stranger');
  let n = 0;
  let magic = 0;
  for (const b of [B.GeneralStore, B.PawnShop])
    for (let q = 1; q <= 20; q += 3)
      for (const level of [1, 5, 10, 30])
        for (let s = 0; s < 12; s++)
          for (const it of stockShopShelf({ buildingType: b, quality: q }, { level, gender: s % 2 ? 'female' : 'male' }, { rolls: lwRng(s * 7919 + q, level, 0x77617265) })) {
            n++;
            if (it.magic) magic++;
            assert.equal(R.counterRefusal(it, level), null, JSON.stringify(it));
          }
  assert.ok(n > 1000 && magic > 0, `${n} pieces, ${magic} magic`);
});

// Online an Alchemist's shelf is stocked by place, in the region the game server names: an ingredient at its homes by
// Daggerfall's stock law, away from them at a share of its chance and dearer. The Alchemist sells Alchemy's own
// ingredients and the Apprentice apparatus. Offline, another shop, or no region: Daggerfall Unity's shelf.
import '../modsOff.js';
import '../../src/systems/professions/profTemplates.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { stockShopShelf, ALCHEMIST_ALWAYS } from '../../src/systems/shopStock.js';
import {
  ALCHEMIST_OWN,
  ALCHEMY_GROUP,
  APPRENTICE_APPARATUS,
  FAR_PRICE_MULT,
  FAR_STOCK_SHARE,
  alchemistRegion,
  placeStockChance,
} from '../../src/systems/alchemistStock.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { regionOfTheatre } from '../../src/formats/mapsTables.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { templateGroups } from '../../src/systems/item/itemLaw.js';
import { atHome } from '../../src/net/ingredientHomes.js';

const SUMMERSET = regionOfTheatre(5);
const SKYRIM = regionOfTheatre(3);
const CYRODIIL = regionOfTheatre(9);
const UNICORN_HORN = 37;
const BASILISK_EYE = 51;
const PEARL = 77;
const SLOAD_SOAP = 733;
const QUALITY = 15;

/** Runs `run` as an online page. @template T @param {() => T} run @returns {T} */
function online(run) {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  Object.defineProperty(globalThis, 'location', { value: { search: '?online' }, configurable: true, writable: true });
  try {
    return run();
  } finally {
    if (had) Object.defineProperty(globalThis, 'location', had);
    else delete globalThis.location;
  }
}
/** Seeded dice, each draw counted in `drawn.n`. */
function dice(seed, drawn = { n: 0 }) {
  let s = seed;
  return () => {
    drawn.n++;
    s = (s * 16807) % 2147483647;
    return s / 2147483647;
  };
}
/** An Alchemist's shelf at QUALITY on seeded dice. */
const shelf = (seed, o = {}, type = BUILDING_TYPES.Alchemist, drawn = { n: 0 }) =>
  stockShopShelf({ buildingType: type, quality: QUALITY }, { level: 5 }, { rolls: dice(seed, drawn), torchesFromItems: false, shelfIndex: 0, ...o });
const valueOf = (items, template) => items.find((item) => item.templateIndex === template)?.value;
const templates = (items) => items.map((item) => item.templateIndex);

test("an ingredient away from its homes is stocked at a share of its chance; at its homes, on another shop, or offline at its own (mutants: the share unapplied; the homes unread; every shop by place)", () => {
  assert.equal(placeStockChance(40, UNICORN_HORN, CYRODIIL), 40, 'at home');
  assert.equal(placeStockChance(40, UNICORN_HORN, SKYRIM), Math.trunc(40 * FAR_STOCK_SHARE), 'away');
  assert.equal(placeStockChance(40, UNICORN_HORN, null), 40, 'no place');
  online(() => {
    assert.equal(alchemistRegion(BUILDING_TYPES.Alchemist, SKYRIM), SKYRIM);
    assert.equal(alchemistRegion(BUILDING_TYPES.GeneralStore, SKYRIM), null, 'a general store');
    assert.equal(alchemistRegion(BUILDING_TYPES.Alchemist, null), null, 'no region');
  });
  assert.equal(alchemistRegion(BUILDING_TYPES.Alchemist, SKYRIM), null, 'offline');
});

test("online a piece away from its homes costs FAR_PRICE_MULT times its value; a piece at home its own (mutants: the price unraised; raised at home)", () => {
  const away = online(() => shelf(7, { region: SKYRIM }));
  const home = online(() => shelf(7, { region: SUMMERSET }));
  const unicorn = templateByIndex(UNICORN_HORN)?.basePrice;
  assert.equal(valueOf(away, UNICORN_HORN), valueOf(shelf(7), UNICORN_HORN) * FAR_PRICE_MULT, "Cyrodiil's Unicorn Horn in Skyrim");
  assert.equal(valueOf(home, PEARL), valueOf(shelf(7), PEARL), 'the Pearl in Summerset');
  assert.equal(valueOf(away, PEARL), valueOf(shelf(7), PEARL) * FAR_PRICE_MULT, 'the Pearl in Skyrim');
  assert.equal(valueOf(home, BASILISK_EYE), valueOf(shelf(7), BASILISK_EYE) * FAR_PRICE_MULT, "Valenwood's Basilisk Eye in Summerset");
  assert.ok(unicorn > 0);
});

test("online every piece of DFU's draws rolls on the dice it did: the place adds one roll for each of the Alchemist's own, after them (mutants: a draw skipped away from home; the own goods first)", () => {
  const nowhere = { n: 0 };
  const onTheLand = { n: 0 };
  const listed = online(() => shelf(11, {}, BUILDING_TYPES.Alchemist, nowhere));
  const placed = online(() => shelf(11, { region: SKYRIM }, BUILDING_TYPES.Alchemist, onTheLand));
  const own = ALCHEMIST_OWN.filter((template) => (templateByIndex(template)?.rarity ?? Infinity) <= QUALITY).length;
  assert.ok(own > 0);
  assert.equal(onTheLand.n, nowhere.n + own);
  const homed = (items) => items.filter((item) => atHome(item.templateIndex, SKYRIM) && !APPRENTICE_APPARATUS.includes(item.templateIndex) && !ALCHEMIST_OWN.includes(item.templateIndex));
  assert.deepEqual(templates(homed(placed)), templates(homed(listed)), "a piece at home stands where it stood");
});

test("Alchemy's own goods stand in the group Alchemy's templates do (mutants: another group)", () => {
  for (const template of [...ALCHEMIST_OWN, ...APPRENTICE_APPARATUS]) assert.deepEqual(templateGroups(template), [ALCHEMY_GROUP]);
});

test("online the counter holds the Apprentice apparatus, and only the counter; offline and at another shop none (mutants: on every shelf; offline too)", () => {
  const counter = online(() => shelf(3, { region: SKYRIM }));
  const back = online(() => shelf(3, { region: SKYRIM, shelfIndex: 1 }));
  for (const template of APPRENTICE_APPARATUS) {
    assert.ok(templates(counter).includes(template), `${template} on the counter`);
    assert.ok(!templates(back).includes(template), `${template} not on a back shelf`);
    assert.ok(!templates(shelf(3, { region: SKYRIM })).includes(template), `${template} offline`);
    assert.ok(!templates(online(() => shelf(3, { region: SKYRIM }, BUILDING_TYPES.GeneralStore))).includes(template), `${template} at a general store`);
  }
  assert.deepEqual(APPRENTICE_APPARATUS, [700, 704, 708, 712]);
  for (const r of ALCHEMIST_ALWAYS) assert.ok(templates(counter).includes(r.templateIndex), 'the rare reagents stay');
});

test("online the Alchemist's own ingredients stand on the shelf at their homes more often than away (mutants: never stocked; stocked away at the home chance)", () => {
  let home = 0;
  let away = 0;
  for (let seed = 1; seed <= 400; seed++) {
    home += online(() => shelf(seed, { region: SUMMERSET })).filter((item) => item.templateIndex === SLOAD_SOAP).length;
    away += online(() => shelf(seed, { region: SKYRIM })).filter((item) => item.templateIndex === SLOAD_SOAP).length;
  }
  assert.ok(home > 20, `Sload Soap in Summerset: ${home} shelves of 400`);
  assert.ok(away < home / 2, `Sload Soap in Skyrim: ${away} against ${home}`);
  assert.equal(valueOf(online(() => shelf(9, { region: SKYRIM })), SLOAD_SOAP) ?? templateByIndex(SLOAD_SOAP).basePrice * FAR_PRICE_MULT, templateByIndex(SLOAD_SOAP).basePrice * FAR_PRICE_MULT);
});

test("the game server stocks a shelf in its place's region (mutants: the region unhanded)", () => {
  const src = readFileSync(new URL('../../game-server/src/stockRolls.js', import.meta.url), 'utf8');
  assert.match(src, /const region = Number\.isSafeInteger\(place\?\.regionIndex\) \? place\.regionIndex : null;/);
  assert.match(src, /stockShopShelf\(\{ buildingType: type, quality \}, sheet, \{ rolls: dice, shelfIndex: m\.s\.i, region, seller \}\)/);
});

// The Black Pearl: Fishing's find on a template of its own (679), kept apart from DFU's Pearl (77), which the
// Apothecaries sell and Cure Poison takes. Each has its own item, its own Stores card and its own name.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { PEARL, ICON_BLACK_PEARL, APOTHECARY_STOCK, COUNTER_ONLY, STOCKS, ingredientKeys, keyTemplate, materialOf, MINED_KEYS } from '../../src/net/professionLaw.js';
import { inventoryItemImage } from '../../src/systems/item/itemTemplates.js';
import { clearVendorTextures, hasTextureReplacement, textureReplacementBytes, isVendorArchive, vendorRecordCount } from '../../src/systems/textureReplacement.js';
import { installBlackPearlArt, blackPearlUrl, BLACK_PEARL_FILE } from '../../src/systems/professions/blackPearlArt.js';
import { herbTier, haulFinds } from '../../src/net/nodeLaw.js';
import { ERRAND_PLACES } from '../../src/systems/revenant/revenantErrands.js';
import { SIEGE_SPOILS } from '../../src/net/townSeatLaw.js';
import { MOTHERLODE_ORES } from '../../src/net/motherlodeLaw.js';
import { GROUP_TEMPLATE_INDICES, customItemsForGroup } from '../../src/systems/item/itemTemplates.js';
import { mintMaterialItem, materialLabel, materialCountLabel } from '../../src/systems/professions/profItems.js';
import { materialKeyOfItem } from '../../src/systems/materialsBag.js';
import { addItem } from '../../src/systems/inventory.js';
import { recipeById, JEWEL_GEMS } from '../../src/net/recipeLaw.js';
import { potionById, brewKeys, brewSpends } from '../../src/net/alchemyLaw.js';

test('BLACK PEARL the sea\'s find is named apart from DFU\'s Pearl, in the Stores and counted', () => {
  assert.equal(PEARL.key, 'gem:pearl', 'the key stays, so the Stores, listings and recipes that hold it keep it');
  assert.equal(materialLabel(PEARL.key), 'Black Pearl');
  assert.equal(materialCountLabel(PEARL.key, 3), 'Black Pearls');
  assert.equal(materialLabel('reagent:pearl'), 'Pearl');
  assert.deepEqual([materialOf(PEARL.key, herbTier)?.family, materialOf('reagent:pearl', herbTier)?.family], ['gems', 'essences'],
    'each on a Stores tab of its own');
  assert.ok(MINED_KEYS.includes(PEARL.key) && MINED_KEYS.includes('reagent:pearl'));
});

test('BLACK PEARL the two pearls are two items: each mints its own template and puts back in under its own key, and they never stack', () => {
  const black = mintMaterialItem(PEARL.key);
  const plain = mintMaterialItem('reagent:pearl');
  assert.deepEqual([black?.group, black?.templateIndex], ['UselessItems2', 679]);
  assert.deepEqual([plain?.group, plain?.templateIndex], ['MiscellaneousIngredients2', 77]);
  assert.deepEqual([materialKeyOfItem(black), materialKeyOfItem(plain)], [PEARL.key, 'reagent:pearl']);
  const pack = [];
  for (const it of [black, plain, mintMaterialItem(PEARL.key), mintMaterialItem('reagent:pearl')]) addItem(pack, it, 'back');
  assert.deepEqual(pack.map((it) => [it.templateIndex, it.stackCount]), [[679, 2], [77, 2]]);
});

test('BLACK PEARL DFU\'s Pearl is the Apothecaries\' at 30 Marks and Cure Poison\'s; the Black one is no potion\'s', () => {
  assert.deepEqual(APOTHECARY_STOCK.find((s) => s.key === 'reagent:pearl'), { key: 'reagent:pearl', marks: 30, counter: 'apothecaries' });
  assert.ok(COUNTER_ONLY.includes('reagent:pearl') && !COUNTER_ONLY.includes(PEARL.key));
  assert.deepEqual([ingredientKeys(77), keyTemplate('reagent:pearl'), keyTemplate(PEARL.key)], [['reagent:pearl'], 77, null]);
  const cure = potionById('curePoison');
  assert.ok(cure?.ingredients.includes(77));
  const keys = brewKeys(cure);
  assert.ok(keys.includes('reagent:pearl') && !keys.includes(PEARL.key));
  assert.ok(brewSpends(cure, keys));
  assert.equal(brewSpends(cure, keys.map((k) => (k === 'reagent:pearl' ? PEARL.key : k))), null, 'a Black Pearl brews nothing');
});

test('BLACK PEARL the jeweller sets the Black Pearl by name, never DFU\'s Pearl', () => {
  assert.ok(JEWEL_GEMS.includes(PEARL.key) && !JEWEL_GEMS.includes('reagent:pearl'));
  const ring = recipeById('ring:silver:pearl');
  assert.deepEqual([ring?.name, ring?.madeOf], ['Silver Black Pearl Ring', 'Silver Black Pearl']);
  assert.ok(ring?.inputs.some((i) => i.key === PEARL.key && i.n === 1));
});

test('BLACK PEARL its picture is its own: archive 679, the game\'s 14x11 art registered as a stand-in, while DFU\'s Pearl keeps TEXTURE.254 record 6 (mutants: the classic picture kept; the art unregistered; the art no stand-in; the boot\'s wire cut)', async () => {
  const art = readFileSync(new URL('../../public/art/black-pearl.png', import.meta.url));
  assert.equal(art.toString('ascii', 12, 16), 'IHDR', 'a PNG');
  assert.deepEqual([art.readUInt32BE(16), art.readUInt32BE(20)], [14, 11], 'at DFU\'s Pearl\'s own size');
  const black = mintMaterialItem(PEARL.key);
  const plain = mintMaterialItem('reagent:pearl');
  assert.deepEqual(ICON_BLACK_PEARL, [679, 0], 'its template\'s own number');
  assert.deepEqual([inventoryItemImage(black)?.archive, inventoryItemImage(black)?.record], [679, 0]);
  assert.deepEqual([inventoryItemImage(plain)?.archive, inventoryItemImage(plain)?.record], [254, 6], 'DFU\'s Pearl keeps its own');
  assert.match(blackPearlUrl(), /\/art\/black-pearl\.png$/);
  clearVendorTextures();
  try {
    const asked = [];
    const fetchBytes = async (/** @type {string} */ file) => (asked.push(file), new Uint8Array(art));
    assert.equal(installBlackPearlArt({ fetchBytes }), 1);
    assert.equal(installBlackPearlArt({ fetchBytes }), 0, 'once');
    assert.ok(isVendorArchive(679) && vendorRecordCount(679) === 1, 'an archive that exists only as this art');
    assert.deepEqual(asked, [], 'nothing fetched until a slot draws it');
    const image = inventoryItemImage(black);
    assert.equal(hasTextureReplacement(image.archive, image.record, 0, 'Albedo', image.dye ?? null), true, 'the slot\'s ask is answered');
    assert.deepEqual(await textureReplacementBytes(image.archive, image.record, 0, 'Albedo', image.dye ?? null), new Uint8Array(art));
    assert.deepEqual(asked, [BLACK_PEARL_FILE]);
  } finally {
    clearVendorTextures();
  }
  const tick = readFileSync(new URL('../../src/systems/worldTick.js', import.meta.url), 'utf8');
  assert.match(tick, /import \{ installBlackPearlArt \} from '\.\/professions\/blackPearlArt\.js'/, 'the boot carries the import');
  assert.match(tick, /^installBlackPearlArt\(\);/m, 'and calls it, so the game draws the picture');
});

test('BLACK PEARL its sources are Fishing and an errand to Sumurset or Black Marsh: no counter, spoil, motherlode, shelf or loot pile gives one', () => {
  assert.equal(haulFinds({ sea: true, confirmed: true }, () => 0).pearl, PEARL.key, 'a haul at sea on witnessed ground gives one');
  assert.deepEqual(ERRAND_PLACES.filter((p) => p.goods.includes(PEARL.key)).map((p) => p.key), ['Sumurset', 'BlackMarsh'],
    'an errand to Sumurset or Black Marsh may bring one back, and an errand anywhere else none');
  assert.ok(!STOCKS.some((s) => s.key === PEARL.key), 'no counter sells one');
  assert.ok(!SIEGE_SPOILS.includes(PEARL.key) && !MOTHERLODE_ORES.includes(PEARL.key), 'no siege or motherlode gives one');
  for (const [group, indices] of Object.entries(GROUP_TEMPLATE_INDICES))
    assert.ok(![...indices, ...customItemsForGroup(group)].includes(PEARL.templateIndex), `no ${group} shelf or loot pile mints one`);
});

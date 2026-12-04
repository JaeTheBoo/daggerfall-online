// The Black Pearl: Fishing's find on a template of its own (679), kept apart from DFU's Pearl (77), which the
// Apothecaries sell and Cure Poison takes. Each has its own item, its own Stores card and its own name.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { PEARL, ICON_BLACK_PEARL, APOTHECARY_STOCK, COUNTER_ONLY, STOCKS, ingredientKeys, keyTemplate, materialOf, MINED_KEYS } from '../../src/net/professionLaw.js';
import { inventoryItemImage } from '../../src/systems/item/itemTemplates.js';
import { clearVendorTextures, setTextureDeriveContext, preloadTextureArchive, decodedTexture, textureReplacementBytes, isVendorArchive, vendorRecordCount } from '../../src/systems/textureReplacement.js';
import { installBlackPearlArt, recolourBlackPearl, BLACK_PEARL_FROM, BLACK_PEARL_RECOLOUR } from '../../src/systems/professions/blackPearlArt.js';
import { classicRecordRgba } from '../../src/formats/derivedTexture.js';
import { TextureFile } from '../../src/formats/textureFile.js';
import { DFPalette } from '../../src/formats/dfPalette.js';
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

test('BLACK PEARL its picture is its own: archive 679, DFU\'s Pearl recoloured black and built from the player\'s own record, never a file, while DFU\'s Pearl keeps TEXTURE.254 record 6 (mutants: the classic picture kept; the art unregistered; the art no stand-in; the recolour unread; the boot\'s wire cut)', async () => {
  const black = mintMaterialItem(PEARL.key);
  const plain = mintMaterialItem('reagent:pearl');
  assert.deepEqual(ICON_BLACK_PEARL, [679, 0], 'its template\'s own number');
  assert.deepEqual(BLACK_PEARL_FROM, [254, 6], 'made from DFU\'s Pearl');
  assert.deepEqual([inventoryItemImage(black)?.archive, inventoryItemImage(black)?.record], [679, 0]);
  assert.deepEqual([inventoryItemImage(plain)?.archive, inventoryItemImage(plain)?.record], [254, 6], 'DFU\'s Pearl keeps its own');
  // a named colour, the dark rim's colour, a clear pixel and a colour the recolour does not name
  const record = { width: 4, height: 1, data: Uint8Array.from([0xa7, 0x67, 0x43, 255, 0x33, 0x33, 0x33, 255, 0, 0, 0, 0, 0x60, 0x60, 0x60, 255]) };
  const painted = [0x24, 0x24, 0x24, 255, 0x99, 0x99, 0x99, 255, 0, 0, 0, 0, 0x20, 0x20, 0x20, 255];
  assert.deepEqual([...recolourBlackPearl(record).data], painted, 'the body near black, the rim light, clear kept, the rest a third as bright');
  assert.equal(record.data[0], 0xa7, 'the record itself is never painted over');
  clearVendorTextures();
  setTextureDeriveContext(null);
  try {
    assert.equal(installBlackPearlArt(), 1);
    assert.equal(installBlackPearlArt(), 0, 'once');
    assert.ok(isVendorArchive(679) && vendorRecordCount(679) === 1, 'an archive that exists only as this picture');
    const asked = [];
    setTextureDeriveContext({
      classicRgba: async (/** @type {number} */ a, /** @type {number} */ r, /** @type {number} */ f) => (asked.push([a, r, f]), record),
      classicScale: async () => ({ width: 0, height: 0 }),
    });
    assert.deepEqual(asked, [], 'nothing built until the archive is drawn');
    await preloadTextureArchive(679);
    assert.deepEqual(asked, [[254, 6, 0]], 'built from the player\'s own DFU Pearl');
    const built = decodedTexture(679, 0);
    assert.deepEqual([built?.width, built?.height], [4, 1]);
    assert.deepEqual([...(built?.colors ?? [])], painted, 'the slot draws the black pearl');
    assert.equal(await textureReplacementBytes(679, 0), null, 'no file: the picture is built, never shipped');
  } finally {
    clearVendorTextures();
    setTextureDeriveContext(null);
  }
  const tick = readFileSync(new URL('../../src/systems/worldTick.js', import.meta.url), 'utf8');
  assert.match(tick, /import \{ installBlackPearlArt \} from '\.\/professions\/blackPearlArt\.js'/, 'the boot carries the import');
  assert.match(tick, /^installBlackPearlArt\(\);/m, 'and calls it, so the game draws the picture');
});

const ARENA2 = process.env.ARENA2_PATH;
const NO_ARENA2 = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set or missing - real-data validation skipped' : false;

test('BLACK PEARL (ARENA2) the player\'s own DFU Pearl recoloured is the black pearl drawn for it, pixel for pixel: every colour it is drawn in named, its outline kept, every pixel grey (mutants: a colour off)', { skip: NO_ARENA2 }, () => {
  const palette = new DFPalette();
  palette.load(readFileSync(join(/** @type {string} */ (ARENA2), 'ART_PAL.COL')), 'ART_PAL.COL');
  const fileName = TextureFile.indexToFileName(BLACK_PEARL_FROM[0]);
  const texture = new TextureFile();
  assert.ok(texture.load(new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), fileName))), fileName, palette));
  const record = classicRecordRgba(texture.getDFBitmap(BLACK_PEARL_FROM[1], 0), palette);
  assert.deepEqual([record.width, record.height], [14, 11]);
  const pearl = recolourBlackPearl(record);
  const hex2 = (/** @type {number} */ v) => v.toString(16).padStart(2, '0');
  for (let at = 0; at < record.data.length; at += 4) {
    assert.equal(pearl.data[at + 3], record.data[at + 3], 'the outline is DFU\'s Pearl\'s');
    if (record.data[at + 3] === 0) continue;
    const colour = hex2(record.data[at]) + hex2(record.data[at + 1]) + hex2(record.data[at + 2]);
    assert.ok(colour in BLACK_PEARL_RECOLOUR, `${colour} is named`);
    assert.ok(pearl.data[at] === pearl.data[at + 1] && pearl.data[at] === pearl.data[at + 2], 'grey');
  }
  assert.equal(createHash('sha256').update(pearl.data).digest('hex'), '42128a641da3a7d6248087ab23243d6a0cf7b0a2e5ce72de734a1a151a112df8',
    'the black pearl drawn for it');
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

// Raw Stalhrim is Skyrim's rarest vein: an ore's Stores row on Alchemy's template, mined on Skyrim's mountains at
// tier 5's chance of a main source, held in the Stores, withdrawn as the ingredient and mixed from the Stores.
import '../modsOff.js';
import '../../src/systems/professions/profTemplates.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { STALHRIM, minedMaterial, materialOf, MINED_KEYS, ORES, professionOfFamily } from '../../src/net/professionLaw.js';
import { REGIONAL_DEFAULTS, REGIONAL_MATERIALS, REGIONAL_TIER_CHANCE, regionalDraws, mainSourceOres } from '../../src/net/regionalNodes.js';
import { isRawOf } from '../../src/net/commonNodes.js';
import { mixKeysOf, mixTemplateOfKey } from '../../src/net/mixLaw.js';
import { mintMaterialItem, materialLabel } from '../../src/systems/professions/profItems.js';
import { oreMapTip } from '../../src/ui/oreMapTip.js';
import { ORE_WASH, mineWash } from '../../src/scenes/mineHost.js';
import { CLIMATES, REGION_NAMES, regionOfTheatre } from '../../src/formats/mapsTables.js';

const SKYRIM = regionOfTheatre(3);
const RAW_STALHRIM = 732;

test("Raw Stalhrim is a tier 5 ore's row on Alchemy's template, Mining's to gather, in the market's catalogue (mutants: the row unregistered; another template)", () => {
  assert.equal(minedMaterial('ore:stalhrim'), STALHRIM);
  assert.deepEqual([STALHRIM.tier, STALHRIM.templateIndex, STALHRIM.family], [5, RAW_STALHRIM, 'metals']);
  assert.equal(professionOfFamily(STALHRIM.family), 'mining');
  assert.ok(MINED_KEYS.includes('ore:stalhrim'));
  assert.ok(!ORES.includes(STALHRIM), "its template is Alchemy's, registered there");
  assert.equal(materialOf('ore:stalhrim', () => null)?.templateIndex, RAW_STALHRIM);
  assert.ok(isRawOf('vein', 'ore:stalhrim'), 'a staff table may hold it');
});

test("only Skyrim's mountains hold it, at a main source's tier 5 chance (mutants: the homes widened; the climate widened)", () => {
  const entry = REGIONAL_MATERIALS.find((material) => material.material === 'ore:stalhrim');
  assert.deepEqual(entry && [entry.kind, entry.full, entry.half, entry.climates], ['vein', [SKYRIM], [], [CLIMATES.Mountain]]);
  const draw = regionalDraws('vein', CLIMATES.Mountain, SKYRIM).find((d) => d.material === 'ore:stalhrim');
  assert.equal(draw?.chance, REGIONAL_TIER_CHANCE[5]);
  assert.ok(!regionalDraws('vein', CLIMATES.MountainWoods, SKYRIM).some((d) => d.material === 'ore:stalhrim'), 'not on the tundra');
  for (let region = 0; region < REGION_NAMES.length; region++) {
    if (region === SKYRIM) continue;
    assert.ok(!regionalDraws('vein', CLIMATES.Mountain, region).some((d) => d.material === 'ore:stalhrim'), REGION_NAMES[region]);
  }
  assert.ok(mainSourceOres(SKYRIM, REGIONAL_DEFAULTS).includes('ore:stalhrim'));
});

test("withdrawn it is the ingredient, the Potion Maker reads it from the Stores, and its vein wears ice on the lump (mutants: unminted; the mix key dropped; no wash)", () => {
  const item = /** @type {any} */ (mintMaterialItem('ore:stalhrim'));
  assert.equal(item?.templateIndex, RAW_STALHRIM);
  assert.equal(materialLabel('ore:stalhrim'), 'Raw Stalhrim');
  assert.deepEqual(mixKeysOf(RAW_STALHRIM), ['ore:stalhrim']);
  assert.equal(mixTemplateOfKey('ore:stalhrim'), RAW_STALHRIM);
  const [r, g, b] = ORE_WASH['ore:stalhrim'];
  assert.ok(b > g && g > r, 'pale blue');
  assert.equal(mineWash({ what: 'vein', material: 'ore:stalhrim' }), ORE_WASH['ore:stalhrim']);
  const tip = oreMapTip({ climate: CLIMATES.Mountain, region: SKYRIM });
  assert.ok(tip?.lines.some((line) => /Rare veins: .*Stalhrim(,|$)/.test(line)), JSON.stringify(tip?.lines));
});

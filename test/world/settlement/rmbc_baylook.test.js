// The Bay's grown houses look like its towns' own: thatch or wooden shingles over timber or stone, never the slate or the
// brick that stood out of a Daggerfall town (and read as water from above).
import test from 'node:test';
import assert from 'node:assert/strict';
import { buildingLook } from '../../../src/world/settlement/settlementModels.js';
import { SETTLEMENT_STYLES } from '../../../src/world/settlement/settlementStyles.js';
import { capitalArt } from '../../../src/world/capitalModels.js';
import { CAPITAL_ART } from '../../../src/world/capitalShapes.js';

test('BAY-LOOK the Bay\'s grown houses are thatched or shingled over timber or stone, most in the style\'s own; the pictures are made (mutants: the roof, the variants)', () => {
  const roofs = new Map(), walls = new Map();
  for (let key = 1; key <= 400; key++) {
    const look = buildingLook(SETTLEMENT_STYLES.IliacBay, { key: key * 7919, storeys: 1 + (key % 2) });
    roofs.set(look.roof, (roofs.get(look.roof) ?? 0) + 1);
    walls.set(look.wall, (walls.get(look.wall) ?? 0) + 1);
  }
  assert.deepEqual([...roofs.keys()].sort(), ['thatch', 'woodShingle'], 'thatch and shingles, no slate');
  assert.deepEqual([...walls.keys()].sort(), ['facadeStone', 'facadeTimber'], 'timber and stone, no brick');
  assert.ok(roofs.get('thatch') > 200 && walls.get('facadeTimber') > 200, 'most in the style\'s own');
  const art = capitalArt();
  for (const name of ['thatch', 'woodShingle', 'earth']) {
    const picture = art.get(CAPITAL_ART[name]);
    assert.ok(picture && picture.width === 64 && picture.data.length >= 64 * 64 * 3, `${name} made`);
    const tones = new Set();
    for (let i = 0; i < picture.data.length; i += 4 * 97) tones.add(picture.data[i]);
    assert.ok(tones.size > 8, `${name} is no flat colour`);
  }
});

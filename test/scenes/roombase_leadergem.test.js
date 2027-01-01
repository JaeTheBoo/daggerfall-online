// The Unknown Gem on a leader's body in a room (src/scenes/roomBaseRoll.js): only where the game server says that they may
// be found, only on an elite or a champion, and after every other draw of the body, so the rest of its list never moves.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { rollContainerBase, lootPlace } from '../../src/scenes/roomBaseRoll.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { isUnknownGem } from '../../src/net/unknownGemLaw.js';

const ORC = 7;
const LEVEL = 12;
const BODIES = 3000;
const terms = { g: 1, lv: LEVEL, n: 1, tm: 1 };
const STATS = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];
const career = () => ({ ...Object.fromEntries(STATS.map((stat) => [stat, 50])), attackModifierFlags: 0 });
const place = { ...lootPlace({ location: { regionIndex: 17, mapTableData: { dungeonType: 0 } } }), unknownGems: true };

/** The lists of many bodies of one kind. @param {any} where @param {{ eliteFoe?: true, champion?: number }} mark */
const bodies = (where, mark) =>
  Array.from({ length: BODIES }, (_, at) => {
    const entity = Object.assign(
      makeEnemyEntity(ORC, ENEMY_BASICS[ORC], career(), LEVEL, () => 0.5),
      { eliteFoe: mark.eliteFoe },
    );
    const foe = { entity, mobileType: ORC, src: mark, ...(mark.eliteFoe ? { eliteFoe: mark.eliteFoe } : {}) };
    return rollContainerBase(where, { foe }, `m1:corpse:${at}`, terms).items;
  });
const gemsIn = (lists) => lists.flat().filter(isUnknownGem).length;
const plain = (lists) => JSON.stringify(lists.map((items) => items.filter((item) => !isUnknownGem(item))));

test('elites and champions of the game server may hold an Unknown Gem, about one in a hundred; a common foe never does, and the rest of the list is the same', () => {
  const elite = { eliteFoe: true };
  const champion = { champion: 0 };
  for (const [name, mark] of Object.entries({ elite, champion })) {
    const lists = bodies(place, mark);
    const found = gemsIn(lists);
    assert.ok(found > BODIES * 0.006 && found < BODIES * 0.014, `${name}: ${found} of ${BODIES}`);
    const without = bodies({ ...place, unknownGems: false }, mark);
    assert.deepEqual([gemsIn(without), plain(without) === plain(lists)], [0, true], name);
    assert.deepEqual(bodies(place, mark), lists, `${name}: the same bodies hold the same`);
  }
  assert.equal(gemsIn(bodies(place, {})), 0);
});

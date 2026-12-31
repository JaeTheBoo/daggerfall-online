// The sockets a jeweler makes: the law of the tries (src/net/socketLaw.js), the pieces that take one
// (src/systems/loot/socketGear.js), a try's answer on a piece (socketCraft.js), and the Socket Kits as items.
import '../../chargenDom.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';

import { HAND_WRAPS_TEMPLATE } from '../../../src/characters/handWrapsIds.js';
import {
  SOCKET_GEAR,
  SOCKET_KITS,
  SOCKET_KIT_ROWS,
  SOCKET_ORES,
  SOCKET_TRIES,
  socketAverageTries,
  socketFailsMost,
  socketGemIds,
  socketGoods,
  socketKitById,
  socketKitFor,
  socketKitOf,
  socketMore,
  socketOdds,
  socketTryOf,
} from '../../../src/net/socketLaw.js';
import { madeGoodOk } from '../../../src/net/realm/madeGrant.js';
import { validSocket } from '../../../src/systems/loot/lootRarity.js';
import { laySocketTry, nextSocket, socketRefusal } from '../../../src/systems/loot/socketCraft.js';
import {
  isHardToSocket,
  socketFailsLine,
  socketGearOf,
  socketMost,
  validSocketFails,
} from '../../../src/systems/loot/socketGear.js';
import { isSocketKit, mintSocketKit, socketKitLines } from '../../../src/systems/socketKitItems.js';
import { addedWords, exactPercent, moreWords, oddsWords } from '../../../src/ui/professions/gemCraft/socketWords.js';

const LONGSWORD = 120;
const ARROW = 131;
const PROVENANCE = '0123456789abcdef';
const weapon = (more = {}) => ({ group: 'Weapons', templateIndex: LONGSWORD, material: 1, ...more });
const armour = (more = {}) => ({ group: 'Armor', templateIndex: 102, material: 0x0200, ...more });
const jewel = (more = {}) => ({ group: 'Jewellery', templateIndex: 133, ...more });

/** What a try spends as `key n`, in order. */
const goodsText = (attempt, gem, ore = null) =>
  socketGoods(attempt, gem, ore)?.map(({ key, n }) => `${key} ${n}`) ?? null;

test('each try as the owner approved it: its rank, first chance, what a failed try adds, its goods and its experience', () => {
  const rows = SOCKET_GEAR.flatMap((gear) =>
    SOCKET_TRIES[gear].map((attempt, at) => {
      const { rank, odds, more, xp, ore } = attempt;
      const gem = socketGemIds(attempt)[0];
      return [gear, at + 1, rank, odds, more, xp, ...goodsText(attempt, gem, ore ? SOCKET_ORES[0] : null)];
    }),
  );
  const first = [10, 40, 5, 20, 'metal:silver 3', 'metal:brass 1', 'gem:chipped-ruby 1'];
  const second = [40, 10, 2, 60, 'metal:gold 3', 'metal:brass 2', 'essence:arcane 50', 'gem:ruby 1'];
  const third = ['metal:platinum 3', 'metal:brass 2', 'essence:arcane 100', 'ore:adamantium 1', 'gem:flawless-ruby 1'];
  assert.deepEqual(rows, [
    ['weapon', 1, ...first],
    ['weapon', 2, ...second],
    ['weapon', 3, 70, 2, 0.5, 120, ...third],
    ['armour', 1, ...first],
    ['armour', 2, ...second],
    ['accessory', 1, 25, 25, 3, 60, 'metal:gold 2', 'metal:brass 1', 'gem:ruby 1'],
  ]);
});

test('there is no try past the sockets a kind of gear can have, and none for a number or a gear that is not one', () => {
  assert.equal(socketTryOf('weapon', 3), SOCKET_TRIES.weapon[2]);
  for (const [gear, nth] of [
    ['weapon', 4],
    ['weapon', 0],
    ['armour', 3],
    ['accessory', 2],
    ['weapon', 1.5],
    ['weapon', '1'],
    ['clothing', 1],
    ['toString', 1],
    [null, 1],
  ])
    assert.equal(socketTryOf(gear, nth), null, `${gear} ${nth}`);
});

test('a failed try raises the chance, hard gear has half of both, and no chance passes certain', () => {
  const [first, , third] = SOCKET_TRIES.weapon;
  assert.deepEqual(
    [
      socketOdds(first, 0, false),
      socketOdds(first, 3, false),
      socketOdds(first, 12, false),
      socketOdds(first, 40, false),
    ],
    [40, 55, 100, 100],
  );
  assert.deepEqual([socketOdds(first, 0, true), socketOdds(first, 3, true)], [20, 27.5]);
  assert.deepEqual([socketOdds(third, 0, true), socketMore(third, true), socketOdds(third, 1, true)], [1, 0.25, 1.25]);
  for (const attempt of [first, third])
    for (const isHard of [false, true]) {
      const most = socketFailsMost(attempt, isHard);
      assert.equal(socketOdds(attempt, most, isHard), 100, 'the try after the last failure is certain');
      assert.ok(socketOdds(attempt, most - 1, isHard) < 100, 'and the one before it can still fail');
    }
});

test('the tries a socket takes on average: worked out from each chance, fewer after failures and more on hard gear', () => {
  const tries = (gear, nth, fails = 0, isHard = false) =>
    Number(socketAverageTries(SOCKET_TRIES[gear][nth - 1], fails, isHard).toFixed(1));
  assert.deepEqual(
    [tries('weapon', 1), tries('weapon', 2), tries('weapon', 3), tries('accessory', 1)],
    [2.2, 5.8, 14.9, 3.3],
  );
  assert.equal(tries('weapon', 1, 0, true), 3.9);
  assert.ok(tries('weapon', 3, 10) < tries('weapon', 3));
  assert.equal(socketAverageTries(SOCKET_TRIES.weapon[0], 12, false), 1, 'a certain try is one try');
});

test('a try takes any ordinary gem of its grade and, for a weapon third socket alone, one of the three ores', () => {
  const [first, second, third] = SOCKET_TRIES.weapon;
  assert.equal(socketGemIds(first).length, 8);
  assert.ok(socketGemIds(first).every((id) => id.startsWith('chipped-')));
  assert.deepEqual(socketGemIds(null), []);
  for (const [attempt, gem, ore] of [
    [first, 'ruby', null],
    [first, 'chipped-pearl', null],
    [first, null, null],
    [first, 'chipped-ruby', 'ore:ebony'],
    [second, 'flawless-ruby', null],
    [third, 'flawless-ruby', null],
    [third, 'flawless-ruby', 'ore:iron'],
  ])
    assert.equal(socketGoods(attempt, gem, ore), null, `${gem} ${ore}`);
  for (const ore of SOCKET_ORES) assert.ok(goodsText(third, 'flawless-amber', ore).includes(`${ore} 1`));
});

test('the six kits: one for each try, each its own item with no weight, no price and no stack', () => {
  assert.deepEqual(
    SOCKET_KITS.map(({ id, gear, nth, templateIndex, name }) => [id, gear, nth, templateIndex, name]),
    [
      ['socket-kit-weapon:silver', 'weapon', 1, 1936, 'First Socket Kit (Weapon)'],
      ['socket-kit-weapon:gold', 'weapon', 2, 1937, 'Second Socket Kit (Weapon)'],
      ['socket-kit-weapon:platinum', 'weapon', 3, 1938, 'Third Socket Kit (Weapon)'],
      ['socket-kit-armour:silver', 'armour', 1, 1939, 'First Socket Kit (Armor)'],
      ['socket-kit-armour:gold', 'armour', 2, 1940, 'Second Socket Kit (Armor)'],
      ['socket-kit-accessory:gold', 'accessory', 1, 1941, 'First Socket Kit (Accessory)'],
    ],
  );
  for (const kit of SOCKET_KITS) {
    assert.equal(kit.attempt, socketTryOf(kit.gear, kit.nth));
    assert.deepEqual([socketKitById(kit.id), socketKitFor(kit.gear, kit.nth), socketKitOf(kit)], [kit, kit, kit]);
  }
  assert.deepEqual(
    [
      socketKitById('ring:silver'),
      socketKitFor('accessory', 2),
      socketKitOf({ templateIndex: 1942 }),
      socketKitOf(null),
    ],
    [null, null, null, null],
  );
  for (const row of SOCKET_KIT_ROWS) assert.deepEqual([row.baseWeight, row.basePrice, row.stackable], [0, 0, false]);
  assert.equal(
    new Set(SOCKET_KIT_ROWS.map((row) => row.worldTextureRecord)).size,
    3,
    'a picture for each socket number',
  );
});

test('what takes sockets: any weapon, armor or accessory, and never an Aetheric piece, an artifact, a quest item, a conjured piece, clothing or ammunition', () => {
  assert.deepEqual([weapon(), armour(), jewel()].map(socketMost), [3, 2, 1]);
  assert.equal(socketMost(weapon({ templateIndex: HAND_WRAPS_TEMPLATE })), 3, 'Hand Wraps are a weapon');
  for (const rarity of ['magic', 'rare', 'legendary', 'gilded'])
    assert.equal(socketGearOf(weapon({ rarity })), 'weapon', rarity);
  for (const item of [
    weapon({ rarity: 'aetheric' }),
    armour({ rarity: 'aetheric' }),
    weapon({ artifact: true }),
    weapon({ rarity: 'artifact' }),
    weapon({ questItem: true }),
    weapon({ timeForItemToDisappear: 9 }),
    weapon({ templateIndex: ARROW }),
    { group: 'MensClothing', templateIndex: 141 },
    { group: 'toString' },
    null,
  ])
    assert.deepEqual([socketGearOf(item), socketMost(item)], [null, 0], JSON.stringify(item));
});

test('hard gear is a Masterwork or a Master’s work', () => {
  assert.deepEqual(
    [
      weapon(),
      weapon({ quality: 3 }),
      weapon({ quality: 4 }),
      weapon({ quality: 5 }),
      weapon({ rarity: 'legendary' }),
      null,
    ].map(isHardToSocket),
    [false, false, true, false, false, false],
  );
});

test('a piece’s failed tries are lawful only where its next socket could have failed so often', () => {
  const most = socketFailsMost(SOCKET_TRIES.weapon[0], false);
  assert.ok(validSocketFails(weapon(), 0));
  assert.ok(validSocketFails(weapon({ socketFails: most }), 0));
  assert.ok(validSocketFails(weapon({ socketFails: most + 1, quality: 4 }), 0), 'hard gear can fail more often');
  for (const [item, open] of [
    [weapon({ socketFails: most + 1 }), 0],
    [weapon({ socketFails: 0 }), 0],
    [weapon({ socketFails: 1.5 }), 0],
    [weapon({ socketFails: '2' }), 0],
    [weapon({ socketFails: 1 }), 3],
    [jewel({ socketFails: 1 }), 1],
    [{ group: 'MensClothing', socketFails: 1 }, 0],
  ])
    assert.equal(validSocketFails(item, open), false, JSON.stringify([item, open]));
  assert.equal(
    validSocket(weapon({ sockets: ['empty', 'empty', 'empty'] })),
    true,
    'a plain weapon with every socket made',
  );
  assert.equal(validSocket(weapon({ sockets: ['empty', 'empty', 'empty', 'empty'] })), false);
  assert.equal(validSocket(jewel({ sockets: ['empty', 'empty'] })), false);
  assert.equal(
    validSocket(weapon({ sockets: ['empty', 'empty', 'empty'], socketFails: 1 })),
    false,
    'no socket is left to have failed',
  );
});

test('the next socket of a piece, and why one takes none now', () => {
  assert.deepEqual(nextSocket(weapon({ sockets: ['empty'], socketFails: 2, quality: 4 })), {
    gear: 'weapon',
    nth: 2,
    fails: 2,
    isHard: true,
    attempt: SOCKET_TRIES.weapon[1],
  });
  assert.equal(nextSocket(weapon({ socket: 'empty' })).nth, 2, 'an old piece’s one socket counts');
  assert.equal(nextSocket(armour({ sockets: ['empty', 'empty'] })), null);
  const unknown = weapon({ enchantments: [{ type: 1, param: 0 }], isIdentified: false });
  assert.deepEqual(
    [weapon(), armour({ sockets: ['empty', 'empty'] }), unknown, { group: 'MensClothing' }].map(socketRefusal),
    [null, 'full', 'unknown', 'not'],
  );
});

test('an answer is laid on the piece it was asked for and on no other', () => {
  const answer = { gear: 'weapon', nth: 1, fails: 0, hard: false, opened: false };
  const sword = weapon();
  assert.equal(laySocketTry(sword, answer), true);
  assert.deepEqual([sword.socketFails, sword.sockets], [1, undefined]);
  for (const other of [
    answer,
    { ...answer, fails: 1, gear: 'armour' },
    { ...answer, fails: 1, nth: 2 },
    { ...answer, fails: 1, hard: true },
  ])
    assert.equal(laySocketTry(sword, other), false, JSON.stringify(other));
  assert.deepEqual([sword.socketFails, sword.sockets], [1, undefined], 'a refused answer leaves the piece alone');
  assert.equal(laySocketTry(sword, { ...answer, fails: 1, opened: true }), true);
  assert.deepEqual([sword.sockets, Object.hasOwn(sword, 'socketFails')], [['empty'], false]);
  const old = weapon({ socket: 'empty' });
  assert.equal(laySocketTry(old, { ...answer, nth: 2, opened: true }), true);
  assert.deepEqual([old.sockets, Object.hasOwn(old, 'socket')], [['empty', 'empty'], false]);
});

test('the service’s word on a try names a socket the gear can have and failed tries it can come to', () => {
  const word = (/** @type {any[]} */ ...good) => madeGoodOk('socket', ['socket', ...good]);
  assert.equal(word('weapon', 3, socketFailsMost(SOCKET_TRIES.weapon[2], false), false, true), true);
  for (const good of [
    ['weapon', 3, socketFailsMost(SOCKET_TRIES.weapon[2], false) + 1, false, true],
    ['weapon', 4, 0, false, true],
    ['weapon', 1, -1, false, true],
    ['weapon', 1, 0, 0, true],
    ['weapon', 1, 0, false, 1],
    ['weapon', 1, 0, false],
    ['weapon', 1, 0, false, true, true],
  ])
    assert.equal(word(...good), false, good.join(' '));
  assert.equal(madeGoodOk('temper', ['socket', 'weapon', 1, 0, false, true]), false);
});

test('a chance is said to its last decimal, and a card counts the failed tries', () => {
  assert.deepEqual([2, 0.25, 27.5, 100].map(exactPercent), ['2%', '0.25%', '27.5%', '100%']);
  const third = { attempt: SOCKET_TRIES.weapon[2], fails: 3, isHard: true };
  assert.deepEqual([oddsWords(third), addedWords(third), moreWords(third)], ['1.75%', '0.75%', '0.25%']);
  assert.deepEqual([{}, { socketFails: 1 }, { socketFails: 7 }, null].map(socketFailsLine), [
    null,
    'Next socket: 1 failed try',
    'Next socket: 7 failed tries',
    null,
  ]);
});

test('a kit is minted from its record alone, and its card says its one try and a Lapidary’s gem', () => {
  const kit = mintSocketKit(
    { recipe: 'socket-kit-weapon:platinum', maker: 'Silverthorn', gemBack: 'flawless-jade' },
    PROVENANCE,
  );
  assert.ok(isSocketKit(kit));
  assert.deepEqual(
    [kit.name, kit.recipe, kit.provenance, kit.maker, kit.gemBack, kit.stackCount],
    ['Third Socket Kit (Weapon)', 'socket-kit-weapon:platinum', PROVENANCE, 'Silverthorn', 'flawless-jade', 1],
  );
  assert.deepEqual(socketKitLines(kit), [
    'Holds one try for the third socket of a weapon.',
    'If the try fails, you get a Flawless Jade back.',
  ]);
  const plain = mintSocketKit({ recipe: 'socket-kit-armour:silver' }, PROVENANCE);
  assert.deepEqual([Object.hasOwn(plain, 'maker'), Object.hasOwn(plain, 'gemBack')], [false, false]);
  assert.deepEqual(socketKitLines(plain), ['Holds one try for the first socket of a piece of armor or a shield.']);
  assert.deepEqual(socketKitLines(mintSocketKit({ recipe: 'socket-kit-accessory:gold' }, PROVENANCE)), [
    'Holds one try for the socket of an accessory.',
  ]);
  assert.equal(mintSocketKit({ recipe: 'ring:silver' }, PROVENANCE), null);
  assert.equal(mintSocketKit({ recipe: 'socket-kit-weapon:silver' }, 'no record'), null);
  assert.deepEqual(
    [isSocketKit({ ...kit, group: 'Weapons' }), isSocketKit(weapon()), socketKitLines(weapon()).length],
    [false, false, 0],
  );
});

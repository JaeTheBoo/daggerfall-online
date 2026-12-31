// The gem of Coin Draw at the game server (game-server/src/loot.js): the gold of an enemy that its wearer killed comes
// from further than a hand reaches, and nothing else does.
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import { GEM_EFFECTS } from '../../src/systems/specialGems/effectNumbers.js';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import { stockSheet } from '../../game-server/src/character.js';
import { LOOT_REACH_SLACK_M } from '../../game-server/src/loot.js';
import { wearGems } from '../specialGemPieces.mjs';
import { claimOf, kill, PARITY, roomFoes, seatAt, skip, take } from './gsLootSeats.mjs';

afterEach(() => _resetForTests());

/** A sheet that wears gems by their effects. @param {...string} effects */
function sheetWith(...effects) {
  const sheet = Object.assign(stockSheet(), { isPlayer: true, servedPlayer: true, level: 5, items: [] });
  wearGems(sheet, ...effects);
  computeEntityMods(sheet);
  return sheet;
}

/** The first body of a kill of the seat's that holds a piece `holds` answers for, and that piece's place. */
function bodyWith(foes, seat, holds) {
  for (const { i } of foes.foes) {
    if (!foes.foes[i].dead) kill(foes, i, seat);
    const box = foes.loot.boxes.get(`corpse:${i}`);
    const items = box ? foes.loot._base(box).items : [];
    const place = items.findIndex((item) => item && holds(item));
    if (place >= 0) return { box, place, count: items[place].stackCount ?? 1 };
  }
  throw new Error('no body holds such a piece');
}

test('its wearer takes the gold of their own kill from fifteen metres, and no other piece', { skip }, async () => {
  setPref('lootRarity', true);
  const { foes } = await roomFoes(PARITY);
  const seat = seatAt([0, 0, 0], { sheet: sheetWith('coinDraw') });
  const gold = bodyWith(foes, seat, isGoldPieces);
  const other = bodyWith(foes, seat, (item) => !isGoldPieces(item));
  /** Stands `who` some metres from a body, has them claim its piece, and answers what they were granted. */
  const claim = (who, { box, place }, n, metres = GEM_EFFECTS.coinDraw.range) => {
    const { pos } = box.holder;
    who.shadow.motor.pos = [pos[0] + metres, pos[1], pos[2]];
    const verdicts = foes.loot.claim(who, claimOf(foes, box.canon, { q: [take(who, place, n)] }));
    return verdicts.map(([, granted]) => granted);
  };
  assert.deepEqual(claim(seat, gold, 1, GEM_EFFECTS.coinDraw.range + LOOT_REACH_SLACK_M + 1), [0], 'too far');
  assert.deepEqual(claim(seat, other, 1), [0], 'gold alone');
  const plain = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002', ci: 'char0002', sheet: sheetWith() });
  assert.deepEqual(claim(plain, gold, 1), [0], 'no gem');
  const guest = seatAt([0, 0, 0], {
    account: 'acct0003',
    rid: 'seat0003',
    ci: 'char0003',
    sheet: sheetWith('coinDraw'),
  });
  assert.deepEqual(claim(guest, gold, 1), [0], 'another’s kill');
  assert.deepEqual(claim(seat, gold, gold.count), [gold.count]);
});

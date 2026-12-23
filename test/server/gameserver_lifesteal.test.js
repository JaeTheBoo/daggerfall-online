// A seat's life steal on the game server (game-server/src/seatLifeSteal.js): the heal it sends for a Vampiric Effect and
// the credit it gives the page's leech are held to the page's own limit (src/systems/lifeSteal.js), and an honest page's
// heal is never cut because the line brought its blows closer together.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { leechCredit, vampiricGift } from '../../game-server/src/seatLifeSteal.js';
import { stealLife } from '../../src/systems/lifeSteal.js';

const countOf = (max, hp, heard = true) => ({ max, hp, heard });

test('a seat’s life steal: a Vampiric Effect’s heal is held to a twentieth of the count’s health a second', () => {
  const ledger = countOf(1000, 200);
  assert.equal(vampiricGift(ledger, { leeched: 0, drained: 2400 }, 0), 50);
  assert.equal(vampiricGift(ledger, { leeched: 0, drained: 2400 }, 900), 0);
  assert.equal(vampiricGift(ledger, { leeched: 0, drained: 2400 }, 1000), 50);
  assert.equal(vampiricGift(countOf(1000, 200), { leeched: 0, drained: 12 }, 0), 12, 'a small blow heals what it dealt');
});

test('a seat’s life steal: the page heals the blow’s leech, so the Vampiric Effect takes what it left', () => {
  assert.equal(vampiricGift(countOf(1000, 200), { leeched: 30, drained: 300 }, 0), 20);
  assert.equal(vampiricGift(countOf(1000, 200), { leeched: 90, drained: 900 }, 0), 0);
  const ledger = countOf(1000, 200);
  vampiricGift(ledger, { leeched: 30, drained: 0 }, 0);
  assert.equal(vampiricGift(ledger, { leeched: 0, drained: 300 }, 500), 20, 'a leech blow before it counts too');
});

test('a seat’s life steal: only health the count lacks spends the limit, and a count not yet heard may lack it all', () => {
  const ledger = countOf(1000, 1000);
  assert.equal(vampiricGift(ledger, { leeched: 40, drained: 400 }, 0), 0);
  ledger.hp = 500;
  assert.equal(vampiricGift(ledger, { leeched: 0, drained: 400 }, 100), 50);
  assert.equal(vampiricGift(countOf(1000, 1000, false), { leeched: 0, drained: 400 }, 0), 50);
});

test('a seat’s life steal: a leech’s credit covers an honest page whose blows came closer together, and no more', () => {
  // the page strikes each 500 ms; the line delays the first blow 200 ms more than the rest
  const player = { isPlayer: true, health: 1, maxHealth: 1000 };
  const ledger = countOf(1000, 1);
  let healed = 0;
  let credited = 0;
  for (let blow = 0; blow < 20; blow++) {
    healed += stealLife(player, 45, blow * 500);
    credited += leechCredit(ledger, 45, blow * 500 + (blow === 0 ? 200 : 0));
    assert.ok(credited >= healed, `blow ${blow}: ${credited} covers ${healed}`);
  }
  let forged = 0;
  const forger = countOf(1000, 1);
  for (let at = 0; at < 10_000; at += 50) forged += leechCredit(forger, 1000, at);
  assert.ok(forged <= 1000 * 0.05 * (10_000 / 750 + 1), `a page that leeches every blow whole is credited ${forged}`);
});

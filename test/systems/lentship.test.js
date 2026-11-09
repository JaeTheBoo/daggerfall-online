// @ts-check
// A ship a quest lends: through a realm character's home the server owns `ownedShip`, so the lend is the page's own
// `lentShip`. It sails, boards and travels free as an owned ship does, it is never saved, and the bank never sees it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  SHIP_TYPES,
  SHIP_COORDS,
  setLoansServed,
  lendShip,
  returnLentShip,
  sailingShip,
  sailsShip,
  ownsShip,
  ownedShipType,
} from '../../src/systems/banking.js';
import { shipTransition, isOnShip } from '../../src/systems/ship.js';
import { BANK_RULES } from '../../src/systems/bankActs.js';

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');

test('through a home a lend writes lentShip and leaves ownedShip the server\'s; given back, the lend goes (mutants: the lend owned; the return a reset)', () => {
  setLoansServed(true);
  try {
    const p = { ownedShip: SHIP_TYPES.None };
    const added = [];
    lendShip(p, SHIP_TYPES.Small, { addPermanentScene: (s) => added.push(s) });
    assert.equal(p.ownedShip, SHIP_TYPES.None, 'the server\'s field is not written');
    assert.equal(p.lentShip, SHIP_TYPES.Small);
    assert.deepEqual(added, [SHIP_TYPES.Small], 'the lent ship\'s scenes stand, as an owned one\'s do');
    assert.equal(ownsShip(p), false, 'the bank sees no ship');
    assert.equal(sailsShip(p), true);
    assert.equal(sailingShip(p), SHIP_TYPES.Small);
    returnLentShip(p);
    assert.equal(p.lentShip, undefined);
    assert.equal(p.ownedShip, SHIP_TYPES.None);
    lendShip(p, SHIP_TYPES.Large);
    lendShip(p, SHIP_TYPES.None);
    assert.equal(p.lentShip, undefined, 'Come Sail Away gives its ship back as an assign of None');
  } finally {
    setLoansServed(false);
  }
});

test('with no home a lend is Daggerfall\'s: the owned ship, and its return a reset', () => {
  setLoansServed(false);
  const p = { ownedShip: SHIP_TYPES.None };
  lendShip(p, SHIP_TYPES.Large);
  assert.equal(p.ownedShip, SHIP_TYPES.Large);
  assert.equal(p.lentShip, undefined);
  returnLentShip(p);
  assert.equal(p.ownedShip, SHIP_TYPES.None);
});

test('an owned ship is sailed before a lent one; a lent ship boards and lands as an owned one does', () => {
  const owner = { ownedShip: SHIP_TYPES.Large, lentShip: SHIP_TYPES.Small };
  assert.equal(sailingShip(owner), SHIP_TYPES.Large);
  const lent = { ownedShip: SHIP_TYPES.None, lentShip: SHIP_TYPES.Large };
  const board = shipTransition(lent, { mapPixel: { x: 100, y: 100 }, position: { mapPixel: { x: 100, y: 100 } } });
  assert.ok(board, 'a lent ship boards');
  assert.deepEqual(board.go, { x: SHIP_COORDS[SHIP_TYPES.Large].x, y: SHIP_COORDS[SHIP_TYPES.Large].y });
  const aboard = { mapPixel: { ...SHIP_COORDS[SHIP_TYPES.Large] } };
  assert.equal(isOnShip(lent, { mapPixel: { x: 100, y: 100 } }, aboard.mapPixel), true);
  assert.equal(shipTransition({ ownedShip: SHIP_TYPES.None }, { mapPixel: { x: 1, y: 1 } }), null, 'no ship, no boarding');
});

test('the bank never sells a lent ship: the judge reads ownedShip alone', () => {
  const e = { ownedShip: SHIP_TYPES.None, lentShip: SHIP_TYPES.Large, level: 5 };
  const r = BANK_RULES.shipSell(e, { r: 17, p: 1, i: '0123456789abcdef' });
  assert.equal(r.ok, false);
  assert.equal(ownedShipType(e), SHIP_TYPES.None);
});

test('the save never writes lentShip, and the hosts lend through it (mutants: the hosts assign; the fare reads the owned ship)', () => {
  assert.doesNotMatch(src('src/systems/save/save.js'), /lentShip/);
  const world = src('src/scenes/world.js');
  assert.match(world, /owns: \(\) => sailsShip\(playerEntity\),\n\s+assign: \(type\) => lendShip\(playerEntity, SHIP_TYPES\[type\]/);
  assert.match(world, /assignShip: \(shipType\) => lendShip\(playerEntity, shipType,/);
  assert.match(world, /resetShip: \(\) => returnLentShip\(playerEntity\),/);
  assert.match(src('src/scenes/travelFareHost.js'), /if \(sailsShip\(playerEntity\)\) return true;/);
  assert.match(src('src/player/mountRig.js'), /ownsShip: sailsShip\(playerEntity\)/);
});

test('the boarding is decided before the cabin\'s wait, so a ship lent and given back in one turn still boards', () => {
  const host = src('src/scenes/shipBoardHost.js');
  const decided = host.indexOf('const t = shipTransition(playerEntity, {');
  const waited = host.indexOf('if (await enterLinkedBankCabin()) return;');
  assert.ok(decided > 0 && waited > decided);
});

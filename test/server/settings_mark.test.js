// A Recall's anchor as a placement cause the game server knows: the page says it laid one (src/scenes/gsMarkTell.js),
// and the server keeps where it believes the body stood then, with the character, for that room
// (game-server/src/placeCause.js mark). It outlasts the places the body stood, which a long trip lets go.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PlaceCauses, STOOD_ROOMS, PLACE_NEAR_M } from '../../game-server/src/placeCause.js';
import { createMarkTell, MARK_HERE_M } from '../../src/scenes/gsMarkTell.js';

const DUNGEON = 'dungeon:m131233';

test('mark: an anchor laid in a dungeon is kept with the character for that room alone, past every room the character goes through between, and one at a time', () => {
  const carry = {};
  const here = new PlaceCauses({ room: DUNGEON, carry });
  here.mark([40, 12.8, 60]);
  // the character walks out and through more rooms than the places it stood are kept for
  for (let k = 0; k < STOOD_ROOMS + 2; k++) new PlaceCauses({ room: `world:${k},27`, carry }).stand([k, 0, 0]);
  assert.equal(carry.stood[DUNGEON], undefined, 'the dungeon’s places it stood are let go (guard)');
  const back = new PlaceCauses({ room: DUNGEON, carry });
  assert.equal(back.of([40 + PLACE_NEAR_M - 0.1, 12.8, 60], 0, 0), 'anchor');
  assert.equal(back.of([40 + PLACE_NEAR_M + 0.5, 12.8, 60], 0, 0), null, 'only on it');
  assert.equal(new PlaceCauses({ room: 'dungeon:m1', carry }).of([40, 12.8, 60], 0, 0), null, 'another room’s is none');
  // a new anchor is the one
  back.mark([10, 0, 10]);
  assert.equal(new PlaceCauses({ room: DUNGEON, carry }).of([40, 12.8, 60], 0, 0), null);
  assert.equal(new PlaceCauses({ room: DUNGEON, carry }).of([10, 0, 10], 0, 0), 'anchor');
  // a seat with no carries keeps none
  const none = new PlaceCauses({ room: DUNGEON });
  none.mark([1, 1, 1]);
  assert.equal(none.of([1, 1, 1], 0, 0), null);
});

test('mark: the page tells an anchor once, when it is laid in a dungeon where the body stands; never a restored one, one outside, or the same twice', () => {
  const entity = { anchorPosition: null };
  const motor = { pos: [5, 1, 5] };
  const sent = [];
  let up = true;
  const send = (f) => (up ? (sent.push(f), true) : false);
  const tell = createMarkTell({ entity, motor });
  tell.pump(send);
  assert.deepEqual(sent, [], 'nothing laid');
  entity.anchorPosition = { insideDungeon: true, local: [5, 1, 5 + MARK_HERE_M - 0.1] };
  up = false;
  tell.pump(send);
  up = true;
  tell.pump(send);
  tell.pump(send);
  assert.deepEqual(sent, [{ t: 'mark' }], 'once, after a send that did not go');
  // a save's anchor restored elsewhere, and one laid outside or in a building, are not told
  entity.anchorPosition = { insideDungeon: true, local: [50, 1, 5] };
  tell.pump(send);
  entity.anchorPosition = { insideDungeon: false, local: null };
  tell.pump(send);
  assert.equal(sent.length, 1);
  // the next one laid here is
  entity.anchorPosition = { insideDungeon: true, local: [5, 1, 5] };
  tell.pump(send);
  assert.equal(sent.length, 2);
});

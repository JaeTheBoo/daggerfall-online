// A staff pull as the game server's own cause for a long placement (game-server/src/staffPull.js): the frame's reader,
// who may pull, whom a pull names, how long it waits, and a player that comes into the room inside the wait.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsPull, GS_PULL_NAME_MAX } from '../../src/net/gsWire.js';
import { staffPulls, pulledHere, pulledIs, PULLS_MAX } from '../../game-server/src/staffPull.js';
import { PlaceCauses } from '../../game-server/src/placeCause.js';
import { STAFF_PULL_TIMEOUT_MS } from '../../src/net/staffTeleport.js';
import { gsPullFrame } from '../../src/scenes/gsStaffPull.js';

const seat = (name, o = {}) => ({ name, rid: `rid-${name}`, account: `acct-${name}`, roomKey: 'dungeon:m1', glyphs: [], log: () => {}, shadow: { anchored: true, motor: { pos: [10, 0, 10] }, causes: new PlaceCauses() }, ...o });

test('pull: the frame names one player by its id, its account or its name, plain text of a name’s length', () => {
  assert.deepEqual(readGsPull({ t: 'pull', id: 'abc' }), { id: 'abc' });
  assert.deepEqual(readGsPull({ t: 'pull', a: 'acct-1' }), { a: 'acct-1' });
  assert.deepEqual(readGsPull({ t: 'pull', nm: 'Pat' }), { nm: 'Pat' });
  for (const bad of [{ t: 'pull' }, { t: 'pull', id: 'a', nm: 'b' }, { t: 'pull', nm: '' }, { t: 'pull', nm: '  ' }, { t: 'pull', nm: 7 }, { t: 'pull', nm: 'a\nb' }, { t: 'pull', nm: 'x'.repeat(GS_PULL_NAME_MAX + 1) }])
    assert.equal(readGsPull(bad), null, JSON.stringify(bad));
  assert.deepEqual(readGsPull({ t: 'pull', nm: 'x'.repeat(GS_PULL_NAME_MAX) }), { nm: 'x'.repeat(GS_PULL_NAME_MAX) });
  // the page's frame for each way a staff command names a player
  assert.deepEqual([gsPullFrame({ id: 5 }), gsPullFrame({ acct: 'a' }), gsPullFrame({ name: 'Pat' })], [{ t: 'pull', id: '5' }, { t: 'pull', a: 'a' }, { t: 'pull', nm: 'Pat' }]);
});

test('pull: a name matches as the relay folds it, from its start; an id and an account match whole', () => {
  const pat = seat('Pat O’Neil-Smith');
  assert.ok(pulledIs({ nm: 'pat oneil smith' }, pat));
  assert.ok(pulledIs({ nm: 'Pat' }, pat));
  assert.equal(pulledIs({ nm: 'Smith' }, pat), false);
  assert.ok(pulledIs({ id: pat.rid }, pat) && pulledIs({ a: pat.account }, pat));
  assert.equal(pulledIs({ id: 'rid-Pat' }, pat), false);
});

test('pull: an Admin’s or the Shadow Fang’s lets the player land on its body for the pull’s wait; a Dungeon Master’s, a player’s and an untold body’s move nobody', () => {
  const pat = seat('Pat');
  const room = { players: new Map([['p', pat]]) };
  for (const [g, anchored] of [[['dm'], true], [[], true], [['dev'], false]]) {
    const by = seat('Staff', { glyphs: g, shadow: { anchored, motor: { pos: [10, 0, 10] } } });
    assert.equal(staffPulls(room, by, { nm: 'Pat' }, 1000), false, `${g} ${anchored}`);
  }
  assert.equal(pat.shadow.causes.of([10, 0, 10], 0, 1000), null, 'no cause');
  for (const g of ['dev', 'shadowfang']) {
    const by = seat(`Staff-${g}`, { glyphs: [g] });
    assert.equal(staffPulls(room, by, { nm: 'Pat' }, 1000), true);
    assert.equal(pat.shadow.causes.of([10.5, 0, 10], 0, 1000 + STAFF_PULL_TIMEOUT_MS), 'ordered', `${g}: lands at its feet within the wait`);
  }
  staffPulls(room, seat('Admin', { glyphs: ['dev'] }), { nm: 'Pat' }, 1000);
  assert.equal(pat.shadow.causes.of([10, 0, 10], 0, 1001 + STAFF_PULL_TIMEOUT_MS), null, 'past it, none');
  // a player who comes in later lands there too, inside the wait alone; the staff member itself is no one it pulls
  const admin = seat('Admin', { glyphs: ['dev'] });
  staffPulls(room, admin, { nm: 'Cy' }, 5000);
  const cy = seat('Cy');
  pulledHere(room, cy, 5000 + STAFF_PULL_TIMEOUT_MS);
  assert.equal(cy.shadow.causes.of([10, 0, 10], 0, 5000 + STAFF_PULL_TIMEOUT_MS), 'ordered');
  const late = seat('Cy');
  pulledHere(room, late, 5001 + STAFF_PULL_TIMEOUT_MS);
  assert.equal(late.shadow.causes.of([10, 0, 10], 0, 5001 + STAFF_PULL_TIMEOUT_MS), null);
  pulledHere(room, admin, 5000);
  assert.equal(admin.shadow.causes.of([10, 0, 10], 0, 5000), null, 'never its own');
  // a room keeps a staff member's latest pull alone, and PULLS_MAX in all
  for (let k = 0; k < PULLS_MAX + 4; k++) staffPulls(room, seat(`S${k}`, { glyphs: ['dev'] }), { nm: `P${k}` }, 9000);
  staffPulls(room, admin, { nm: 'Dee' }, 9000);
  assert.equal(room.pulls.length, PULLS_MAX);
  assert.equal(room.pulls.filter((p) => p.by === admin).length, 1);
});

// A private line (server/src/privateLines.js over net/wire.js): one player's words to another online, found by name on
// the hub and heard by the two of them alone, with the sender told when nobody online has that name.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { CHAT_WORLD_ROOM, CHAT_LINE_CHANNELS, PM_FAIL_WHYS, pmTargetOf, relaySupportsPm, NAME_MAX, chatRegionRoom } from '../../src/net/wire.js';
import { stampTabOf, STAMP_TABS, PUBLIC_TABS } from '../../src/net/safety/chatStamp.js';

const framesOf = (socket, type) => socket.sent.filter((frame) => frame.t === type);
const privateLinesOf = (socket) => framesOf(socket, 'chat').filter((frame) => frame.ch === 'pm');
const say = (room, socket, frame) => room.raw(socket, JSON.stringify({ t: 'chat', ch: 'pm', ...frame }));

/** The hub with three players in it, each with an account. `extra` lays fields over a player's hello. */
async function hub(extra = {}) {
  const world = fakeRooms();
  const room = world.room(CHAT_WORLD_ROOM);
  await room.signer();
  const players = {};
  for (const [id, name, acct] of [['alice-01', 'Alice', 'acct-alice-00000001'], ['bob-0002', 'Bran Stone', 'acct-bobby-00000002'], ['carol-03', 'Carol', 'acct-carol-00000003']]) {
    players[name] = room.connect();
    await room.hello(players[name], id, null, { acct, asecret: `secret-of-${acct}`, name, ...(extra[name] ?? {}) });
  }
  return { world, room, alice: players.Alice, bran: players['Bran Stone'], carol: players.Carol };
}

test('the wire: a private line names its player in printable ASCII up to NAME_MAX; world399 is the first relay that passes one; its stamp names its own tab, never a public one', () => {
  assert.ok(CHAT_LINE_CHANNELS.includes('pm'));
  assert.deepEqual([...PM_FAIL_WHYS], ['offline', 'unsent']);
  assert.equal(pmTargetOf('  Bran Stone '), 'Bran Stone');
  assert.equal(pmTargetOf('x'.repeat(NAME_MAX)), 'x'.repeat(NAME_MAX));
  for (const bad of ['', '   ', 'x'.repeat(NAME_MAX + 1), 'Brán', 'Bran\nStone', 7, null]) assert.equal(pmTargetOf(bad), null, JSON.stringify(bad));
  assert.equal(relaySupportsPm('world402'), false);
  assert.equal(relaySupportsPm('world402'), true);
  assert.equal(stampTabOf(CHAT_WORLD_ROOM, 'pm'), 'pm');
  assert.ok(STAMP_TABS.includes('pm') && !PUBLIC_TABS.includes('pm'), 'reportable, and never in the reviewer\'s feed');
});

test('the hub passes a private line to the player named and back to the sender, and no one else hears it; the name is found whatever its case and spaces (mutants: the line fanned to the hub; no echo; the name matched as typed)', async () => {
  const { room, alice, bran, carol } = await hub();
  await say(room, alice, { to: 'branstone', text: 'meet me at the docks' });
  const heard = privateLinesOf(bran);
  assert.equal(heard.length, 1);
  assert.equal(heard[0].text, 'meet me at the docks');
  assert.equal(heard[0].name, 'Alice');
  assert.equal(heard[0].to, 'Bran Stone', 'the name as its player wears it');
  assert.equal(heard[0].sub, 'acct-alice-00000001');
  assert.deepEqual(privateLinesOf(alice).map((frame) => [frame.text, frame.to]), [['meet me at the docks', 'Bran Stone']], 'the echo is the receipt');
  assert.equal(privateLinesOf(carol).length, 0);
  assert.equal(framesOf(carol, 'chat').length, 0, 'nor as a line of the hub');
  await say(room, carol, { to: 'BRAN STONE', text: 'hello' });
  assert.equal(privateLinesOf(bran).length, 2);
});

test('a line that reaches nobody is said to its sender alone: offline for a name nobody online has, unsent for the sender\'s own name, a name two players share or a frozen player (mutants: offline said for every miss; a frozen player reached)', async () => {
  const frozenUntil = Math.floor(Date.now() / 1000) + 3600;
  const { room, alice, bran, carol } = await hub({ Carol: { fz: frozenUntil, fv: 1 } });
  await say(room, alice, { to: 'Dagoth', text: 'are you there?' });
  assert.deepEqual(framesOf(alice, 'pmfail'), [{ t: 'pmfail', to: 'Dagoth', why: 'offline' }]);
  await say(room, alice, { to: 'Alice', text: 'me' });
  assert.equal(framesOf(alice, 'pmfail')[1].why, 'unsent');
  await say(room, bran, { to: 'Carol', text: 'hello' });
  assert.deepEqual(framesOf(bran, 'pmfail').map((frame) => frame.why), ['unsent'], 'a frozen player hears nothing aimed at them');
  assert.equal(privateLinesOf(carol).length, 0);
  const twins = [room.connect(), room.connect()];
  await room.hello(twins[0], 'twin-001', null, { acct: 'acct-twinn-00000004', asecret: 'secret-of-acct-twinn-00000004', name: 'Dave' });
  await room.hello(twins[1], 'twin-002', null, { acct: 'acct-twinn-00000005', asecret: 'secret-of-acct-twinn-00000005', name: 'Dave' });
  await say(room, bran, { to: 'Dave', text: 'which one?' });
  assert.deepEqual(framesOf(bran, 'pmfail').map((frame) => frame.why), ['unsent', 'unsent'], 'never a guess between two players');
  assert.equal(privateLinesOf(twins[0]).length + privateLinesOf(twins[1]).length, 0);
  assert.equal(privateLinesOf(alice).length + privateLinesOf(bran).length, 0, 'no echo for a line that went nowhere');
});

test('a private line is the hub\'s alone and a chat line\'s in every other way: a mute stops it, a roll is never one, a line with no name is refused, and a region room takes it for junk (mutants: a muted sender heard; a region fanning it)', async () => {
  const mutedUntil = Math.floor(Date.now() / 1000) + 3600;
  const { world, room, alice, bran } = await hub({ Alice: { mu: mutedUntil } });
  await say(room, alice, { to: 'Bran Stone', text: 'can you hear me?' });
  assert.equal(framesOf(alice, 'muted').length, 1);
  assert.equal(privateLinesOf(bran).length, 0);
  await say(room, bran, { text: 'to nobody' });
  await room.raw(bran, JSON.stringify({ t: 'roll', ch: 'pm', to: 'Alice', spec: { n: 1, m: 20, k: 0 } }));
  assert.equal(framesOf(alice, 'roll').length + privateLinesOf(alice).length, 0);
  const region = world.room(chatRegionRoom(17));
  await region.signer();
  const dave = region.connect();
  await region.hello(dave, 'dave-004', null, { acct: 'acct-david-00000004', asecret: 'secret-of-acct-david-00000004', name: 'Dave' });
  const eve = region.connect();
  await region.hello(eve, 'eve-0005', null, { acct: 'acct-evely-00000005', asecret: 'secret-of-acct-evely-00000005', name: 'Eve' });
  await say(region, dave, { to: 'Eve', text: 'psst' });
  assert.equal(privateLinesOf(eve).length, 0);
  assert.equal(dave.meters.junk, 1);
});

// The relay's spawn grant honoured by the game server (game-server/src/spawnGrant.js, src/net/standGrant.js): a page
// that asks the server to stand a foe with a mark shows the grant the foe stands on, signed by the relay. The
// grants here are real ones, signed in the test with a key pair of its own as the relay signs them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadGameFiles, fieldLevel, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { createSpawnGate, spawnGrantsFromEnv, spawnKeyOf, SPAWN_GRANT_MODES, SPAWN_MEMBERS_MAX, SPAWN_VERDICTS_MAX } from '../../game-server/src/spawnGrant.js';
import { seatFrame, seatPlayer, seatLeave } from '../../game-server/src/seats.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { signGrant, grantHanded, grantRenewed, GRANT_TTL_MS, GRANT_SKEW_MS } from '../../src/net/grantLaw.js';
import { standGrantRefusal, standMark, readStandGrant, STAND_GRANT_REASONS } from '../../src/net/standGrant.js';
import { readGsStand } from '../../src/net/gsWire.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const CELL = 'world:12,27';
const CEMETERY = 'dungeon:m131233';
const HERE = [10000, -3, 21800];
const RAT = 0;
const ORC = 7;
const WALL = 1_700_000_000_000;

const { subtle } = globalThis.crypto;
const pairOf = async () => {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  return { sign: pair.privateKey, pub: Buffer.from(await subtle.exportKey('raw', pair.publicKey)).toString('base64url') };
};
const RELAY = await pairOf();
const FORGER = await pairOf();

/** A grant as the relay mints it for account `acct-1` in the cell: four members, the second an elite and the third
 *  a champion of trait 2. `over` changes fields before it is signed with `key`. */
const grantOf = async (over = {}, key = RELAY.sign) => {
  const gr = { g: 7, o: 'rid-acct-1', q: CELL, a: 'acct-1', k: 'band', p: [12, 27], m: 5, l: 5, r: 10, n: 4, s: 0xbeef, e: 0b0010, c: [-1, -1, 2, -1], h: -1, x: WALL + GRANT_TTL_MS, ...over };
  return { ...gr, sg: await signGrant(gr, key, { subtle }) };
};
const ask = (n, more = {}, p = HERE) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, led: true, ...more });
const elite = (n, gr, i = 1, more = {}) => ask(n, { elite: true, traits: 1, ...(gr ? { grant: { gr, i } } : {}), ...more });
const seatOf = (account = 'acct-1', room = CELL, store = null) => {
  const sent = [];
  const seat = { rid: `rid-${account}`, account, roomKey: room, ci: 'r0123456789abcdef0123', name: account, sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...HERE] } }, send: (f) => sent.push(f), sent };
  if (store) openSeatEvents(seat, () => {}, store);
  return seat;
};
/** A gate of its own under `mode`, the rest it counts refusals on, and the lines it logged. */
const gateOf = (mode, more = {}) => {
  const lines = [];
  return { gate: createSpawnGate({ mode, key: RELAY.pub, log: (l) => lines.push(l), wallMs: () => WALL, ...more }), rest: { refused: 0, room: { key: CELL } }, lines };
};
async function roomOf(mode, level = fieldLevel(files, CELL), more = {}) {
  const lines = [];
  const foes = new RoomFoes({ level, log: (l) => lines.push(l), spawnGrants: { mode, key: RELAY.pub, wallMs: () => WALL, ...more } });
  await foes.stand(5);
  foes.loot.clock = () => WALL;
  return { foes, lines };
}
const kill = (foes, seat, f) => {
  f.entity.health = 0.001;
  for (let t = 4000; !f.dead && t < 60_000; t += 1000) foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0, xs: true }, t);
  assert.equal(f.dead, true);
};

test('spawn grant: the setting is off unless said, another word stops the start, and with no key to read a grant by it is off and says so', () => {
  assert.deepEqual(SPAWN_GRANT_MODES, ['off', 'log', 'on']);
  for (const unset of [undefined, null, '', 'off']) assert.deepEqual(spawnGrantsFromEnv(unset, RELAY.pub), { mode: 'off', key: null });
  assert.deepEqual(spawnGrantsFromEnv('log', RELAY.pub), { mode: 'log', key: RELAY.pub });
  assert.deepEqual(spawnGrantsFromEnv('on', RELAY.pub), { mode: 'on', key: RELAY.pub });
  assert.throws(() => spawnGrantsFromEnv('enforce', RELAY.pub), /GS_GRANTS must be one of off, log, on: enforce/);
  assert.throws(() => spawnGrantsFromEnv(1, RELAY.pub), /GS_GRANTS must be one of/);
  for (const [mode, key] of [['log', undefined], ['on', ''], ['on', 'not a key'], ['log', `${RELAY.pub}A`], ['on', 7]]) {
    const said = [];
    assert.deepEqual(spawnGrantsFromEnv(mode, key, (l) => said.push(l)), { mode: 'off', key: null }, `${mode} ${key}`);
    assert.deepEqual(said, [`GS_GRANTS=${mode}, but GS_SPAWN_KEY is not the relay's public key: spawn grants are off`]);
  }
  // off with no key says nothing, and the key's own reader takes 32 bytes as base64url alone
  const quiet = [];
  spawnGrantsFromEnv('off', undefined, (l) => quiet.push(l));
  assert.deepEqual(quiet, []);
  assert.ok(spawnKeyOf(RELAY.pub));
  for (const bad of [null, '', 'A'.repeat(42), 'A'.repeat(44), `${'A'.repeat(42)}+`]) assert.equal(spawnKeyOf(bad), null, String(bad));
  // a gate made with no key, or under a word it does not know, is off: it never refuses everything
  for (const o of [{ mode: 'on', key: null }, { mode: 'on', key: 'x' }, { mode: 'enforce', key: RELAY.pub }, {}, undefined]) {
    const gate = createSpawnGate(o);
    assert.equal(gate.mode, 'off');
    assert.equal(gate.refusal({ refused: 0, room: { key: CELL } }, seatOf(), elite(1, null)), null);
  }
});

test('spawn grant: a plain foe and a quest’s foe need no grant, and each mark has its name', () => {
  assert.equal(standMark(ask(1)), null);
  assert.equal(standMark(ask(1, { quest: true })), null);
  assert.equal(standMark(ask(1, { champion: 0 })), 'champion');
  assert.equal(standMark(ask(1, { elite: true })), 'elite');
  assert.equal(standMark(ask(1, { elite: true, leader: 1 })), 'leader');
  assert.equal(standMark(ask(1, { boss: { hp: 500 } })), 'mini boss');
  assert.equal(standMark(null), null);
  const at = { account: 'acct-1', room: CELL, nowMs: WALL, signed: () => assert.fail('a plain foe’s grant is never read') };
  assert.equal(standGrantRefusal(ask(1), at), null);
  assert.equal(standGrantRefusal(ask(1, { quest: true, grant: { gr: {}, i: 0 } }), at), null);
});

test('spawn grant: each reason an ask’s marks stand on no good grant, in the rule’s order', async () => {
  const { gate } = gateOf('on');
  const why = (a, seat = seatOf()) => {
    const rest = { refused: 0, room: { key: CELL } };
    const r = gate.refusal(rest, seat, a);
    assert.equal(rest.refused, r ? 1 : 0, 'a refusal is counted on the room’s encounters');
    return r ? r.refused : null;
  };
  const good = await grantOf();
  assert.equal(why(elite(1, good)), null, 'the relay’s own elite stands');
  assert.equal(why(elite(2, null)), 'no grant for its mark: none');
  // signed by another key, and the relay's signature over fields changed since
  assert.equal(why(elite(3, await grantOf({}, FORGER.sign))), 'no grant for its mark: unsigned');
  assert.equal(why(elite(3, { ...good, e: 0b1111 }, 0)), 'no grant for its mark: unsigned');
  assert.equal(why(elite(3, { ...good, sg: 'AAAA' })), 'no grant for its mark: unsigned');
  assert.equal(why(elite(3, { ...good, sg: 7 })), 'no grant for its mark: unsigned');
  // another account's grant, heard in the cell's stream
  assert.equal(why(elite(4, await grantOf({ a: 'acct-2', o: 'rid-acct-2' }))), 'no grant for its mark: owner');
  assert.equal(why(elite(4, await grantOf({ a: '' }))), 'no grant for its mark: owner', 'a grant for a socket with no account is nobody’s');
  assert.equal(why(elite(4, good), seatOf('acct-2')), 'no grant for its mark: owner');
  assert.equal(why(elite(4, await grantOf({ a: '' })), { ...seatOf(), account: '' }), 'no grant for its mark: owner');
  // one for another room
  assert.equal(why(elite(5, await grantOf({ q: 'world:12,28' }))), 'no grant for its mark: room');
  // one that ran out, past the slack a reader's clock is given
  assert.equal(why(elite(6, await grantOf({ s: 1, x: WALL - GRANT_SKEW_MS }))), null, 'inside the slack');
  assert.equal(why(elite(7, await grantOf({ s: 2, x: WALL - GRANT_SKEW_MS - 1 }))), 'no grant for its mark: expired');
  // a member the grant does not have
  assert.equal(why(elite(8, good, 4)), 'no grant for its mark: member');
  // marks the relay did not roll: an elite where it rolled none, a champion of another trait or where it rolled none
  assert.equal(why(elite(9, good, 0)), 'no grant for its mark: marks');
  assert.equal(why(ask(9, { champion: 2, grant: { gr: good, i: 2 } })), null, 'the relay’s own champion stands');
  assert.equal(why(ask(10, { champion: 3, grant: { gr: good, i: 2 } })), 'no grant for its mark: marks');
  assert.equal(why(ask(10, { champion: 2, grant: { gr: good, i: 3 } })), 'no grant for its mark: marks');
  assert.equal(why(elite(10, good, 2)), 'no grant for its mark: marks', 'a champion’s member is no elite');
  // a member that stood already, under another ask's number
  assert.equal(why(elite(11, good)), 'no grant for its mark: spent');
  assert.deepEqual(STAND_GRANT_REASONS, ['none', 'unsigned', 'owner', 'room', 'expired', 'member', 'marks', 'spent']);
});

test('spawn grant: the checks come in one order, so the first that fails is the one said', async () => {
  const { gate, rest } = gateOf('on');
  // forged, another's, another room's, run out and past its members: unsigned is said
  const all = await grantOf({ a: 'acct-2', q: 'world:1,1', x: 1 }, FORGER.sign);
  assert.match(gate.refusal(rest, seatOf(), elite(1, all, 9)).refused, /: unsigned$/);
  assert.match(gate.refusal(rest, seatOf(), elite(1, await grantOf({ a: 'acct-2', q: 'world:1,1', x: 1 }), 9)).refused, /: owner$/);
  assert.match(gate.refusal(rest, seatOf(), elite(1, await grantOf({ q: 'world:1,1', x: 1 }), 9)).refused, /: room$/);
  assert.match(gate.refusal(rest, seatOf(), elite(1, await grantOf({ x: 1 }), 9)).refused, /: expired$/);
  assert.match(gate.refusal(rest, seatOf(), elite(1, await grantOf(), 9)).refused, /: member$/);
  // a member that has no such mark is refused for its marks before it is counted stood
  const g = await grantOf();
  assert.match(gate.refusal(rest, seatOf(), elite(1, g, 0)).refused, /: marks$/);
  assert.equal(gate.refusal(rest, seatOf(), ask(2, { champion: 2, grant: { gr: g, i: 2 } })), null);
});

test('spawn grant: a handed-on grant stands for its heir by the relay id it was made out to, and for its one member', async () => {
  const { gate, rest } = gateOf('on');
  const first = await grantOf();
  const handedOn = grantHanded(first, 1, 'rid-acct-2', 99, WALL);
  const handed = { ...handedOn, sg: await signGrant(handedOn, RELAY.sign, { subtle }) };
  const heir = seatOf('acct-2');
  assert.equal(gate.refusal(rest, heir, elite(1, handed)), null, 'the heir’s account is not the grant’s, its relay id is');
  assert.match(gate.refusal(rest, heir, elite(2, handed, 0)).refused, /: member$/, 'a handed-on grant stands its one member');
  assert.match(gate.refusal(rest, seatOf('acct-3'), elite(1, handed)).refused, /: owner$/);
  assert.match(gate.refusal(rest, { ...seatOf('acct-3'), rid: null }, elite(1, handed)).refused, /: owner$/);
  // a grant that was never handed on is its account's alone, whatever relay id a seat names
  assert.match(gate.refusal(rest, { ...seatOf('acct-3'), rid: 'rid-acct-1' }, elite(1, first)).refused, /: owner$/);
  // the first owner's own member is counted apart from its heir's
  assert.equal(gate.refusal(rest, seatOf(), elite(5, first)), null);
});

test('spawn grant: a leader’s and a mini boss’s marks, and a dungeon’s elite, are their page’s own and still need a grant', async () => {
  const { gate, rest } = gateOf('on');
  const plain = await grantOf({ k: 'loose', e: 0, c: [-1, -1, -1, -1] });
  assert.equal(gate.refusal(rest, seatOf(), elite(1, plain, 0, { leader: 1 })), null, 'a raid’s leader on a raider’s grant');
  assert.equal(gate.refusal(rest, seatOf(), ask(2, { boss: { hp: 900 }, grant: { gr: plain, i: 1 } })), null, 'a mini boss on a raider’s grant');
  assert.match(gate.refusal(rest, seatOf(), elite(3, null, 0, { leader: 1 })).refused, /: none$/);
  assert.match(gate.refusal(rest, seatOf(), ask(3, { boss: { hp: 900 } })).refused, /: none$/);
  assert.match(gate.refusal(rest, seatOf(), elite(3, plain, 0, { leader: 1 })).refused, /: spent$/, 'and one member stands one of them');
  assert.match(gate.refusal(rest, seatOf(), elite(3, plain, 2)).refused, /: marks$/, 'an elite that is no leader is the relay’s roll');
  // a dungeon's elite is the search's that stood it: any member of its own grant stands it
  const deep = await grantOf({ q: CEMETERY, k: 'loose', e: 0, c: [-1, -1, -1, -1] });
  assert.equal(gate.refusal(rest, seatOf('acct-1', CEMETERY), elite(4, deep, 3)), null);
  assert.match(gate.refusal(rest, seatOf('acct-1', CEMETERY), elite(5, null)).refused, /: none$/);
  // a kind whose marks the relay never rolls is believed, as every reader believes it
  const kept = await grantOf({ k: 'kept', e: 0, c: [-1, -1, -1, -1], s: 77 });
  assert.equal(gate.refusal(rest, seatOf(), elite(6, kept, 0)), null);
  assert.equal(gate.refusal(rest, seatOf(), ask(7, { champion: 4, grant: { gr: kept, i: 1 } })), null);
});

test('spawn grant: under log nothing is refused, each reason is logged once a seat and counted for its leave line; under on it is refused', async () => {
  const good = await grantOf();
  for (const mode of ['log', 'on']) {
    const { gate, rest, lines } = gateOf(mode);
    const seat = seatOf();
    const other = seatOf('acct-2');
    const on = mode === 'on';
    const tail = on ? 'refused' : 'which GS_GRANTS=on refuses';
    const first = gate.refusal(rest, seat, elite(1, null));
    assert.deepEqual(first, on ? { refused: 'no grant for its mark: none' } : null);
    assert.deepEqual(lines, [`spawn grant: acct-1 in ${CELL} asked for an elite of species ${RAT} on no grant: its ask carries no grant, ${tail}`]);
    // the same reason again says nothing more, and another reason and another seat each say theirs once
    gate.refusal(rest, seat, elite(2, null));
    assert.equal(lines.length, 1);
    gate.refusal(rest, seat, ask(3, { champion: 0, grant: { gr: good, i: 2 } }));
    gate.refusal(rest, other, ask(4, { boss: { hp: 5 } }));
    assert.deepEqual(lines.slice(1), [
      `spawn grant: acct-1 in ${CELL} asked for a champion of species ${RAT} on member 2 of a band grant: its grant rolled no such mark, ${tail}`,
      `spawn grant: acct-2 in ${CELL} asked for a mini boss of species ${RAT} on no grant: its ask carries no grant, ${tail}`,
    ]);
    assert.equal(rest.refused, on ? 4 : 0);
    assert.equal(gate.summary(seat), `, marked foes ${on ? 'refused for' : 'with'} no good grant: 2 none, 1 marks`);
    assert.equal(gate.summary(other), `, marked foes ${on ? 'refused for' : 'with'} no good grant: 1 none`);
    // a good grant and a plain foe say nothing and count nothing
    const quiet = seatOf('acct-3');
    assert.equal(gate.refusal(rest, quiet, ask(5)), null);
    assert.equal(gate.refusal(rest, seat, elite(6, good)), null);
    assert.equal(gate.summary(quiet), '');
    assert.equal(lines.length, 3);
  }
  // a seat with no room key of its own is named by the room's
  const { gate, rest, lines } = gateOf('log');
  gate.refusal(rest, { account: 'acct-1', name: null, rid: null }, elite(1, await grantOf({ q: 'world:9,9' })));
  assert.deepEqual(lines, [`spawn grant: ? in ${CELL} asked for an elite of species ${RAT} on member 1 of a band grant: its grant is for another room, which GS_GRANTS=on refuses`]);
});

test('spawn grant: a member stands one foe: the same ask’s number again while it lives, never another’s, never once its foe has died', async () => {
  const { gate, rest } = gateOf('on');
  const seat = seatOf();
  const good = await grantOf();
  const first = elite(4, good);
  assert.equal(gate.refusal(rest, seat, first), null);
  // the room refused it for a reason of its own, or its page let it go and asks again: the same number passes
  assert.equal(gate.refusal(rest, seat, elite(4, good)), null);
  assert.match(gate.refusal(rest, seat, elite(5, good)).refused, /: spent$/);
  // the grant signed again with a later expiry is the same member
  const later = grantRenewed(good, WALL + 60_000);
  const renewed = { ...later, sg: await signGrant(later, RELAY.sign, { subtle }) };
  assert.match(gate.refusal(rest, seat, elite(5, renewed)).refused, /: spent$/);
  assert.equal(gate.refusal(rest, seat, elite(4, renewed)), null);
  // another account's own grant with the same seed is another member
  assert.equal(gate.refusal(rest, seatOf('acct-2'), elite(5, await grantOf({ a: 'acct-2', o: 'rid-acct-2' }))), null);
  // the foe it was built as died: the member is spent for good, whatever the foe is later
  const foe = { dead: false };
  const again = elite(4, good);
  assert.equal(gate.refusal(rest, seat, again), null);
  gate.stood(again, Promise.resolve(foe));
  await Promise.resolve();
  assert.equal(gate.refusal(rest, seat, elite(4, good)), null, 'it stands');
  foe.dead = true;
  assert.match(gate.refusal(rest, seat, elite(4, good)).refused, /: spent$/);
  foe.dead = false;
  assert.match(gate.refusal(rest, seat, elite(4, good)).refused, /: spent$/, 'spent for good');
  // an ask that built nothing, or whose build failed, links nothing; an ask the gate never judged is not linked
  const b = elite(8, await grantOf({ s: 5 }));
  assert.equal(gate.refusal(rest, seat, b), null);
  gate.stood(b, Promise.resolve(null));
  gate.stood(b, Promise.reject(new Error('no build')));
  gate.stood(b, undefined);
  gate.stood(ask(9), Promise.resolve({ dead: true }));
  gate.stood(null, Promise.resolve({ dead: true }));
  await new Promise((r) => setImmediate(r));
  assert.equal(gate.refusal(rest, seat, elite(8, await grantOf({ s: 5 }))), null);
});

test('spawn grant: a room remembers the newest members and verdicts, and no more than its most', async () => {
  const { gate, rest } = gateOf('on');
  const seat = seatOf();
  const good = await grantOf({ n: 24, k: 'kept', e: 0, c: Array(24).fill(-1) });
  // member 0 stood first, member 1 second, and member 0 was asked for again: member 1 is now the oldest
  assert.equal(gate.refusal(rest, seat, elite(1, good, 0)), null);
  assert.equal(gate.refusal(rest, seat, elite(2, good, 1)), null);
  assert.equal(gate.refusal(rest, seat, elite(1, good, 0)), null);
  // one handed-on grant stands for any account's seat that wears its relay id, so one signature fills the room
  const on = grantHanded(good, 2, 'rid-heir', 50, WALL);
  const handed = { ...on, sg: await signGrant(on, RELAY.sign, { subtle }) };
  for (let k = 0; k < SPAWN_MEMBERS_MAX - 1; k++) assert.equal(gate.refusal(rest, { ...seatOf(`acct-m${k}`), rid: 'rid-heir' }, elite(3, handed, 2)), null);
  assert.equal(rest.refused, 0);
  assert.match(gate.refusal(rest, seat, elite(9, good, 0)).refused, /: spent$/, 'the newer of the two is still held');
  assert.equal(gate.refusal(rest, seat, elite(9, good, 1)), null, 'and the oldest was forgotten');
  // a verdict is kept by the grant's bytes and its signature, so a signature shown with other fields is read again
  for (let k = 0; k < SPAWN_VERDICTS_MAX + 8; k++) assert.match(gate.refusal(rest, seat, elite(3, { ...good, m: 1000 + k }, 3)).refused, /: unsigned$/);
  assert.equal(gate.refusal(rest, seat, elite(9, good, 1)), null, 'and the good grant is still the relay’s');
});

test('spawn grant: the stand frame’s grant is read whole or not at all, and the ask a seat sends carries it to the room', async () => {
  const good = await grantOf();
  assert.deepEqual(readStandGrant({ gr: good, gi: 1 }), { gr: good, i: 1 });
  assert.equal(readStandGrant({ gr: good, gi: 9 }).i, 9, 'a member past the grant is the rule’s to refuse');
  for (const bad of [null, {}, { gr: good }, { gr: good, gi: -1 }, { gr: good, gi: 1.5 }, { gr: good, gi: '1' }, { gr: { ...good, sg: undefined }, gi: 1 }, { gr: { ...good, k: 'nope' }, gi: 1 }, { gr: { ...good, n: 99 }, gi: 1 }, { gi: 1 }])
    assert.equal(readStandGrant(bad), null, JSON.stringify(bad));
  // the reader of the ask itself takes a frame with a grant as it took it without
  const frame = { t: 'stand', n: 4, m: RAT, p: [...HERE], ld: 1, z: 1, bt: 1, gr: good, gi: 1 };
  assert.deepEqual(readGsStand(frame), readGsStand({ ...frame, gr: undefined, gi: undefined }));
  // a seat's frame: the room's ask carries the grant, and a frame with a broken one carries none
  const asks = [];
  const rooms = { get: () => ({ foes: { askStand: (_seat, a) => asks.push(a) } }) };
  const seat = { ...seatOf(), close: () => assert.fail('a good frame closes nothing') };
  seatFrame(rooms, seat, JSON.stringify(frame));
  seatFrame(rooms, seat, JSON.stringify({ ...frame, n: 5, gr: { ...good, n: 99 } }));
  seatFrame(rooms, seat, JSON.stringify({ ...frame, n: 6, gr: undefined, gi: undefined }));
  assert.deepEqual(asks.map((a) => [a.n, a.grant ?? null]), [[4, { gr: good, i: 1 }], [5, null], [6, null]]);
});

test('spawn grant: a cell under on stands the relay’s elite and champion, refuses a page’s own, and a plain foe always stands', { skip: !files }, async () => {
  const { foes, lines } = await roomOf('on');
  const seat = seatOf();
  const good = await grantOf();
  const stood = await foes.askStand(seat, elite(4, good), 1000).stood;
  assert.equal(stood.entity.eliteFoe, true);
  assert.deepEqual(stood.marks, { elite: true, champion: null });
  const champ = await foes.askStand(seat, ask(5, { t: ORC, champion: 2, grant: { gr: good, i: 2 } }), 1000).stood;
  assert.deepEqual([champ.entity.champion, champ.entity.eliteFoe === true, champ.marks], ['swift', false, { elite: false, champion: 2 }]);
  // no grant, and marks the grant did not roll: refused, told `no`, and nothing stands
  assert.equal(foes.askStand(seat, elite(6, null), 1000).refused, 'no grant for its mark: none');
  assert.equal(foes.askStand(seat, elite(7, good, 0), 1000).refused, 'no grant for its mark: marks');
  assert.equal(foes.askStand(seat, ask(8, { boss: { hp: 400 } }), 1000).refused, 'no grant for its mark: none');
  assert.deepEqual(seat.sent.filter((f) => f.no).map((f) => f.n), [6, 7, 8]);
  assert.equal(foes.rest.size, 2);
  // a plain foe and a quest's foe stand with no grant, and with a grant nobody signed
  const plain = await foes.askStand(seat, ask(9), 1000).stood;
  const quest = await foes.askStand(seat, ask(10, { quest: true, grant: { gr: await grantOf({}, FORGER.sign), i: 0 } }), 1000).stood;
  assert.deepEqual([plain.entity.eliteFoe === true, quest.quest, foes.rest.size], [false, true, 4]);
  assert.match(foes.summary(seat), / refused, marked foes refused for no good grant: 2 none, 1 marks(,|$)/);
  assert.equal(lines.filter((l) => l.startsWith('spawn grant: ')).length, 2, 'once a reason');
  // the foe the member stood as dies by the server's word: its member stands no second elite
  kill(foes, seat, stood);
  assert.equal(foes.askStand(seat, elite(4, good), 60_000).refused, 'no grant for its mark: spent');
});

test('spawn grant: a cell under log stands every ask as it did and says what on would refuse; off says nothing', { skip: !files }, async () => {
  const good = await grantOf();
  const logged = await roomOf('log');
  const seat = seatOf();
  const own = await logged.foes.askStand(seat, elite(4, null), 1000).stood;
  assert.equal(own.entity.eliteFoe, true, 'the page’s own elite still stands');
  await logged.foes.askStand(seat, elite(5, good), 1000).stood;
  await logged.foes.askStand(seat, elite(6, null), 1000).stood;
  assert.deepEqual(logged.lines.filter((l) => l.startsWith('spawn grant: ')), [`spawn grant: acct-1 in ${CELL} asked for an elite of species ${RAT} on no grant: its ask carries no grant, which GS_GRANTS=on refuses`]);
  assert.match(logged.foes.summary(seat), /^0 blows, marked foes with no good grant: 2 none(,|$)/);
  assert.equal(logged.foes.rest.size, 3);
  // off, and a room made with no word of the setting: exactly as before
  for (const room of [await roomOf('off'), await roomOf(undefined), { foes: new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} }), lines: [] }]) {
    await room.foes.stand(5);
    room.foes.loot.clock = () => WALL;
    const s = seatOf();
    assert.equal((await room.foes.askStand(s, elite(4, null), 1000).stood).entity.eliteFoe, true);
    assert.equal(room.foes.spawnGrants.mode, 'off');
    assert.doesNotMatch(room.foes.summary(s), /grant/);
    assert.deepEqual(room.lines.filter((l) => l.startsWith('spawn grant: ')), []);
  }
});

test('spawn grant: a carried foe and a carried body are never asked for a grant, and a number used again for a new marked foe is', { skip: !files }, async () => {
  const store = new Map();
  const first = await roomOf('on');
  const seat = seatOf('acct-1', CELL, store);
  const good = await grantOf();
  const stood = await first.foes.askStand(seat, elite(4, good), 1000).stood;
  const fallen = await first.foes.askStand(seat, ask(5, { champion: 2, grant: { gr: good, i: 2 } }), 1000).stood;
  const rat = await first.foes.askStand(seat, ask(6), 1000).stood;
  stood.entity.health = 2;
  kill(first.foes, seat, fallen);
  assert.equal(first.foes.ledLeft(seat, true), 3);
  // the next cell: the page asks for each with no grant at all, and with one for the room it left
  const next = await roomOf('on');
  const there = seatOf('acct-1', 'world:12,28', store);
  const again = await next.foes.askStand(there, elite(4, null), 1000).stood;
  assert.deepEqual([again.entity.eliteFoe, again.entity.health], [true, 2]);
  const body = await next.foes.askStand(there, ask(5, { champion: 2, carry: true, grant: { gr: good, i: 2 } }), 1000).stood;
  assert.equal(body.dead, true);
  // a plain foe it carried, asked for as an elite, is a new foe: that one needs its grant
  assert.equal(next.foes.askStand(there, elite(6, null), 1000).refused, 'no grant for its mark: none');
  assert.equal(next.foes.askStand(there, elite(6, good), 1000).refused, 'no grant for its mark: room');
  assert.equal(rat.entity.eliteFoe === true, false);
  assert.doesNotMatch(next.foes.summary(there), /spent/);
});

test('spawn grant: a dungeon’s loose elite stands on any member of its own grant, and on none it does not', { skip: !files }, async () => {
  const { foes } = await roomOf('on', dungeonLevel(files, CEMETERY));
  const spot = foes.foes[0].ai.feet;
  const seat = { ...seatOf('acct-1', CEMETERY), shadow: { anchored: true, motor: { pos: [...spot] } } };
  const deep = await grantOf({ q: CEMETERY, k: 'loose', e: 0, c: [-1, -1, -1, -1] });
  assert.equal(foes.askStand(seat, elite(4, null, 1, { p: [...spot] }), 1000).refused, 'no grant for its mark: none');
  const stood = await foes.askStand(seat, elite(4, deep, 3, { p: [...spot] }), 1000).stood;
  assert.equal(stood.entity.eliteFoe, true);
});

test('spawn grant: a seat’s own frames in a cell: the setting reaches its room, an ungranted elite is told no, a granted one stands, and its leave line counts them', { skip: !files }, async () => {
  const lines = [];
  const rooms = new RoomTable({ placeOf: (key) => fieldLevel(files, key), log: (l) => lines.push(l) });
  const sent = [];
  let now = 1000;
  const conn = { send: (f) => sent.push(f), close: (_code, why) => assert.fail(`closed: ${why}`), open: () => true };
  const seat = seatPlayer({ rooms, conn, roomKey: CELL, who: { s: 'acct-1', n: 'Tester' }, hello: { tok: 't' }, log: (l) => lines.push(l), clock: () => now, foes: true, spawnGrants: { mode: 'on', key: RELAY.pub, wallMs: () => WALL } });
  await seat.welcomed;
  const room = rooms.get(CELL);
  await room.foes.ready;
  assert.equal(room.foes.spawnGrants.mode, 'on');
  const say = (frame) => seatFrame(rooms, seat, JSON.stringify(frame));
  say({ t: 'in', f: [[0.05, 0.5, 0, 1, 0, 0]], p: HERE });
  room.step((now += 50));
  const good = await grantOf();
  const stand = (n, more) => say({ t: 'stand', n, m: RAT, p: [HERE[0] + 2, HERE[1], HERE[2]], ld: 1, ...more });
  stand(4, { z: 1, bt: 1 });
  stand(5, { z: 1, bt: 1, gr: good, gi: 1 });
  stand(6, {});
  await new Promise((r) => setTimeout(r, 300));
  assert.deepEqual(sent.filter((f) => f.t === 'stood'), [{ t: 'stood', n: 4, no: 1 }, { t: 'stood', n: 5, i: 1 }, { t: 'stood', n: 6, i: 2 }]);
  assert.deepEqual([room.foes.rest.get(1).entity.eliteFoe, room.foes.rest.get(2).entity.eliteFoe === true], [true, false]);
  assert.deepEqual(lines.filter((l) => l.startsWith('spawn grant: ')), [`spawn grant: Tester in ${CELL} asked for an elite of species ${RAT} on no grant: its ask carries no grant, refused`]);
  seatLeave(rooms, seat, (now += 50), (l) => lines.push(l));
  assert.match(lines.find((l) => l.startsWith('left: Tester')), / refused, marked foes refused for no good grant: 1 none(,|$)/);
  // a room whose seats say nothing of the setting asks for no grant
  const plain = new RoomTable({ placeOf: (key) => fieldLevel(files, key), log: () => {} });
  const other = seatPlayer({ rooms: plain, conn, roomKey: CELL, who: { s: 'acct-2', n: 'Other' }, hello: { tok: 't' }, log: () => {}, clock: () => now, foes: true });
  await other.welcomed;
  assert.equal(plain.get(CELL).foes.spawnGrants.mode, 'off');
  seatLeave(plain, other, now, () => {});
});

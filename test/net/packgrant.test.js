// @ts-check
// A grown pack's spawn grant (src/net/grantLaw.js): how many of its members the pack had before it grew rides on the ask
// and on the signed grant, the added ones carry no mark, a large pack has a leader, and the relay mints it as asked.
import test from 'node:test';
import assert from 'node:assert/strict';
import { fakeRoom } from '../fakeRoom.mjs';
import { cellRoomOfWire, PIXEL_UNITS, parseClient } from '../../src/net/wire.js';
import {
  GRANT_CELL_CEILING,
  GRANT_CHAMPION_TRAITS,
  GRANT_GROWN_KINDS,
  GRANT_KINDS,
  GRANT_PACK_GROWTH,
  GRANT_PACK_LEADER_SIZE,
  PACK_GRANT_RELAY_MIN,
  grantBytes,
  grantMarks,
  grantMembersMost,
  grantMintGate,
  grantSizeMax,
  relaySupportsPackGrant,
  validGrant,
  validGrantAsk,
  validGrantOut,
  verifyGrant,
} from '../../src/net/grantLaw.js';
import { PACK_GROWTH, PACK_LEADER_SIZE } from '../../src/systems/packGrowth.js';
import { ROAD_PARTY_MAX } from '../../src/systems/roadEncounters.js';

const { subtle } = globalThis.crypto;
const NOW = 1_800_000_000_000;
const OWNER_RENOWN = 7;

/** A grant of `n` members, `b` of them there before the pack grew. @param {string} k @param {number} n @param {number} [b] */
function grantOf(k, n, b) {
  const grown = b === undefined ? {} : { b };
  const marks = grantMarks(58, n, OWNER_RENOWN, b);
  return {
    g: 3,
    o: 'peer-0001',
    q: 'world:25,9',
    a: 'acct-ann',
    k,
    p: [402, 151],
    m: 9,
    l: 12,
    r: OWNER_RENOWN,
    n,
    s: 58,
    ...marks,
    h: -1,
    x: NOW,
    ...grown,
  };
}

test('the copies the relay holds are the pack law’s own: a leader’s pack size and the most a pack grows', () => {
  assert.equal(GRANT_PACK_LEADER_SIZE, PACK_LEADER_SIZE);
  assert.equal(GRANT_PACK_GROWTH, PACK_GROWTH.most);
  assert.deepEqual(GRANT_GROWN_KINDS, ['enc', 'encr', 'camp', 'band']);
  assert.equal(grantMembersMost('enc'), ROAD_PARTY_MAX * PACK_GROWTH.most, 'the largest road party, doubled');
  assert.equal(grantMembersMost('camp'), GRANT_KINDS.camp.max * PACK_GROWTH.most);
  assert.equal(grantMembersMost('band'), 24, 'the elite mask stays a small integer');
  for (const kind of Object.keys(GRANT_KINDS)) {
    assert.equal(grantSizeMax(kind), GRANT_KINDS[/** @type {keyof typeof GRANT_KINDS} */ (kind)].max, kind);
    if (!GRANT_GROWN_KINDS.includes(kind)) assert.equal(grantMembersMost(kind), grantSizeMax(kind), kind);
  }
});

test('a grant is read with its ungrown count, or not at all: fewer than stand, within the kind’s own most, for a kind that grows', () => {
  for (const [kind, n, b] of /** @type {[string, number, number][]} */ ([
    ['enc', 8, 4],
    ['encr', 2, 1],
    ['camp', 16, 8],
    ['band', 24, 12],
  ])) {
    const grant = grantOf(kind, n, b);
    assert.deepEqual(validGrant(grant), grant, `${kind} ${b} grown to ${n}`);
    assert.deepEqual(
      validGrantAsk({ k: 'mint', id: 1, kind, n, b }),
      kind === 'encr' ? null : { k: 'mint', id: 1, kind, n, b },
    );
  }
  for (const [why, kind, n, b] of /** @type {[string, string, number, any][]} */ ([
    ['as many as stand', 'camp', 6, 6],
    ['more than stand', 'camp', 6, 7],
    ['none of its own', 'camp', 6, 0],
    ['past the kind’s own most', 'enc', 8, 5],
    ['past the grown most', 'enc', 9, 4],
    ['a part of one', 'camp', 6, 2.5],
    ['a word', 'camp', 6, '3'],
    ['a kind that does not grow', 'loose', 6, 3],
    ['a bounty’s pack', 'bounty', 6, 3],
  ])) {
    assert.equal(validGrant({ ...grantOf('camp', n, undefined), k: kind, b }), null, why);
    assert.equal(validGrantAsk({ k: 'mint', id: 1, kind, n, b }), null, why);
    assert.equal(grantMintGate(kind, n, undefined, 0, NOW, b).refusal, 'size', why);
  }
  assert.equal(
    validGrantAsk({ k: 'mint', id: 1, kind: 'enc', n: 8 }),
    null,
    'a pack that did not grow keeps its kind’s most',
  );
});

test('the ungrown count is signed, and a grant with none has the bytes an older relay signed', () => {
  const ungrown = grantOf('camp', 6),
    grown = grantOf('camp', 6, 3);
  assert.ok(grantBytes(ungrown).endsWith(`|${NOW}`), 'nothing after the expiry');
  assert.equal(grantBytes({ ...grown, e: ungrown.e, c: ungrown.c }), `${grantBytes(ungrown)}|3`);
});

test('the added members carry no mark, the pack’s own roll as they did, and a large pack with no mark gets one champion of its own', () => {
  let leaders = 0;
  for (let seed = 1; seed <= 600; seed++) {
    const own = grantMarks(seed, 4, OWNER_RENOWN);
    const grown = grantMarks(seed, 8, OWNER_RENOWN, 4);
    assert.ok(
      grown.c.slice(4).every((trait) => trait === -1) && grown.e < 1 << 4,
      `seed ${seed}: an added member is marked`,
    );
    const marked = own.e > 0 || own.c.some((trait) => trait >= 0);
    if (marked) {
      assert.deepEqual([grown.e, grown.c.slice(0, 4)], [own.e, own.c], `seed ${seed}: its own members’ marks moved`);
      continue;
    }
    leaders++;
    const led = grown.c.filter((trait) => trait >= 0);
    assert.ok(
      grown.e === 0 && led.length === 1 && led[0] < GRANT_CHAMPION_TRAITS,
      `seed ${seed}: ${JSON.stringify(grown)}`,
    );
    assert.deepEqual(grantMarks(seed, 8, OWNER_RENOWN, 4), grown, 'the same on every machine');
  }
  assert.ok(leaders > 300, `most packs roll no mark of their own: ${leaders}`);
  // a pack one short of the size, and a pack of the size that did not grow, get none
  let plain = 0;
  for (let seed = 1; seed <= 200; seed++) {
    const small = grantMarks(seed, PACK_LEADER_SIZE - 1, OWNER_RENOWN, 2),
      first = grantMarks(seed, 2, OWNER_RENOWN);
    assert.deepEqual([small.e, small.c.slice(0, 2)], [first.e, first.c], 'a small grown pack');
    assert.deepEqual(
      grantMarks(seed, 8, OWNER_RENOWN, 8),
      grantMarks(seed, 8, OWNER_RENOWN),
      'a pack that did not grow',
    );
    const { e, c } = grantMarks(seed, 8, OWNER_RENOWN);
    if (!e && c.every((trait) => trait === -1)) plain++;
  }
  assert.ok(plain > 0, 'eight that did not grow may stand with no leader');
});

test('every member of a grown pack counts against the cell’s ceiling, and the ask is one of the account’s', () => {
  assert.equal(grantMintGate('camp', 16, undefined, GRANT_CELL_CEILING - 16, NOW, 8).refusal, null);
  assert.equal(grantMintGate('camp', 16, undefined, GRANT_CELL_CEILING - 15, NOW, 8).refusal, 'ceiling');
  const { bucket } = grantMintGate('camp', 16, undefined, 0, NOW, 8);
  assert.equal(bucket?.tokens, GRANT_KINDS.camp.cap - 1);
});

test('a relay mints a grown pack’s grant from this release on: past the Bay as in it, signed whole', async (t) => {
  assert.deepEqual(
    [`world${PACK_GRANT_RELAY_MIN - 1}`, `world${PACK_GRANT_RELAY_MIN}`, 'world900', 'nope', undefined].map(
      relaySupportsPackGrant,
    ),
    [false, true, true, false, false],
  );
  assert.deepEqual(parseClient('{"t":"grant","k":"mint","id":1,"kind":"camp","n":10,"b":5}', { hasHello: true }), {
    t: 'grant',
    k: 'mint',
    id: 1,
    kind: 'camp',
    n: 10,
    b: 5,
  });
  t.mock.method(Date, 'now', () => NOW);
  const keys = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  const privateKey = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', keys.privateKey))).toString('base64');
  for (const [px, py] of [
    [402, 151],
    [2300, 1200],
  ]) {
    const pose = { x: px * PIXEL_UNITS + 100, y: 60, z: (499 - py) * PIXEL_UNITS + 100, yaw: 0, pitch: 0 };
    const relay = fakeRoom(cellRoomOfWire(pose.x, pose.z), { now: () => NOW });
    relay.env.GATE_SIGNING_KEY = privateKey;
    t.after(() => relay.room._grantFlush());
    const socket = relay.connect();
    await relay.hello(socket, 'peer-0001', pose, { lv: OWNER_RENOWN, charLevel: 34 });
    await relay.raw(socket, JSON.stringify({ t: 'grant', k: 'mint', id: 5, kind: 'camp', n: 10, b: 5 }));
    const answer = validGrantOut(socket.sent.find((/** @type {any} */ message) => message.t === 'grant'));
    assert.equal(answer?.k, 'ok', `${px},${py}`);
    const grant = /** @type {any} */ (answer).gr;
    assert.deepEqual([grant.k, grant.n, grant.b, grant.p], ['camp', 10, 5, [px, py]]);
    assert.deepEqual(
      { e: grant.e, c: grant.c },
      grantMarks(grant.s, 10, OWNER_RENOWN, 5),
      'its marks the seed’s, five of them its own',
    );
    assert.equal(await verifyGrant(grant, keys.publicKey, { subtle }), true);
    assert.equal(await verifyGrant({ ...grant, b: 4 }, keys.publicKey, { subtle }), false, 'the ungrown count moved');
  }
});

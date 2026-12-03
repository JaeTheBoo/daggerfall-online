// The grant a foe stands on, shown with the page's ask that the game server hold it (scenes/gsLedHost.js `stand`,
// net/standGrant.js ledGrant). The grants' host puts the relay's signed grant on each foe it stands and signs it
// again in place, so the ask carries the newest one. These run the real led host and the real grants' host over a
// pool of plain data, with the socket's frames kept.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsLedHost, ledNumberOf, LED_ASK_AGAIN_MS } from '../../src/scenes/gsLedHost.js';
import { createGrantHost } from '../../src/scenes/grantHost.js';
import { ledGrant, readStandGrant } from '../../src/net/standGrant.js';
import { signGrant, wireGrant, validGrant, grantRenewed, GRANT_TTL_MS } from '../../src/net/grantLaw.js';
import { readGsStand } from '../../src/net/gsWire.js';
import { createSpawnGate } from '../../game-server/src/spawnGrant.js';

const ROOM = 'world:12,27';
const ME = 'mac-0001';
const WALL = 1_700_000_000_000;
const { subtle } = globalThis.crypto;
const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
const PUB = Buffer.from(await subtle.exportKey('raw', pair.publicKey)).toString('base64url');
const signed = async (gr) => ({ ...gr, sg: await signGrant(gr, pair.privateKey, { subtle }) });
/** The relay's grant for four members of mine in the cell: the second an elite. */
const grantOf = (over = {}) => signed({ g: 7, o: ME, q: ROOM, a: 'acct-1', k: 'band', p: [12, 27], m: 5, l: 5, r: 10, n: 4, s: 0xbeef, e: 0b0010, c: [-1, -1, 2, -1], h: -1, x: WALL + GRANT_TTL_MS, ...over });

/** A cell the server holds foes in, the led host over it and the frames it sent. */
function served(t) {
  const sent = [];
  const clock = { now: 0 };
  const host = createGsLedHost({ mode: 'exterior' }, { send: (f) => sent.push(f) > 0, selfId: () => ME, frameOf: () => ({ at: [0, 0, 0] }), now: () => clock.now, log: () => {} });
  t.after(() => host.stop());
  host.welcome(true, ROOM);
  const pool = { numberOf: ledNumberOf, wild: () => false };
  return { sent, host, pool, clock, stands: () => sent.filter((f) => f.t === 'stand') };
}
const foe = (seq, entity = {}) => ({ seq, mobileType: 0, gender: 'male', entity, ai: { feet: [seq, 0, 5], yaw: 0 }, puppet: null, dead: false, companion: null });
/** The grants' host with no session: it stands a member on a foe as it does for a pool. */
const grants = () => createGrantHost({ session: () => null });

test('gs led grant: a foe’s ask carries the grant it stands on and its member, in the grant’s wire form, and a foe with none carries nothing', async (t) => {
  const S = served(t);
  const gr = await grantOf();
  const elite = foe(4, { eliteFoe: true, bossTraits: ['warded'] });
  grants().stood({ ...gr, _members: 0 }, 1, elite);
  assert.equal(S.host.door.stand(elite, S.pool), true);
  const [frame] = S.stands();
  assert.deepEqual([frame.n, frame.z, frame.gi], [ledNumberOf(elite), 1, 1]);
  assert.deepEqual(frame.gr, wireGrant(gr), 'the grant’s own fields alone: none of the host’s bookkeeping');
  assert.deepEqual(Object.keys(frame.gr).sort(), Object.keys(gr).sort());
  // the frame is one the server's readers take: the ask as it was, and the grant whole
  const wire = JSON.parse(JSON.stringify(frame));
  assert.deepEqual(readGsStand(wire), readGsStand({ ...wire, gr: undefined, gi: undefined }));
  assert.deepEqual(readStandGrant(wire), { gr: validGrant(gr), i: 1 });
  // a plain foe on a grant shows it too: what needs one is the server's to say
  const rat = foe(5);
  grants().stood({ ...gr, _members: 0 }, 0, rat);
  S.host.door.stand(rat, S.pool);
  assert.deepEqual([S.stands()[1].gi, S.stands()[1].gr.sg], [0, gr.sg]);
  // no grant came for this one: its ask is as it always was
  const bare = foe(6, { eliteFoe: true });
  S.host.door.stand(bare, S.pool);
  assert.deepEqual(['gr' in S.stands()[2], 'gi' in S.stands()[2], S.stands()[2].z], [false, false, 1]);
});

test('gs led grant: a grant with no signature, one its relay gave up and a foe with no member show nothing', async () => {
  const gr = await grantOf();
  assert.deepEqual(ledGrant({ _grant: gr, _grantI: 2 }), { gr: wireGrant(gr), gi: 2 });
  assert.deepEqual(ledGrant({ _grant: gr, _grantI: 0 }).gi, 0);
  const { sg: _sg, ...unsigned } = gr;
  for (const f of [null, {}, { _grant: null, _grantI: 1 }, { _grant: unsigned, _grantI: 1 }, { _grant: { ...gr, _dead: true }, _grantI: 1 }, { _grant: gr }, { _grant: gr, _grantI: -1 }, { _grant: gr, _grantI: 1.5 }, { _grant: gr, _grantI: '1' }])
    assert.deepEqual(ledGrant(f), {}, JSON.stringify(f));
  // the grants' host ends a foe's member when it leaves the pool: it shows nothing after
  const f = foe(4);
  const host = grants();
  host.stood({ ...gr, _members: 0 }, 1, f);
  assert.equal(ledGrant(f).gi, 1);
  host.ended(f);
  assert.deepEqual(ledGrant(f), {});
});

test('gs led grant: a grant signed again in place is the one a later ask shows, and the server takes the ask’s marks on it', async (t) => {
  const S = served(t);
  const gr = { ...(await grantOf()), _members: 0 };
  const elite = foe(4, { eliteFoe: true, bossTraits: ['warded'] });
  grants().stood(gr, 1, elite);
  S.host.door.stand(elite, S.pool);
  // the server refused it; meanwhile the grants' host renewed the grant, as its clock does: the same object, signed again
  assert.equal(S.host.stood({ t: 'stood', n: S.stands()[0].n, no: 1 }), true);
  const later = await signed(grantRenewed(validGrant(gr), WALL + 60_000));
  Object.assign(gr, { x: later.x, sg: later.sg });
  S.clock.now = LED_ASK_AGAIN_MS;
  assert.equal(S.host.door.stand(elite, S.pool), true);
  const again = S.stands()[1];
  assert.deepEqual([again.gr.x, again.gr.sg, again.gr.sg === S.stands()[0].gr.sg], [later.x, later.sg, false]);
  // the game server's gate reads both asks off the wire: each is the relay's own, and the member's elite stands
  const gate = createSpawnGate({ mode: 'on', key: PUB, wallMs: () => WALL });
  const seat = { account: 'acct-1', rid: ME, roomKey: ROOM, name: 'me' };
  const rest = { refused: 0, room: { key: ROOM } };
  for (const frame of S.stands()) {
    const wire = JSON.parse(JSON.stringify(frame));
    const ask = { ...readGsStand(wire), grant: readStandGrant(wire) };
    assert.equal(gate.refusal(rest, seat, ask), null);
  }
  // a foe crowned after its ask is asked for again as a leader, and still shows the grant it first stood on
  const raider = foe(9);
  const loose = { ...(await grantOf({ k: 'loose', e: 0, c: [-1, -1, -1, -1], s: 9 })), _members: 0 };
  grants().stood(loose, 3, raider);
  S.host.door.stand(raider, S.pool);
  S.host.stood({ t: 'stood', n: ledNumberOf(raider), no: 1 });
  Object.assign(raider.entity, { eliteFoe: true, bossTraits: ['warded', 'frostproof'], raidLeader: { name: 'the leader' } });
  S.clock.now = LED_ASK_AGAIN_MS * 4;
  assert.equal(S.host.door.stand(raider, S.pool), true);
  const crowned = JSON.parse(JSON.stringify(S.stands().at(-1)));
  assert.deepEqual([crowned.rl, crowned.z, crowned.gi, crowned.gr.k], [1, 1, 3, 'loose']);
  assert.equal(gate.refusal(rest, seat, { ...readGsStand(crowned), grant: readStandGrant(crowned) }), null);
  assert.equal(rest.refused, 0);
});

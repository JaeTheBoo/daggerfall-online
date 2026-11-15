// Under GS_GRANTS=on the game server holds a marked foe only on its relay's grant (net/standGrant.js). These drive
// the page's own stand (scenes/exteriorFoes.js spawnFoe) over a fake relay that signs real grants, and read each
// stand's ask as the game server reads it: a stand whose grant never came carries no mark of the page's own, and a
// fallen star's master asks the kind whose marks the server believes.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createExteriorFoes } from '../../src/scenes/exteriorFoes.js';
import { createGrantHost } from '../../src/scenes/grantHost.js';
import { signGrant, grantMarksFor, grantKindOf, GRANT_TTL_MS } from '../../src/net/grantLaw.js';
import { ledGrant, readStandGrant } from '../../src/net/standGrant.js';
import { ledMarks } from '../../src/scenes/gsLedHost.js';
import { readGsStand } from '../../src/net/gsWire.js';
import { createSpawnGate } from '../../game-server/src/spawnGrant.js';
import { createGsLedHost, ledNumberOf } from '../../src/scenes/gsLedHost.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { LOOT_RARITY_KEY } from '../../src/systems/loot/lootRarity.js';
import { rollStreetChampion, championTraitFor, _resetStreetChampionsForTests } from '../../src/systems/champions.js';

const { subtle } = globalThis.crypto;
function craftCfg() {
  const b = new Uint8Array(74);
  const v = new DataView(b.buffer);
  b[10] = 0x08;
  v.setUint16(52, 4, true);
  [40, 50, 50, 85, 50, 50, 90, 55].forEach((a, i) => v.setUint16(58 + i * 2, a, true));
  return b;
}
function craftMonsterBsa(records) {
  const NAME_FIELD = 14, ENTRY = 18;
  const out = new Uint8Array(4 + records.reduce((a, [, b]) => a + b.length, 0) + ENTRY * records.length);
  const v = new DataView(out.buffer);
  v.setInt16(0, records.length, true);
  v.setUint16(2, 0x0100, true);
  let pos = 4;
  for (const [, bytes] of records) { out.set(bytes, pos); pos += bytes.length; }
  for (const [name, bytes] of records) { for (let i = 0; i < name.length; i++) out[pos + i] = name.charCodeAt(i); v.setInt32(pos + NAME_FIELD, bytes.length, true); pos += ENTRY; }
  return out;
}
const bsa = craftMonsterBsa(Array.from({ length: 43 }, (_, i) => [`ENEMY${String(i).padStart(3, '0')}.CFG`, craftCfg()]));
const stubTex = { getSize: () => ({ width: 64, height: 100 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 8, getFrameCount: () => 1 };
const settle = async (n = 8) => { for (let i = 0; i < n; i++) await new Promise((r) => setTimeout(r, 0)); };
const CELL = 'world:3,12', OWNER = 'aaa-0001';
/** An orc: a kind that may stand as an elite. */
const ORC = 7;

/** A relay that signs each mint with the test's key, or (`silent`) answers none. */
async function relay() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const clock = 1_800_000_000_000;
  let n = 100;
  const s = { id: OWNER, room: CELL, status: 'open', grantMode: 'measure', asks: [], host: null, silent: false, late: 0, sendGrant(ask) { s.asks.push(ask); void reply(ask); return true; } };
  async function reply(ask) {
    if (s.silent || ask.k !== 'mint') return;
    // `late`: the next answer comes after this many milliseconds, past a stand's wait
    const late = s.late;
    s.late = 0;
    if (late > 0) await new Promise((r) => setTimeout(r, late));
    const seed = (n * 2654435761) >>> 0;
    const gr = { g: ++n, o: OWNER, q: CELL, a: `acct-${OWNER}`, k: ask.kind, p: [3, 12], m: 9, l: 9, r: 7, n: ask.n, s: seed, ...grantMarksFor(ask.kind, seed, ask.n, 7), h: -1, x: clock + GRANT_TTL_MS };
    await settle(1);
    s.host?.answer({ k: 'ok', id: ask.id, gr: { ...gr, sg: await signGrant(gr, kp.privateKey, { subtle }) } });
  }
  const host = createGrantHost({ session: () => s, climateAt: () => 231, now: () => clock, fetchKey: async () => kp.publicKey, wait: 150 });
  s.host = host;
  const pool = createExteriorFoes({
    renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch: () => {}, textures: new Map() },
    collider: { raycast: () => Infinity, heightAt: () => 0, raycastHit: () => ({ dist: Infinity, normal: null }), sphereOverlaps: () => false, capsuleCast: () => ({ dist: Infinity, key: null }), sphereCast: () => ({ dist: Infinity, key: null }), move: (feet, m) => [feet[0] + m[0], feet[1] + m[1], feet[2] + m[2]] },
    fetchBytes: async (name) => { if (name === 'MONSTER.BSA') return bsa; throw new Error(`no ${name} in this pin`); },
    getTexture: async () => stubTex, uploadRecordFrame: () => {},
    currentMinute: () => 0, currentPixelKey: () => '3,12', inLocation: () => false,
    playerEntity: { level: 9, reflexes: 2, health: 50, maxHealth: 50, skills: new Array(40).fill(20), skillUses: new Array(40).fill(0), items: [], activeEffects: [], stats: { strength: 50, agility: 50, luck: 50, speed: 50, endurance: 50 }, armorValues: new Array(7).fill(100) },
    audio: null, onPlayerHurt: () => {}, rolls: () => 0.01, rand: () => 0.01,
  });
  pool.setNet({ room: () => CELL, selfId: () => OWNER, peers: () => [], now: () => 0, staleMs: 0, onPeerHit: () => true, toWire: (f) => [f[0], f[1], f[2]], toScene: (w) => [w[0], w[1], w[2]], grants: host });
  const key = /** @type {string} */ ((await subtle.exportKey('jwk', kp.publicKey)).x);
  const gate = createSpawnGate({ mode: 'on', key, wallMs: () => clock });
  const sign = async (/** @type {any} */ gr) => ({ ...gr, sg: await signGrant(gr, kp.privateKey, { subtle }) });
  return { s, pool, gate, host, sign, clock };
}

/** The led host over the relay's cell, the frames it sent, and the server's word on each stand it asked. */
function led(t, R) {
  const sent = [];
  const host = createGsLedHost({ mode: 'exterior' }, { send: (f) => sent.push(f) > 0, selfId: () => OWNER, frameOf: () => ({ at: [0, 0, 0] }), now: () => 0, log: () => {} });
  t.after(() => host.stop());
  host.welcome(true, CELL);
  const judged = (frame) => {
    const wire = JSON.parse(JSON.stringify(frame));
    const ask = readGsStand(wire);
    const grant = readStandGrant(wire);
    if (grant) ask.grant = grant;
    return R.gate.refusal({ room: { key: CELL }, refused: 0 }, { account: `acct-${OWNER}`, rid: OWNER, name: 'Owner', roomKey: CELL }, ask)?.refused ?? null;
  };
  return { host, pool: { numberOf: ledNumberOf, wild: () => false }, stands: () => sent.filter((f) => f.t === 'stand'), judged };
}
const until = async (ok, ms = 2000) => {
  for (const end = Date.now() + ms; !ok() && Date.now() < end; ) await new Promise((r) => setTimeout(r, 5));
  return ok();
};

let asked = 0;
/** The game server's word on a foe's stand under GS_GRANTS=on: the ask its page sends, read and judged as the server
 *  reads it. Null where it holds the foe, else why not. */
function serverSays(R, f) {
  const frame = { t: 'stand', n: ++asked, m: f.mobileType, p: [0, 0, 0], ...ledMarks(f), ...ledGrant(f) };
  const ask = readGsStand(frame);
  const grant = readStandGrant(frame);
  if (grant) ask.grant = grant;
  const why = R.gate.refusal({ room: { key: CELL }, refused: 0 }, { account: `acct-${OWNER}`, rid: OWNER, name: 'Owner', roomKey: CELL }, ask);
  return why?.refused ?? null;
}

test('settings, grants: a street foe whose grant never came stands with no elite or champion of the page’s own roll, so the game server holds it', async (t) => {
  const R = await relay();
  R.s.silent = true;
  const random = Math.random;
  t.after(() => { Math.random = random; });
  // the loot ladder on, as it is online, and feet where the street's seeded roll would make a champion
  setPref(LOOT_RARITY_KEY, true);
  t.after(() => setPref(LOOT_RARITY_KEY, false));
  let x = 100;
  for (_resetStreetChampionsForTests(); rollStreetChampion([x, 0, 100], ORC) == null && x < 100_000; _resetStreetChampionsForTests()) x++;
  const trait = (_resetStreetChampionsForTests(), rollStreetChampion([x, 0, 100], ORC));
  _resetStreetChampionsForTests();
  Math.random = () => 0.001;
  const f = await R.pool.spawnFoe(ORC, [x, 0, 100], {});
  Math.random = random;
  assert.ok(f, 'it stands while the relay measures');
  assert.ok(championTraitFor(f.entity, trait), 'its own roll would have made it a champion (guard)');
  assert.deepEqual(R.s.asks.filter((a) => a.k === 'mint').map((a) => [a.kind, a.n]), [['band', 1], ['band', 1]], 'its grant was asked, and asked again when none came');
  assert.deepEqual([f._grant ?? null, !!f.entity.eliteFoe, f.entity.champion ?? null], [null, false, null], 'no grant, so no mark of its own');
  assert.equal(serverSays(R, f), null, 'held under GS_GRANTS=on');
});

test('settings, grants: a fallen star’s master asks `kept` and stands as the elite it is on that grant; a `star` grant would be refused for its marks', async () => {
  const R = await relay();
  // the master as the star's host stands it: an elite of its caller's word, on a relay that mints the star's kind
  assert.equal(grantKindOf({ kept: true, site: 'm', placed: true }), 'kept');
  const master = await R.pool.spawnFoe(ORC, [100, 0, 100], { placed: true, site: { key: 'm' }, transient: true, eliteFoe: true, eventFoe: true });
  assert.ok(master?._grant, 'it stood on a grant');
  assert.deepEqual([master._grant.k, master.entity.eliteFoe], ['kept', true]);
  assert.equal(serverSays(R, master), null, 'held under GS_GRANTS=on');
  // the same master on a `star` grant, whose member the seed rolled plain, as the star's host asked before
  let plain = 0;
  for (let k = 0; k < 6; k++) {
    const star = await R.pool.spawnFoe(ORC, [101 + k, 0, 100], { placed: true, site: { key: 'm' }, transient: true, eliteFoe: true, eventFoe: true, grantKind: 'star' });
    assert.equal(star._grant.k, 'star');
    if (((star._grant.e >>> star._grantI) & 1) === 1) continue;
    plain++;
    assert.equal(serverSays(R, star), 'no grant for its mark: marks', 'refused: the grant rolled it plain');
  }
  assert.ok(plain > 0, 'a star grant rolled a plain member (guard)');
});

test('settings, grants: an elite its caller made, as a searched grave’s, whose grant came too late is owed it: its page asks the server for it only once the grant came, and the server holds it', async (t) => {
  const R = await relay();
  const L = led(t, R);
  R.s.late = 400;
  const f = await R.pool.spawnFoe(ORC, [100, 0, 100], { eliteFoe: true });
  assert.deepEqual([f.entity.eliteFoe, f._grant ?? null, f._grantDue], [true, null, true], 'it stood an elite with no grant, which it is owed');
  assert.equal(L.host.door.stand(f, L.pool), false, 'not asked for while its grant is owed');
  assert.ok(await until(() => f._grant), 'its member came');
  assert.deepEqual(R.s.asks.filter((a) => a.k === 'mint').map((a) => a.kind), ['kept', 'kept'], 'asked again as the stand it is');
  assert.equal(L.host.door.stand(f, L.pool), true);
  assert.equal(L.judged(L.stands()[0]), null, 'held under GS_GRANTS=on');
});

test('settings, grants: a marked foe taken over from a player who left waits for its grant and asks one anew at once, so the server never refuses it, and the handed grant that comes after is not laid on it', async (t) => {
  const R = await relay();
  const L = led(t, R);
  const THEM = 'zzz-0009';
  const theirs = await R.sign({ g: 9, o: THEM, q: CELL, a: 'acct-zzz', k: 'band', p: [3, 12], m: 9, l: 9, r: 7, n: 1, s: 0xfeed, e: 1, c: [-1], h: -1, x: R.clock + GRANT_TTL_MS });
  R.host.heard(THEM, [theirs]);
  assert.equal(await R.host.check(THEM, CELL, { i: 4, t: ORC, z: 1, gr: [9, 0] }), null, 'its first owner’s grant read (guard)');
  const f = await R.pool.spawnFoe(ORC, [100, 0, 100], { puppet: THEM, seq: 4 });
  f.entity.eliteFoe = true;
  R.host.adopted(THEM, f, 4);
  f.puppet = null;
  assert.equal(f._grantDue, true, 'its grant is owed');
  assert.equal(L.host.door.stand(f, L.pool), false, 'and it is not asked for meanwhile');
  assert.ok(await until(() => f._grant), 'one came');
  assert.deepEqual(R.s.asks.filter((a) => a.k === 'mint').map((a) => a.kind), ['kept']);
  assert.equal(L.host.door.stand(f, L.pool), true);
  assert.equal(L.judged(L.stands()[0]), null, 'held under GS_GRANTS=on');
  // the handed grant comes after: the foe keeps the one it stands on
  const mine = f._grant;
  R.host.answer({ k: 'heir', gr: await R.sign({ ...theirs, sg: undefined, o: OWNER, h: 0 }) });
  assert.equal(f._grant, mine);
});

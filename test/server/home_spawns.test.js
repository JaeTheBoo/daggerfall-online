// A character's own gathering nodes as its home keeps them (server/src/homeSpawns.js) against a real home and the
// real vault: the road's stand rolls the pixels in reach, the page hears the rolls in sight with their seeds, a page
// asks its rolls again at a boot and at the day's turn, and a voucher is signed only for a roll the page still sees.
// A home that slept wakes with its ledger. In the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSeed, spawnVoucherTrue, spawnWindowOf } from '../../src/net/realm/spawnLaw.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { Character } from '../../server/src/characterHome.js';
import { GATHERING_SLOT_BY_NAME, GATHERING_TOOL } from '../../src/characters/gatheringSlots.js';
import { createForagingItem } from '../../src/systems/foraging/foragingInstall.js';
import { SPAWNS_KEY, ledgerFromRecord, ledgerRecord } from '../../server/src/homeSpawns.js';
import { standHome, skew, fakeSocket, fakeState } from '../homeHarness.mjs';

/** One internal ask of the character's home, as the road makes it: the response itself. @param {any} H @param {any} m */
const askRaw = (H, m) =>
  H.env.CHARACTERS.get(H.a.character).fetch(
    new Request(`https://home/char/${H.a.character}`, { method: 'POST', headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: H.env.VAULT_KEY }, body: JSON.stringify(m) }),
  );
/** One internal ask's answer. @param {any} H @param {any} m */
const ask = async (H, m) => (await askRaw(H, m)).json();

for (const [where, x, y] of /** @type {const} */ ([['in the Bay', 412, 188], ['past the Bay', -120, 640]])) {
  test(`home spawns ${where}: the road's stand rolls the 3 x 3, the page hears each roll in sight with its seed, and a stand that changes nothing tells nothing (mutants: home spawns)`, async () => {
    const H = await standHome(null);
    const ci = H.a.character;
    assert.deepEqual(await ask(H, { t: 'stand', at: [x, y] }), { ok: true, made: 9 });
    const frame = H.ws.last('spawns');
    assert.deepEqual(frame.at, [x, y]);
    assert.equal(frame.r.length, 9);
    const { d, w } = spawnWindowOf(Date.now());
    for (const [rx, ry, rd, rw, seed] of frame.r) {
      assert.ok(Math.abs(rx - x) <= 1 && Math.abs(ry - y) <= 1 && rd === d && rw === w);
      assert.equal(seed, await spawnSeed(H.env.VAULT_KEY, ci, rx, ry, rd, rw), 'the seed the service works out too');
    }
    const told = H.ws.all('spawns').length;
    assert.deepEqual(await ask(H, { t: 'stand', at: [x, y] }), { ok: true, made: 0 });
    assert.equal(H.ws.all('spawns').length, told, 'the same rolls in sight: nothing told');
    assert.deepEqual(await ask(H, { t: 'stand', at: [x + 1, y] }), { ok: true, made: 3 });
    assert.equal(H.ws.last('spawns').r.length, 12, 'the column left behind is still in sight');
    for (const bad of [{ t: 'stand' }, { t: 'stand', at: [x] }, { t: 'stand', at: [x, 1e6] }, { t: 'stand', at: `${x},${y}` }])
      assert.equal((await askRaw(H, bad)).status, 400, JSON.stringify(bad));
  });

  test(`home spawns ${where}: a voucher is signed for a roll the page sees, for its account and character, and refused for any other (mutants: home voucher)`, async () => {
    const H = await standHome(null);
    await ask(H, { t: 'stand', at: [x, y] });
    const [rx, ry, d, w] = H.ws.last('spawns').r[0];
    await H.send({ t: 'vouch', q: 7, x: rx, y: ry, d, w });
    const vouched = H.ws.last('vouched');
    assert.equal(vouched.q, 7);
    const parts = await spawnVoucherTrue(H.env.VAULT_KEY, H.home.held.player, H.a.character, vouched.v);
    assert.ok(parts, 'the service reads the home\'s signature');
    assert.deepEqual([parts.x, parts.y, parts.d, parts.w], [rx, ry, d, w]);
    assert.ok(Math.abs(parts.t - Date.now() / 1000) < 5, 'signed now');
    await H.send({ t: 'vouch', q: 8, x: x + 5, y, d, w });
    assert.deepEqual(H.ws.last('vouched'), { t: 'vouched', q: 8, why: 'gone' }, 'a pixel the home never rolled');
    await H.send({ t: 'vouch', q: 9, x: rx, y: ry, d, w: (w + 1) % 48 });
    assert.deepEqual(H.ws.last('vouched'), { t: 'vouched', q: 9, why: 'gone' }, 'another half hour of a pixel it rolled');
    await H.send({ t: 'vouch', q: 10, x: rx, y: ry, d, w: 48 });
    assert.deepEqual(H.ws.last('vouched'), { t: 'vouched', q: 10, why: 'shape' });
    // the character walks three pixels on: the roll it asked of is out of sight, and vouched no more
    await ask(H, { t: 'stand', at: [x + 3, y] });
    await H.send({ t: 'vouch', q: 11, x: x - 1, y, d, w });
    assert.deepEqual(H.ws.last('vouched'), { t: 'vouched', q: 11, why: 'gone' }, 'out of sight');
    const stranger = fakeSocket(H.state, H.a.character);
    await H.home.webSocketMessage(stranger, JSON.stringify({ t: 'vouch', q: 12, x: x + 3, y, d, w }));
    assert.deepEqual(stranger.last('vouched'), { t: 'vouched', q: 12, why: 'hello' }, 'a socket that said no hello');
  });

  test(`home spawns ${where}: a roll keeps the Rare spawns of the pick equipped when it was made, on its frame, its voucher and its kept ledger`, async () => {
    const pick = { ...createForagingItem(GATHERING_TOOL.PickAxe), rarity: 'magic', affixes: [{ id: 'toolSpawns', value: 10 }], equipSlot: GATHERING_SLOT_BY_NAME.GatheringPick };
    const H = await standHome(null, { items: [pick] });
    await ask(H, { t: 'stand', at: [x, y] });
    const rolls = H.ws.last('spawns').r;
    assert.deepEqual(rolls.map((/** @type {number[]} */ roll) => roll.slice(5)), Array(9).fill([0, 10, 0]));
    const [rx, ry, d, w] = rolls[0];
    await wake(H).webSocketMessage(H.ws, JSON.stringify({ t: 'vouch', q: 1, x: rx, y: ry, d, w }));
    const told = await spawnVoucherTrue(H.env.VAULT_KEY, H.home.held.player, H.a.character, H.ws.last('vouched').v);
    assert.deepEqual(told?.s, [0, 10, 0]);
  });

  test(`home spawns ${where}: a home that slept wakes with its ledger: it signs a voucher for a roll its page still shows, and hears the road's stand before any page frame (mutants: home wake)`, async () => {
    const H = await standHome(null);
    await ask(H, { t: 'stand', at: [x, y] });
    const [rx, ry, d, w] = H.ws.last('spawns').r[0];
    const woken = wake(H);
    await woken.webSocketMessage(H.ws, JSON.stringify({ t: 'vouch', q: 1, x: rx, y: ry, d, w }));
    const vouched = H.ws.last('vouched');
    assert.equal(typeof vouched.v, 'string', JSON.stringify(vouched));
    const parts = await spawnVoucherTrue(H.env.VAULT_KEY, H.home.held.player, H.a.character, vouched.v);
    assert.deepEqual([parts?.x, parts?.y, parts?.d, parts?.w], [rx, ry, d, w]);
    // asleep again, then the road's stand first: the held character is read, and the kept ledger rolls one new column
    wake(H);
    assert.deepEqual(await ask(H, { t: 'stand', at: [x + 1, y] }), { ok: true, made: 3 }, 'the kept rolls, not a new 3 x 3');
    assert.equal(H.ws.last('spawns').r.length, 12);
  });
}

/**
 * The home asleep and woken, as the relay lets a quiet one: a new instance over the same storage, the page's socket
 * and its attachment kept. The road's asks go to the new instance from now on. @param {any} H
 */
function wake(H) {
  const state = fakeState(H.state.store);
  state.sockets.push(H.ws);
  const woken = new Character(state, H.env);
  H.homes.set(H.a.character, woken);
  return woken;
}

test('home spawns: a ledger record out of shape starts a new ledger, and a roll out of shape is left out (mutants: home wake)', async () => {
  assert.equal(ledgerFromRecord(null), null);
  assert.equal(ledgerFromRecord({ at: [1, 2], budget: 9, filled: 0, rolls: 'none' }), null);
  assert.equal(ledgerFromRecord({ at: [1, 2], budget: 99, filled: 0, rolls: [] }), null, 'a budget past the most');
  const good = { x: -120, y: 640, d: 20000, w: 3, made: 5 };
  const ledger = ledgerFromRecord({ at: [-120, 640], budget: 4, filled: 7, rolls: [good, { x: 1e6, y: 0, d: 1, w: 1, made: 0 }, { x: 3, y: 4, d: 1, w: 48, made: 0 }] });
  assert.deepEqual([...(ledger?.rolls.values() ?? [])], [good]);
  assert.deepEqual(ledgerRecord(/** @type {any} */ (ledger)), { at: [-120, 640], budget: 4, filled: 7, rolls: [good] });
  const H = await standHome(null);
  H.state.store.set(SPAWNS_KEY, { rolls: 'damaged' });
  wake(H);
  assert.deepEqual(await ask(H, { t: 'stand', at: [412, 188] }), { ok: true, made: 9 });
});

test('home spawns: a page asks its rolls at a boot and hears them alone; at the day\'s turn its ask rolls the lapsed pixels anew (mutants: the page\'s ask)', async () => {
  const H = await standHome(null);
  await H.send({ t: 'spawn' });
  assert.deepEqual(H.ws.last('spawns'), { t: 'spawns', at: null, r: [] }, 'nothing stood yet: nothing in sight');
  await ask(H, { t: 'stand', at: [300, 200] });
  const before = H.ws.last('spawns').r;
  const count = H.ws.all('spawns').length;
  await H.send({ t: 'spawn' });
  assert.equal(H.ws.all('spawns').length, count + 1, 'answered, though nothing changed');
  assert.deepEqual(H.ws.last('spawns').r, before);
  const msToTurn = 86_400_000 - (Date.now() % 86_400_000);
  skew.ms += msToTurn + 60_000;
  await H.send({ t: 'spawn' });
  const after = H.ws.last('spawns').r;
  assert.equal(after.length, 9);
  assert.ok(after.every(([, , d, w]) => d === before[0][2] + 1 && w === 0), 'each pixel rolled on the new day');
  // the ask's new rolls are kept too: a home asleep after it still vouches for them
  const [rx, ry, d, w] = after[0];
  await wake(H).webSocketMessage(H.ws, JSON.stringify({ t: 'vouch', q: 2, x: rx, y: ry, d, w }));
  assert.equal(typeof H.ws.last('vouched').v, 'string', JSON.stringify(H.ws.last('vouched')));
});

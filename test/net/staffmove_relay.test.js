// A staff act on a character in play at the relay (server/src/staffMove.js, server/src/homeServiceMove.js): the law
// door takes a service move order signed by the account service and hands it to the character's home, never the hub,
// and the home lets an older checkout of its own player's character go, sending its page to the title screen. A
// forged order, one for another player, one the held save stands past, and homes switched off move nothing. The last
// test runs a staff Hold through the service, the relay's door and a real home (test/homeHarness.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import relay from '../../server/src/index.js';
import { standHome } from '../homeHarness.mjs';
import { mintServiceMoveOrder } from '../../src/net/identityToken.js';
import { SAFE_LAW_PATH } from '../../src/net/wire.js';
import { HOME_CLOSE } from '../../src/net/realm/charHome.js';
import { signingKey } from '../../server-account/src/signing.js';
import { STAFF_GAME_DOOR_PATH } from '../../server-account/src/staffGameDoor.js';
import { STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { applyRarity } from '../../src/systems/loot/lootRarity.js';
import { seeded } from '../honestItems.mjs';

const { subtle } = globalThis.crypto;
const nowSeconds = () => Math.floor(Date.now() / 1000);
/** The hub, which a service move must never wake. */
const quietHub = (woken) => ({
  idFromName: (name) => name,
  get: () => ({
    fetch: async () => {
      woken.push(true);
      return new Response(JSON.stringify({ ok: true }), { status: 200 });
    },
  }),
});

/** A home holding one character, and the relay's door before it, beside the service that signs the orders. */
async function standRelay(save = {}) {
  const stood = await standHome(null, save);
  const woken = [];
  const relayEnv = { ...stood.env, ROOMS: quietHub(woken) };
  const post = async (order, env = relayEnv) => {
    const response = await relay.fetch(new Request(`https://relay.example${SAFE_LAW_PATH}`, { method: 'POST', body: JSON.stringify({ order }) }), env);
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  const key = await signingKey(stood.S.env, subtle);
  const order = (claims, signWith = key) => mintServiceMoveOrder(claims, signWith, { subtle, nowS: nowSeconds() });
  return { ...stood, relayEnv, woken, post, key, order };
}

test("the law door hands a service move to its character's home, which lets its player's older checkout go", async () => {
  const stood = await standRelay();
  const { home, ws, a } = stood;
  const heldSeq = home.held.seq;
  const forger = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const forged = await stood.post(await stood.order({ s: a.id, ci: a.character, sq: heldSeq + 1 }, forger.privateKey));
  assert.equal(forged.status, 403, 'a forged order is refused at the door');
  const stale = await stood.post(await stood.order({ s: a.id, ci: a.character, sq: heldSeq }));
  assert.deepEqual([stale.status, stale.body], [200, { ok: true, live: false }], 'the held save stands at the order: a join after the act');
  const stranger = await stood.post(await stood.order({ s: 'p0000000000000000', ci: a.character, sq: heldSeq + 1 }));
  assert.deepEqual(stranger.body, { ok: true, live: false }, "another player's order moves nothing");
  assert.ok(home.held && !ws.closed, 'still held, still playing');

  const moved = await stood.post(await stood.order({ s: a.id, ci: a.character, sq: heldSeq + 1 }));
  assert.deepEqual([moved.status, moved.body], [200, { ok: true, live: true }]);
  assert.equal(home.held, null, 'the home let the character go');
  assert.deepEqual(ws.last('lost'), { t: 'lost', why: 'moved' });
  assert.deepEqual([ws.closed?.code, ws.closed?.why], [HOME_CLOSE.lost, 'moved'], 'and its page goes to the title screen');
  assert.equal(stood.woken.length, 0, 'the hub was never woken');
});

test('with the homes off, a service move is taken and lets nothing go', async () => {
  const stood = await standRelay();
  const off = { ...stood.relayEnv, CHAR_HOME: 'off' };
  const answer = await stood.post(await stood.order({ s: stood.a.id, ci: stood.a.character, sq: stood.home.held.seq + 1 }), off);
  assert.deepEqual([answer.status, answer.body], [200, { ok: true, live: false }]);
  assert.ok(stood.home.held);
});

test("a staff Hold on a character in play goes through the service, the relay's door and its home: the page goes to the title screen", async () => {
  const worn = { ...applyRarity(createWeapon(113, 1, seeded(7)), 'rare', seeded(12)), uid: 'a1a1a1a1a1a1a1a1', equipSlot: 'RightHand' };
  const stood = await standRelay({ items: [worn] });
  const service = stood.S;
  service.env.STAFF_GAME_DOOR = 'on';
  service.env.DEVELOPER_HANDLES = 'Chief';
  service.env.RELAY_LAW_URL = `https://relay.example${SAFE_LAW_PATH}`;
  service.env.RELAY = { fetch: (request) => relay.fetch(request, stood.relayEnv) };
  const chief = await service.registered('Chief');
  const session = (await service.call(STAFF_GAME_DOOR_PATH, {}, chief.secret)).body.session;
  const staff = async (path, body) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', [STAFF_SESSION_HEADER]: session },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  const seq = service.env.DB._raw.prepare('SELECT seq FROM realm_characters WHERE id = ?').get(stood.a.character).seq;
  const items = (await staff('/v1/staff/character/items', { id: stood.a.character })).body.items;
  const wornRow = items.find((row) => row.key === 'a1a1a1a1a1a1a1a1');
  const held = await staff('/v1/staff/item/hold', { id: stood.a.character, at: [wornRow.li, wornRow.i], seq, note: 'looks copied' });
  assert.equal(held.status, 200, JSON.stringify(held.body));
  assert.equal(held.body.live, true, 'the service heard the home let it go');
  assert.equal(stood.home.held, null);
  assert.deepEqual(stood.ws.last('lost'), { t: 'lost', why: 'moved' });
});

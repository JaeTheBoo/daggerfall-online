// The herald through the bot, the relay's half (server/src/heraldRelay.js, index.js _heraldSend): each card sealed with
// the relay's receipt key and sent to the account service's door with the webhook's channel (or the family's thread)
// and where the event stands; the webhook posts only what the bot did not. End to end, the service opens it and posts
// it as the bot with the Courier's map.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRoom } from '../../fakeRoom.mjs';
import { standService } from '../../accountDb.mjs';
import * as gateHerald from '../../../src/net/gate/gateHerald.js';
import { SOCIAL_ROOM } from '../../../src/net/wire.js';
import { gateHeraldPin, serpentHeraldPin, abyssHeraldPin, ketchHeraldPin } from '../../../server/src/heraldRelay.js';
import { openHeraldPost, HERALD_POST_SIG_HEADER, HERALD_POST_PATH } from '../../../server/src/heraldBotLaw.js';
import { KT_STATION_CITIES } from '../../../src/net/ketch/ketchLaw.js';

const { subtle } = globalThis.crypto;
const HOOK = 'https://discord.com/api/webhooks/123456789012345678/abcDEF_123';
const CHANNEL = '223456789012345678';
const THREAD = '323456789012345678';
const DOOR = `https://accounts.example${HERALD_POST_PATH}`;

/** The relay's receipt key pair: its private half as the relay holds it, its public half as the service does. */
async function keyPair() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  return {
    pkcs8: Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString('base64'),
    pub: Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url'),
    publicKey: kp.publicKey,
  };
}

/** The hub with its herald set, the bot's door answered by `accounts`, and the world's fetch recorded. */
async function withHub(keys, { env = {}, accounts }, fn) {
  const realFetch = globalThis.fetch;
  const r = fakeRoom(SOCIAL_ROOM);
  Object.assign(r.env, { GATE_DISCORD_WEBHOOK: HOOK, GATE_SIGNING_KEY: keys.pkcs8, HERALD_BOT_URL: DOOR, ...env });
  const door = [];
  r.env.ACCOUNTS = {
    fetch: async (/** @type {Request} */ req) => {
      const body = new Uint8Array(await req.arrayBuffer());
      door.push({ url: req.url, sig: req.headers.get(HERALD_POST_SIG_HEADER), body });
      return accounts(req, body);
    },
  };
  const world = [];
  globalThis.fetch = async (url, init = {}) => {
    world.push({ url: String(url), method: init.method ?? 'GET', init });
    if (String(url) === HOOK && (init.method ?? 'GET') === 'GET')
      return new Response(JSON.stringify({ id: '123456789012345678', channel_id: CHANNEL }), { status: 200 });
    if (String(url).startsWith('https://discord.com/api/v10/channels/'))
      return new Response(JSON.stringify({ id: '923456789012345678' }), { status: 200 });
    return new Response(null, { status: 204 });
  };
  const warn = console.warn;
  console.warn = () => {};
  try {
    await fn({ r, door, world });
  } finally {
    globalThis.fetch = realFetch;
    console.warn = warn;
  }
}
const webhookPosts = (/** @type {any[]} */ world) => world.filter((c) => c.url.startsWith(HOOK) && c.method === 'POST');

test('HERALD-BOT relay: a card goes to the bot\'s door sealed, with the webhook\'s channel and the event\'s pin, and the webhook posts nothing; the channel is asked of Discord once', async () => {
  const keys = await keyPair();
  await withHub(keys, { accounts: async () => new Response('{"ok":true,"posted":true}', { status: 202 }) }, async ({ r, door, world }) => {
    const card = gateHerald.omenPost({ day: 538, place: 'Copperham' });
    assert.equal(await r.room._heraldSend(card, 'gate', gateHeraldPin(0, { px: 400, py: 300 })), true);
    assert.equal(door.length, 1);
    assert.equal(door[0].url, DOOR);
    const opened = await openHeraldPost(door[0].body, door[0].sig, keys.publicKey, { subtle, nowMs: Date.now() });
    assert.equal(opened.ok, true, JSON.stringify(opened));
    const post = /** @type {any} */ (opened).post;
    assert.deepEqual([post.family, post.channel, post.pin], ['gate', CHANNEL, { lane: 0, px: 400.5, py: 300.5 }]);
    assert.deepEqual(post.card, card, 'the card as the herald built it');
    assert.equal(webhookPosts(world).length, 0, 'the webhook posts nothing the bot posted');
    await r.room._heraldSend(gateHerald.omenPost({ day: 539 }), 'gate', gateHeraldPin(0, null));
    assert.equal(world.filter((c) => c.url === HOOK && c.method === 'GET').length, 1, 'the channel read once');
    const second = /** @type {any} */ (await openHeraldPost(door[1].body, door[1].sig, keys.publicKey, { subtle, nowMs: Date.now() })).post;
    assert.deepEqual(second.pin, { lane: 0 }, 'no agreed site: the theatre alone');
  });
});

test('HERALD-BOT relay: the bot refusing, or its door unset, leaves the card to the webhook as before; a family\'s thread is the bot\'s channel too', async () => {
  const keys = await keyPair();
  await withHub(keys, { accounts: async () => new Response('{"error":"herald-no-bot"}', { status: 503 }) }, async ({ r, door, world }) => {
    assert.equal(await r.room._heraldSend(gateHerald.omenPost({ day: 538 }), 'gate', null), true);
    assert.equal(door.length, 1, 'asked first');
    assert.equal(webhookPosts(world).length, 1, 'then the webhook');
  });
  await withHub(keys, { env: { HERALD_BOT_URL: '' }, accounts: async () => assert.fail('no door set') }, async ({ r, world }) => {
    assert.equal(await r.room._heraldSend(gateHerald.omenPost({ day: 538 }), 'gate', null), true);
    assert.equal(webhookPosts(world).length, 1);
  });
  await withHub(keys, { env: { GATE_DISCORD_THREAD: THREAD }, accounts: async () => new Response('{}', { status: 202 }) }, async ({ r, door, world }) => {
    await r.room._heraldSend(gateHerald.omenPost({ day: 538 }), 'gate', null);
    const post = /** @type {any} */ (await openHeraldPost(door[0].body, door[0].sig, keys.publicKey, { subtle, nowMs: Date.now() })).post;
    assert.equal(post.channel, THREAD);
    assert.equal(world.filter((c) => c.url === HOOK).length, 0, 'a thread named: Discord not asked for the channel');
  });
});

test('HERALD-BOT relay: each family\'s pin - a gate\'s site or its theatre, the serpent\'s ring or none, an Abyss Dungeon\'s theatre, the Sky-Ketch\'s station city', () => {
  assert.deepEqual(gateHeraldPin(3, { px: 10, py: 20, pl: 'Somewhere' }), { lane: 3, px: 10.5, py: 20.5 });
  assert.deepEqual(gateHeraldPin(3, null), { lane: 3 });
  assert.equal(serpentHeraldPin(null, 5), null, 'no site agreed: no map');
  assert.deepEqual(abyssHeraldPin(4), { lane: 4 });
  const withCity = KT_STATION_CITIES.findIndex(Boolean);
  assert.deepEqual(ketchHeraldPin(withCity), { lane: withCity, station: KT_STATION_CITIES[withCity] });
  const past = KT_STATION_CITIES.findIndex((c, i) => i > 0 && Boolean(c));
  assert.ok(past > 0);
  assert.deepEqual(ketchHeraldPin(past), { lane: past, station: KT_STATION_CITIES[past] }, 'a station past the Bay');
  assert.deepEqual(abyssHeraldPin(past), { lane: past });
  const without = KT_STATION_CITIES.findIndex((c) => !c);
  if (without >= 0) assert.deepEqual(ketchHeraldPin(without), { lane: without });
});

test('HERALD-BOT end to end: the relay\'s sealed card through the ACCOUNTS binding is posted by the service as the bot, with the map attached', async () => {
  const keys = await keyPair();
  const s = await standService({ DISCORD_BOT_TOKEN: 'bot-token', GATE_PUBLIC_KEY: keys.pub });
  const accounts = async (/** @type {Request} */ req, /** @type {Uint8Array} */ body) =>
    s.fetch(req.url, { method: 'POST', headers: { [HERALD_POST_SIG_HEADER]: req.headers.get(HERALD_POST_SIG_HEADER) }, body });
  await withHub(keys, { accounts }, async ({ r, world }) => {
    assert.equal(await r.room._heraldSend(gateHerald.omenPost({ day: 538, place: 'Copperham' }), 'gate', gateHeraldPin(0, { px: 400, py: 300 })), true);
    const posted = world.filter((c) => c.url === `https://discord.com/api/v10/channels/${CHANNEL}/messages`);
    assert.equal(posted.length, 1, 'posted by the bot');
    assert.equal(posted[0].init.headers.authorization, 'Bot bot-token');
    const form = /** @type {FormData} */ (posted[0].init.body);
    assert.ok(form instanceof FormData, 'with a file');
    assert.deepEqual(JSON.parse(String(form.get('payload_json'))).embeds[0].image, { url: 'attachment://map.png' });
    assert.equal(webhookPosts(world).length, 0);
    assert.equal(s.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM herald_posts').get().n, 1);
  });
});

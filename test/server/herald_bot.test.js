// The herald through the bot: a card the relay seals (server/src/heraldBotLaw.js) is posted as the bot with the Courier's
// map marking the event (server-account/src/heraldBot.js), once however often it is sent; every refusal is one the relay
// can fall back to its webhook on.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { ROUTES } from '../../server-account/src/service.js';
import { takeHeraldPost, heraldPins, heraldMentions, HERALD_MAP_NAME, HERALD_KEEP_S } from '../../server-account/src/heraldBot.js';
import {
  sealHeraldPost,
  openHeraldPost,
  heraldPostId,
  heraldPostValid,
  HERALD_POST_V,
  HERALD_POST_PATH,
  HERALD_POST_SIG_HEADER,
  HERALD_POST_AGE_MAX_MS,
} from '../../server/src/heraldBotLaw.js';
import { heraldCard } from '../../src/net/herald/heraldCard.js';
import { CITIES } from '../../src/world/tamriel/tamrielGeography.js';

const { subtle } = globalThis.crypto;
const CHANNEL = '123456789012345678';
const ROLE = '223456789012345678';
const nowS = () => Math.floor(Date.now() / 1000);

/** A Discord that keeps every call and answers each as told; a multipart body is read back to its JSON and files. */
function fakeDiscord(status = 200) {
  const calls = [];
  const fetchFn = async (url, init) => {
    const call = { url: String(url), method: init.method, headers: init.headers };
    if (init.body instanceof FormData) {
      call.payload = JSON.parse(String(init.body.get('payload_json')));
      const file = init.body.get('files[0]');
      call.file = file ? new Uint8Array(await file.arrayBuffer()) : null;
    } else call.payload = init.body ? JSON.parse(init.body) : null;
    calls.push(call);
    const text = status === 200 ? JSON.stringify({ id: '900000000000000001' }) : JSON.stringify({ message: 'Missing Permissions', code: 50013 });
    return { ok: status >= 200 && status < 300, status, text: async () => text };
  };
  return { fetchFn, calls };
}

/** A post as the relay builds it: the card, its family, its channel and its pin. */
async function postOf({ family = 'gate', card = heraldCard({ family: 'gate', moment: 'Omen', title: 'The sky burns near Copperham', fields: [['Where', 'Copperham']], role: ROLE }), pin = { lane: 0, px: 400, py: 300 }, at = Date.now() } = {}) {
  return { v: HERALD_POST_V, id: await heraldPostId(family, card, { subtle }), at, family, channel: CHANNEL, card, pin };
}

async function stand(extra = {}) {
  const s = await standService({ DISCORD_BOT_TOKEN: 'bot-token', ...extra });
  const ctx = () => ({ db: s.env.DB, nowS: nowS(), subtle });
  const seal = async (post, key = s.gatePriv) => {
    const sealed = await sealHeraldPost(post, key, { subtle });
    assert.ok(sealed, 'the post is one');
    return sealed;
  };
  return { ...s, ctx, seal, raw: s.env.DB._raw };
}

test('HERALD-BOT: a sealed card is posted as the bot to the channel the relay names, with the Courier\'s map as its picture - once, however often it is sent', async () => {
  const s = await stand();
  const d = fakeDiscord();
  const post = await postOf();
  const sealed = await s.seal(post);
  assert.deepEqual(await takeHeraldPost(s.ctx(), s.env, sealed.body, sealed.sig, { fetchFn: d.fetchFn }), { ok: true, posted: true });
  assert.equal(d.calls.length, 1);
  const c = d.calls[0];
  assert.equal(c.method, 'POST');
  assert.equal(c.url, `https://discord.com/api/v10/channels/${CHANNEL}/messages`);
  assert.equal(c.headers.authorization, 'Bot bot-token', 'as the bot, never the webhook');
  assert.equal(c.payload.embeds[0].title, 'The sky burns near Copperham');
  assert.deepEqual(c.payload.embeds[0].image, { url: `attachment://${HERALD_MAP_NAME}` });
  assert.deepEqual(c.payload.attachments, [{ id: 0, filename: HERALD_MAP_NAME }]);
  assert.deepEqual([...c.file.slice(0, 8)], [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a], 'the map, a PNG');
  assert.equal(c.payload.content, post.card.content, 'the ping line kept');
  assert.deepEqual(c.payload.allowed_mentions, { roles: [ROLE] });
  assert.equal(s.raw.prepare('SELECT message FROM herald_posts WHERE id = ?').get(post.id).message, '900000000000000001');
  assert.deepEqual(await takeHeraldPost(s.ctx(), s.env, sealed.body, sealed.sig, { fetchFn: d.fetchFn }), { ok: true, posted: false });
  assert.equal(d.calls.length, 1, 'sent again, posted once');
});

test('HERALD-BOT: a card with no place goes without a map; only the role its own line names may be pinged, whatever the card\'s mentions say', async () => {
  const s = await stand();
  const d = fakeDiscord();
  const card = heraldCard({ family: 'spire', moment: 'Open', title: 'A breach opens in the Battlespire' });
  card.allowed_mentions = { parse: ['everyone', 'roles'] };
  card.content = '@everyone the Spire';
  const sealed = await s.seal(await postOf({ family: 'spire', card, pin: null }));
  assert.equal((await takeHeraldPost(s.ctx(), s.env, sealed.body, sealed.sig, { fetchFn: d.fetchFn })).posted, true);
  assert.equal(d.calls[0].file, undefined, 'a plain message, no file');
  assert.equal(d.calls[0].payload.embeds[0].image, undefined);
  assert.deepEqual(d.calls[0].payload.allowed_mentions, { parse: [] }, 'no one pinged');
  assert.deepEqual(heraldMentions({ content: `<@&${ROLE}> and <@&323456789012345678>` }), { roles: [ROLE] }, 'one role at most');
});

test('HERALD-BOT: the map marks the event where the Courier would - its place, a Ketch station\'s city, or nothing for an event with no place', () => {
  const at = heraldPins({ family: 'gate', pin: { lane: 0, px: 400, py: 300 } });
  assert.equal(at?.length, 1);
  assert.equal(at[0].n, 1);
  assert.equal(at[0].live, true);
  const city = CITIES[0];
  const ketch = heraldPins({ family: 'ketch', pin: { lane: 1, station: city.name } });
  assert.deepEqual([ketch?.[0].x, ketch?.[0].y, ketch?.[0].exact], [city.at[0], city.at[1], true]);
  assert.equal(heraldPins({ family: 'serpent', pin: { lane: 0, station: 'Nowhere' } }), null, 'a serpent the map cannot place');
  assert.equal(heraldPins({ family: 'spire', pin: { lane: 0, px: 1, py: 1 } }), null, 'the Battlespire is never pinned');
  assert.equal(heraldPins({ family: 'gate', pin: null }), null);
});

test('HERALD-BOT: every refusal is one the relay falls back to its webhook on, and nothing is kept for it - the bot off, Discord refusing or away', async () => {
  const s = await stand();
  const post = await postOf();
  const sealed = await s.seal(post);
  const refused = fakeDiscord(403);
  assert.deepEqual(await takeHeraldPost(s.ctx(), s.env, sealed.body, sealed.sig, { fetchFn: refused.fetchFn }), { error: 'herald-refused' });
  const away = fakeDiscord(503);
  assert.deepEqual(await takeHeraldPost(s.ctx(), s.env, sealed.body, sealed.sig, { fetchFn: away.fetchFn }), { error: 'herald-down' });
  assert.equal(s.raw.prepare('SELECT COUNT(*) AS n FROM herald_posts').get().n, 0, 'not kept, so a later send posts it');
  const off = await stand({ DISCORD_BOT_TOKEN: '' });
  const offSealed = await off.seal(post);
  assert.deepEqual(await takeHeraldPost(off.ctx(), off.env, offSealed.body, offSealed.sig, { fetchFn: refused.fetchFn }), { error: 'herald-no-bot' });
});

test('HERALD-BOT: only the relay\'s key opens a post, and only a young one of the law\'s shape - the door answers each refusal\'s status', async () => {
  const s = await stand({ DISCORD_BOT_TOKEN: '' });
  const post = await postOf();
  const sealed = await s.seal(post);
  const pub = await subtle.importKey('raw', new Uint8Array(Buffer.from(s.env.GATE_PUBLIC_KEY, 'base64url')), { name: 'Ed25519' }, true, ['verify']);
  assert.equal((await openHeraldPost(sealed.body, sealed.sig, pub, { subtle, nowMs: Date.now() })).ok, true);
  const other = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const forged = await sealHeraldPost(post, other.privateKey, { subtle });
  assert.deepEqual(await openHeraldPost(forged.body, forged.sig, pub, { subtle, nowMs: Date.now() }), { error: 'herald-signature' });
  const tampered = new TextEncoder().encode(new TextDecoder().decode(sealed.body).replace('Copperham', 'Daggerfall'));
  assert.deepEqual(await openHeraldPost(tampered, sealed.sig, pub, { subtle, nowMs: Date.now() }), { error: 'herald-signature' });
  assert.deepEqual(await openHeraldPost(sealed.body, sealed.sig, pub, { subtle, nowMs: Date.now() + HERALD_POST_AGE_MAX_MS + 1 }), { error: 'herald-stale' });
  assert.deepEqual(await openHeraldPost(sealed.body, sealed.sig, null, { subtle, nowMs: Date.now() }), { error: 'herald-closed' });
  for (const bad of [{ family: 'nobody' }, { channel: 'general' }, { id: 'xyz' }, { pin: { lane: 99, px: 1, py: 1 } }, { pin: { lane: 0, px: 1 } }, { pin: { lane: 0, station: '' } }, { card: { embeds: [] } }])
    assert.equal(heraldPostValid({ ...post, ...bad }), false, JSON.stringify(bad));
  assert.equal(await sealHeraldPost({ ...post, family: 'nobody' }, s.gatePriv, { subtle }), null, 'the relay never seals one the law refuses');
  // through the Worker's door
  assert.ok(ROUTES.has(HERALD_POST_PATH));
  const door = async (body, sig) => {
    const res = await s.fetch(`https://accounts.invalid${HERALD_POST_PATH}`, { method: 'POST', headers: { [HERALD_POST_SIG_HEADER]: sig }, body });
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  assert.equal((await door(forged.body, forged.sig)).status, 401);
  const noBot = await door(sealed.body, sealed.sig);
  assert.equal(noBot.status, 503, 'the bot off: the relay posts through its webhook');
  assert.equal(noBot.body.error, 'herald-no-bot');
  assert.equal((await s.fetch(`https://accounts.invalid${HERALD_POST_PATH}`, { method: 'GET' })).status, 405);
});

test('HERALD-BOT: a card\'s id is its family and its body, so the relay\'s resend is the same post and another card another; old rows are swept as cards are posted', async () => {
  const card = heraldCard({ family: 'gate', moment: 'Slain', title: 'Valkynaz Ruhn has fallen' });
  assert.equal(await heraldPostId('gate', card, { subtle }), await heraldPostId('gate', structuredClone(card), { subtle }));
  assert.notEqual(await heraldPostId('gate', card, { subtle }), await heraldPostId('serpent', card, { subtle }));
  const s = await stand();
  s.raw.prepare("INSERT INTO herald_posts (id, at, channel, message) VALUES ('old', ?, ?, '1')").run(nowS() - HERALD_KEEP_S - 10, CHANNEL);
  const sealed = await s.seal(await postOf({ card }));
  await takeHeraldPost(s.ctx(), s.env, sealed.body, sealed.sig, { fetchFn: fakeDiscord().fetchFn });
  assert.equal(s.raw.prepare("SELECT COUNT(*) AS n FROM herald_posts WHERE id = 'old'").get().n, 0);
});

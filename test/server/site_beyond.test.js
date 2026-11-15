// Beyond the account: the halls of champions, a character's page and share card where its owner turned it on, gift
// codes an owner makes and an account redeems, and web push to an account's own browsers.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { standStaff } from '../staffRig.mjs';
import { SITE_HALLS_PATH, SITE_CHARACTER_PATH, SITE_CARD_PATH, PUBLIC_CHARS_PATH, GIFT_PATH, PUSH_PATH, SITE_CONFIG_PATH, APPEAL_PATH } from '../../src/net/sitePaths.js';
import {
  siteHalls, publicCharacter, shareCardSvg, publicRace, publicClass, PUBLIC_RACES, PUBLIC_CLASSES, HALL_SEASONS, HALLS_KEPT_S, CHAR_ID_RE, CHAR_KEPT_S, _resetSiteHallsForTests,
} from '../../server-account/src/siteHalls.js';
import { RACES } from '../../src/systems/races.js';
import { readFileSync } from 'node:fs';
import { giftCodeOf, giftsOn, GIFT_AURUM_MAX, GIFT_TRIES_MAX, GIFT_ROUTES } from '../../server-account/src/giftCodes.js';
import {
  encryptPush, vapidToken, sendPush, pushOn, pushEndpointOk, pushAppealsStep, pushToAccount, pushFailCounts, PUSH_SUBS_MAX, PUSH_HOSTS, VAPID_TOKEN_S, PUSH_FAILS_MAX, PUSH_A_STEP, PUSH_UNSENDABLE,
} from '../../server-account/src/webPush.js';
import { keptRead, keptSlot, KEPT_RETRY_S, KEPT_FLIGHT_S, KEPT_STALE_S } from '../../server-account/src/siteKept.js';
import worker from '../../server-account/src/index.js';
import { ACCEPTED } from '../../src/net/legalLaw.js';

const { subtle } = globalThis.crypto;
const BASE = 'https://accounts.invalid';
const nowS = () => Math.floor(Date.now() / 1000);
const get = (stood, path) => stood.fetch(`${BASE}${path}`, { headers: { 'cf-connecting-ip': '203.0.113.9' } });
const un = (text) => new Uint8Array(Buffer.from(text, 'base64url'));
const character = (raw, playerId, id, name, summary = { level: 12, race: 'Breton', className: 'Mage' }) =>
  raw.prepare("INSERT INTO realm_characters (id, player, name, summary, seq, bytes, created_at, updated_at) VALUES (?, ?, ?, ?, 1, 10, 1800000000, 1800000000)").run(id, playerId, name, JSON.stringify(summary));

test('HALLS each season\'s champions, by name, kept a while and behind the feeds\' switch', async () => {
  const off = await standService();
  assert.equal((await get(off, SITE_HALLS_PATH)).status, 503);
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteHallsForTests();
  const raw = stood.env.DB._raw;
  const one = await stood.registered('Champion');
  const two = await stood.registered('Gambiter');
  raw.prepare('INSERT INTO arena_champions (season, player, at) VALUES (3, ?, 1), (2, ?, 1)').run(one.id, two.id);
  raw.prepare('INSERT INTO gambit_champions (season, player, at) VALUES (1, ?, 1)').run(two.id);
  raw.prepare("INSERT INTO eg_champions (season, bracket, account) VALUES (4, 'solo', ?)").run(one.id);
  const res = await get(stood, SITE_HALLS_PATH);
  assert.equal(res.headers.get('cache-control'), 'public, max-age=600');
  const halls = await res.json();
  assert.deepEqual(halls.arena, [{ season: 3, name: 'Champion' }, { season: 2, name: 'Gambiter' }]);
  assert.deepEqual(halls.gambit, [{ season: 1, name: 'Gambiter' }]);
  assert.deepEqual(halls.hand, []);
  assert.deepEqual(halls.gates, [{ season: 4, bracket: 'solo', name: 'Champion' }]);
  assert.equal(JSON.stringify(halls).includes(one.id), false, 'no account id is shown');
  raw.prepare('INSERT INTO arena_champions (season, player, at) VALUES (9, ?, 1)').run(one.id);
  assert.equal((await siteHalls({ db: stood.env.DB, nowS: nowS() })).arena.length, 2, 'kept inside its window');
  assert.equal((await stood.call(SITE_HALLS_PATH, {})).status, 405);
  assert.ok(HALL_SEASONS >= 10);
});

test('CHARACTER a page exists only where its owner turned it on, and says what the character\'s own record says', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteHallsForTests();
  const raw = stood.env.DB._raw;
  const who = await stood.registered('Owner');
  const other = await stood.registered('Other');
  const id = `r${'a'.repeat(20)}`;
  character(raw, who.id, id, 'Zoe the Bold', { level: 12, race: 'DarkElf', className: 'Mage' });
  raw.prepare("INSERT INTO guilds (id, name, name_key, tag, ranks, treasury, founded_at) VALUES ('g1', 'The Test', 'the test', 'TST', '[]', 0, 1)").run();
  raw.prepare("INSERT INTO guild_members (player, char_id, guild_id, rank, name, joined_at) VALUES (?, ?, 'g1', 2, 'Zoe', 1)").run(who.id, id);
  assert.ok(CHAR_ID_RE.test(id));

  assert.equal((await get(stood, `${SITE_CHARACTER_PATH}?id=${id}`)).status, 404, 'no page until it is turned on');
  assert.deepEqual((await stood.call(PUBLIC_CHARS_PATH, {}, who.secret)).body, { characters: [{ id, name: 'Zoe the Bold', open: false }] });
  assert.equal((await stood.call(PUBLIC_CHARS_PATH, { character: id, open: true }, other.secret)).status, 404, 'not another account\'s character');
  assert.equal((await stood.call(PUBLIC_CHARS_PATH, { character: 'nope', open: true }, who.secret)).status, 400);
  assert.equal((await stood.call(PUBLIC_CHARS_PATH, { character: id, open: true }, who.secret)).body.characters[0].open, true);

  const page = await (await get(stood, `${SITE_CHARACTER_PATH}?id=${id}`)).json();
  assert.deepEqual(page, { id, name: 'Zoe the Bold', level: 12, race: 'Dark Elf', className: 'Mage', guild: { name: 'The Test', tag: 'TST' }, fallen: false, since: 1800000000 });
  const card = await get(stood, `${SITE_CARD_PATH}?id=${id}`);
  assert.equal(card.headers.get('content-type'), 'image/svg+xml; charset=utf-8');
  assert.equal(card.headers.get('content-security-policy'), "default-src 'none'");
  const svg = await card.text();
  assert.match(svg, /^<svg xmlns="http:\/\/www\.w3\.org\/2000\/svg"/);
  assert.match(svg, /Level 12 Dark Elf Mage/);
  assert.match(svg, /\[TST\] The Test/);
  assert.equal(/<image|href=|<script/.test(svg), false, 'words and a frame: nothing else is in it');

  assert.equal((await stood.call(PUBLIC_CHARS_PATH, { character: id, open: false }, who.secret)).body.characters[0].open, false);
  assert.equal((await get(stood, `${SITE_CHARACTER_PATH}?id=${id}`)).status, 404, 'turned off, the page is gone from the isolate that heard it');
  assert.equal(await publicCharacter({ db: stood.env.DB, nowS: nowS() }, 'r123'), null);
  const drawn = shareCardSvg({ id, name: 'A & <b>B</b>', level: null, race: null, className: null, guild: null, fallen: false, since: 1 });
  assert.match(drawn, /A &#38; &#60;b&#62;B&#60;\/b&#62;/);
  assert.equal(drawn.includes('<b>'), false, 'a name is text in the picture, never markup');
});

test('CHARACTER a page is always its owner\'s to turn off, a fallen character\'s too, and the list shows it while it is on', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteHallsForTests();
  const raw = stood.env.DB._raw;
  const who = await stood.registered('Mourner');
  const [fallen, living, buried] = ['c', 'd', 'e'].map((letter) => `r${letter.repeat(20)}`);
  character(raw, who.id, fallen, 'Zoe the Fallen');
  character(raw, who.id, living, 'Ann the Living');
  character(raw, who.id, buried, 'Old Tom');
  assert.equal((await stood.call(PUBLIC_CHARS_PATH, { character: fallen, open: true }, who.secret)).status, 200);
  raw.prepare('UPDATE realm_characters SET dead_at = ? WHERE id IN (?, ?)').run(nowS(), fallen, buried);
  _resetSiteHallsForTests();
  assert.equal((await (await get(stood, `${SITE_CHARACTER_PATH}?id=${fallen}`)).json()).fallen, true, 'the page of a character that fell stays up, as its owner left it');

  // the list: the living, and a fallen one only while its page is on
  const listed = (await stood.call(PUBLIC_CHARS_PATH, {}, who.secret)).body.characters;
  assert.deepEqual(listed.map((row) => [row.name, row.open, row.fallen ?? false]).sort(), [['Ann the Living', false, false], ['Zoe the Fallen', true, true]]);
  // a tombstone acts in nothing: its page is not turned on, and any other door that names it is still shut
  assert.deepEqual(await stood.call(PUBLIC_CHARS_PATH, { character: buried, open: true }, who.secret), { status: 404, body: { error: 'no-page' } });
  assert.deepEqual(await stood.call('/v1/guilds/mine', { character: fallen }, who.secret), { status: 410, body: { error: 'dead' } }, 'the tombstone\'s door stands for every other act');
  // and its owner turns the page off
  const closed = await stood.call(PUBLIC_CHARS_PATH, { character: fallen, open: false }, who.secret);
  assert.equal(closed.status, 200);
  assert.deepEqual(closed.body.characters.map((row) => row.name), ['Ann the Living'], 'off, it leaves the list');
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM site_public_chars').get().n, 0);
  assert.equal((await get(stood, `${SITE_CHARACTER_PATH}?id=${fallen}`)).status, 404);
});

test('CHARACTER a banned account\'s pages are not served while its ban stands', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteHallsForTests();
  const raw = stood.env.DB._raw;
  const who = await stood.registered('Outcast');
  const id = `r${'f'.repeat(20)}`;
  character(raw, who.id, id, 'Vex the Loud');
  assert.equal((await stood.call(PUBLIC_CHARS_PATH, { character: id, open: true }, who.secret)).status, 200);
  assert.equal((await get(stood, `${SITE_CHARACTER_PATH}?id=${id}`)).status, 200);
  raw.prepare('UPDATE players SET banned_until = ?, ban_reason = ? WHERE id = ?').run(nowS() + 3600, 'slurs', who.id);
  _resetSiteHallsForTests();
  for (const path of [SITE_CHARACTER_PATH, SITE_CARD_PATH]) {
    const res = await get(stood, `${path}?id=${id}`);
    assert.deepEqual([res.status, await res.json()], [404, { error: 'no-page' }], `${path}: as for a page that is off`);
  }
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM site_public_chars').get().n, 1, 'the choice is kept');
  // the ban ends, or is lifted: the page its owner left on is served again
  assert.equal((await publicCharacter({ db: stood.env.DB, nowS: nowS() + 3601 + CHAR_KEPT_S }, id)).name, 'Vex the Loud');
  raw.prepare('UPDATE players SET banned_until = NULL WHERE id = ?').run(who.id);
  _resetSiteHallsForTests();
  assert.equal((await get(stood, `${SITE_CHARACTER_PATH}?id=${id}`)).status, 200);
});

test('CHARACTER a frozen account\'s pages are not served while the freeze stands', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteHallsForTests();
  const raw = stood.env.DB._raw;
  const who = await stood.registered('Held');
  const id = `r${'d'.repeat(20)}`;
  character(raw, who.id, id, 'Under Review');
  assert.equal((await stood.call(PUBLIC_CHARS_PATH, { character: id, open: true }, who.secret)).status, 200);
  assert.equal((await get(stood, `${SITE_CHARACTER_PATH}?id=${id}`)).status, 200);
  // staff freeze the account: its owner can turn nothing off while it is held, so the page is not shown
  raw.prepare('UPDATE players SET frozen_until = ? WHERE id = ?').run(nowS() + 3600, who.id);
  _resetSiteHallsForTests();
  assert.equal((await stood.call(PUBLIC_CHARS_PATH, { character: id, open: false }, who.secret)).body.error, 'frozen');
  for (const path of [SITE_CHARACTER_PATH, SITE_CARD_PATH]) {
    const res = await get(stood, `${path}?id=${id}`);
    assert.deepEqual([res.status, await res.json()], [404, { error: 'no-page' }], `${path}: as for a page that is off`);
  }
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM site_public_chars').get().n, 1, 'the choice is kept');
  // the freeze runs out, or is lifted: the page its owner left on is served again
  assert.equal((await publicCharacter({ db: stood.env.DB, nowS: nowS() + 3601 + CHAR_KEPT_S }, id)).name, 'Under Review');
  raw.prepare('UPDATE players SET frozen_until = NULL WHERE id = ?').run(who.id);
  _resetSiteHallsForTests();
  assert.equal((await get(stood, `${SITE_CHARACTER_PATH}?id=${id}`)).status, 200);
});

test('CHARACTER the account\'s own door is behind the feeds\' switch, as the pages are', async () => {
  const stood = await standService();
  const who = await stood.registered('Pageless');
  const id = `r${'9'.repeat(20)}`;
  character(stood.env.DB._raw, who.id, id, 'Nobody Yet');
  assert.deepEqual(await stood.call(PUBLIC_CHARS_PATH, {}, who.secret), { status: 503, body: { error: 'site-closed' } });
  assert.deepEqual(await stood.call(PUBLIC_CHARS_PATH, { character: id, open: true }, who.secret), { status: 503, body: { error: 'site-closed' } });
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM site_public_chars').get().n, 0, 'off, no row is written');
});

test('KEPT a public read is asked once however many ask together, and a failed refresh hands out the answer held', async (t) => {
  t.mock.method(console, 'warn', () => {});
  // the law itself
  const slot = keptSlot();
  let reads = 0;
  let fail = false;
  const read = async () => {
    reads += 1;
    await new Promise((go) => setTimeout(go, 5));
    if (fail) throw new Error('the database did not answer');
    return { n: reads };
  };
  const first = await Promise.all(Array.from({ length: 20 }, () => keptRead(slot, 100, 60, read)));
  assert.equal(reads, 1, 'twenty at once on a cold slot: one read');
  assert.ok(first.every((body) => body === first[0]));
  assert.equal(await keptRead(slot, 159, 60, read), first[0], 'kept inside its window');
  assert.deepEqual(await Promise.all([keptRead(slot, 160, 60, read), keptRead(slot, 160, 60, read)]), [{ n: 2 }, { n: 2 }], 'and expired, one read again');
  fail = true;
  assert.deepEqual(await Promise.all([keptRead(slot, 300, 60, read), keptRead(slot, 300, 60, read)]), [{ n: 2 }, { n: 2 }], 'a refresh that fails hands out the answer held');
  assert.equal(reads, 3);
  assert.deepEqual(await keptRead(slot, 300 + KEPT_RETRY_S - 1, 60, read), { n: 2 });
  assert.equal(reads, 3, 'and the read is not tried again at once');
  await keptRead(slot, 300 + KEPT_RETRY_S, 60, read);
  assert.equal(reads, 4);
  await assert.rejects(keptRead(keptSlot(), 1, 60, read), /did not answer/, 'with nothing held, the failure is the answer');
  fail = false;
  assert.deepEqual(await keptRead(slot, 400, 60, read), { n: 6 }, 'and a slot is never left holding a read that ended');

  // through the service: a cold isolate, many readers at once
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteHallsForTests();
  const raw = stood.env.DB._raw;
  const who = await stood.registered('Crowded');
  const id = `r${'7'.repeat(20)}`;
  character(raw, who.id, id, 'Seen by Many');
  await stood.call(PUBLIC_CHARS_PATH, { character: id, open: true }, who.secret);
  raw.prepare('INSERT INTO arena_champions (season, player, at) VALUES (1, ?, 1)').run(who.id);
  _resetSiteHallsForTests();
  const real = stood.env.DB;
  let asked = 0;
  const slow = async () => {
    asked += 1;
    await new Promise((go) => setTimeout(go, 10));
  };
  const lag = (stmt) => new Proxy(stmt, {
    get(target, key) {
      if (key === 'bind') return (...args) => lag(target.bind(...args));
      if (key === 'first' || key === 'all' || key === 'run') return async (...args) => (await slow(), target[key](...args));
      const value = Reflect.get(target, key);
      return typeof value === 'function' ? value.bind(target) : value;
    },
  });
  stood.env.DB = new Proxy(real, {
    get(target, key) {
      if (key === 'prepare') return (sql) => lag(target.prepare(sql));
      if (key === 'batch') return async (list) => (await slow(), target.batch(list));
      const value = Reflect.get(target, key);
      return typeof value === 'function' ? value.bind(target) : value;
    },
  });
  const many = (path) => Promise.all(Array.from({ length: 30 }, (_unused, i) => stood.fetch(`${BASE}${path}`, { headers: { 'cf-connecting-ip': `198.51.100.${i}` } })));
  for (const [path, most] of [[SITE_HALLS_PATH, 1], [`${SITE_CHARACTER_PATH}?id=${id}`, 1], [`${SITE_CARD_PATH}?id=${id}`, 0]]) {
    asked = 0;
    const answers = await many(path);
    assert.ok(answers.every((res) => res.status === 200), path);
    assert.equal(asked, most, `${path}: thirty at once cost the database ${most}`);
  }
  // the database fails once the halls' window has run out: the page stays up on what was held
  stood.env.DB = { prepare: () => { throw new Error('D1_ERROR'); }, batch: async () => { throw new Error('D1_ERROR'); } };
  const late = { db: stood.env.DB, nowS: nowS() + HALLS_KEPT_S + 30 };
  assert.deepEqual((await siteHalls(late)).arena, [{ season: 1, name: 'Crowded' }]);
  assert.equal((await publicCharacter(late, id)).name, 'Seen by Many');
  // and not for ever: ten minutes past its own time, a source that still fails is answered as the failure it is
  const tooLate = { db: stood.env.DB, nowS: nowS() + HALLS_KEPT_S + KEPT_STALE_S + 5 };
  await assert.rejects(siteHalls(tooLate), /D1_ERROR/);
  await assert.rejects(publicCharacter(tooLate, id), /D1_ERROR/);
  stood.env.DB = real;
});

test('KEPT a read that never ends holds no later caller, a late answer undoes no newer one, and an answer held is not handed out for ever', async (t) => {
  t.mock.method(console, 'warn', () => {});
  const settled = (work) => Promise.race([work.then((body) => body, (err) => err), new Promise((go) => setTimeout(go, 20, 'waiting'))]);
  // a read cut off with its request never settles: a caller inside its ten seconds waits on it, a later one begins anew
  const slot = keptSlot();
  let reads = 0;
  const hung = () => {
    reads += 1;
    return new Promise(() => {});
  };
  const good = async () => ({ n: (reads += 1) });
  const first = keptRead(slot, 100, 60, hung);
  assert.equal(await settled(keptRead(slot, 100 + KEPT_FLIGHT_S - 1, 60, good)), 'waiting', 'inside the wait, the read begun is the one waited on');
  assert.equal(reads, 1);
  assert.deepEqual(await settled(keptRead(slot, 100 + KEPT_FLIGHT_S, 60, good)), { n: 2 }, 'past it, a caller begins a read of its own');
  assert.deepEqual(await keptRead(slot, 100_000, 60, good), { n: 3 }, 'and the slot is never held by the read that hangs');
  assert.equal(await settled(first), 'waiting');
  // with an older answer held, the same: a hung refresh does not hold the page
  const page = keptSlot();
  await keptRead(page, 0, 60, async () => 'old');
  keptRead(page, 100, 60, hung);
  assert.equal(await settled(keptRead(page, 100 + KEPT_FLIGHT_S, 60, async () => 'new')), 'new');

  // a read another outran: when it ends it clears nothing of the newer read's, which is still the one waited on
  const raced = keptSlot();
  const gates = {};
  const gated = (name) => () => new Promise((go, fail) => (gates[name] = { go, fail }));
  const slow = keptRead(raced, 100, 60, gated('slow'));
  const newer = keptRead(raced, 100 + KEPT_FLIGHT_S, 60, gated('newer'));
  await new Promise((go) => setTimeout(go, 5));
  gates.slow.fail(new Error('cut off at last'));
  await assert.rejects(slow, /cut off/);
  let third = 0;
  const joined = keptRead(raced, 100 + KEPT_FLIGHT_S + 1, 60, async () => (third += 1));
  gates.newer.go('the newer answer');
  assert.deepEqual([await newer, await joined, third], ['the newer answer', 'the newer answer', 0]);
  // and an answer read earlier never replaces one read later
  const older = keptSlot();
  const behind = keptRead(older, 100, 60, gated('behind'));
  await keptRead(older, 100 + KEPT_FLIGHT_S, 60, async () => 'ahead');
  gates.behind.go('behind');
  assert.equal(await behind, 'behind', 'its own callers are answered');
  assert.equal(await keptRead(older, 100 + KEPT_FLIGHT_S + 1, 60, async () => 'unread'), 'ahead');

  // a source that keeps failing: the answer held is handed out until ten minutes past its own time, and no longer
  const held = keptSlot();
  await keptRead(held, 0, 60, async () => 'the body of second 0');
  let tries = 0;
  const down = async () => {
    tries += 1;
    throw new Error('still down');
  };
  for (let at = 60; at < 60 + KEPT_STALE_S; at += 5) assert.equal(await keptRead(held, at, 60, down), 'the body of second 0', `second ${at}`);
  assert.equal(tries, KEPT_STALE_S / KEPT_RETRY_S, 'the source tried once each retry');
  await assert.rejects(keptRead(held, 60 + KEPT_STALE_S, 60, down), /still down/, 'past it, the failure is the answer');
  await assert.rejects(keptRead(held, 60 + KEPT_STALE_S + 1, 60, down), /still down/);
  assert.equal(await keptRead(held, 60 + KEPT_STALE_S + 2, 60, async () => 'back'), 'back', 'and a read that answers is kept as ever');
  // a refresh that fails just short of the bound does not carry the old answer past it
  const edge = keptSlot();
  await keptRead(edge, 0, 60, async () => 'old');
  assert.equal(await keptRead(edge, 60 + KEPT_STALE_S - 3, 60, down), 'old');
  await assert.rejects(keptRead(edge, 60 + KEPT_STALE_S, 60, down), /still down/);

  // the Worker's own wait is handed each read begun, and only that: one that fails is no failure of the Worker's
  const waits = [];
  const later = (work) => waits.push(work);
  const waited = keptSlot();
  const both = [keptRead(waited, 0, 60, async () => 'x', later), keptRead(waited, 0, 60, async () => 'y', later)];
  assert.deepEqual([await both[0], await both[1], waits.length], ['x', 'x', 1]);
  await assert.rejects(keptRead(keptSlot(), 0, 60, down, later), /still down/);
  assert.deepEqual([waits.length, await waits[1]], [2, undefined]);

  // through the Worker: each public read is handed to the request's own wait, so it outlives the request that began it
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteHallsForTests();
  const who = await stood.registered('Waited');
  const id = `r${'6'.repeat(20)}`;
  character(stood.env.DB._raw, who.id, id, 'Read to the End');
  await stood.call(PUBLIC_CHARS_PATH, { character: id, open: true }, who.secret);
  for (const path of [SITE_HALLS_PATH, `${SITE_CHARACTER_PATH}?id=${id}`, '/v1/site/news', '/v1/site/status']) {
    const handed = [];
    const res = await worker.fetch(new Request(`${BASE}${path}`, { headers: { 'cf-connecting-ip': '203.0.113.9' } }), stood.env, { waitUntil: (work) => handed.push(work) });
    assert.deepEqual([res.status, handed.length], [200, 1], path);
    await handed[0];
    const again = await worker.fetch(new Request(`${BASE}${path}`, { headers: { 'cf-connecting-ip': '203.0.113.9' } }), stood.env, { waitUntil: (work) => handed.push(work) });
    assert.deepEqual([again.status, handed.length], [200, 1], `${path}: kept, no read is begun`);
  }
});

test('CHARACTER a page says nothing a player typed that nobody has read', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteHallsForTests();
  const raw = stood.env.DB._raw;
  const who = await stood.registered('Typist');
  const ctx = { db: stood.env.DB, nowS: nowS() };
  // a class the player made and named, a race that is none of the game's, a level below the first
  const made = `r${'b'.repeat(20)}`;
  character(raw, who.id, made, 'Plain Name', { level: 0, race: 'Elfish', className: 'Buy gold at example dot com' });
  assert.equal((await stood.call(PUBLIC_CHARS_PATH, { character: made, open: true }, who.secret)).status, 200);
  const page = await publicCharacter(ctx, made);
  assert.deepEqual([page.name, page.level, page.race, page.className], ['Plain Name', null, null, null]);
  assert.equal(JSON.stringify(page).includes('example'), false);
  assert.equal(shareCardSvg(page).includes('example'), false);
  // a name the law for names read out to everyone refuses is on no page, however it got on the record
  for (const [index, name] of ['someone@example.com', 'x'.repeat(40)].entries()) {
    const id = `r${String(index).repeat(20)}`;
    character(raw, who.id, id, name);
    assert.deepEqual(await stood.call(PUBLIC_CHARS_PATH, { character: id, open: true }, who.secret), { status: 404, body: { error: 'no-page' } }, name);
    raw.prepare('INSERT INTO site_public_chars (char_id, player_id, opened_at) VALUES (?, ?, 1)').run(id, who.id);
    assert.equal(await publicCharacter(ctx, id), null, 'nor is one that was on a page before its name changed');
  }
  // the lists are the game's own
  assert.deepEqual(Object.keys(PUBLIC_RACES), Object.keys(RACES));
  for (const [key, name] of Object.entries(PUBLIC_RACES)) assert.equal(publicRace(name), name, key);
  const chargen = readFileSync(new URL('../../src/ui/enhanced/enhancedChargen.js', import.meta.url), 'utf8');
  const ways = chargen.slice(chargen.indexOf('export const CLASS_WAYS'), chargen.indexOf(']);', chargen.indexOf('export const CLASS_WAYS')));
  const classes = [...ways.matchAll(/Object\.freeze\(\[((?:'[A-Za-z]+',? ?)+)\]\)/g)].flatMap((found) => found[1].split(',').map((name) => name.trim().replace(/'/g, '')).filter(Boolean));
  assert.deepEqual([...PUBLIC_CLASSES], classes);
  assert.equal(PUBLIC_CLASSES.length, 18);
  assert.deepEqual([publicClass('Knight'), publicClass('knight'), publicClass(7), publicRace('Dark Elf'), publicRace('Orc'), publicRace(null)], ['Knight', null, null, 'Dark Elf', null, null]);
  assert.equal(CHAR_KEPT_S <= 60, true, 'a page turned off is gone everywhere within a minute');
});

test('GIFT an owner makes a code, an account redeems it once, and a spent or void code gives nothing', async (t) => {
  const stood = await standStaff({ GIFT_CODES: 'on', AURUM_OPEN: 'on' });
  t.after(stood.restore);
  assert.deepEqual([...GIFT_ROUTES], ['/v1/staff/gifts', '/v1/staff/gift/make', '/v1/staff/gift/void']);
  assert.equal((await stood.staff('/v1/staff/gift/make', { aurum: 100, uses: 2, days: 7 }, stood.asy.session)).body.error, 'staff-owner');
  assert.equal((await stood.staff('/v1/staff/gifts', {}, stood.asy.session)).body.error, 'staff-admin');
  assert.equal((await stood.staff('/v1/staff/gift/make', { aurum: GIFT_AURUM_MAX + 1, uses: 1, days: 1 }, stood.chief.session)).status, 400);
  const made = (await stood.staff('/v1/staff/gift/make', { aurum: 100, uses: 2, days: 7, note: 'launch day' }, stood.chief.session)).body;
  assert.match(made.code, /^[A-Z2-9]{5}-[A-Z2-9]{5}-[A-Z2-9]{5}$/);
  assert.equal(JSON.stringify(stood.raw.prepare('SELECT * FROM gift_codes').get()).includes(made.code.replace(/-/g, '')), false, 'the code is kept only as its hash');
  assert.equal(stood.audits('gift-make').length, 1);

  const balance = (who) => stood.raw.prepare("SELECT COALESCE(SUM(amount), 0) AS n FROM aurum_ledger WHERE account = ? AND kind = 'gift'").get(who.id).n;
  assert.deepEqual(await stood.call(GIFT_PATH, { code: 'AAAAA-BBBBB-CCCCC' }, stood.troll.secret), { status: 404, body: { error: 'gift-code' } });
  const got = await stood.call(GIFT_PATH, { code: made.code.toLowerCase() }, stood.troll.secret);
  assert.deepEqual([got.status, got.body.aurum, got.body.balance], [200, 100, 100]);
  assert.deepEqual(await stood.call(GIFT_PATH, { code: made.code }, stood.troll.secret), { status: 409, body: { error: 'gift-used' } });
  assert.equal(balance(stood.troll), 100, 'once an account');
  assert.equal((await stood.call(GIFT_PATH, { code: made.code }, stood.sylvia.secret)).status, 200);
  const third = await stood.registered('Third');
  assert.equal((await stood.call(GIFT_PATH, { code: made.code }, third.secret)).body.error, 'gift-code', 'its uses are spent');
  const guest = await stood.guest();
  assert.equal((await stood.call(GIFT_PATH, { code: made.code }, guest.secret)).body.error, 'gift-guest');

  const listed = (await stood.staff('/v1/staff/gifts', {}, stood.chief.session)).body.gifts;
  assert.deepEqual([listed[0].id, listed[0].used, listed[0].state, listed[0].note], [made.id, 2, 'spent', 'launch day']);
  const second = (await stood.staff('/v1/staff/gift/make', { aurum: 50, uses: 5, days: 1 }, stood.chief.session)).body;
  assert.deepEqual((await stood.staff('/v1/staff/gift/void', { id: second.id }, stood.chief.session)).body, { ok: true, id: second.id });
  assert.equal((await stood.call(GIFT_PATH, { code: second.code }, third.secret)).body.error, 'gift-code');
  assert.equal((await stood.staff('/v1/staff/gift/void', { id: second.id }, stood.chief.session)).status, 404);
  for (let i = 0; i < GIFT_TRIES_MAX; i++) await stood.call(GIFT_PATH, { code: 'AAAAA-BBBBB-CCCCC' }, third.secret);
  assert.equal((await stood.call(GIFT_PATH, { code: 'AAAAA-BBBBB-CCCCC' }, third.secret)).status, 429, 'guessing is bounded');
  assert.equal(giftCodeOf('aaaaa bbbbb ccccc'), 'AAAAABBBBBCCCCC');
  assert.equal(giftCodeOf('AAAAA-BBBBB-CCCC0'), null);
});

test('GIFT off, nothing is made and nothing redeemed', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  assert.equal(giftsOn({}), false);
  assert.equal((await stood.staff('/v1/staff/gift/make', { aurum: 1, uses: 1, days: 1 }, stood.chief.session)).body.error, 'gifts-off');
  assert.equal((await stood.call(GIFT_PATH, { code: 'AAAAA-BBBBB-CCCCC' }, stood.troll.secret)).body.error, 'gifts-off');
});

test('PUSH a message is encrypted as RFC 8291 says, to the letter', async () => {
  const point = un('BP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A8');
  const privateKey = await subtle.importKey('jwk', { kty: 'EC', crv: 'P-256', d: 'yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw', x: Buffer.from(point.subarray(1, 33)).toString('base64url'), y: Buffer.from(point.subarray(33)).toString('base64url') }, { name: 'ECDH', namedCurve: 'P-256' }, false, ['deriveBits']);
  const sub = { p256dh: 'BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4', auth: 'BTBZMqHH6r4Tts7J_aSIgg' };
  const body = await encryptPush(sub, new TextEncoder().encode('When I grow up, I want to be a watermelon'), subtle, { pair: { privateKey, point }, salt: un('DGv6ra1nlYgDCS1FRnbzlw') });
  assert.equal(Buffer.from(body).toString('base64url'),
    'DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN',
    'the example of RFC 8291, Appendix A');
  const fresh = await encryptPush(sub, new TextEncoder().encode('x'), subtle);
  const again = await encryptPush(sub, new TextEncoder().encode('x'), subtle);
  assert.notDeepEqual([...fresh], [...again], 'a real send draws a new key and salt each time');
  assert.equal(await encryptPush({ p256dh: 'AAAA', auth: sub.auth }, new Uint8Array(1), subtle), null);
  assert.equal(await encryptPush({ p256dh: sub.p256dh, auth: 'AA' }, new Uint8Array(1), subtle), null);
});

/** A service's own push key, as its two halves. */
async function vapidKeys() {
  const pair = await subtle.generateKey({ name: 'ECDSA', namedCurve: 'P-256' }, true, ['sign', 'verify']);
  const jwk = await subtle.exportKey('jwk', pair.privateKey);
  return { VAPID_PUBLIC_KEY: Buffer.from(await subtle.exportKey('raw', pair.publicKey)).toString('base64url'), VAPID_PRIVATE_KEY: jwk.d, publicKey: pair.publicKey };
}

test('PUSH the token says who sends, to one push service, for half a day', async () => {
  const keys = await vapidKeys();
  const env = { WEB_PUSH: 'on', SITE_URL: 'https://site.example', ...keys };
  assert.equal(pushOn(env), true);
  assert.equal(pushOn({ ...env, WEB_PUSH: 'off' }), false);
  assert.equal(pushOn({ ...env, VAPID_PRIVATE_KEY: 'short' }), false);
  const token = await vapidToken(env, 'https://fcm.googleapis.com', 1_800_000_000, subtle);
  const [head, claims, mark] = token.split('.');
  assert.deepEqual(JSON.parse(Buffer.from(head, 'base64url')), { typ: 'JWT', alg: 'ES256' });
  assert.deepEqual(JSON.parse(Buffer.from(claims, 'base64url')), { aud: 'https://fcm.googleapis.com', exp: 1_800_000_000 + VAPID_TOKEN_S, sub: 'https://site.example' });
  assert.equal(await subtle.verify({ name: 'ECDSA', hash: 'SHA-256' }, keys.publicKey, un(mark), new TextEncoder().encode(`${head}.${claims}`)), true);
  assert.equal(pushEndpointOk('https://fcm.googleapis.com/fcm/send/abc'), true);
  assert.equal(pushEndpointOk('https://x.notify.windows.com/w/?token=1'), true);
  assert.equal(pushEndpointOk('https://fcm.googleapis.com.evil.example/x'), false);
  assert.equal(pushEndpointOk('http://fcm.googleapis.com/x'), false);
  assert.equal(pushEndpointOk('https://10.0.0.1/x'), false, 'the service posts to push services alone');
  assert.ok(PUSH_HOSTS.includes('updates.push.services.mozilla.com'));
});

test('PUSH an account subscribes its browsers, an answered appeal is told once, and a gone browser is forgotten', async () => {
  const keys = await vapidKeys();
  const stood = await standService({ WEB_PUSH: 'on', APPEALS: 'on', SITE_URL: 'https://site.example', VAPID_PUBLIC_KEY: keys.VAPID_PUBLIC_KEY, VAPID_PRIVATE_KEY: keys.VAPID_PRIVATE_KEY });
  const who = await stood.registered('Pushed');
  const raw = stood.env.DB._raw;
  const browser = await subtle.generateKey({ name: 'ECDH', namedCurve: 'P-256' }, true, ['deriveBits']);
  const keysOf = { p256dh: Buffer.from(await subtle.exportKey('raw', browser.publicKey)).toString('base64url'), auth: Buffer.from(globalThis.crypto.getRandomValues(new Uint8Array(16))).toString('base64url') };
  const sub = (n) => ({ endpoint: `https://fcm.googleapis.com/fcm/send/${n}`, keys: keysOf });

  assert.deepEqual((await stood.call(PUSH_PATH, {}, who.secret)).body, { on: true, key: keys.VAPID_PUBLIC_KEY, count: 0 });
  assert.equal((await stood.call(PUSH_PATH, { sub: { endpoint: 'https://evil.example/hook', keys: keysOf } }, who.secret)).body.error, 'push-sub');
  assert.equal((await stood.call(PUSH_PATH, { sub: sub(1) }, who.secret)).body.count, 1);
  assert.equal((await stood.call(PUSH_PATH, { sub: sub(1) }, who.secret)).body.count, 1, 'one browser, one row');
  for (let i = 2; i <= PUSH_SUBS_MAX; i++) assert.equal((await stood.call(PUSH_PATH, { sub: sub(i) }, who.secret)).body.count, i);
  // one more than the account may hold: nothing is kept, and the answer says so
  for (const over of [PUSH_SUBS_MAX + 1, PUSH_SUBS_MAX + 2]) assert.deepEqual(await stood.call(PUSH_PATH, { sub: sub(over) }, who.secret), { status: 409, body: { error: 'push-full' } });
  assert.equal((await stood.call(PUSH_PATH, { sub: sub(3) }, who.secret)).body.count, PUSH_SUBS_MAX, 'a browser it already keeps is kept again, full or not');
  assert.equal((await stood.call(PUSH_PATH, {}, who.secret)).body.count, PUSH_SUBS_MAX);
  assert.equal((await stood.call(PUSH_PATH, { remove: sub(2).endpoint }, who.secret)).body.count, PUSH_SUBS_MAX - 1);
  const config = await (await stood.fetch(`${BASE}${SITE_CONFIG_PATH}`)).json();
  assert.deepEqual([config.push, config.gifts], [true, false]);

  raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowS() + 3600, who.id);
  raw.prepare("INSERT INTO mod_actions (target, kind, until, actor, at) VALUES (?, 'ban', ?, 'x', ?)").run(who.id, nowS() + 3600, nowS());
  await stood.call(APPEAL_PATH, { text: 'Please read the lines again, this was not me.' }, who.secret);
  const sent = [];
  const service = async (url, init) => {
    sent.push([url, init]);
    return new Response(null, { status: url.endsWith('/1') ? 410 : 201 });
  };
  const ctx = { db: stood.env.DB, nowS: nowS(), subtle };
  assert.equal(await pushAppealsStep(ctx, stood.env, service), 0, 'an appeal not yet answered tells nobody');
  raw.prepare("UPDATE appeals SET status = 'upheld', answered_at = ?").run(nowS());
  assert.equal(await pushAppealsStep(ctx, stood.env, service), PUSH_SUBS_MAX - 2, 'every browser but the one that is gone');
  assert.equal(sent.length, PUSH_SUBS_MAX - 1);
  const [url, init] = sent[1];
  assert.match(url, /^https:\/\/fcm\.googleapis\.com\/fcm\/send\//);
  assert.equal(init.headers['content-encoding'], 'aes128gcm');
  assert.match(init.headers.authorization, new RegExp(`^vapid t=[\\w-]+\\.[\\w-]+\\.[\\w-]+, k=${keys.VAPID_PUBLIC_KEY}$`));
  assert.equal(Buffer.from(init.body).includes(Buffer.from('appeal')), false, 'the push service reads nothing of the message');
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM push_subs').get().n, PUSH_SUBS_MAX - 2, 'the browser its push service said is gone is forgotten');
  assert.equal(await pushAppealsStep(ctx, stood.env, service), 0, 'told once');
  assert.equal(await sendPush({}, { endpoint: sub(1).endpoint, ...keysOf }, {}, { subtle, nowS: 1 }), 0);
});

test('PUSH a browser a push service keeps refusing is forgotten after a few sends; a push service that is down, busy or out of reach counts against none', async () => {
  const keys = await vapidKeys();
  const stood = await standService({ WEB_PUSH: 'on', SITE_URL: 'https://site.example', VAPID_PUBLIC_KEY: keys.VAPID_PUBLIC_KEY, VAPID_PRIVATE_KEY: keys.VAPID_PRIVATE_KEY });
  const who = await stood.registered('Flaky');
  const raw = stood.env.DB._raw;
  const browser = await subtle.generateKey({ name: 'ECDH', namedCurve: 'P-256' }, true, ['deriveBits']);
  const keysOf = { p256dh: Buffer.from(await subtle.exportKey('raw', browser.publicKey)).toString('base64url'), auth: Buffer.from(globalThis.crypto.getRandomValues(new Uint8Array(16))).toString('base64url') };
  for (const name of ['dead', 'well', 'unsure', 'ours', 'away']) await stood.call(PUSH_PATH, { sub: { endpoint: `https://fcm.googleapis.com/fcm/send/${name}`, keys: keysOf } }, who.secret);
  const fails = () => Object.fromEntries(raw.prepare('SELECT endpoint, fails FROM push_subs').all().map((row) => [row.endpoint.split('/').pop(), row.fails]));
  const ctx = { db: stood.env.DB, nowS: nowS(), subtle };
  let round = 0;
  // one endpoint is refused every time, one twice and then gets through, one is refused the service's own token, and
  // one's push service is busy, then down, then out of reach, round after round
  const service = async (url) => {
    const name = url.split('/').pop();
    if (name === 'dead') return new Response(null, { status: 400 });
    if (name === 'unsure') return new Response(null, { status: round < 2 ? 413 : 201 });
    if (name === 'ours') return new Response(null, { status: round % 2 ? 401 : 403 });
    if (name === 'away' && round % 3 === 2) throw new Error('no route');
    if (name === 'away') return new Response(null, { status: round % 3 ? 503 : 429 });
    return new Response(null, { status: 201 });
  };
  const send = async () => {
    const told = await pushToAccount(ctx, stood.env, who.id, { kind: 'test' }, service);
    round += 1;
    return told;
  };
  assert.equal(await send(), 1);
  assert.deepEqual(fails(), { dead: 1, well: 0, unsure: 1, ours: 0, away: 0 }, 'only a refusal of the request itself is the browser\'s');
  assert.equal(await send(), 1);
  assert.equal(await send(), 2);
  assert.deepEqual(fails(), { dead: 3, well: 0, unsure: 0, ours: 0, away: 0 }, 'a send that gets through starts the count again');
  for (let i = 3; i < PUSH_FAILS_MAX - 1; i++) await send();
  assert.equal(fails().dead, PUSH_FAILS_MAX - 1);
  await send();
  assert.deepEqual(fails(), { well: 0, unsure: 0, ours: 0, away: 0 }, `forgotten at ${PUSH_FAILS_MAX} fails in a row`);
  // a push service that is down for every browser, however long, forgets none of them
  for (const outage of [async () => new Response(null, { status: 503 }), async () => new Response(null, { status: 429 }), async () => { throw new Error('no route'); }]) {
    for (let i = 0; i < PUSH_FAILS_MAX + 1; i++) assert.equal(await pushToAccount(ctx, stood.env, who.id, { kind: 'test' }, outage), 0);
    assert.deepEqual(fails(), { well: 0, unsure: 0, ours: 0, away: 0 });
  }
  assert.deepEqual([400, 404, 410, 413, 401, 403, 429, 500, 503, 0, 201].map(pushFailCounts), [true, true, true, true, false, false, false, false, false, false, false]);
  // a subscription no send can ever reach is the browser's own to lose: keys that cannot be read, an address that is
  // no push service's any more. Nothing is posted for it.
  const asked = [];
  const quiet = async (url) => {
    asked.push(url.split('/').pop());
    return new Response(null, { status: 201 });
  };
  raw.prepare('DELETE FROM push_subs').run();
  const point = new Uint8Array(65);
  point[0] = 4;
  raw.prepare("INSERT INTO push_subs (endpoint_hash, player_id, endpoint, p256dh, auth, made_at) VALUES ('unread', ?, 'https://fcm.googleapis.com/fcm/send/unread', ?, ?, 1)").run(who.id, Buffer.from(point).toString('base64url'), keysOf.auth);
  raw.prepare("INSERT INTO push_subs (endpoint_hash, player_id, endpoint, p256dh, auth, made_at) VALUES ('moved', ?, 'https://push.example/moved', ?, ?, 1)").run(who.id, keysOf.p256dh, keysOf.auth);
  assert.equal(await sendPush(stood.env, { endpoint: 'https://push.example/moved', ...keysOf }, {}, { subtle, nowS: 1, fetchFn: quiet }), PUSH_UNSENDABLE);
  for (let i = 0; i < PUSH_FAILS_MAX - 1; i++) await pushToAccount(ctx, stood.env, who.id, { kind: 'test' }, quiet);
  assert.deepEqual(fails(), { unread: PUSH_FAILS_MAX - 1, moved: PUSH_FAILS_MAX - 1 });
  await pushToAccount(ctx, stood.env, who.id, { kind: 'test' }, quiet);
  assert.deepEqual([fails(), asked], [{}, []]);
});

test('PUSH a telling that throws gives its claim back: a later firing tells it, and the firing\'s other appeals are still told', async () => {
  const keys = await vapidKeys();
  const stood = await standService({ WEB_PUSH: 'on', APPEALS: 'on', SITE_URL: 'https://site.example', VAPID_PUBLIC_KEY: keys.VAPID_PUBLIC_KEY, VAPID_PRIVATE_KEY: keys.VAPID_PRIVATE_KEY });
  const raw = stood.env.DB._raw;
  const browser = await subtle.generateKey({ name: 'ECDH', namedCurve: 'P-256' }, true, ['deriveBits']);
  const keysOf = { p256dh: Buffer.from(await subtle.exportKey('raw', browser.publicKey)).toString('base64url'), auth: Buffer.from(globalThis.crypto.getRandomValues(new Uint8Array(16))).toString('base64url') };
  for (let i = 0; i < PUSH_A_STEP; i++) {
    const who = await stood.registered(`Kept${i}`);
    await stood.call(PUSH_PATH, { sub: { endpoint: `https://fcm.googleapis.com/fcm/send/k${i}`, keys: keysOf } }, who.secret);
    raw.prepare("INSERT INTO appeals (id, player_id, kind, text, status, created_at, answered_at) VALUES (?, ?, 'ban', 'words words words words', 'upheld', 1, ?)").run(`k${i}`, who.id, 10 + i);
  }
  const pushed = () => raw.prepare('SELECT id FROM appeals WHERE pushed = 1 ORDER BY id').all().map((row) => row.id);
  const sent = [];
  const service = async (url) => {
    sent.push(url.split('/').pop());
    return new Response(null, { status: 201 });
  };
  // the database does not answer the first telling's own read, once: its appeal is claimed by then
  const real = stood.env.DB;
  let armed = true;
  const db = new Proxy(real, {
    get(target, key) {
      if (key !== 'prepare') return typeof target[key] === 'function' ? target[key].bind(target) : target[key];
      return (sql) => {
        if (armed && sql.startsWith('SELECT endpoint_hash, endpoint')) {
          armed = false;
          throw new Error('D1_ERROR: the database did not answer');
        }
        return target.prepare(sql);
      };
    },
  });
  const ctx = { db, nowS: nowS(), subtle };
  await assert.rejects(pushAppealsStep(ctx, stood.env, service), /did not answer/, 'the firing is recorded as one that failed');
  assert.deepEqual([pushed(), [...sent].sort()], [['k1', 'k2'], ['k1', 'k2']], 'the claim is given back, and the rest were told');
  assert.equal(await pushAppealsStep(ctx, stood.env, service), 1, 'the next firing tells the one that was not');
  assert.deepEqual([pushed(), [...sent].sort()], [['k0', 'k1', 'k2'], ['k0', 'k1', 'k2']]);
  assert.equal(await pushAppealsStep(ctx, stood.env, service), 0, 'and each is told once');
});

test('PUSH an appeal is claimed before it is told, so a firing that runs long and the next never both tell of it', async () => {
  const keys = await vapidKeys();
  const stood = await standService({ WEB_PUSH: 'on', APPEALS: 'on', SITE_URL: 'https://site.example', VAPID_PUBLIC_KEY: keys.VAPID_PUBLIC_KEY, VAPID_PRIVATE_KEY: keys.VAPID_PRIVATE_KEY });
  const raw = stood.env.DB._raw;
  const browser = await subtle.generateKey({ name: 'ECDH', namedCurve: 'P-256' }, true, ['deriveBits']);
  const keysOf = { p256dh: Buffer.from(await subtle.exportKey('raw', browser.publicKey)).toString('base64url'), auth: Buffer.from(globalThis.crypto.getRandomValues(new Uint8Array(16))).toString('base64url') };
  for (let i = 0; i < PUSH_A_STEP; i++) {
    const who = await stood.registered(`Told${i}`);
    await stood.call(PUSH_PATH, { sub: { endpoint: `https://fcm.googleapis.com/fcm/send/t${i}`, keys: keysOf } }, who.secret);
    raw.prepare("INSERT INTO appeals (id, player_id, kind, text, status, created_at, answered_at) VALUES (?, ?, 'ban', 'words words words words', 'upheld', 1, ?)").run(`a${i}`, who.id, 10 + i);
  }
  const sent = [];
  // a push service that takes its time: the next firing begins while this one is still sending
  const slow = async (url) => {
    sent.push(url.split('/').pop());
    await new Promise((go) => setTimeout(go, 20));
    return new Response(null, { status: 201 });
  };
  const ctx = { db: stood.env.DB, nowS: nowS(), subtle };
  const told = await Promise.all([pushAppealsStep(ctx, stood.env, slow), pushAppealsStep(ctx, stood.env, slow)]);
  assert.equal(told[0] + told[1], PUSH_A_STEP, 'each appeal told by one firing');
  assert.deepEqual([...sent].sort(), ['t0', 't1', 't2'], 'and each browser once');
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM appeals WHERE pushed = 0').get().n, 0);
});

test('PUSH a recovery and a sign-out everywhere forget the browsers the account was told on', async () => {
  const keys = await vapidKeys();
  const stood = await standService({ WEB_PUSH: 'on', SITE_URL: 'https://site.example', VAPID_PUBLIC_KEY: keys.VAPID_PUBLIC_KEY, VAPID_PRIVATE_KEY: keys.VAPID_PRIVATE_KEY });
  const raw = stood.env.DB._raw;
  const point = new Uint8Array(65);
  point[0] = 4;
  const sub = (n) => ({ endpoint: `https://fcm.googleapis.com/fcm/send/${n}`, keys: { p256dh: Buffer.from(point).toString('base64url'), auth: Buffer.from(new Uint8Array(16)).toString('base64url') } });
  const subs = (id) => raw.prepare('SELECT COUNT(*) AS n FROM push_subs WHERE player_id = ?').get(id).n;
  const guest = await stood.guest();
  const made = (await stood.call('/v1/auth/register', { handle: 'Owner', password: 'a good long one', set: true, ...ACCEPTED }, guest.secret)).body;
  const other = await stood.registered('Bystander');
  await stood.call(PUSH_PATH, { sub: sub('bystander') }, other.secret);
  // whoever holds the password for now subscribes a browser of their own
  const taker = (await stood.call('/v1/auth/login', { handle: 'Owner', password: 'a good long one' })).body;
  assert.equal((await stood.call(PUSH_PATH, { sub: sub('taker') }, taker.secret)).body.count, 1);
  const back = await stood.call('/v1/auth/recover', { handle: 'Owner', code: made.recoveryCodes[0], password: 'the owner has it back', set: true });
  assert.equal(back.status, 200);
  assert.deepEqual([subs(guest.id), subs(other.id)], [0, 1], 'gone with the old password, and nobody else\'s');
  // signing out everywhere is every device: a browser that is told is one
  assert.equal((await stood.call(PUSH_PATH, { sub: sub('mine') }, back.body.secret)).body.count, 1);
  assert.equal((await stood.call('/v1/auth/logout', {}, (await stood.call('/v1/auth/login', { handle: 'Owner', password: 'the owner has it back' })).body.secret)).status, 200);
  assert.equal(subs(guest.id), 1, 'signing one device out forgets nothing');
  assert.deepEqual((await stood.call('/v1/auth/logout', { all: true }, back.body.secret)).body.scope, 'all');
  assert.deepEqual([subs(guest.id), subs(other.id)], [0, 1]);
});

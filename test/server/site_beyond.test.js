// Beyond the account: the halls of champions, a character's page and share card where its owner turned it on, gift
// codes an owner makes and an account redeems, and web push to an account's own browsers.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { standStaff } from '../staffRig.mjs';
import { SITE_HALLS_PATH, SITE_CHARACTER_PATH, SITE_CARD_PATH, PUBLIC_CHARS_PATH, GIFT_PATH, PUSH_PATH, SITE_CONFIG_PATH, APPEAL_PATH } from '../../src/net/sitePaths.js';
import {
  siteHalls, publicCharacter, shareCardSvg, publicRace, publicClass, PUBLIC_RACES, PUBLIC_CLASSES, HALL_SEASONS, CHAR_ID_RE, CHAR_KEPT_S, _resetSiteHallsForTests,
} from '../../server-account/src/siteHalls.js';
import { RACES } from '../../src/systems/races.js';
import { readFileSync } from 'node:fs';
import { giftCodeOf, giftsOn, GIFT_AURUM_MAX, GIFT_TRIES_MAX, GIFT_ROUTES } from '../../server-account/src/giftCodes.js';
import {
  encryptPush, vapidToken, sendPush, pushOn, pushEndpointOk, pushAppealsStep, PUSH_SUBS_MAX, PUSH_HOSTS, VAPID_TOKEN_S,
} from '../../server-account/src/webPush.js';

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
  for (let i = 2; i <= PUSH_SUBS_MAX + 2; i++) await stood.call(PUSH_PATH, { sub: sub(i) }, who.secret);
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

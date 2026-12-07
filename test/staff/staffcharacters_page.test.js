// The staff page's Characters tab: its view models (staff/app/actionsModel.js), its staff session's door
// (staff/app/staffDoor.js) against a made-up service, and its made-up answers (staff/app/actionsMock.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  refusalWords, doorGate, standingWords, holdWords, clickId, countWords, characterLine, locationWords, characterActs,
  itemCardLines, trendGraphs, MUTE_MINUTES, FREEZE_MINUTES, BAN_DAYS, TREND_DAYS, MESSAGE_MAX,
  TRAIL_FINDINGS, trailNeeded, actedWords, transferWords, ACT_GRANTS, ACT_HINTS, CHARACTERS_POLL_MS, inPlayWords, aurumAmountOk, aurumAskWords,
} from '../../staff/app/actionsModel.js';
import { TRANSFER_REFUSALS } from '../../server-account/src/staffCharacterTransfer.js';
import {
  createStaffDoor, keptSession, discordReturnOf, DISCORD_START_PATH, DISCORD_FINISH_PATH, DISCORD_PENDING_KEY, STAFF_SESSION_HEADER, STAFF_TOKEN_KEY,
  STAFF_RENEW_PATH, STAFF_RENEW_EVERY_MS,
} from '../../staff/app/staffDoor.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
import { MUTE_MAX_MIN } from '../../src/net/moderation.js';
import { BAN_DAYS_MAX } from '../../src/net/safety/safetyLaw.js';
import { FREEZE_MINUTES_MAX } from '../../server-account/src/staffFreeze.js';
import { TRENDS_DAYS_MAX } from '../../server-account/src/staffCharacters.js';

const NOW_SECONDS = 1_800_000_000;

/** A tab's session storage, kept in a map. */
function tabStore(initial = {}) {
  const kept = new Map(Object.entries(initial));
  return {
    kept,
    getItem: (key) => (kept.has(key) ? kept.get(key) : null),
    setItem: (key, value) => kept.set(key, String(value)),
    removeItem: (key) => kept.delete(key),
  };
}

/** A made-up account service: each answer in `script` is taken in turn, and each request is written down. */
function service(script) {
  const asked = [];
  const fetch = async (url, init) => {
    asked.push({ url, headers: init.headers, body: JSON.parse(init.body) });
    const next = script.shift();
    if (next === 'throw') throw new Error('offline');
    return { ok: next.status < 400, status: next.status, json: async () => next.body };
  };
  return { asked, fetch };
}

test('the refusals read as plain words, and a word the page does not know is shown as the service said it', () => {
  assert.equal(refusalWords('staff-admin'), 'Only an Admin can do this.');
  assert.equal(refusalWords('no-gold'), 'The purse holds no gold.');
  assert.equal(refusalWords('marks-none'), 'The account holds no silver.');
  assert.equal(refusalWords('made-up-word'), 'The service refused: made-up-word.');
  assert.equal(refusalWords(undefined), 'The service refused: error.');
  assert.equal(doorGate({ ok: true }), 'open');
  assert.equal(doorGate({ ok: false, error: 'auth', status: 401 }), 'signin');
  assert.equal(doorGate({ ok: false, error: 'staff-login', status: 401 }), 'not-staff');
  assert.equal(doorGate({ ok: false, error: 'staff-admin', status: 403 }), 'not-admin');
  assert.equal(doorGate({ ok: false, error: 'not-found', status: 404 }), 'no-door');
  assert.equal(doorGate({ ok: false, error: 'offline' }), 'offline');
  assert.equal(doorGate({ ok: false, error: 'rate', status: 429 }), 'error');
});

test("a Transfer's preview in words: who moves where, the new account's room, the rows the most first; every refusal has its own words", () => {
  const preview = actionsMockAnswer('/v1/staff/character/transfer', { id: 'r00000000000000000003', to: 'Newhome' }).data;
  const words = transferWords(preview);
  assert.equal(words.summary, 'Orvald moves from Orvald to Newhome.');
  assert.equal(words.room, 'Newhome holds 2 characters of 6.');
  assert.equal(words.rows, '23 rows move with it: item_uids 14, prof_stores 6, guild_members 1, homes 1, renown_tracks 1.');
  assert.equal(transferWords({ ...preview, moves: {}, total: 0 }).rows, 'No other row moves with it.');
  assert.deepEqual(actionsMockAnswer('/v1/staff/character/transfer', { id: 'r00000000000000000005', to: 'Newhome' }).data.refusals, ['dead'], 'the made-up dead character cannot move');
  for (const word of [...TRANSFER_REFUSALS, 'transfer-conflict', 'no-storage']) assert.doesNotMatch(refusalWords(word), /^The service refused/, word);
});

test("a character's acts: Unban, Lift mute, Unfreeze and Lift trade hold only while they stand, their opposites only while they do not", () => {
  const free = { standing: {}, character: { held: null } };
  assert.deepEqual(characterActs(free, NOW_SECONDS), ['ban', 'mute', 'freeze', 'message', 'signout', 'tradehold', 'gold', 'silver', 'aurum', 'rename', 'transfer', 'watch']);
  const bound = { standing: { bannedUntil: NOW_SECONDS + 60, mutedUntil: NOW_SECONDS + 60, frozenUntil: NOW_SECONDS + 60 }, character: { held: 'staff' } };
  assert.deepEqual(characterActs(bound, NOW_SECONDS, { watched: true }), ['unban', 'unmute', 'unfreeze', 'message', 'signout', 'unhold', 'gold', 'silver', 'aurum', 'rename', 'transfer', 'unwatch']);
  const lapsed = { standing: { bannedUntil: NOW_SECONDS - 1, mutedUntil: NOW_SECONDS - 1, frozenUntil: NOW_SECONDS }, character: {} };
  assert.deepEqual(characterActs(lapsed, NOW_SECONDS).slice(0, 3), ['ban', 'mute', 'freeze'], 'a lapsed sanction stands no more');
  assert.equal(standingWords({ bannedUntil: NOW_SECONDS + 60, banForever: true }, NOW_SECONDS), 'banned for good');
  assert.match(standingWords({ mutedUntil: NOW_SECONDS + 60, frozenUntil: NOW_SECONDS + 60 }, NOW_SECONDS, 'en-US'), /^muted until .*, frozen until /);
  assert.equal(standingWords({}, NOW_SECONDS), '');
  assert.deepEqual([countWords(1, 'strike'), countWords(3, 'strike')], ['1 strike', '3 strikes']);
  assert.equal(holdWords('law'), 'held: the server found something no honest game makes');
});

test("a character's line, place and pieces in words", () => {
  const line = characterLine({ id: 'r1', name: 'Orvald', level: 21, race: 'Nord', className: 'Knight', account: { name: 'Orv' }, playing: true, held: 'staff' });
  assert.equal(line.title, 'Orvald');
  assert.equal(line.facts, 'level 21 Nord Knight · account Orv · playing now · held by staff');
  assert.match(characterLine({ name: 'Brenna', account: { name: 'B' }, savedAt: NOW_SECONDS, dead: true }, 'en-US').facts, /^account B · saved .* · dead$/);
  const placeWordsOf = (x, y) => `place at ${x},${y}`;
  assert.equal(locationWords({ pixel: { x: 207, y: 213 }, key: 'world', indoors: false, dungeon: false }, placeWordsOf), 'place at 207,213, map pixel 207, 213');
  assert.equal(locationWords({ pixel: null, key: 'dungeon:12', indoors: false, dungeon: true }, placeWordsOf), 'No map pixel, in a dungeon');
  assert.equal(locationWords(null, placeWordsOf), 'No save to read');
  const card = itemCardLines({ name: 'Ebony Longsword', group: 'Weapons', materialName: 'Ebony', where: 'carried', slot: 'RightHand', quality: 5, cond: [880, 1000], worth: 4200, enchantments: [{ name: 'Cast When Strikes', setting: 'Shock' }], key: 'k1', locked: true, flags: ['provenance'] });
  assert.deepEqual(card, [
    'Ebony Weapons', 'Lies in: carried, equipped (RightHand)', 'Quality: 5', 'Condition: 880 of 1,000', 'Worth: 4,200 gold',
    'Enchanted: Cast When Strikes, Shock', 'Ledger id: k1', 'The ledger marks it a copy', 'The judge found: provenance',
  ]);
  assert.deepEqual(itemCardLines({ where: 'bag', count: 6, worth: 30 }), ['Lies in: bag', 'Count: 6', 'Worth: 30 gold']);
});

test('the trends become four graphs, each saying whose it is, silver gained and spent apart, times in ms', () => {
  const graphs = trendGraphs({
    gold: { of: 'character', points: [[100, 5]] },
    level: { of: 'character', points: [[100, 2]] },
    renown: { of: 'account', points: [[200, 40]] },
    silver: { of: 'account', points: [[86400, 30, 10]] },
  });
  assert.deepEqual(graphs.map((graph) => [graph.id, graph.whose]), [['gold', "this character's"], ['level', "this character's"], ['renown', "the account's"], ['silver', "the account's"]]);
  assert.deepEqual(graphs[0].lines[0].points, [[100_000, 5]]);
  assert.deepEqual(graphs[3].lines.map((line) => [line.label, line.points]), [['gained', [[86_400_000, 30]]], ['spent', [[86_400_000, 10]]]]);
  assert.deepEqual(trendGraphs({}).map((graph) => graph.lines[0].points), [[], [], [], []], 'an answer with nothing draws empty graphs');
});

test("the page's choices are within the service's own bounds", () => {
  assert.ok(MUTE_MINUTES.every((minutes) => minutes > 0 && minutes <= MUTE_MAX_MIN));
  assert.ok(FREEZE_MINUTES.every((minutes) => minutes > 0 && minutes <= FREEZE_MINUTES_MAX));
  assert.ok(BAN_DAYS.every((days) => days >= 0 && days <= BAN_DAYS_MAX) && BAN_DAYS.includes(0), 'for good is offered');
  assert.ok(TREND_DAYS.every((days) => days >= 1 && days <= TRENDS_DAYS_MAX));
  assert.equal(MESSAGE_MAX, 200);
  const click = clickId(new Uint8Array(16).map((_, index) => index * 37));
  assert.match(click, /^[A-Za-z0-9_-]{16}$/, 'a press id the service takes (8 to 64 of word characters and dashes)');
  assert.notEqual(click, clickId(new Uint8Array(16).fill(5)));
});

/** SHA-256 of a word, base64url, as the service checks a verifier against its challenge. */
const challengeOf = async (word) => Buffer.from(await globalThis.crypto.subtle.digest('SHA-256', new TextEncoder().encode(word))).toString('base64url');

test("the door begins Discord's sign-in, takes the pass the tab came back with once, keeps the session in the tab, and sends it on each staff request", async () => {
  const tabStorage = tabStore();
  const { asked, fetch } = service([
    { status: 200, body: { state: 'state-1', url: 'https://discord.com/oauth2/authorize?state=state-1' } },
    { status: 200, body: { session: 'staff-token', role: 'admin', handle: 'Chief', owner: false, expiresAt: NOW_SECONDS + 3600 } },
    { status: 200, body: { players: [], next: null } },
  ]);
  const went = [];
  const door = createStaffDoor({ fetch, base: 'https://accounts.example', tabStorage, go: (url) => went.push(url), now: () => NOW_SECONDS * 1000 });
  assert.deepEqual(await door.open(), { ok: false, error: 'auth', status: 401 }, 'no session yet: sign in');
  assert.deepEqual(await door.begin(), { ok: true, data: null });
  assert.equal(asked[0].url, `https://accounts.example${DISCORD_START_PATH}`);
  const pending = JSON.parse(tabStorage.getItem(DISCORD_PENDING_KEY));
  assert.equal(pending.state, 'state-1');
  assert.equal(asked[0].body.challenge, await challengeOf(pending.verifier), 'the service is told the challenge, the tab keeps the verifier');
  assert.deepEqual(went, ['https://discord.com/oauth2/authorize?state=state-1']);

  const back = discordReturnOf('#state=state-1&pass=the-pass');
  assert.deepEqual(back, { state: 'state-1', pass: 'the-pass' });
  const collected = await door.collect(back);
  assert.equal(collected.ok, true);
  assert.equal(asked[1].url, `https://accounts.example${DISCORD_FINISH_PATH}`);
  assert.deepEqual(asked[1].body, { state: 'state-1', verifier: pending.verifier, pass: 'the-pass' });
  assert.equal(tabStorage.getItem(DISCORD_PENDING_KEY), null, 'the sign-in under way is spent');
  assert.equal(keptSession(tabStorage).session, 'staff-token');
  assert.equal(door.who().role, 'admin');

  const answer = await door.call('/v1/staff/struck', {});
  assert.deepEqual(answer, { ok: true, data: { players: [], next: null }, status: 200 });
  assert.equal(asked[2].headers[STAFF_SESSION_HEADER], 'staff-token');
  assert.equal(asked[2].headers.authorization, undefined, 'no game sign-in is ever sent');
  assert.deepEqual(await door.collect(back), { ok: false, error: 'discord-state', status: 404 }, 'a reload sends the pass no more');
  assert.equal(asked.length, 3);
  assert.equal(discordReturnOf(''), null);
  assert.equal(discordReturnOf('#state=state-1'), null);
});

test("a way back the tab did not begin, Discord's refusal, and a link that is not Discord's open nothing", async () => {
  const tabStorage = tabStore({ [DISCORD_PENDING_KEY]: JSON.stringify({ state: 'mine', verifier: 'v'.repeat(43) }) });
  const nobody = service([]);
  const stranger = createStaffDoor({ fetch: nobody.fetch, base: '', tabStorage, go: () => assert.fail('nowhere to go') });
  assert.deepEqual(await stranger.collect({ state: 'theirs', pass: 'p' }), { ok: false, error: 'discord-state', status: 404 });
  assert.equal(nobody.asked.length, 0, 'a state this tab did not begin is never sent');

  const refused = service([{ status: 403, body: { error: 'discord-role' } }]);
  const roleless = createStaffDoor({ fetch: refused.fetch, base: '', tabStorage: tabStore({ [DISCORD_PENDING_KEY]: JSON.stringify({ state: 's', verifier: 'v'.repeat(43) }) }) });
  assert.deepEqual(await roleless.collect({ state: 's', pass: 'p' }), { ok: false, error: 'discord-role', status: 403 });
  assert.equal(roleless.signedIn(), false);

  const went = [];
  const odd = service([{ status: 200, body: { state: 's', url: 'http://elsewhere.example/' } }]);
  const oddDoor = createStaffDoor({ fetch: odd.fetch, base: '', tabStorage: tabStore(), go: (url) => went.push(url) });
  assert.deepEqual(await oddDoor.begin(), { ok: false, error: 'server' });
  assert.equal(went.length, 0);
  const offline = createStaffDoor({ fetch: service(['throw']).fetch, base: '', tabStorage: tabStore(), go: () => {} });
  assert.deepEqual(await offline.begin(), { ok: false, error: 'offline' });
});

test('a session the service ended is forgotten and the tab signs in again; one past its life is never sent; signing out ends it at the service', async () => {
  const kept = { session: 'old-token', role: 'admin', handle: 'Chief', expiresAt: NOW_SECONDS + 3600 };
  const tabStorage = tabStore({ [STAFF_TOKEN_KEY]: JSON.stringify(kept) });
  const ended = service([{ status: 401, body: { error: 'staff-session' } }]);
  const door = createStaffDoor({ fetch: ended.fetch, base: '', tabStorage, now: () => NOW_SECONDS * 1000 });
  assert.deepEqual(await door.call('/v1/staff/unban', { target: 'p1' }), { ok: false, error: 'auth', status: 401 });
  assert.equal(keptSession(tabStorage), null, 'an ended session is forgotten');
  assert.equal(ended.asked.length, 1);

  const nobody = service([]);
  const stale = createStaffDoor({ fetch: nobody.fetch, base: '', tabStorage: tabStore({ [STAFF_TOKEN_KEY]: JSON.stringify({ ...kept, expiresAt: NOW_SECONDS - 1 }) }), now: () => NOW_SECONDS * 1000 });
  assert.deepEqual(await stale.call('/v1/staff/banned'), { ok: false, error: 'auth', status: 401 });
  assert.equal(nobody.asked.length, 0, 'past its life, nothing is asked');

  const { asked, fetch } = service([{ status: 200, body: { ok: true } }]);
  const fresh = tabStore({ [STAFF_TOKEN_KEY]: JSON.stringify({ ...kept, session: 'fresh' }) });
  const leaving = createStaffDoor({ fetch, base: '', tabStorage: fresh, now: () => NOW_SECONDS * 1000 });
  await leaving.signOut();
  assert.equal(asked[0].url, '/v1/staff/logout');
  assert.equal(asked[0].headers[STAFF_SESSION_HEADER], 'fresh');
  assert.equal(keptSession(fresh), null);
  assert.equal(leaving.who(), null);
});

test("the open page asks the service to renew Discord's word every few minutes, as a poll, and only while it holds a session", async () => {
  const kept = { session: 'renewing', role: 'admin', handle: 'Chief', expiresAt: NOW_SECONDS + 3600 };
  const { asked, fetch } = service([{ status: 200, body: { ok: true } }]);
  let clock = NOW_SECONDS * 1000;
  const door = createStaffDoor({ fetch, base: '', tabStorage: tabStore({ [STAFF_TOKEN_KEY]: JSON.stringify(kept) }), now: () => clock });
  let tick = null;
  let every = 0;
  let stopped = false;
  const stop = door.keepRenewed({ repeat: (run, ms) => { tick = run; every = ms; return 'timer'; }, stopRepeat: (timer) => { stopped = timer === 'timer'; } });
  assert.equal(every, STAFF_RENEW_EVERY_MS);
  assert.ok(STAFF_RENEW_EVERY_MS <= 5 * 60_000, 'often enough that the ten-minute renewal comes before the fifteen');
  tick();
  await new Promise((settled) => setTimeout(settled, 0));
  assert.deepEqual([asked[0].url, asked[0].body, asked[0].headers[STAFF_SESSION_HEADER]], [STAFF_RENEW_PATH, { poll: true }, 'renewing']);
  clock = (NOW_SECONDS + 3601) * 1000;
  tick();
  await new Promise((settled) => setTimeout(settled, 0));
  assert.equal(asked.length, 1, 'a session past its life asks nothing');
  stop();
  assert.equal(stopped, true);
});

test('made-up answers stand in for the list, a record, its trends and pieces, and every act, and ask no service', async () => {
  const nobody = service([]);
  const door = createStaffDoor({ fetch: nobody.fetch, base: '', tabStorage: tabStore(), mockAnswer: (path, body) => actionsMockAnswer(path, body, NOW_SECONDS * 1000) });
  assert.equal((await door.open()).data.role, 'admin');
  const playing = (await door.call('/v1/staff/characters', {})).data.characters;
  const resting = (await door.call('/v1/staff/characters', { inactive: true })).data.characters;
  assert.ok(playing.length && playing.every((row) => row.playing) && resting.length && resting.every((row) => !row.playing));
  assert.deepEqual((await door.call('/v1/staff/characters', { inactive: true, q: 'orv' })).data.characters.map((row) => row.name), ['Orvald']);
  const record = (await door.call('/v1/staff/character', { id: resting[0].id })).data;
  assert.equal(record.character.id, resting[0].id);
  assert.ok(record.account.id && record.location.pixel && record.gold && record.renown && record.silver.of === 'account');
  const trends = (await door.call('/v1/staff/character/trends', { id: resting[0].id, days: 7 })).data;
  assert.ok(trendGraphs(trends).every((graph) => graph.lines.every((line) => line.points.length > 0)), 'every graph has readings');
  const items = (await door.call('/v1/staff/character/items', { id: resting[0].id })).data;
  assert.ok(items.items.some((item) => item.slot != null) && items.held.length);
  assert.ok(items.items.every((item) => itemCardLines(item).length >= 2));
  assert.equal((await door.call('/v1/staff/item/revoke', { id: resting[0].id, at: [0, 1] })).data.piece.name, 'Steel Cuirass', 'a revoke shows its piece first');
  assert.deepEqual((await door.call('/v1/staff/item/hold', { id: resting[0].id, at: [0, 0] })).data, { ok: true });
  assert.equal(nobody.asked.length, 0);
});

test("a revoke asks for the trail only where this character's own copy mark has none, as the service refuses it", () => {
  const look = (copies, more = {}) => ({ contested: true, key: 'piece-key', trail: { copies }, ...more });
  assert.equal(trailNeeded(look([{ char_id: 'r1', at: 1, trail_at: null }]), 'r1'), true, 'its own mark, unchecked');
  assert.equal(trailNeeded(look([{ char_id: 'r1', at: 1, trail_at: 5 }]), 'r1'), false, 'its own mark, checked');
  assert.equal(trailNeeded(look([{ char_id: 'r2', at: 1, trail_at: null }]), 'r1'), false, "another character's mark");
  assert.equal(trailNeeded(look([{ char_id: 'r1', trail_at: null }], { contested: false }), 'r1'), false, 'not contested');
  assert.equal(trailNeeded(look([{ char_id: 'r1', trail_at: null }], { key: null }), 'r1'), false, 'no ledger key to check');
  assert.equal(trailNeeded(null, 'r1'), false);
  assert.deepEqual(TRAIL_FINDINGS.map((finding) => finding.key), ['copier', 'innocent', 'unclear']);
});

test('an act on a character in play says its player went to the title screen, and one on a character at rest does not', () => {
  assert.equal(actedWords('Held Ebony Longsword.', { ok: true, live: true }), 'Held Ebony Longsword. Their game went to the title screen.');
  assert.equal(actedWords('Held Ebony Longsword.', { ok: true, live: false, playing: true }), 'Held Ebony Longsword.', 'the home let nothing go');
  assert.equal(actedWords('Held Ebony Longsword.', null), 'Held Ebony Longsword.');
});

test("every act on a character has a hint that says what it does, in a few plain words", () => {
  assert.deepEqual(Object.keys(ACT_HINTS).sort(), Object.keys(ACT_GRANTS).sort());
  for (const [act, hint] of Object.entries(ACT_HINTS)) {
    assert.ok(hint.split(/\s+/).length <= 25 && hint.endsWith('.'), act);
  }
  assert.ok(characterActs({ standing: {}, character: {} }, 0).includes('aurum'), 'an Admin is offered Give Aurum');
  assert.ok(!characterActs({ standing: {}, character: {} }, 0, { may: (grant) => grant !== 'give-aurum' }).includes('aurum'), 'and nobody else');
});

test('the list says how many play now, and is read again every few seconds while it is shown', () => {
  assert.deepEqual([inPlayWords(0), inPlayWords(1), inPlayWords(12_345)], ['0 in play now', '1 in play now', '12,345 in play now']);
  assert.deepEqual([inPlayWords(undefined), inPlayWords(-1), inPlayWords(2.5)], ['', '', '']);
  assert.ok(CHARACTERS_POLL_MS >= 5000 && CHARACTERS_POLL_MS <= 60_000);
  const mock = actionsMockAnswer('/v1/staff/characters', {}, NOW_SECONDS * 1000).data;
  assert.equal(mock.inPlay, mock.characters.filter((row) => row.playing).length);
});

test('Give Aurum asks a whole amount, then names it, the account and its balance after, with a warning', () => {
  assert.deepEqual([1, 500, 0, -3, 2.5, NaN, '10'].map(aurumAmountOk), [true, true, false, false, false, false, false]);
  const words = aurumAskWords({ preview: true, account: { id: 'a1', name: 'Buyer' }, amount: 1500, balance: 200, after: 1700 });
  assert.equal(words.ask, 'Give 1,500 Aurum to Buyer?');
  assert.equal(words.balance, 'Buyer holds 200 Aurum now, and 1,700 after.');
  assert.match(words.warning, /cannot take it back/);
  assert.equal(aurumAskWords({ amount: 5 }).ask, 'Give 5 Aurum to this account?');
  for (const error of ['aurum-guest', 'aurum-most']) assert.notEqual(refusalWords(error), refusalWords('no-such-word'), error);
  const preview = actionsMockAnswer('/v1/staff/aurum/give', { target: 'mock000001', amount: 300 }, NOW_SECONDS * 1000).data;
  assert.deepEqual([preview.preview, preview.amount, preview.after - preview.balance], [true, 300, 300]);
  const given = actionsMockAnswer('/v1/staff/aurum/give', { target: 'mock000001', amount: 300, confirm: true, click: 'press-0001', note: 'n' }, NOW_SECONDS * 1000).data;
  assert.deepEqual([given.ok, given.given, given.again], [true, 300, false]);
});

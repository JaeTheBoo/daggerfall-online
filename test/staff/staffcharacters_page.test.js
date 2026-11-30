// The staff page's Characters tab: its view models (staff/app/actionsModel.js), its staff session's door
// (staff/app/staffDoor.js) against a made-up service, and its made-up answers (staff/app/actionsMock.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  refusalWords, doorGate, standingWords, holdWords, clickId, countWords, characterLine, locationWords, characterActs,
  itemCardLines, trendGraphs, MUTE_MINUTES, FREEZE_MINUTES, BAN_DAYS, TREND_DAYS, MESSAGE_MAX,
  TRAIL_FINDINGS, trailNeeded, actedWords,
} from '../../staff/app/actionsModel.js';
import { createStaffDoor, keptSession, GAME_DOOR_PATH, STAFF_SESSION_HEADER, STAFF_TOKEN_KEY } from '../../staff/app/staffDoor.js';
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
  assert.equal(refusalWords('staff-admin'), 'Only an Aedra can do this.');
  assert.equal(refusalWords('no-gold'), 'The purse holds no gold.');
  assert.equal(refusalWords('marks-none'), 'The account holds no silver.');
  assert.equal(refusalWords('made-up-word'), 'The service refused: made-up-word.');
  assert.equal(refusalWords(undefined), 'The service refused: error.');
  assert.equal(doorGate({ ok: true }), 'open');
  assert.equal(doorGate({ ok: false, error: 'auth', status: 401 }), 'signin');
  assert.equal(doorGate({ ok: false, error: 'staff-login', status: 401 }), 'not-staff');
  assert.equal(doorGate({ ok: false, error: 'staff-admin', status: 403 }), 'not-aedra');
  assert.equal(doorGate({ ok: false, error: 'not-found', status: 404 }), 'no-door');
  assert.equal(doorGate({ ok: false, error: 'offline' }), 'offline');
  assert.equal(doorGate({ ok: false, error: 'rate', status: 429 }), 'error');
});

test("a character's acts: Unban, Lift mute, Unfreeze and Lift trade hold only while they stand, their opposites only while they do not", () => {
  const free = { standing: {}, character: { held: null } };
  assert.deepEqual(characterActs(free, NOW_SECONDS), ['ban', 'mute', 'freeze', 'message', 'signout', 'tradehold', 'gold', 'silver']);
  const bound = { standing: { bannedUntil: NOW_SECONDS + 60, mutedUntil: NOW_SECONDS + 60, frozenUntil: NOW_SECONDS + 60 }, character: { held: 'staff' } };
  assert.deepEqual(characterActs(bound, NOW_SECONDS), ['unban', 'unmute', 'unfreeze', 'message', 'signout', 'unhold', 'gold', 'silver']);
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

test('the door opens a staff session with the game sign-in, keeps it in the tab, and sends it on each staff request', async () => {
  const tabStorage = tabStore();
  const { asked, fetch } = service([
    { status: 200, body: { session: 'staff-token', role: 'admin', handle: 'Chief', owner: false, expiresAt: NOW_SECONDS + 3600 } },
    { status: 200, body: { players: [], next: null } },
  ]);
  const door = createStaffDoor({ fetch, base: 'https://accounts.example', tabStorage, gameSession: () => ({ secret: 'game-secret' }), now: () => NOW_SECONDS * 1000 });
  const answer = await door.call('/v1/staff/struck', {});
  assert.deepEqual(answer, { ok: true, data: { players: [], next: null }, status: 200 });
  assert.equal(asked[0].url, `https://accounts.example${GAME_DOOR_PATH}`);
  assert.equal(asked[0].headers.authorization, 'Bearer game-secret');
  assert.equal(asked[1].url, 'https://accounts.example/v1/staff/struck');
  assert.equal(asked[1].headers[STAFF_SESSION_HEADER], 'staff-token');
  assert.equal(asked[1].headers.authorization, undefined, 'the game secret goes to the door alone');
  assert.equal(keptSession(tabStorage).session, 'staff-token');
  assert.equal(door.who().role, 'admin');
});

test('a session the service ended is opened again once; a second refusal, no game sign-in, or no answer is passed on', async () => {
  const kept = { session: 'old-token', role: 'admin', handle: 'Chief', expiresAt: NOW_SECONDS + 3600 };
  const tabStorage = tabStore({ [STAFF_TOKEN_KEY]: JSON.stringify(kept) });
  const { asked, fetch } = service([
    { status: 401, body: { error: 'staff-session' } },
    { status: 200, body: { session: 'new-token', role: 'admin', handle: 'Chief', expiresAt: NOW_SECONDS + 3600 } },
    { status: 200, body: { ok: true } },
  ]);
  const door = createStaffDoor({ fetch, base: '', tabStorage, gameSession: () => ({ secret: 'game-secret' }), now: () => NOW_SECONDS * 1000 });
  assert.deepEqual((await door.call('/v1/staff/unban', { target: 'p1' })).data, { ok: true });
  assert.deepEqual(asked.map((request) => request.headers[STAFF_SESSION_HEADER] ?? request.headers.authorization), ['old-token', 'Bearer game-secret', 'new-token']);
  assert.deepEqual(asked[2].body, { target: 'p1' });

  const refusedTwice = service([
    { status: 401, body: { error: 'staff-session' } },
    { status: 401, body: { error: 'staff-login' } },
  ]);
  const shutDoor = createStaffDoor({ fetch: refusedTwice.fetch, base: '', tabStorage, gameSession: () => ({ secret: 'game-secret' }), now: () => NOW_SECONDS * 1000 });
  assert.deepEqual(await shutDoor.call('/v1/staff/struck'), { ok: false, error: 'staff-login', status: 401 });
  assert.equal(keptSession(tabStorage), null, 'a refused session is forgotten');

  const nobody = service([]);
  const signedOut = createStaffDoor({ fetch: nobody.fetch, base: '', tabStorage: tabStore(), gameSession: () => null });
  assert.deepEqual(await signedOut.call('/v1/staff/struck'), { ok: false, error: 'auth', status: 401 });
  assert.equal(nobody.asked.length, 0, 'no game sign-in, nothing asked');

  const offline = createStaffDoor({ fetch: service(['throw']).fetch, base: '', tabStorage: tabStore(), gameSession: () => ({ secret: 'game-secret' }) });
  assert.deepEqual(await offline.open(), { ok: false, error: 'offline' });
});

test('a kept session past its life is not sent: the door is asked first, and signing out ends it at the service', async () => {
  const tabStorage = tabStore({ [STAFF_TOKEN_KEY]: JSON.stringify({ session: 'stale', role: 'admin', expiresAt: NOW_SECONDS - 1 }) });
  const { asked, fetch } = service([
    { status: 200, body: { session: 'fresh', role: 'moderator', handle: 'Asynian', expiresAt: NOW_SECONDS + 60 } },
    { status: 200, body: { banned: [], next: null } },
    { status: 200, body: { ok: true } },
  ]);
  const door = createStaffDoor({ fetch, base: '', tabStorage, gameSession: () => ({ secret: 'game-secret' }), now: () => NOW_SECONDS * 1000 });
  await door.call('/v1/staff/banned');
  assert.deepEqual(asked.map((request) => request.url), [GAME_DOOR_PATH, '/v1/staff/banned']);
  await door.signOut();
  assert.equal(asked[2].url, '/v1/staff/logout');
  assert.equal(asked[2].headers[STAFF_SESSION_HEADER], 'fresh');
  assert.equal(keptSession(tabStorage), null);
  assert.equal(door.who(), null);
});

test('made-up answers stand in for the list, a record, its trends and pieces, and every act, and ask no service', async () => {
  const nobody = service([]);
  const door = createStaffDoor({ fetch: nobody.fetch, base: '', tabStorage: tabStore(), gameSession: () => null, mockAnswer: (path, body) => actionsMockAnswer(path, body, NOW_SECONDS * 1000) });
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

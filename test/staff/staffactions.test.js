// The staff page's Actions tab: its view models (staff/app/actionsModel.js), its staff session's door
// (staff/app/staffDoor.js) against a made-up service, and its made-up answers (staff/app/actionsMock.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  refusalWords, doorGate, standingWords, accountActs, pieceActs, pieceView, holdWords, clickId, countWords,
  MUTE_MINUTES, BAN_DAYS, TAKE_REASONS, TRAIL_FINDINGS,
} from '../../staff/app/actionsModel.js';
import { createStaffDoor, keptSession, GAME_DOOR_PATH, STAFF_SESSION_HEADER, STAFF_TOKEN_KEY } from '../../staff/app/staffDoor.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
// the service's entry first: its modules load in its own order, as every server test loads them
import '../../server-account/src/index.js';
import { REMOVE_REASONS } from '../../server-account/src/staffRealm.js';
import { MUTE_MAX_MIN } from '../../src/net/moderation.js';
import { BAN_DAYS_MAX } from '../../src/net/safety/safetyLaw.js';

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
  assert.equal(refusalWords('staff-trail'), "Check this piece's trail first.");
  assert.equal(refusalWords('protected'), 'This account is protected from that act.');
  assert.equal(refusalWords('made-up-word'), 'The service refused: made-up-word.');
  assert.equal(refusalWords(undefined), 'The service refused: error.');
  assert.equal(doorGate({ ok: true }), 'open');
  assert.equal(doorGate({ ok: false, error: 'auth', status: 401 }), 'signin');
  assert.equal(doorGate({ ok: false, error: 'staff-login', status: 401 }), 'not-staff');
  assert.equal(doorGate({ ok: false, error: 'not-found', status: 404 }), 'no-door');
  assert.equal(doorGate({ ok: false, error: 'offline' }), 'offline');
  assert.equal(doorGate({ ok: false, error: 'rate', status: 429 }), 'error');
});

test("an account's row offers the ladder's next rung first, Unban only while banned, and Lift mute only while muted", () => {
  assert.deepEqual(accountActs({ next: 'mute' }, NOW_SECONDS), ['mute', 'ban']);
  assert.deepEqual(accountActs({ next: 'ban' }, NOW_SECONDS), ['ban', 'mute']);
  assert.deepEqual(accountActs({ bannedUntil: NOW_SECONDS + 60, mutedUntil: NOW_SECONDS + 60 }, NOW_SECONDS), ['unban']);
  assert.deepEqual(accountActs({ mutedUntil: NOW_SECONDS + 60 }, NOW_SECONDS), ['mute', 'ban', 'unmute']);
  assert.deepEqual(accountActs({ bannedUntil: NOW_SECONDS - 60, mutedUntil: NOW_SECONDS - 1 }, NOW_SECONDS), ['mute', 'ban'], 'a lapsed ban and mute stand no more');
  assert.equal(standingWords({ bannedUntil: NOW_SECONDS + 60, banForever: true }, NOW_SECONDS), 'banned for good');
  assert.match(standingWords({ bannedUntil: NOW_SECONDS + 60 }, NOW_SECONDS, 'en-US'), /^banned until /);
  assert.match(standingWords({ mutedUntil: NOW_SECONDS + 60 }, NOW_SECONDS, 'en-US'), /^muted until /);
  assert.equal(standingWords({}, NOW_SECONDS), '');
  assert.deepEqual([countWords(1, 'strike'), countWords(3, 'strike')], ['1 strike', '3 strikes']);
});

test('a copied piece is removed only after its trail is checked, as the service asks, and its row names both holders', () => {
  const unchecked = { uid: 'u1', item: { t: 120, name: 'Ebony Longsword' }, copy: { char: 'r1', name: 'Copyhand', handle: 'Copyhand' }, first: { char: 'r2', name: 'Brenna' }, trail: null, level: 'high', why: ['no trail check'] };
  assert.deepEqual(pieceActs(unchecked), ['trail']);
  assert.deepEqual(pieceActs({ ...unchecked, trail: { found: 'copier' } }), ['trail', 'take']);
  assert.deepEqual(pieceActs({ ...unchecked, trail: { found: 'copier' }, copy: null }), ['trail'], 'no copy holder, nothing to remove from');
  const view = pieceView(unchecked);
  assert.equal(view.title, 'Ebony Longsword');
  assert.equal(view.copyHolder, 'Copyhand', 'an account named as its character is said once');
  assert.equal(view.firstHolder, 'Brenna');
  assert.equal(pieceView({ ...unchecked, copy: { char: 'r1', name: 'Sela', handle: 'Copyhand' } }).copyHolder, 'Sela (Copyhand)');
  assert.equal(view.trail, 'Not checked');
  assert.equal(pieceView({ item: { t: 7 } }).title, 'Item 7');
  assert.equal(holdWords('law'), 'held: the server found something no honest game makes');
  assert.equal(holdWords('budget'), 'held: it gained more than its allowance');
});

test("the page's choices are the service's own: its reasons, findings and bounds", () => {
  assert.deepEqual(TAKE_REASONS.map((reason) => reason.key), [...REMOVE_REASONS]);
  assert.deepEqual(TRAIL_FINDINGS.map((finding) => finding.key), ['copier', 'innocent', 'unclear']);
  assert.ok(MUTE_MINUTES.every((minutes) => minutes > 0 && minutes <= MUTE_MAX_MIN));
  assert.ok(BAN_DAYS.every((days) => days >= 0 && days <= BAN_DAYS_MAX) && BAN_DAYS.includes(0), 'for good is offered');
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

test('made-up answers stand in for every list and act, in the shapes the tab reads, and ask no service', async () => {
  const nobody = service([]);
  const door = createStaffDoor({ fetch: nobody.fetch, base: '', tabStorage: tabStore(), gameSession: () => null, mockAnswer: (path, body) => actionsMockAnswer(path, body, NOW_SECONDS * 1000) });
  assert.equal((await door.open()).data.role, 'admin');
  const struck = (await door.call('/v1/staff/struck')).data.players;
  assert.ok(struck.length && struck.every((row) => row.id && row.name && Number.isFinite(row.strikes)));
  const banned = (await door.call('/v1/staff/banned')).data.banned;
  assert.ok(banned.some((row) => row.banForever) && banned.every((row) => row.bannedUntil > NOW_SECONDS));
  const pieces = (await door.call('/v1/staff/contested', {})).data.pieces;
  assert.ok(pieces.some((piece) => pieceActs(piece).includes('take')) && pieces.some((piece) => !pieceActs(piece).includes('take')));
  const unchecked = (await door.call('/v1/staff/contested', { open: true })).data.pieces;
  assert.ok(unchecked.length && unchecked.every((piece) => !piece.trail), 'unchecked only, as the service filters');
  assert.ok((await door.call('/v1/staff/trade-holds')).data.characters.length);
  assert.equal((await door.call('/v1/staff/strikes', { name: 'Orvald' })).data.record.name, 'Orvald');
  assert.equal((await door.call('/v1/staff/item/take', { id: 'r1', key: 'k' })).data.seq, 7, 'a removal shows its piece first');
  assert.deepEqual((await door.call('/v1/staff/ban', { target: 'p1' })).data, { ok: true });
  assert.equal(nobody.asked.length, 0);
});

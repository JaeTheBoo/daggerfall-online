// Signing in again without leaving the staff page: the door tells the page when its session lapses
// (staff/app/staffDoor.js onLapse), begins a sign-in for a window of its own, and the sign-in window hands its pass
// back to the tab that began it (staff/app/signInAgain.js handBack, hearBack). The red bar itself is the page's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createStaffDoor, STAFF_TOKEN_KEY, DISCORD_PENDING_KEY, STAFF_RENEW_PATH, LAPSE_ERRORS } from '../../staff/app/staffDoor.js';
import { handBack, hearBack, SIGN_IN_CHANNEL, SIGN_IN_AGAIN_WORDS } from '../../staff/app/signInAgain.js';
import { gateOf } from '../../staff/app/data.js';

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
    asked.push({ url, body: JSON.parse(init.body) });
    const next = script.shift();
    return { ok: next.status < 400, status: next.status, json: async () => next.body };
  };
  return { asked, fetch };
}

/** A door holding a staff session good until `expiresAt`, on a clock the test moves. */
function signedInDoor(script, { expiresAt = NOW_SECONDS + 3600 } = {}) {
  const clock = { seconds: NOW_SECONDS };
  const tabStorage = tabStore({ [STAFF_TOKEN_KEY]: JSON.stringify({ session: 'staff-token', expiresAt, role: 'admin', handle: 'Chief' }) });
  const said = service(script);
  const door = createStaffDoor({ fetch: said.fetch, base: '', tabStorage, go: () => assert.fail('the page never leaves'), now: () => clock.seconds * 1000 });
  let lapses = 0;
  door.onLapse(() => {
    lapses += 1;
  });
  return { door, clock, tabStorage, asked: said.asked, lapses: () => lapses };
}

/** Channels by name in one browser: a message reaches every other channel of that name, never its sender. */
function channelBus() {
  const open = new Set();
  return (name) => {
    const channel = {
      name,
      onmessage: null,
      postMessage(data) {
        for (const other of open) if (other !== channel && other.name === name) queueMicrotask(() => other.onmessage?.({ data }));
      },
      close() {
        open.delete(channel);
      },
    };
    open.add(channel);
    return channel;
  };
}

test('an ended session and a Discord word that cannot be renewed are lapses; a slow Discord is not', async () => {
  assert.deepEqual([...LAPSE_ERRORS].sort(), ['discord-again', 'staff-session']);
  const ended = signedInDoor([{ status: 401, body: { error: 'staff-session' } }]);
  assert.deepEqual(await ended.door.call('/v1/staff/struck', {}), { ok: false, error: 'auth', status: 401 });
  assert.equal(ended.lapses(), 1);
  assert.equal(ended.door.signedIn(), false, 'the session the service ended is forgotten');
  assert.equal(ended.tabStorage.getItem(STAFF_TOKEN_KEY), null);

  const unvouched = signedInDoor([{ status: 403, body: { error: 'discord-again' } }]);
  assert.equal((await unvouched.door.call('/v1/staff/struck', {})).error, 'discord-again');
  assert.equal(unvouched.lapses(), 1);

  const slow = signedInDoor([{ status: 503, body: { error: 'discord-wait' } }, { status: 403, body: { error: 'staff-admin' } }]);
  await slow.door.call('/v1/staff/struck', {});
  await slow.door.call('/v1/staff/ban', {});
  assert.equal(slow.lapses(), 0, 'a wait or a refusal of the act is no lapse');
});

test("a session past its hours lapses at the next request and at the page's renewal, and asks the service nothing", async () => {
  const run = signedInDoor([{ status: 200, body: { ok: true } }]);
  const ticks = [];
  run.door.keepRenewed({ repeat: (tick) => ticks.push(tick), stopRepeat: () => {} });
  ticks[0]();
  await Promise.resolve();
  assert.deepEqual(run.asked.map((request) => [request.url, request.body]), [[STAFF_RENEW_PATH, { poll: true }]]);
  assert.equal(run.lapses(), 0);
  run.clock.seconds += 3601;
  ticks[0]();
  assert.equal(run.lapses(), 1, 'the renewal finds it ran out, while the member is away');
  assert.equal((await run.door.call('/v1/staff/struck', {})).error, 'auth');
  assert.equal(run.lapses(), 2);
  assert.equal(run.asked.length, 1);
});

test('signing out on purpose is no lapse, and a listener stops hearing or fails alone', async () => {
  const run = signedInDoor([{ status: 200, body: { ok: true } }]);
  let other = 0;
  const stop = run.door.onLapse(() => {
    other += 1;
  });
  run.door.onLapse(() => {
    throw new Error('a broken listener');
  });
  run.clock.seconds += 3601;
  await run.door.call('/v1/staff/struck', {});
  assert.deepEqual([run.lapses(), other], [1, 1], 'a listener that throws keeps no other from hearing');
  stop();
  await run.door.call('/v1/staff/struck', {});
  assert.deepEqual([run.lapses(), other], [2, 1]);
  const leaving = signedInDoor([{ status: 200, body: { ok: true } }]);
  await leaving.door.signOut();
  await leaving.door.call('/v1/staff/struck', {});
  assert.equal(leaving.lapses(), 0);
});

test("a sign-in begun for a window sends that window to Discord, and the tab knows the sign-in as its own", async () => {
  const tabStorage = tabStore();
  const said = service([{ status: 200, body: { state: 'state-9', url: 'https://discord.com/oauth2/authorize?state=state-9' } }]);
  const door = createStaffDoor({ fetch: said.fetch, base: '', tabStorage, go: () => assert.fail('the page itself stays') });
  const windowWent = [];
  assert.deepEqual(await door.begin({ goTo: (url) => windowWent.push(url) }), { ok: true, data: null });
  assert.deepEqual(windowWent, ['https://discord.com/oauth2/authorize?state=state-9']);
  assert.equal(JSON.parse(tabStorage.getItem(DISCORD_PENDING_KEY)).state, 'state-9', 'the verifier stays in this tab');
  assert.deepEqual([door.pendingFor('state-9'), door.pendingFor('state-8'), door.pendingFor(undefined)], [true, false, false]);
});

test('a sign-in window hands its pass to the tab that began it, and to no other', async () => {
  const channelOf = channelBus();
  const heard = [];
  const stopMine = hearBack({ pendingFor: (state) => state === 'mine', onBack: (back) => heard.push(back), channelOf });
  const stopOther = hearBack({ pendingFor: (state) => state === 'theirs', onBack: () => assert.fail('not its sign-in'), channelOf });
  const never = (done, ms) => assert.ok(ms > 0);
  assert.equal(await handBack({ state: 'mine', pass: 'the-pass' }, { channelOf, wait: never }), true);
  assert.deepEqual(heard, [{ state: 'mine', pass: 'the-pass' }]);

  // nobody began it: the window waits its while, then finishes the sign-in itself
  let waited = null;
  const untaken = handBack({ state: 'nobodys', pass: 'p' }, { channelOf, wait: (done, ms) => (waited = { done, ms }) });
  await Promise.resolve();
  waited.done();
  assert.equal(await untaken, false);
  assert.equal(heard.length, 1);
  stopMine();
  stopOther();
  assert.equal(await handBack({ state: 'mine', pass: 'p' }, { channelOf: () => null }), false, 'a browser with no channel finishes in the window');
  assert.equal(SIGN_IN_CHANNEL, 'dfo-staff-sign-in');
});

test("two sign-in windows at once: each hears only its own pass taken", async () => {
  const channelOf = channelBus();
  hearBack({ pendingFor: (state) => state === 'mine', onBack: () => {}, channelOf });
  let staleWait = null;
  const stale = handBack({ state: 'older', pass: 'p1' }, { channelOf, wait: (done) => (staleWait = done) });
  assert.equal(await handBack({ state: 'mine', pass: 'p2' }, { channelOf, wait: () => {} }), true);
  await new Promise((resolve) => setTimeout(resolve, 0));
  staleWait();
  assert.equal(await stale, false, "the older window is not fooled by the newer one's word");
});

test("a hearer passes over what is no sign-in window's pass", async () => {
  const channelOf = channelBus();
  const heard = [];
  hearBack({ pendingFor: () => true, onBack: (back) => heard.push(back), channelOf });
  const stranger = channelOf(SIGN_IN_CHANNEL);
  for (const data of [null, { kind: 'taken', state: 's' }, { kind: 'back', state: 's' }, { kind: 'back', state: 7, pass: 'p' }]) stranger.postMessage(data);
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(heard, []);
});

test('the Metrics read asks for a sign-in where Discord no longer vouches, and the red bar speaks plainly', () => {
  assert.equal(gateOf({ ok: false, error: 'discord-again', status: 403 }), 'signin');
  assert.equal(gateOf({ ok: false, error: 'staff-admin', status: 403 }), 'staff');
  for (const [key, words] of Object.entries(SIGN_IN_AGAIN_WORDS)) {
    for (const sentence of words.split(/(?<=\.)\s+/)) assert.ok(sentence.split(/\s+/).length <= 25, key);
  }
});

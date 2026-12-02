// Discord's word on a player's role renewed by the account service itself (server-account/src/discordLogin.js
// discordRenew), on the real service over a stand-in Discord that gives refresh tokens and replaces each at its use:
// a stale link that still holds the role plays on, one whose role is gone is refused as before. And in play, a
// refusal the service could not renew opens the sign-in card over the game (src/ui/discordAgainPrompt.js), keeps the
// session until the sign-in replaces it, and the page's token mint goes on after it.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { DISCORD_TOKEN, DISCORD_API, DISCORD_FRESH_S, DISCORD_RENEW_RETRY_S } from '../../server-account/src/discordLogin.js';
import { AccountFlow } from '../../src/ui/accountFlow.js';
import { accountCard } from '../../src/ui/enhanced/enhancedAccount.js';
import { discordAgainPrompt, DISCORD_AGAIN_QUIET_MS } from '../../src/ui/discordAgainPrompt.js';
import { accountTokenMinter, keepSession, storedSession, onDiscordAgain, call, SERVICE_KEY } from '../../src/net/accountClient.js';
import { collectReturn, finishAt } from '../../src/net/discordReturn.js';

const GUILD = '900000000000000001';
const QA = '900000000000000011';
const ADMIN = '900000000000000013';
const OTHER = '900000000000000099';
const BASE = 'https://accounts.invalid';
const ON = Object.freeze({
  DISCORD_LOGIN: 'only',
  DISCORD_CLIENT_ID: '900000000000000002',
  DISCORD_CLIENT_SECRET: 'a-client-secret-of-the-test',
  DISCORD_LOGIN_GUILD: GUILD,
  DISCORD_LOGIN_ROLES: `${QA}, ${ADMIN}`,
  DISCORD_ADMIN_ROLES: ADMIN,
  DISCORD_LOGIN_REDIRECT: `${BASE}/v1/auth/discord/callback`,
  DISCORD_LOGIN_PAGE: 'https://game.invalid/discord/',
});

/**
 * The stand-in Discord. A code is a person; each grant gives an access token and a refresh token, and a refresh token
 * is spent at its use (Discord gives a new one). `down` makes every call fail; `hold`, while set, keeps a refresh's
 * answer until it resolves. `refreshes` counts the refresh grants asked, and `presented` keeps the token each carried.
 */
const discord = {
  people: /** @type {Record<string, any>} */ ({}),
  down: false,
  hold: /** @type {Promise<void> | null} */ (null),
  refreshes: 0,
  presented: /** @type {string[]} */ ([]),
  live: new Map(),   // refresh token -> code
  access: new Map(),   // access token -> code
  sent: /** @type {Record<string, string | null>} */ ({}),
  n: 0,
};
const grant = (/** @type {string} */ code) => {
  const n = ++discord.n;
  discord.access.set(`acc-${n}`, code);
  discord.live.set(`ref-${n}`, code);
  return Response.json({ access_token: `acc-${n}`, refresh_token: `ref-${n}`, token_type: 'Bearer', expires_in: 604800 });
};
const realFetch = globalThis.fetch;
globalThis.fetch = async (u, init) => {
  const url = String(u);
  if (discord.down) return new Response('no', { status: 500 });
  if (url === DISCORD_TOKEN) {
    const form = new URLSearchParams(String(init?.body ?? ''));
    assert.equal(form.get('client_secret'), ON.DISCORD_CLIENT_SECRET);
    if (form.get('grant_type') === 'refresh_token') {
      discord.refreshes++;
      const token = form.get('refresh_token') ?? '';
      discord.presented.push(token);
      if (discord.hold) await discord.hold;
      const code = discord.live.get(token);
      if (!code) return Response.json({ error: 'invalid_grant' }, { status: 400 });
      discord.live.delete(token);
      return grant(code);
    }
    const code = form.get('code') ?? '';
    const proved = !!discord.sent[code] && discord.sent[code] === (await hashed(form.get('code_verifier') ?? ''));
    return proved && discord.people[code] ? grant(code) : new Response('{}', { status: 400 });
  }
  const who = discord.people[discord.access.get(String(init?.headers?.authorization ?? '').replace('Bearer ', '')) ?? ''];
  if (!who) return new Response('{}', { status: 401 });
  if (url === `${DISCORD_API}/users/@me`) return Response.json({ id: who.id, username: who.username, global_name: who.name });
  if (url === `${DISCORD_API}/users/@me/guilds/${GUILD}/member`) {
    const member = { user: { id: who.id, username: who.username, global_name: who.name }, nick: null, roles: who.roles, pending: who.pending === true };
    return who.roles ? Response.json(member) : new Response('{}', { status: 404 });
  }
  throw new Error(`the stand-in Discord was asked ${url}`);
};
after(() => {
  globalThis.fetch = realFetch;
});

const b64url = (/** @type {Uint8Array} */ b) => Buffer.from(b).toString('base64url');
const hashed = async (/** @type {string} */ word) => b64url(new Uint8Array(await globalThis.crypto.subtle.digest('SHA-256', new TextEncoder().encode(word))));
const nowS = () => Math.floor(Date.now() / 1000);
const passOf = (/** @type {Response} */ res) => new URLSearchParams(new URL(res.headers.get('location') ?? 'https://none.invalid/').hash.slice(1)).get('pass');

/** One sign-in as a page makes it: started, Discord's way back followed as `code`, collected. */
async function signIn(/** @type {any} */ S, /** @type {string} */ code, { ticked = true } = {}) {
  const verifier = b64url(globalThis.crypto.getRandomValues(new Uint8Array(32)));
  const { state, url } = (await S.call('/v1/auth/discord/start', { challenge: await hashed(verifier), back: 'page', ...(ticked ? ACCEPTED : {}) })).body;
  discord.sent[code] = new URL(url).searchParams.get('code_challenge');
  const pass = passOf(await S.fetch(`${BASE}/v1/auth/discord/callback?state=${state}&code=${code}`));
  return (await S.call('/v1/auth/discord/finish', { state, verifier, label: 'test', pass })).body;
}
const link = (/** @type {any} */ S, /** @type {string} */ id) => S.env.DB._raw.prepare('SELECT * FROM discord_signins WHERE player = ?').get(id);
const stale = (/** @type {any} */ S, /** @type {string} */ id) => S.env.DB._raw.prepare('UPDATE discord_signins SET checked_at = checked_at - ? WHERE player = ?').run(DISCORD_FRESH_S + 60, id);
const mint = (/** @type {any} */ S, /** @type {string} */ secret) => S.call('/v1/auth/token', {}, secret);
const account = async (/** @type {any} */ S, /** @type {string} */ secret) => {
  const res = await S.fetch(`${BASE}/v1/account`, { headers: { authorization: `Bearer ${secret}` } });
  return { status: res.status, body: await res.json().catch(() => null) };
};

test('a stale link that still holds the role renews itself: the service asks Discord with the kept token, and the account plays on', async () => {
  const S = await standService(ON);
  discord.people.joe = { id: '800000000000000101', username: 'joe', name: 'Joe', roles: [QA, ADMIN] };
  const joe = await signIn(S, 'joe');
  assert.equal(joe.name, 'Joe');
  const first = link(S, joe.id);
  assert.ok(first.refresh, 'the sign-in keeps the refresh token Discord gave');
  assert.ok(!first.refresh.includes('ref-') && !JSON.stringify(S.env.DB._raw.prepare('SELECT * FROM discord_logins').all()).includes('ref-'), 'kept sealed, never in plain text');
  assert.equal(S.env.DB._raw.prepare('SELECT discord_admin FROM players WHERE id = ?').get(joe.id).discord_admin, 1);

  // a day on, the role still held and the admins' role taken away: the next mint is renewed, not refused
  stale(S, joe.id);
  discord.people.joe.roles = [QA];
  const before = discord.refreshes;
  const renewed = await mint(S, joe.secret);
  assert.equal(renewed.status, 200, 'the 24th hour costs an honest player nothing');
  assert.equal(typeof renewed.body.token, 'string');
  assert.equal(discord.refreshes, before + 1);
  assert.equal(discord.presented.at(-1), 'ref-1', 'the token the sign-in gave is the one presented');
  const after1 = link(S, joe.id);
  assert.ok(after1.checked_at >= nowS() - 5, "Discord's word is fresh again");
  assert.notEqual(after1.refresh, first.refresh, 'and the token Discord gave in its place is the one kept');
  assert.deepEqual([after1.renewing_at, after1.renew_after], [null, null]);
  assert.equal(S.env.DB._raw.prepare('SELECT discord_admin FROM players WHERE id = ?').get(joe.id).discord_admin, 0, "the admins' role is read anew, as a sign-in reads it");
  // while fresh, no call goes to Discord
  assert.equal((await mint(S, joe.secret)).status, 200);
  assert.equal(discord.refreshes, before + 1);

  // another day: the replaced token renews again (the first is spent, and Discord would refuse it)
  stale(S, joe.id);
  assert.equal((await mint(S, joe.secret)).status, 200);
  assert.equal(discord.presented.at(-1), 'ref-2');
});

test('a stale link whose role is gone, or whose member left the server, is refused as before, and its token is let go', async () => {
  const S = await standService(ON);
  discord.people.ann = { id: '800000000000000102', username: 'ann', name: 'Ann', roles: [QA] };
  discord.people.bo = { id: '800000000000000103', username: 'bo', name: 'Bo', roles: [QA] };
  const ann = await signIn(S, 'ann');
  const bo = await signIn(S, 'bo');
  discord.people.ann.roles = [OTHER];
  discord.people.bo.roles = null;
  for (const who of [ann, bo]) {
    stale(S, who.id);
    const asked = discord.refreshes;
    const r = await account(S, who.secret);
    assert.deepEqual([r.status, r.body.error], [403, 'discord-again']);
    assert.equal(discord.refreshes, asked + 1, 'Discord was asked');
    assert.equal(link(S, who.id).refresh, null, 'the token goes with the role');
    assert.deepEqual([(await mint(S, who.secret)).status, discord.refreshes], [403, asked + 1], 'and nothing is asked of Discord again');
  }
  // the role given back: a sign-in lets the account in and keeps a token again
  discord.people.ann.roles = [QA];
  const back = await signIn(S, 'ann', { ticked: false });
  assert.equal(back.id, ann.id);
  assert.ok(link(S, ann.id).refresh);
  assert.equal((await mint(S, back.secret)).status, 200);
});

test('open to every member, a stale link renews while its member stays, and one who left the server or went back into screening is refused', async () => {
  const S = await standService({ ...ON, DISCORD_LOGIN_ROLES: '', DISCORD_LOGIN_ANY_MEMBER: 'on' });
  discord.people.ev = { id: '800000000000000121', username: 'ev', name: 'Ev', roles: [] };
  discord.people.fy = { id: '800000000000000122', username: 'fy', name: 'Fy', roles: [] };
  discord.people.gu = { id: '800000000000000123', username: 'gu', name: 'Gu', roles: [] };
  const [ev, fy, gu] = [await signIn(S, 'ev'), await signIn(S, 'fy'), await signIn(S, 'gu')];
  stale(S, ev.id);
  assert.equal((await mint(S, ev.secret)).status, 200, 'a member with no role renews');
  discord.people.fy.roles = null;
  discord.people.gu.pending = true;
  for (const who of [fy, gu]) {
    stale(S, who.id);
    const refused = await account(S, who.secret);
    assert.deepEqual([refused.status, refused.body.error], [403, 'discord-again']);
    assert.equal(link(S, who.id).refresh, null, 'the token goes with the membership');
  }
});

test('Discord refusing the kept token lets it go; Discord not answering keeps it and holds the next try off a minute', async () => {
  const S = await standService(ON);
  discord.people.cy = { id: '800000000000000104', username: 'cy', name: 'Cy', roles: [QA] };
  discord.people.di = { id: '800000000000000105', username: 'di', name: 'Di', roles: [QA] };
  const cy = await signIn(S, 'cy');
  const di = await signIn(S, 'di');
  // the player took the application's leave back on Discord: its tokens are dead
  for (const [token, code] of [...discord.live]) if (code === 'cy') discord.live.delete(token);
  stale(S, cy.id);
  assert.equal((await mint(S, cy.secret)).body.error, 'discord-again');
  assert.equal(link(S, cy.id).refresh, null);

  stale(S, di.id);
  const kept = link(S, di.id).refresh;
  discord.down = true;
  const down = await mint(S, di.secret);
  discord.down = false;
  assert.deepEqual([down.status, down.body.error], [403, 'discord-again']);
  const held = link(S, di.id);
  assert.equal(held.refresh, kept, 'a token Discord never answered for is kept');
  assert.ok(held.renew_after > nowS() && held.renew_after <= nowS() + DISCORD_RENEW_RETRY_S, 'and the next try waits');
  assert.equal(held.renewing_at, null, 'the renewal let the link go');
  const asked = discord.refreshes;
  assert.equal((await mint(S, di.secret)).status, 403);
  assert.equal(discord.refreshes, asked, 'nothing is asked within the minute');
  S.env.DB._raw.prepare('UPDATE discord_signins SET renew_after = ? WHERE player = ?').run(nowS() - 1, di.id);
  assert.equal((await mint(S, di.secret)).status, 200, 'past it, Discord is asked again and answers');
});

test('two calls at once on a stale link spend the kept token once, and both are answered by its outcome', async () => {
  const S = await standService(ON);
  discord.people.ed = { id: '800000000000000106', username: 'ed', name: 'Ed', roles: [QA] };
  const ed = await signIn(S, 'ed');
  stale(S, ed.id);
  /** @type {() => void} */
  let let_ = () => {};
  discord.hold = new Promise((r) => { let_ = () => r(undefined); });
  const asked = discord.refreshes;
  const both = Promise.all([mint(S, ed.secret), account(S, ed.secret)]);
  for (let i = 0; i < 200 && discord.refreshes === asked; i++) await new Promise((r) => setTimeout(r, 5));
  await new Promise((r) => setTimeout(r, 150));   // the second call has found the renewal under way and waits on it
  let_();
  discord.hold = null;
  const [a, b] = await both;
  assert.deepEqual([a.status, b.status], [200, 200]);
  assert.equal(discord.refreshes, asked + 1, 'one refresh, though two calls met the stale word');
});

/** The game's smallest document: the overlay's mount and the card's nodes, nothing drawn. */
function fakeDoc({ cardUp = false } = {}) {
  const mk = (/** @type {string} */ tag) => {
    const n = /** @type {any} */ ({
      tag, className: '', type: null, value: '', disabled: false, children: [], style: {}, parent: null,
      append: (/** @type {any[]} */ ...kids) => { for (const k of kids.filter(Boolean)) { k.parent = n; n.children.push(k); } },
      remove: () => { if (n.parent) n.parent.children = n.parent.children.filter((/** @type {any} */ c) => c !== n); n.parent = null; },
      setAttribute() {},
      get all() { return [n, ...n.children.flatMap((/** @type {any} */ c) => c.all)]; },
    });
    Object.defineProperty(n, 'textContent', {
      get() { return n._txt ?? null; },
      set(v) { n._txt = v; if (v === '') n.children.length = 0; },
    });
    return n;
  };
  const body = mk('body');
  let unlocked = 0;
  return {
    body, createElement: mk, querySelector: (/** @type {string} */ q) => (cardUp && q === '.card.acct' ? {} : null),
    exitPointerLock: () => { unlocked++; }, get unlocked() { return unlocked; },
  };
}

test("in play, a refusal the service could not renew opens the sign-in card over the game; the session stays until the sign-in, and the token mint goes on", async () => {
  const S = await standService(ON);
  discord.people.kim = { id: '800000000000000107', username: 'kim', name: 'Kim', roles: [QA] };
  const kim = await signIn(S, 'kim');
  const kept = new Map([[SERVICE_KEY, BASE]]);
  const storage = { getItem: (/** @type {string} */ k) => kept.get(k) ?? null, setItem: (/** @type {string} */ k, /** @type {string} */ v) => kept.set(k, v), removeItem: (/** @type {string} */ k) => kept.delete(k) };
  keepSession(storage, kim);
  const fetch = (/** @type {any} */ u, /** @type {any} */ i) => S.fetch(u, i);
  let clock = 1_000_000;
  const minter = accountTokenMinter({ fetch, storage, now: () => clock });
  // the cell edge of the first day: a token
  assert.equal(typeof (await minter('cell:1')), 'string');
  clock += 3_600_000;   // the hours of play pass: the token held is long past its reuse
  /** @type {(() => void)[]} */
  const waits = [];
  const doc = fakeDoc();
  const prompt = discordAgainPrompt({
    doc, storage, card: accountCard,
    flowOf: (onChange) => AccountFlow({ io: { fetch, base: BASE }, storage, onChange, wait: () => new Promise((done) => waits.push(() => done(undefined))) }),
  });
  const off = onDiscordAgain(prompt.heard);
  try {
    // the 24th hour, the token kept: the service renews, the cell edge mints, and the player sees nothing
    stale(S, kim.id);
    assert.equal(typeof (await minter('cell:1b')), 'string');
    assert.equal(prompt.shown, false);
    clock += 3_600_000;

    // a day on, for a player whose token the service holds none of (signed in before it kept them): no renewal
    S.env.DB._raw.prepare('UPDATE discord_signins SET refresh = NULL, checked_at = checked_at - ? WHERE player = ?').run(DISCORD_FRESH_S + 60, kim.id);
    // the next cell edge: no token, and the card is over the game, saying why
    assert.equal(await minter('cell:2'), null);
    assert.equal(minter.lastWhy, 'discord-again');
    assert.equal(prompt.shown, true, 'the card opened over the game');
    assert.equal(doc.body.children.length, 1);
    assert.equal(doc.unlocked, 1, 'and the cursor is let go for its button');
    const said = doc.body.all.filter((/** @type {any} */ n) => typeof n._txt === 'string').map((/** @type {any} */ n) => n._txt);
    assert.ok(said.includes('Sign in with Discord again to keep playing.'), said.join(' | '));
    assert.ok(said.includes('Sign in with Discord'), 'the one way in, offered');
    assert.equal(storedSession(storage)?.secret, kim.secret, 'the session is kept: nothing of the game in play is let go');
    // more refusals while it shows open nothing more
    assert.equal(await minter('cell:3'), null);
    assert.equal(doc.body.children.length, 1);

    // the player ticks the boxes, presses the button and says yes on Discord: the card signs itself in and goes
    const flow = prompt.flow;
    assert.equal(await flow.discordSignIn(), false, 'the signed-out card asks for the ticks first');
    flow.agree('terms', true);
    flow.agree('privacy', true);
    assert.equal(await flow.discordSignIn(), true);
    assert.equal(flow.stage, 'discord');
    discord.sent.kim = new URL(flow.discordLink).searchParams.get('code_challenge');
    const res = await S.fetch(`${BASE}/v1/auth/discord/callback?state=${new URL(flow.discordLink).searchParams.get('state')}&code=kim`);
    // the game's return page, on this same device, collects it with the pass Discord's way back sent on
    await collectReturn({ storage, hash: new URL(res.headers.get('location') ?? '').hash, nowMs: Date.now(), finish: (body) => finishAt((u, i) => S.fetch(u, i), BASE, body) });
    waits.shift()?.();
    for (let i = 0; i < 500 && prompt.shown; i++) await new Promise((r) => setImmediate(r));
    assert.equal(prompt.shown, false, 'the card closed once signed in');
    assert.equal(doc.body.children.length, 0);
    const now = storedSession(storage);
    assert.ok(now?.secret && now.secret !== kim.secret, 'the new session replaced the old');
    assert.ok(link(S, kim.id).refresh, 'and the service keeps a token from this sign-in on');
    // the game goes on: the next cell edge mints with the new session, at once
    assert.equal(typeof (await minter('cell:4')), 'string');
    assert.equal(minter.lastWhy, null);
  } finally {
    off();
  }
});

test('the prompt opens no second card: not over the menu\'s own account card, and not again soon after the player closed it', () => {
  const prompt = discordAgainPrompt({ doc: fakeDoc({ cardUp: true }), storage: { getItem: () => null, setItem() {}, removeItem() {} }, card: accountCard, flowOf: (onChange) => AccountFlow({ io: { fetch: async () => { throw new Error('no network'); } }, storage: { getItem: () => null, setItem() {}, removeItem() {} }, onChange }) });
  assert.equal(prompt.heard(), false, "the menu's card offers Discord by itself");
  let t = 1_000;
  const doc = fakeDoc();
  const store = { getItem: () => null, setItem() {}, removeItem() {} };
  const other = discordAgainPrompt({ doc, storage: store, card: accountCard, now: () => t, flowOf: (onChange) => AccountFlow({ io: { fetch: async () => { throw new Error('no network'); } }, storage: store, onChange }) });
  assert.equal(other.heard(), true);
  assert.equal(other.heard(), false, 'one at a time');
  other.close();
  assert.equal(doc.body.children.length, 0);
  assert.equal(other.heard(), false, 'closed by the player, it waits');
  t += DISCORD_AGAIN_QUIET_MS;
  assert.equal(other.heard(), true, 'and offers again after a while');
});

test("a page's first token minter arms the prompt: from then on any call's discord-again opens the card", async () => {
  assert.equal(globalThis.document, undefined, 'the tests before ran with no page, so nothing was armed');
  const doc = fakeDoc();
  /** @type {any} */ (globalThis).document = doc;
  try {
    accountTokenMinter({ fetch: async () => { throw new Error('no network'); }, storage: { getItem: () => null, setItem() {}, removeItem() {} } });
    const refused = async () => Response.json({ error: 'discord-again' }, { status: 403 });
    for (let i = 0; i < 200 && !doc.body.children.length; i++) {
      await call({ fetch: refused, base: BASE, secret: 'x'.repeat(40) }, '/v1/account');
      await new Promise((r) => setTimeout(r, 5));
    }
    assert.equal(doc.body.children.length, 1, 'the card is over the game');
  } finally {
    delete (/** @type {any} */ (globalThis)).document;
  }
});

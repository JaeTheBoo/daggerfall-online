// Discord beside the password (DISCORD_LOGIN = "on", live's way in), on the real service over a stand-in Discord
// (test/discordStandIn.mjs): a player registers and signs in with a password, any Discord account signs in, a
// signed-in account links a Discord account (Link Discord), and the server's roles give powers alone. A word not
// renewed refuses nothing and takes its powers back. The live-account claim is the beta's alone.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { DISCORD_FRESH_S, discordLoginOf } from '../../server-account/src/discordLogin.js';
import { isDeveloper } from '../../server-account/src/titles.js';
import { AccountFlow } from '../../src/ui/accountFlow.js';
import { keepSession } from '../../src/net/accountClient.js';
import { collectReturn, finishAt } from '../../src/net/discordReturn.js';
import { standInDiscord, gameSignIn, hashed, freshVerifier, staffCall, DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE, SERVICE_BASE } from '../discordStandIn.mjs';

const stood = standInDiscord();
after(() => stood.restore());
const { discord, person } = stood;

/** Live's config: Discord beside the password, the server's roles read for the powers they give. */
const BESIDE = Object.freeze({ ...DISCORD_ONLY, DISCORD_LOGIN: 'on' });

/** Discord's answer for `code` to a start's link: the one-time pass the browser was sent back with. */
async function answered(/** @type {any} */ service, /** @type {string} */ url, /** @type {string} */ state, /** @type {string} */ code) {
  discord.sent[code] = new URL(url).searchParams.get('code_challenge') ?? '';
  const back = await service.fetch(`${SERVICE_BASE}/v1/auth/discord/callback?state=${state}&code=${code}`);
  return new URLSearchParams(new URL(back.headers.get('location') ?? '').hash.slice(1)).get('pass') ?? '';
}

/** Link Discord, begun by the account `secret` opens and answered by Discord account `code`: the finish's answer. */
async function linkDiscord(/** @type {any} */ service, /** @type {string} */ secret, /** @type {string} */ code) {
  const verifier = freshVerifier();
  const begun = await service.call('/v1/account/discord/link', { challenge: await hashed(verifier), back: 'page' }, secret);
  if (begun.status !== 200) return begun;
  const pass = await answered(service, begun.body.url, begun.body.state, code);
  return service.call('/v1/auth/discord/finish', { state: begun.body.state, verifier, pass });
}

/** The account read, as the profile card asks it. */
async function accountRead(/** @type {any} */ service, /** @type {string} */ secret) {
  const response = await service.fetch(`${SERVICE_BASE}/v1/account`, { headers: { authorization: `Bearer ${secret}` } });
  return { status: response.status, body: await response.json() };
}

const rowOf = (/** @type {any} */ service, /** @type {string} */ id) => service.env.DB._raw.prepare('SELECT * FROM players WHERE id = ?').get(id);
const linkOf = (/** @type {any} */ service, /** @type {string} */ id) => service.env.DB._raw.prepare('SELECT * FROM discord_signins WHERE player = ?').get(id);
/** Discord's word on the account made older than a day, so the next request asks Discord again. */
const ageWord = (/** @type {any} */ service, /** @type {string} */ id) =>
  service.env.DB._raw.prepare('UPDATE discord_signins SET checked_at = checked_at - ? WHERE player = ?').run(DISCORD_FRESH_S + 60, id);

test('beside the password, a player registers and signs in with one, and any Discord account signs in, off the server too', async () => {
  const cfg = discordLoginOf(BESIDE);
  assert.deepEqual([cfg?.only, cfg?.rolesRead, cfg?.ready], [false, true, true]);
  const service = await standService(BESIDE);
  const keeper = await service.registered('Keeper');
  const signedIn = await service.call('/v1/auth/login', { handle: 'Keeper', password: 'a good long one' });
  assert.deepEqual([signedIn.status, signedIn.body.id], [200, keeper.id], 'the password opens its account');
  assert.equal((await accountRead(service, signedIn.body.secret)).status, 200, 'and it acts, with no Discord account behind it');
  assert.deepEqual((await accountRead(service, signedIn.body.secret)).body.discord, { only: false, linked: false, name: null });

  const stranger = person('stranger', []);
  stranger.left = true;
  const made = await gameSignIn(service, discord, 'stranger');
  assert.equal(typeof made.secret, 'string', `a Discord account off the server signs in: ${JSON.stringify(made)}`);
  assert.deepEqual([rowOf(service, made.id).discord_admin, rowOf(service, made.id).discord_staff], [0, ''], 'holding no role');
  const begun = await service.call('/v1/auth/discord/start', { challenge: await hashed(freshVerifier()), back: 'page', ...ACCEPTED });
  assert.ok(new URL(begun.body.url).searchParams.get('scope')?.includes('guilds.members.read'), 'the roles are asked, for powers');
});

test('Link Discord: a password account links a Discord account, and Discord signs it in from then on', async () => {
  const service = await standService(BESIDE);
  const linker = await service.registered('Linker');
  person('linker_dc', [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE]);
  const linked = await linkDiscord(service, linker.secret, 'linker_dc');
  assert.deepEqual([linked.status, linked.body], [200, { linked: true, name: 'linker_dc' }], 'no session: the account is signed in already');
  assert.deepEqual((await accountRead(service, linker.secret)).body.discord, { only: false, linked: true, name: 'linker_dc' });
  assert.equal(rowOf(service, linker.id).discord_admin, 1, "the link writes Discord's word on the roles, as a sign-in does");
  assert.equal(isDeveloper(rowOf(service, linker.id), service.env), true);

  const viaDiscord = await gameSignIn(service, discord, 'linker_dc');
  assert.equal(viaDiscord.id, linker.id, 'Sign in with Discord opens the linked account');
  assert.equal(rowOf(service, linker.id).handle, 'Linker', 'under its own name');
  const again = await service.call('/v1/account/discord/link', { challenge: await hashed(freshVerifier()), back: 'page' }, linker.secret);
  assert.deepEqual([again.status, again.body], [409, { error: 'discord-linked' }], 'one Discord account an account');
});

test('Link Discord refuses a Discord account that signs in to another account, and links nothing', async () => {
  const service = await standService(BESIDE);
  person('twice', []);
  const madeByDiscord = await gameSignIn(service, discord, 'twice');
  const other = await service.registered('Other');
  const refused = await linkDiscord(service, other.secret, 'twice');
  assert.deepEqual([refused.status, refused.body], [409, { error: 'discord-taken' }]);
  assert.equal(linkOf(service, other.id), undefined);
  assert.equal((await gameSignIn(service, discord, 'twice')).id, madeByDiscord.id, 'that Discord account still opens its own');
});

test("a link is collected only by the page that began it, with its pass, and never by the staff site's finish", async () => {
  const service = await standService(BESIDE);
  const owner = await service.registered('Owner');
  person('owner_dc', []);
  const verifier = freshVerifier();
  const begun = await service.call('/v1/account/discord/link', { challenge: await hashed(verifier), back: 'page' }, owner.secret);
  assert.equal(begun.status, 200, JSON.stringify(begun.body));
  assert.deepEqual((await service.call('/v1/account/discord/link', { challenge: await hashed(verifier), back: 'https://elsewhere.invalid/' }, owner.secret)).body, { error: 'body' }, 'no way back a caller names');
  assert.equal((await service.call('/v1/account/discord/link', { challenge: await hashed(verifier), back: 'page' })).status, 401, 'no session, no link');
  const pass = await answered(service, begun.body.url, begun.body.state, 'owner_dc');
  const finish = (/** @type {any} */ more) => service.call('/v1/auth/discord/finish', { state: begun.body.state, ...more });
  assert.deepEqual(Object.values(await finish({ verifier })), [404, { error: 'discord-state' }], 'no pass');
  assert.deepEqual(Object.values(await finish({ verifier: freshVerifier(), pass })), [404, { error: 'discord-state' }], 'another verifier');
  assert.equal((await staffCall(service, '/v1/staff/discord/finish', { state: begun.body.state, verifier, pass })).status, 404, 'the staff site takes no game link');
  assert.equal(linkOf(service, owner.id), undefined, 'none of them linked anything');
  assert.equal((await finish({ verifier, pass })).status, 200);
  assert.equal(linkOf(service, owner.id)?.name, 'owner_dc');
});

test("beside the password, Discord's word gives powers alone: a word not renewed refuses nothing and takes its powers back", async () => {
  const service = await standService(BESIDE);
  // no token to renew with: the account acts, and its admin word is gone before the request reads it
  person('tokenless', [DISCORD_ADMIN_ROLE]);
  const tokenless = await gameSignIn(service, discord, 'tokenless');
  assert.equal(rowOf(service, tokenless.id).discord_admin, 1);
  ageWord(service, tokenless.id);
  service.env.DB._raw.prepare('UPDATE discord_signins SET refresh = NULL WHERE player = ?').run(tokenless.id);
  const read = await accountRead(service, tokenless.secret);
  assert.equal(read.status, 200, 'no discord-again beside the password');
  assert.equal(rowOf(service, tokenless.id).discord_admin, 0, 'the stale word is taken back');

  // the role taken away in Discord: the renewal hears it, the account still acts
  person('demoted', [DISCORD_ADMIN_ROLE]);
  const demoted = await gameSignIn(service, discord, 'demoted');
  discord.people.demoted.roles = [];
  ageWord(service, demoted.id);
  const aged = linkOf(service, demoted.id).checked_at;
  const refreshesBefore = discord.refreshes;
  assert.equal((await accountRead(service, demoted.secret)).status, 200);
  assert.equal(rowOf(service, demoted.id).discord_admin, 0, "Discord's word, asked again");
  assert.deepEqual([discord.refreshes - refreshesBefore, linkOf(service, demoted.id).checked_at > aged], [1, true], 'the link renewed, once');

  // Discord silent: the word held off, the account still acts
  person('waiting', [DISCORD_ADMIN_ROLE]);
  const waiting = await gameSignIn(service, discord, 'waiting');
  ageWord(service, waiting.id);
  discord.busy = true;
  try {
    assert.equal((await accountRead(service, waiting.secret)).status, 200);
    assert.equal(rowOf(service, waiting.id).discord_admin, 0, 'no stale word stands while Discord is silent');
  } finally {
    discord.busy = false;
  }
});

test("the live-account claim is the beta's alone, and beside the password a listed name is no stranger's to register", async () => {
  const service = await standService({ ...BESIDE, DISCIPLE_HANDLES: 'Dutchess' });
  person('claimer_dc', []);
  const made = await gameSignIn(service, discord, 'claimer_dc');
  await service.registered('Kept');
  const claim = await service.call('/v1/account/claim', { handle: 'Kept', password: 'a good long one' }, made.secret);
  assert.deepEqual([claim.status, claim.body], [404, { error: 'not-found' }]);
  assert.deepEqual((await accountRead(service, made.secret)).body.discord.only, false, 'and the card is told so');

  const guest = await service.guest();
  const named = await service.call('/v1/auth/register', { handle: 'Dutchess', password: 'a good long one', ...ACCEPTED }, guest.secret);
  assert.deepEqual([named.status, named.body], [400, { error: 'handle-taken' }]);
});

test("the game's card links Discord: Link Discord, Discord's link, and the profile says it is linked", async () => {
  const service = await standService(BESIDE);
  const carder = await service.registered('Carder');
  person('carder_dc', []);
  const kept = new Map();
  const storage = { getItem: (/** @type {string} */ k) => kept.get(k) ?? null, setItem: (/** @type {string} */ k, /** @type {string} */ v) => kept.set(k, v), removeItem: (/** @type {string} */ k) => kept.delete(k) };
  keepSession(storage, { ...carder, name: 'Carder', kind: 'linked' });
  /** @type {(() => void)[]} */
  const waits = [];
  const flow = AccountFlow({ io: { fetch: (/** @type {any} */ u, /** @type {any} */ i) => service.fetch(u, i), base: SERVICE_BASE }, storage, wait: () => new Promise((done) => waits.push(() => done(undefined))) });
  const until = async (/** @type {() => boolean} */ so) => {
    const end = Date.now() + 10_000;
    while (!so() && Date.now() < end) await new Promise((r) => setImmediate(r));
    assert.ok(so(), 'the card got there');
  };
  await flow.start();
  assert.deepEqual([flow.stage, flow.discordCard], ['in', { only: false, linked: false, name: null }]);
  assert.equal(await flow.linkDiscord(), true);
  assert.equal(flow.stage, 'discordLink');
  const link = new URL(String(flow.discordLink));
  discord.sent.carder_dc = link.searchParams.get('code_challenge') ?? '';
  const back = await service.fetch(`${SERVICE_BASE}/v1/auth/discord/callback?state=${link.searchParams.get('state')}&code=carder_dc`);
  const returned = await collectReturn({ storage: /** @type {any} */ (storage), hash: new URL(back.headers.get('location') ?? '').hash, nowMs: Date.now(), finish: (body) => finishAt((u, i) => service.fetch(u, i), SERVICE_BASE, body) });
  assert.equal(returned.said, 'linked', 'the return page says Discord is linked, not signed in');
  waits.shift()?.();
  await until(() => flow.stage === 'in' && flow.discordCard?.linked === true);
  assert.equal(flow.discordCard.name, 'carder_dc');
  assert.match(flow.note, /Discord is linked/);

  // a link refused lands on the profile with its reason, never on the signed-out card
  const other = await service.registered('Second');
  keepSession(storage, { ...other, name: 'Second', kind: 'linked' });
  await flow.start();
  assert.equal(await flow.linkDiscord(), true);
  const second = new URL(String(flow.discordLink));
  discord.sent.carder_dc = second.searchParams.get('code_challenge') ?? '';
  const backAgain = await service.fetch(`${SERVICE_BASE}/v1/auth/discord/callback?state=${second.searchParams.get('state')}&code=carder_dc`);
  await collectReturn({ storage: /** @type {any} */ (storage), hash: new URL(backAgain.headers.get('location') ?? '').hash, nowMs: Date.now(), finish: (body) => finishAt((u, i) => service.fetch(u, i), SERVICE_BASE, body) });
  waits.shift()?.();
  await until(() => flow.stage === 'in' && !!flow.error);
  assert.equal(flow.error, 'Discord already paired with account', 'a Discord account another account holds is refused, and said so');
  assert.equal(flow.discordCard?.linked, false, 'and nothing is linked');
});

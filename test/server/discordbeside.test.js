// Discord beside the password (DISCORD_LOGIN = "on", live's way in), on the real service over a stand-in Discord
// (test/discordStandIn.mjs): a player registers and signs in with a password, any Discord account signs in, a
// signed-in account links a Discord account (Link Discord), changes it or unlinks it, and the server's roles give powers
// alone. A word not renewed refuses nothing and takes its powers back. The live-account claim is the beta's alone.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { DISCORD_FRESH_S, DISCORD_CHANGE_FRESH_S, discordLoginOf } from '../../server-account/src/discordLogin.js';
import { isDeveloper } from '../../server-account/src/titles.js';
import { AccountFlow } from '../../src/ui/accountFlow.js';
import { keepSession } from '../../src/net/accountClient.js';
import { collectReturn, finishAt } from '../../src/net/discordReturn.js';
import { standInDiscord, gameSignIn, linkDiscord, changeDiscord, hashed, freshVerifier, staffCall, DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE, SERVICE_BASE } from '../discordStandIn.mjs';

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
/** How many of the account's sessions a Discord sign-in opened, and so carry its Discord powers. */
const discordSessionCount = (/** @type {any} */ service, /** @type {string} */ id) =>
  service.env.DB._raw.prepare('SELECT COUNT(*) AS count FROM sessions WHERE player_id = ? AND via_discord = 1').get(id).count;
/** The profile's Unlink, pressed in the session `secret` opens: `{ status, body }`. */
const unlinkWith = (/** @type {any} */ service, /** @type {string} */ secret) => service.call('/v1/account/discord/unlink', {}, secret);

/** A page's storage, kept in memory, for the game's card to keep its session in. */
function memoryStorage() {
  const kept = new Map();
  return {
    getItem: (/** @type {string} */ key) => kept.get(key) ?? null,
    setItem: (/** @type {string} */ key, /** @type {string} */ value) => kept.set(key, value),
    removeItem: (/** @type {string} */ key) => kept.delete(key),
  };
}

/**
 * The game's card over the service, its session kept in `storage`: `{ flow, waits }`, where each wait the card asks
 * for between looks at the return page's answer is held in `waits` until the test lets it go.
 * @param {any} service @param {any} storage
 */
function cardOver(service, storage) {
  /** @type {(() => void)[]} */
  const waits = [];
  const io = { fetch: (/** @type {any} */ url, /** @type {any} */ init) => service.fetch(url, init), base: SERVICE_BASE };
  const flow = AccountFlow({ io, storage, wait: () => new Promise((done) => waits.push(() => done(undefined))) });
  return { flow, waits };
}

/** Waits for the card to get where `arrived` says, for ten seconds at most. @param {() => boolean} arrived */
async function cardReaches(arrived) {
  const end = Date.now() + 10_000;
  while (!arrived() && Date.now() < end) await new Promise((resolve) => setImmediate(resolve));
  assert.ok(arrived(), 'the card got there');
}

/**
 * Discord's answer, by Discord account `code`, to the link the card shows, collected by the game's return page as a
 * browser brings it there: what the return page says.
 * @param {any} service @param {any} storage @param {string} cardLink @param {string} code
 */
async function cardLinkAnswered(service, storage, cardLink, code) {
  const link = new URL(cardLink);
  discord.sent[code] = link.searchParams.get('code_challenge') ?? '';
  const back = await service.fetch(`${SERVICE_BASE}/v1/auth/discord/callback?state=${link.searchParams.get('state')}&code=${code}`);
  const finish = (/** @type {any} */ body) => finishAt((url, init) => service.fetch(url, init), SERVICE_BASE, body);
  return collectReturn({ storage, hash: new URL(back.headers.get('location') ?? '').hash, nowMs: Date.now(), finish });
}

test('beside the password, a player registers and signs in with one, and any Discord account signs in, off the server too', async () => {
  const cfg = discordLoginOf(BESIDE);
  assert.deepEqual([cfg?.only, cfg?.rolesRead, cfg?.ready], [false, true, true]);
  const service = await standService(BESIDE);
  const keeper = await service.registered('Keeper');
  const signedIn = await service.call('/v1/auth/login', { handle: 'Keeper', password: 'a good long one' });
  assert.deepEqual([signedIn.status, signedIn.body.id], [200, keeper.id], 'the password opens its account');
  assert.equal((await accountRead(service, signedIn.body.secret)).status, 200, 'and it acts, with no Discord account behind it');
  assert.deepEqual((await accountRead(service, signedIn.body.secret)).body.discord, { only: false, linked: false, name: null, canUnlink: false });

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
  const linked = await linkDiscord(service, discord, linker.secret, 'linker_dc');
  assert.deepEqual([linked.status, linked.body], [200, { linked: true, name: 'linker_dc' }], 'no session: the account is signed in already');
  assert.deepEqual((await accountRead(service, linker.secret)).body.discord, { only: false, linked: true, name: 'linker_dc', canUnlink: true });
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
  const refused = await linkDiscord(service, discord, other.secret, 'twice');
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
  const storage = memoryStorage();
  keepSession(storage, { ...carder, name: 'Carder', kind: 'linked' });
  const { flow, waits } = cardOver(service, storage);
  await flow.start();
  assert.deepEqual([flow.stage, flow.discordCard], ['in', { only: false, linked: false, name: null, canUnlink: false }]);
  assert.equal(await flow.linkDiscord(), true);
  assert.equal(flow.stage, 'discordLink');
  const returned = await cardLinkAnswered(service, storage, String(flow.discordLink), 'carder_dc');
  assert.equal(returned.said, 'linked', 'the return page says Discord is linked, not signed in');
  waits.shift()?.();
  await cardReaches(() => flow.stage === 'in' && flow.discordCard?.linked === true);
  assert.equal(flow.discordCard.name, 'carder_dc');
  assert.match(flow.note, /Discord is linked/);

  // a link refused lands on the profile with its reason, never on the signed-out card
  const other = await service.registered('Second');
  keepSession(storage, { ...other, name: 'Second', kind: 'linked' });
  await flow.start();
  assert.equal(await flow.linkDiscord(), true);
  await cardLinkAnswered(service, storage, String(flow.discordLink), 'carder_dc');
  waits.shift()?.();
  await cardReaches(() => flow.stage === 'in' && !!flow.error);
  assert.equal(flow.error, 'Discord already paired with account', 'a Discord account another account holds is refused, and said so');
  assert.equal(flow.discordCard?.linked, false, 'and nothing is linked');
});

test('Unlink Discord: a password account lets the wrong Discord account go, its Discord sessions end, and another links', async () => {
  const service = await standService(BESIDE);
  const owner = await service.registered('Mislinked');
  const wrong = person('wrong_dc', [DISCORD_ADMIN_ROLE]);
  person('right_dc', []);
  // the tie live's own database may hold to the same Discord account, which would refuse the next link `claim-taken`
  service.env.DB._raw.prepare('INSERT INTO discord_links (discord_id, player_id, linked_at) VALUES (?, ?, ?)').run(wrong.id, owner.id, 1);
  assert.equal((await linkDiscord(service, discord, owner.secret, 'wrong_dc')).status, 200);
  assert.equal((await accountRead(service, owner.secret)).body.discord.canUnlink, true, 'a password account is offered Unlink');
  const viaWrong = await gameSignIn(service, discord, 'wrong_dc');
  assert.equal(viaWrong.id, owner.id);

  const unlinked = await unlinkWith(service, owner.secret);
  assert.deepEqual([unlinked.status, unlinked.body], [200, { discord: { only: false, linked: false, name: null, canUnlink: false } }]);
  assert.equal(linkOf(service, owner.id), undefined, 'Discord signs this account in no more');
  assert.equal(rowOf(service, owner.id).discord_admin, 0, "the wrong Discord account's role word is taken back");
  assert.equal((await accountRead(service, viaWrong.secret)).status, 401, 'the session the wrong Discord account opened is signed out');
  assert.equal((await accountRead(service, owner.secret)).status, 200, 'the session that asked stays');

  const relinked = await linkDiscord(service, discord, owner.secret, 'right_dc');
  assert.deepEqual([relinked.status, relinked.body], [200, { linked: true, name: 'right_dc' }], "live's old tie refuses nothing now");
  assert.equal((await gameSignIn(service, discord, 'right_dc')).id, owner.id, 'the right Discord account signs it in');
  assert.notEqual((await gameSignIn(service, discord, 'wrong_dc')).id, owner.id, 'and the wrong one opens an account of its own');
});

test('Unlink from a session the Discord account opened: that session stays, with no Discord power', async () => {
  const service = await standService(BESIDE);
  const owner = await service.registered('Selfunlink');
  person('self_dc', [DISCORD_ADMIN_ROLE]);
  await linkDiscord(service, discord, owner.secret, 'self_dc');
  const viaDiscord = await gameSignIn(service, discord, 'self_dc');
  assert.equal(discordSessionCount(service, owner.id), 1);
  assert.equal((await unlinkWith(service, viaDiscord.secret)).status, 200);
  assert.equal((await accountRead(service, viaDiscord.secret)).status, 200, 'the player who pressed Unlink is not signed out');
  assert.equal(discordSessionCount(service, owner.id), 0, 'and no session of the account carries a Discord power');
});

test('Unlink is refused where Discord is the only way in: an account with no password, or a realm Discord alone opens', async () => {
  const service = await standService(BESIDE);
  assert.equal((await service.call('/v1/account/discord/unlink', {})).status, 401, 'no session, no unlink');
  person('made_dc', []);
  const made = await gameSignIn(service, discord, 'made_dc');
  assert.equal((await accountRead(service, made.secret)).body.discord.canUnlink, false, 'made through Discord, it has no password');
  const refused = await unlinkWith(service, made.secret);
  assert.deepEqual([refused.status, refused.body], [409, { error: 'discord-sole-way' }]);
  assert.equal(linkOf(service, made.id)?.name, 'made_dc', 'and it stays linked');

  const keeper = await service.registered('Onlykeeper');
  person('only_dc', [DISCORD_PLAYER_ROLE]);
  assert.equal((await linkDiscord(service, discord, keeper.secret, 'only_dc')).status, 200);
  service.env.DISCORD_LOGIN = 'only';
  const onlyRefused = await unlinkWith(service, keeper.secret);
  assert.deepEqual([onlyRefused.status, onlyRefused.body], [409, { error: 'discord-sole-way' }], 'a password opens nothing there');
  assert.equal(linkOf(service, keeper.id)?.name, 'only_dc');
});

test("the game's card unlinks Discord: Unlink, the row back to Link Discord, and a note that says so", async () => {
  const service = await standService(BESIDE);
  const owner = await service.registered('Cardunlink');
  person('cardunlink_dc', []);
  await linkDiscord(service, discord, owner.secret, 'cardunlink_dc');
  const storage = memoryStorage();
  keepSession(storage, { ...owner, name: 'Cardunlink', kind: 'linked' });
  const { flow } = cardOver(service, storage);
  await flow.start();
  assert.deepEqual([flow.stage, flow.discordCard], ['in', { only: false, linked: true, name: 'cardunlink_dc', canUnlink: true }]);
  assert.equal(await flow.unlinkDiscord(), true);
  assert.deepEqual([flow.stage, flow.discordCard], ['in', { only: false, linked: false, name: null, canUnlink: false }]);
  assert.match(flow.note, /Discord unlinked/);
});

/** A session's start moved back `seconds`, as if it had been opened that long ago. */
const sessionAged = (/** @type {any} */ service, /** @type {string} */ id, /** @type {number} */ seconds) =>
  service.env.DB._raw.prepare('UPDATE sessions SET created_at = created_at - ? WHERE player_id = ?').run(seconds, id);

test('Change Discord: an account made through Discord, signed in afresh, moves to another Discord account', async () => {
  const service = await standService(BESIDE);
  person('old_dc', [DISCORD_ADMIN_ROLE]);
  const newer = person('new_dc', []);
  const made = await gameSignIn(service, discord, 'old_dc');
  const begun = await service.call('/v1/account/discord/change', { challenge: await hashed(freshVerifier()), back: 'page' }, made.secret);
  assert.equal(new URL(begun.body.url).searchParams.get('prompt'), 'consent', "Discord's page shows, so the player can switch accounts there");

  const changed = await changeDiscord(service, discord, made.secret, 'new_dc');
  assert.deepEqual([changed.status, changed.body], [200, { linked: true, name: 'new_dc' }]);
  assert.equal(linkOf(service, made.id).discord_id, newer.id);
  assert.equal(rowOf(service, made.id).discord_admin, 0, "the role word is the new Discord account's");
  assert.equal((await accountRead(service, made.secret)).status, 200, 'the session that asked stays');
  assert.equal((await gameSignIn(service, discord, 'new_dc')).id, made.id, 'the new Discord account signs it in');
  assert.notEqual((await gameSignIn(service, discord, 'old_dc')).id, made.id, 'and the old one no more');
});

test('Change Discord needs a fresh Discord sign-in: a password session or an old one is refused, and nothing moves', async () => {
  const service = await standService(BESIDE);
  const owner = await service.registered('Changer');
  const old = person('changer_dc', []);
  person('changer_new', []);
  const tieOf = () => service.env.DB._raw.prepare('SELECT discord_id FROM discord_links WHERE player_id = ?').get(owner.id);
  service.env.DB._raw.prepare('INSERT INTO discord_links (discord_id, player_id, linked_at) VALUES (?, ?, ?)').run(old.id, owner.id, 1);
  await linkDiscord(service, discord, owner.secret, 'changer_dc');
  const byPassword = await changeDiscord(service, discord, owner.secret, 'changer_new');
  assert.deepEqual([byPassword.status, byPassword.body], [403, { error: 'discord-change-fresh' }], 'a password proves nothing about Discord');

  const viaDiscord = await gameSignIn(service, discord, 'changer_dc');
  sessionAged(service, owner.id, DISCORD_CHANGE_FRESH_S + 60);
  const stale = await changeDiscord(service, discord, viaDiscord.secret, 'changer_new');
  assert.deepEqual([stale.status, stale.body], [403, { error: 'discord-change-fresh' }], 'a Discord sign-in older than the window');
  assert.equal(linkOf(service, owner.id).name, 'changer_dc');

  const fresh = await gameSignIn(service, discord, 'changer_dc');
  assert.equal((await changeDiscord(service, discord, fresh.secret, 'changer_new')).status, 200, 'a fresh one changes it');
  assert.equal(linkOf(service, owner.id).name, 'changer_new');
  assert.equal(tieOf(), undefined, "live's tie to the old Discord account is let go with it");

  const unlinked = await service.registered('Nolink');
  person('nolink_dc', []);
  const plainLink = await changeDiscord(service, discord, unlinked.secret, 'nolink_dc');
  assert.deepEqual([plainLink.status, plainLink.body], [200, { linked: true, name: 'nolink_dc' }], 'with nothing to replace, a change is a link');
});

test('Change Discord refuses the same Discord account, one that signs in to another account, and a link that moved', async () => {
  const service = await standService(BESIDE);
  person('mover_dc', []);
  person('elsewhere_dc', []);
  const mover = await gameSignIn(service, discord, 'mover_dc');
  await gameSignIn(service, discord, 'elsewhere_dc');
  const same = await changeDiscord(service, discord, mover.secret, 'mover_dc');
  assert.deepEqual([same.status, same.body], [409, { error: 'discord-change-same' }], "Discord's page answered with the old account");
  const taken = await changeDiscord(service, discord, mover.secret, 'elsewhere_dc');
  assert.deepEqual([taken.status, taken.body], [409, { error: 'discord-taken' }]);
  assert.equal(linkOf(service, mover.id).name, 'mover_dc', 'nothing moved');

  // the link let go between the change's start and Discord's answer
  const owner = await service.registered('Raced');
  person('raced_dc', []);
  person('raced_new', []);
  await linkDiscord(service, discord, owner.secret, 'raced_dc');
  const viaDiscord = await gameSignIn(service, discord, 'raced_dc');
  const verifier = freshVerifier();
  const begun = await service.call('/v1/account/discord/change', { challenge: await hashed(verifier), back: 'page' }, viaDiscord.secret);
  assert.equal((await unlinkWith(service, owner.secret)).status, 200);
  const pass = await answered(service, begun.body.url, begun.body.state, 'raced_new');
  const moved = await service.call('/v1/auth/discord/finish', { state: begun.body.state, verifier, pass });
  assert.deepEqual([moved.status, moved.body], [404, { error: 'discord-state' }]);
  assert.equal(linkOf(service, owner.id), undefined, 'and the change linked nothing');

  // another change landed between this change's start and Discord's answer
  person('first_dc', []);
  person('second_dc', []);
  person('late_dc', []);
  const raced = await gameSignIn(service, discord, 'first_dc');
  const lateVerifier = freshVerifier();
  const late = await service.call('/v1/account/discord/change', { challenge: await hashed(lateVerifier), back: 'page' }, raced.secret);
  assert.equal((await changeDiscord(service, discord, raced.secret, 'second_dc')).status, 200);
  const latePass = await answered(service, late.body.url, late.body.state, 'late_dc');
  const lateFinish = await service.call('/v1/auth/discord/finish', { state: late.body.state, verifier: lateVerifier, pass: latePass });
  assert.deepEqual([lateFinish.status, lateFinish.body], [404, { error: 'discord-state' }]);
  assert.equal(linkOf(service, raced.id).name, 'second_dc', 'the change that landed first stands');
});

test('where Discord is the only way in, the new Discord account needs a role that gets in', async () => {
  const service = await standService(DISCORD_ONLY);
  person('beta_dc', [DISCORD_PLAYER_ROLE]);
  person('beta_norole', []);
  person('beta_new', [DISCORD_PLAYER_ROLE]);
  const made = await gameSignIn(service, discord, 'beta_dc');
  const refused = await changeDiscord(service, discord, made.secret, 'beta_norole');
  assert.deepEqual([refused.status, refused.body], [403, { error: 'discord-role' }]);
  assert.equal(linkOf(service, made.id).name, 'beta_dc');
  assert.equal((await changeDiscord(service, discord, made.secret, 'beta_new')).status, 200);
  assert.equal(linkOf(service, made.id).name, 'beta_new');
});

test("the game's card changes Discord: Change Discord, Discord's link, and a note; a stale session is told how", async () => {
  const service = await standService(BESIDE);
  person('cardold_dc', []);
  person('cardnew_dc', []);
  const made = await gameSignIn(service, discord, 'cardold_dc');
  const storage = memoryStorage();
  keepSession(storage, { ...made, kind: 'linked' });
  const { flow, waits } = cardOver(service, storage);
  await flow.start();
  assert.deepEqual(flow.discordCard, { only: false, linked: true, name: 'cardold_dc', canUnlink: false });
  assert.equal(await flow.changeDiscord(), true);
  assert.equal(flow.stage, 'discordChange');
  await cardLinkAnswered(service, storage, String(flow.discordLink), 'cardnew_dc');
  waits.shift()?.();
  await cardReaches(() => flow.stage === 'in' && flow.discordCard?.name === 'cardnew_dc');
  assert.match(flow.note, /Discord is changed/);

  sessionAged(service, made.id, DISCORD_CHANGE_FRESH_S + 60);
  assert.equal(await flow.changeDiscord(), false);
  assert.equal(flow.stage, 'in', 'refused on the profile');
  assert.match(flow.error, new RegExp(`sign in with Discord again\\. Then use Change Discord within ${DISCORD_CHANGE_FRESH_S / 60} minutes`));
});

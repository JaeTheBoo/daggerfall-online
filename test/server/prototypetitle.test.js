// The Prototype: the title Discord's QA Testers hold. Where Discord is the only way in, a holder of a tester role
// (DISCORD_TESTER_ROLES) holds it while Discord says so (server-account/src/titles.js discordTester), on the real
// service over a stand-in Discord (test/discordStandIn.mjs). The game draws it as black letters edged and lit in white,
// on a plate of a storm with blue lightning arcing through it (src/ui/titleFlame.js paintLightning).
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { discordLoginOf, DISCORD_FRESH_S } from '../../server-account/src/discordLogin.js';
import { discordTester, titlesHeld, TESTER_TITLE } from '../../server-account/src/titles.js';
import { verifyToken, TITLES } from '../../src/net/identityToken.js';
import { realmDiscordVars, REALM_DISCORD } from '../../infra/realm/realmConfigs.mjs';
import { TITLE_TEXT, TITLE_RGBA, TITLE_GRADIENT, TITLE_EDGE, TITLE_FLAME, titleBadge, titlePaint, cssRgba } from '../../src/ui/playerBadge.js';
import { PLATE_PAINTERS, flameSheetPixels } from '../../src/ui/titleFlame.js';
import { TRAVEL_VIEW_TITLE_EDGE, travelTitleEdge } from '../../src/ui/travel/travelViewHud.js';
import { WARDROBE } from '../../src/ui/collections/wardrobeCatalogue.js';
import { standInDiscord, gameSignIn, DISCORD_ONLY, DISCORD_PLAYER_ROLE } from '../discordStandIn.mjs';

const DISCORD_TESTER_ROLE = '900000000000000017';
const QA_TESTER_ROLE = '1567308118713565245';
const TESTERS_NAMED = { ...DISCORD_ONLY, DISCORD_TESTER_ROLES: DISCORD_TESTER_ROLE };

const stood = standInDiscord();
after(() => stood.restore());
const { discord, person } = stood;

/** The service where Discord is the only way in and names the tester role, with its reads of an account. */
async function stand(/** @type {Record<string, string>} */ extra = {}) {
  const service = await standService({ ...TESTERS_NAMED, ...extra });
  const database = service.env.DB._raw;
  return {
    service,
    database,
    accountRow: (/** @type {string} */ playerId) => database.prepare('SELECT * FROM players WHERE id = ?').get(playerId),
    /** Discord's word on the account made older than a day, so the next request asks Discord again. */
    age: (/** @type {string} */ playerId) =>
      database.prepare('UPDATE discord_signins SET checked_at = checked_at - ? WHERE player = ?').run(DISCORD_FRESH_S + 60, playerId),
    wear: (/** @type {string} */ secret, /** @type {string} */ title) => service.call('/v1/account/title', { title }, secret),
    /** The title the account's next token carries, verified as the relay verifies it. */
    tokenTitle: async (/** @type {string} */ secret) => {
      const minted = await service.call('/v1/auth/token', {}, secret);
      assert.equal(minted.status, 200, JSON.stringify(minted.body));
      const read = await verifyToken(minted.body.token, service.identityPublic, { subtle: globalThis.crypto.subtle, nowS: Math.floor(Date.now() / 1000) });
      assert.ok(read.ok, read.why);
      return read.claims.t ?? null;
    },
  };
}

test('the sign-in reads the tester roles the config names, and only role ids', () => {
  assert.deepEqual(discordLoginOf(TESTERS_NAMED)?.testers, [DISCORD_TESTER_ROLE]);
  assert.deepEqual(discordLoginOf({ ...DISCORD_ONLY, DISCORD_TESTER_ROLES: `${DISCORD_TESTER_ROLE}, QA Tester, 12` })?.testers, [DISCORD_TESTER_ROLE]);
  assert.deepEqual(discordLoginOf(DISCORD_ONLY)?.testers, [], 'none named, no one is a tester');
});

test('a QA Tester signed in through Discord holds The Prototype, wears it, and the token carries it', async () => {
  const { service, accountRow, wear, tokenTitle } = await stand();
  person('qa', [DISCORD_PLAYER_ROLE, DISCORD_TESTER_ROLE]);
  person('player', [DISCORD_PLAYER_ROLE]);
  const tester = await gameSignIn(service, discord, 'qa');
  const player = await gameSignIn(service, discord, 'player');

  assert.equal(accountRow(tester.id).discord_tester, 1);
  assert.equal(accountRow(player.id).discord_tester, 0);
  assert.ok(titlesHeld(accountRow(tester.id), service.env).includes(TESTER_TITLE));
  assert.ok(!titlesHeld(accountRow(player.id), service.env).includes(TESTER_TITLE));

  assert.equal((await wear(tester.secret, 'prototype')).status, 200);
  assert.equal(await tokenTitle(tester.secret), 'prototype');
  assert.equal((await wear(player.secret, 'prototype')).status, 403, 'a player without the role may not wear it');
});

test('the role taken away in Discord takes the title away at the next renewal, and a refused renewal clears the word', async () => {
  const { service, accountRow, age, wear, tokenTitle } = await stand();
  person('leaving', [DISCORD_PLAYER_ROLE, DISCORD_TESTER_ROLE]);
  person('gone', [DISCORD_PLAYER_ROLE, DISCORD_TESTER_ROLE]);
  const leaving = await gameSignIn(service, discord, 'leaving');
  const gone = await gameSignIn(service, discord, 'gone');
  assert.equal((await wear(leaving.secret, 'prototype')).status, 200);

  discord.people.leaving.roles = [DISCORD_PLAYER_ROLE];
  age(leaving.id);
  // the request that asks Discord again reads the account as it stood before; every one after it reads Discord's new word
  assert.equal((await service.call('/v1/auth/token', {}, leaving.secret)).status, 200, 'still a player');
  assert.equal(accountRow(leaving.id).discord_tester, 0);
  assert.equal(await tokenTitle(leaving.secret), null, 'no longer wearing it');

  discord.people.gone.roles = [];
  age(gone.id);
  assert.equal((await service.call('/v1/auth/token', {}, gone.secret)).status, 403);
  assert.equal(accountRow(gone.id).discord_tester, 0, 'the word goes with the role');
});

test('the stored word gives the title only where Discord signs players in and the config names a tester role', () => {
  const row = { handle: 'Tester', discord_tester: 1 };
  assert.equal(discordTester(row, TESTERS_NAMED), true);
  assert.equal(discordTester(row, { ...TESTERS_NAMED, DISCORD_LOGIN: 'on' }), true, 'beside the password, the word is asked again too');
  assert.equal(discordTester(row, { ...TESTERS_NAMED, DISCORD_LOGIN: undefined }), false, 'where Discord signs nobody in, nothing asks it again');
  assert.equal(discordTester(row, DISCORD_ONLY), false, 'no tester role named');
  assert.equal(discordTester({ ...row, discord_tester: 0 }, TESTERS_NAMED), false);
  assert.equal(discordTester({ ...row, handle: null }, TESTERS_NAMED), false, 'a guest row is nobody');
});

test("beta and live both name Discord's QA Tester role", () => {
  assert.deepEqual([...REALM_DISCORD.testers], [QA_TESTER_ROLE]);
  for (const realm of /** @type {const} */ (['beta', 'live']))
    assert.ok(realmDiscordVars(REALM_DISCORD, 'only', realm).includes(`DISCORD_TESTER_ROLES = "${QA_TESTER_ROLE}"`), realm);
  assert.ok(!realmDiscordVars({ ...REALM_DISCORD, testers: [] }, 'only', 'beta').some((line) => line.startsWith('DISCORD_TESTER_ROLES')));
});

test('the game draws The Prototype as black letters edged and lit in white, on a plate of lightning', () => {
  assert.equal(TITLES[TITLES.length - 1], 'prototype', 'last, so no title before it moves');
  assert.equal(TITLE_TEXT.prototype, 'The Prototype');
  const badge = titleBadge({ title: 'prototype' });
  assert.equal(badge?.flame, true, 'drawn on its plate');
  const paint = titlePaint(badge);
  assert.equal(paint.color, '#000000');
  assert.match(paint.textShadow, /^0 1px 0 #ffffff, 1px 0 0 #ffffff, -1px 0 0 #ffffff, 0 -1px 0 #ffffff, 0 0 \.35em rgba\(255,255,255,\.9\)$/);
  // a face with no plate draws the black letters over their white edge
  assert.deepEqual([...TITLE_RGBA.prototype], [0, 0, 0, 1]);
  assert.deepEqual(TITLE_GRADIENT.prototype.map((stop) => [...stop]), [[0, 0, 0, 1], [0, 0, 0, 1]]);
  assert.deepEqual([...TITLE_EDGE.prototype], [1, 1, 1, 1]);
  assert.deepEqual({ src: WARDROBE.title.prototype.src, avail: WARDROBE.title.prototype.avail }, { src: 'staff', avail: 'staff' });
});

test('the travel view edges The Prototype in white, and every other gradient title in its own colour', () => {
  assert.deepEqual([...TRAVEL_VIEW_TITLE_EDGE], ['prototype']);
  const prototype = titleBadge({ title: 'prototype' });
  assert.ok(prototype);
  assert.equal(travelTitleEdge(prototype), cssRgba(TITLE_EDGE.prototype), 'white, so the black letters show on the map');
  const others = Object.keys(TITLE_GRADIENT).filter((title) => title !== 'prototype');
  assert.ok(others.includes('penitent'), 'a title whose TITLE_EDGE is black is among them');
  for (const title of others) {
    const badge = titleBadge({ title });
    if (badge) assert.equal(travelTitleEdge(badge), cssRgba(badge.rgba), title);
  }
});

test('the lightning plate: an arc of blue-white light on every frame, a new shape on each, the same sheet every time', () => {
  const spec = TITLE_FLAME.prototype;
  assert.equal(spec.style, 'lightning');
  assert.equal(PLATE_PAINTERS[spec.style].name, 'paintLightning');
  const sheet = flameSheetPixels(spec);
  const frameBytes = spec.w * spec.h * 4;
  const arcLight = (/** @type {number} */ frame) => {
    let lit = 0;
    for (let at = frame * frameBytes; at < (frame + 1) * frameBytes; at += 4)
      if (sheet.data[at + 2] > 230 && sheet.data[at + 1] > 160 && sheet.data[at + 3] > 200) lit++;
    return lit;
  };
  for (let frame = 0; frame < spec.frames; frame++) assert.ok(arcLight(frame) > 20, `frame ${frame} has an arc`);
  const frameOf = (/** @type {number} */ frame) => sheet.data.subarray(frame * frameBytes, (frame + 1) * frameBytes);
  for (let frame = 1; frame < spec.frames; frame++) assert.notDeepEqual(frameOf(frame), frameOf(frame - 1), `frame ${frame} moves`);
  assert.deepEqual(flameSheetPixels(spec).data, sheet.data, 'seeded: the same on every machine');
  // the gutter rows at each frame's foot stay clear, so a scaled plate never shows the next frame's arcs
  for (let frame = 0; frame < spec.frames; frame++)
    for (let at = ((frame + 1) * spec.h - 2) * spec.w * 4; at < (frame + 1) * frameBytes; at += 4) assert.equal(sheet.data[at + 3], 0);
});

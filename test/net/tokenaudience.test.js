// Each identity token names the door it is minted for (src/net/identityToken.js TOKEN_AUDIENCES): a relay room, a
// character's home or the game server. A door refuses a token minted for another, so a token that leaks from one door
// opens none of the others. Every mint names a door, and a token that names none opens no door.
// The home's own door, the vault and the service's seat read are pinned beside the home (test/server/charhome_record),
// and the game server's beside its hello (test/server/gameserver_hello).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { claimsValid, mintToken, verifyToken, importPublicKeyB64, TOKEN_AUDIENCES, _b64url } from '../../src/net/identityToken.js';
import { accountTokenMinter, SESSION_KEY, GS_TOKEN_ROOM } from '../../src/net/accountClient.js';
import { GS_TOKEN_ROOM as SHADOW_TOKEN_ROOM } from '../../src/scenes/gsShadowHost.js';
import { mintAudienceOf } from '../../server-account/src/mintAudience.js';
import { standService } from '../accountDb.mjs';
import { fakeRoom } from '../fakeRoom.mjs';

const { subtle } = globalThis.crypto;
const NOW = 1_790_000_000;
const WHO = { s: 'acct-abcdef123456', n: 'Nystul', k: 'linked' };
const claimsOf = (/** @type {string} */ t) => JSON.parse(new TextDecoder().decode(_b64url.decode(t.split('.')[1])));

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = _b64url.encode(new Uint8Array(await subtle.exportKey('raw', kp.publicKey)));
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

test('the token law: `ad` is one of the doors or absent, the minter writes it only when told, and a door refuses a token minted for another or for none', async () => {
  const base = { ...WHO, i: NOW, e: NOW + 300 };
  assert.equal(claimsValid(base), true, 'absent: a well-formed token, which no door opens for');
  for (const ad of TOKEN_AUDIENCES) assert.equal(claimsValid({ ...base, ad }), true, ad);
  for (const ad of ['relay', 'ROOM', '', null, 1, ['room']]) assert.equal(claimsValid({ ...base, ad }), false, `${JSON.stringify(ad)} is no door`);
  const { privateKey, publicKey } = await keys();
  const at = { subtle, nowS: NOW };
  assert.equal('ad' in claimsOf(await mintToken(WHO, privateKey, at)), false, 'not told, not written');
  const tokens = Object.fromEntries(await Promise.all(TOKEN_AUDIENCES.map(async (ad) => [ad, await mintToken({ ...WHO, ad }, privateKey, at)])));
  const none = await mintToken(WHO, privateKey, at);
  for (const door of TOKEN_AUDIENCES) {
    for (const ad of TOKEN_AUDIENCES) {
      const r = await verifyToken(tokens[ad], publicKey, { ...at, aud: door });
      assert.deepEqual(r.ok ? 'ok' : r.why, ad === door ? 'ok' : 'audience', `a token for ${ad} at the ${door}'s door`);
    }
    assert.deepEqual(await verifyToken(none, publicKey, { ...at, aud: door }), { ok: false, why: 'audience' }, `a token for no door at the ${door}'s`);
  }
  assert.equal((await verifyToken(tokens.home, publicKey, at)).ok, true, 'a verifier that names no door asks nothing');
  assert.equal((await verifyToken(none, publicKey, at)).ok, true, 'not even of a token for no door');
});

test("the mint: a page asking for the relay's rooms is answered the game server's token beside them, with the same claims; a home's mint is the home's; a mint that names no door is the rooms'", async () => {
  const S = await standService();
  const who = await S.registered('Mara');
  const mint = async (body) => {
    const r = await S.call('/v1/auth/token', body, who.secret);
    assert.equal(r.status, 200, JSON.stringify(r.body));
    return r.body;
  };
  const rooms = await mint({ character: who.character, guild: true, aud: 'room' });
  const room = claimsOf(rooms.token);
  const gs = claimsOf(rooms.gsToken);
  assert.deepEqual([room.ad, gs.ad], ['room', 'gs']);
  const { ad: _r, ...roomRest } = room;
  const { ad: _g, ...gsRest } = gs;
  assert.deepEqual(gsRest, roomRest, 'the same player, claims and life');
  const home = await mint({ character: who.character, home: true, aud: 'room' });
  assert.deepEqual([claimsOf(home.token).ad, home.gsToken], ['home', undefined], "a home's mint is the home's, whatever else it names");
  const old = await mint({ character: who.character, guild: true });
  assert.deepEqual([claimsOf(old.token).ad, claimsOf(old.gsToken).ad], ['room', 'gs'], "an older page that asks for no door is minted the rooms'");
  for (const aud of ['gs', 'home', 'relay', undefined]) assert.equal(mintAudienceOf({ aud }), 'room', `a page cannot name ${aud} for itself`);
});

test("the relay's rooms: a token for a home, the game server or no door is refused before anything is written; the rooms' own is welcomed", async () => {
  for (const key of ['world:3,12', 'chat:world']) {
    const r = fakeRoom(key);
    for (const ad of ['home', 'gs', null]) {
      const ws = r.connect();
      await r.hello(ws, `p${ad}00000001`, null, { ad });
      assert.equal(ws.sent.some((f) => f.t === 'welcome'), false, `${key}: a token for the ${ad} opens no room`);
      assert.ok(ws.sent.some((f) => f.t === 'error' && f.m === 'token audience'), `${key}: and says why: ${JSON.stringify(ws.sent)}`);
      assert.equal(r.store.has(`secret:p${ad}00000001`), false, `${key}: nothing written`);
    }
    const own = r.connect();
    await r.hello(own, 'proom0000001', null, { ad: 'room' });
    assert.equal(own.sent[0]?.t, 'welcome', `${key}: the rooms' own token`);
  }
});

/** A device signed in, and a service that answers each mint `answer`; `asked` holds each mint's body. */
function minterWith(answer) {
  const m = new Map([[SESSION_KEY, JSON.stringify({ id: 'p_me', name: 'Mac', kind: 'linked', sessionId: 's1', secret: 'SECRETSECRETSECRETSECRET' })]]);
  const storage = { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, v), removeItem: (k) => m.delete(k) };
  const asked = [];
  let n = 0;
  const fetch = async (_url, init) => {
    asked.push(JSON.parse(init.body));
    n++;
    return { ok: true, status: 200, json: async () => ({ name: 'Mac', kind: 'linked', glyphs: [], ...answer(n) }) };
  };
  return { mint: accountTokenMinter({ fetch, storage, character: () => 'r0123456789abcdef0001' }), asked };
}

test("the page's minter: one mint serves a connect - the relay's rooms are handed its token and the game server's room the game server's, and a service that answers none hands the game server the rooms' one", async () => {
  assert.equal(SHADOW_TOKEN_ROOM, GS_TOKEN_ROOM, 'the shadow host asks for the room the minter keeps the game server under');
  const { mint, asked } = minterWith((n) => ({ token: `v1.room${n}.s`, gsToken: `v1.gs${n}.s` }));
  assert.equal(await mint(GS_TOKEN_ROOM), 'v1.gs1.s', "the game server's room asking first is answered its own");
  assert.equal(await mint('world:3,12'), 'v1.room1.s');
  assert.equal(await mint('chat:world'), 'v1.room1.s');
  assert.equal(asked.length, 1, 'one mint for the three');
  assert.equal(asked[0].aud, 'room', "the mint asks for the relay's rooms");
  mint.opened(GS_TOKEN_ROOM, 'v1.gs1.s');
  assert.equal(await mint(GS_TOKEN_ROOM), 'v1.gs2.s', 'a token the game server took is not handed it again');
  const older = minterWith(() => ({ token: 'v1.only.s' }));
  assert.equal(await older.mint(GS_TOKEN_ROOM), 'v1.only.s', "a service before the audience: the rooms' token, which names no door");
  assert.equal(await older.mint('world:3,12'), 'v1.only.s');
  assert.equal(older.asked.length, 1);
});

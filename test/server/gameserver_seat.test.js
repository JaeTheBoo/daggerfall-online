import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import worker from '../../server-account/src/index.js';
import { _resetGsSeatKey } from '../../server-account/src/gsSeat.js';
import { standService } from '../accountDb.mjs';
import { layRecord } from '../realmSeat.mjs';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { recordStats, boundStats, createSeatSource, CLAIM_ALLOWANCE } from '../../game-server/src/character.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { Collider } from '../../src/player/collider.js';

const { subtle } = globalThis.crypto;
const HOME = { mapId: 7, buildingKey: 300 };

/** A save the client writes, of a character whose Speed and Running are its own. */
function realSave({ speed = 62, running = 41 } = {}) {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  entity.stats.speed = speed;
  entity.skills = new Array(Math.max(...Object.values(SKILLS)) + 1).fill(30);
  entity.skills[SKILLS.Running] = running;
  return snapshotPlayer(entity);
}

/** A service whose public key is published, with a realm character holding `save` and a home with a piece taken out. */
async function stood(save) {
  _resetGsSeatKey();
  const S = await standService();
  S.env.IDENTITY_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  const who = await S.seated('Aldric');
  if (save) layRecord(S.env, who.character, save);
  S.env.DB._raw.prepare("INSERT INTO homes (map_id, building_key, player, char_id, owner_name, region, entry, price, bought_at) VALUES (?, ?, ?, ?, 'Aldric', 17, 'private', 40000, 1)").run(HOME.mapId, HOME.buildingKey, who.id, who.character);
  S.env.DB._raw.prepare('INSERT INTO home_hidden (map_id, building_key, keys) VALUES (?, ?, ?)').run(HOME.mapId, HOME.buildingKey, JSON.stringify(['m0:41000']));
  const tok = (await S.call('/v1/auth/token', { character: who.character }, who.secret)).body.gsToken;
  const fetch = (url, init) => worker.fetch(new Request(url, init), S.env);
  return { S, who, tok, fetch };
}

test('seat: a realm character restored from its record has the stats its client folds', async () => {
  const stats = await recordStats(JSON.stringify(realSave({ speed: 62, running: 41 })));
  assert.equal(stats.speed, 62);
  assert.equal(stats.running, 41);
  assert.equal(await recordStats('not a save'), null);
  assert.equal(await recordStats(JSON.stringify({ v: -1 })), null);
});

test('seat: a claim stands up to its record and the allowance, and no further', () => {
  const record = { speed: 60, running: 40, swimming: 30 };
  const honest = boundStats({ speed: 60 + CLAIM_ALLOWANCE.speed, running: 20, swimming: 30 }, record);
  assert.deepEqual(honest, { stats: { speed: 60 + CLAIM_ALLOWANCE.speed, running: 20, swimming: 30 }, over: [] });
  const greedy = boundStats({ speed: 200, running: 40, swimming: 30 }, record);
  assert.equal(greedy.stats.speed, 60 + CLAIM_ALLOWANCE.speed);
  assert.equal(greedy.over.length, 1);
  assert.deepEqual(boundStats({ speed: 200, running: 1, swimming: 1 }, null).stats.speed, 200, 'no record: the claim stands');
});

test('seat: the account service answers a token with its record, once a save number, and the home list', async () => {
  const { S, tok } = await stood(realSave());
  const first = await S.call('/v1/gs/seat', { tok, home: HOME });
  assert.equal(first.status, 200);
  assert.ok(Number.isSafeInteger(first.body.seq));
  assert.equal(JSON.parse(first.body.save).v, realSave().v);
  assert.deepEqual(first.body.hidden, ['m0:41000']);
  const again = await S.call('/v1/gs/seat', { tok, seq: first.body.seq });
  assert.equal(again.body.save, undefined, 'a save the game server holds is not sent again');
  assert.equal(again.body.hidden, undefined, 'no home asked, none said');
  assert.equal((await S.call('/v1/gs/seat', { tok: `${tok}x` })).status, 401);
  assert.equal((await S.call('/v1/gs/seat', { tok: 'v1.forged' })).status, 401);
  delete S.env.IDENTITY_PUBLIC_KEY;
  _resetGsSeatKey();
  assert.equal((await S.call('/v1/gs/seat', { tok })).status, 503, 'no key published, no seat read');
});

test('seat: an account character has no record to read', async () => {
  const { S, who } = await stood(null);
  const tok = (await S.call('/v1/auth/token', {}, who.secret)).body.gsToken;
  const r = await S.call('/v1/gs/seat', { tok });
  assert.equal(r.status, 200);
  assert.equal(r.body.seq, null);
});

test('seat: the game server reads a record once a save number and bounds the hello by it', async (t) => {
  const { S, who, tok, fetch } = await stood(realSave({ speed: 62, running: 41 }));
  let asked = 0;
  const seatOf = createSeatSource({ url: 'https://accounts.invalid', fetch: (u, i) => (asked++, fetch(u, i)) });
  const a = await seatOf(tok, who.character, HOME);
  assert.deepEqual([a.record.speed, a.record.running, a.hidden], [62, 41, ['m0:41000']]);
  const b = await seatOf(tok, who.character, null);
  assert.equal(b.record, a.record, 'the same save number: restored once');
  assert.equal(asked, 2);
  const down = createSeatSource({ url: 'https://accounts.invalid', fetch: async () => { throw new Error('down'); } });
  assert.equal(await down(tok, who.character, null), null);

  const publicKey = await importPublicKeyB64(S.env.IDENTITY_PUBLIC_KEY, { subtle });
  const logs = [];
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => ({ collider: new Collider(() => -Infinity) }), seatOf, log: (l) => logs.push(l) });
  t.after(() => gs.close());
  const welcome = await new Promise((resolve) => {
    const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
    ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room: 'dungeon:m123', stats: { speed: 300, running: 41, swimming: 30 } })));
    ws.on('message', (data) => {
      resolve(JSON.parse(String(data)));
      ws.close();
    });
  });
  assert.equal(welcome.t, 'welcome');
  assert.ok(logs.some((l) => l.startsWith('stats: ') && l.includes(`speed 300 > ${62 + CLAIM_ALLOWANCE.speed}`)), logs.join('\n'));
});

test('seat: a guest token, as the relay signs one, is read with no record', async () => {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const { S } = await stood(null);
  const tok = await mintToken({ s: 'nobody', n: 'Nobody', k: 'guest', ad: 'gs' }, kp.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  assert.equal((await S.call('/v1/gs/seat', { tok })).status, 401, 'a token this service did not sign');
});

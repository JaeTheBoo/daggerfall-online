// The sheet a seat with no record is rolled on: a fresh character at the level its token signs, every skill at the
// class character's rule for that level, which the hello's claim may only lower. A realm record wins over any claim,
// one kept from an earlier read stands only while the service is not reached, and one that comes late takes over. A
// read the client can make fail never leaves the seat better off than its record would.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { WebSocket } from 'ws';
import worker from '../../server-account/src/index.js';
import { _resetGsSeatKey } from '../../server-account/src/gsSeat.js';
import { standService } from '../accountDb.mjs';
import { layRecord } from '../realmSeat.mjs';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS, skillValue } from '../../src/systems/skills.js';
import { liveStat } from '../../src/systems/statMods.js';
import { WEAPONS, WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { skillsLevel } from '../../src/characters/enemy/enemyEntity.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { calculateAttackDamage, registerFormulaOverride } from '../../src/combat/formulas.js';
import { equipItem, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { LEVEL_CAP } from '../../src/systems/levelCap.js';
import { armsTop } from '../../src/net/siege/siegeRef.js';
import { mintToken, importPublicKeyB64, verifyToken } from '../../src/net/identityToken.js';
import { encodeFrame } from '../../src/net/gsWire.js';
import { gsSheetOf, readGsSheet } from '../../src/net/gsSheet.js';
import { createSeatSource, stockSheet } from '../../game-server/src/character.js';
import { sheetLevel, raisedSheet, claimedSheet, standSheet } from '../../game-server/src/sheet.js';
import { RoomFoes, weaponOf } from '../../game-server/src/foes.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { Collider } from '../../src/player/collider.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const ROOM = 'dungeon:m123';
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
const LONGSWORD = WEAPONS.Longsword;
/** An Elven Longsword's reach: the arms a token signs for a character whose best blade is one. */
const ELVEN_ARMS = /** @type {[number, 0|1]} */ ([armsTop(LONGSWORD, 3), 0]);
/** A realm character at level 12 whose judged pack holds an Elven Longsword at best. */
const SIGNED = { rc: 1, ci: 'r0123456789abcdef0123', cl: 12, wa: ELVEN_ARMS };
/** A claim past the raised sheet in its weapon skill, strength, luck and weapon, and under it elsewhere. */
const CLAIM = { sk: [95, 40, 20, 70], st: [80, 45, 60], w: [LONGSWORD, 9] };

/** The same rolls every run. */
function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

const until = async (ok, ms = 5000) => {
  for (const end = Date.now() + ms; Date.now() < end; await new Promise((r) => setTimeout(r, 20))) if (ok()) return true;
  return ok();
};

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const tokenOf = (privateKey, extra = {}) => mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs', ...extra }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });

/**
 * A socket that sends `hello` once open: every frame it gets, its welcome and its close. A busy machine can open the
 * socket before an await returns, so every listener goes on here, before the caller's next await.
 */
function opened(port, hello) {
  const ws = new WebSocket(`ws://localhost:${port}/play`);
  const frames = [];
  ws.on('error', () => {});
  const closed = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  const welcome = new Promise((resolve, reject) => {
    ws.on('message', (d) => {
      const m = JSON.parse(String(d));
      frames.push(m);
      if (m.t === 'welcome') resolve(m);
    });
    closed.then((code) => reject(new Error(`the socket closed with ${code} before the welcome`)));
  });
  ws.on('open', () => ws.send(JSON.stringify(hello)));
  return { ws, frames, closed, welcome };
}

/** A save the client writes, of a character whose Running and Dodging are its own. */
function realSave(running = 41) {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  entity.skills = new Array(Math.max(...Object.values(SKILLS)) + 1).fill(30);
  entity.skills[SKILLS.Running] = running;
  entity.skills[SKILLS.Dodging] = 22;
  return snapshotPlayer(entity);
}

/**
 * A service whose public key is published, a realm character holding `save`, and its token. With `judged`, the
 * judge has seen the character at that level and arms, so its token signs `cl` and `wa`.
 */
async function stood(save, judged = null) {
  _resetGsSeatKey();
  const S = await standService();
  S.env.IDENTITY_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  const who = await S.seated('Aldric');
  layRecord(S.env, who.character, save);
  if (judged) S.env.DB._raw.prepare('UPDATE realm_characters SET level_seen = ?, arms_top = ?, arms_bow = 0 WHERE id = ?').run(judged.level, judged.arms, who.character);
  const tok = (await S.call('/v1/auth/token', { character: who.character }, who.secret)).body.gsToken;
  const fetch = (url, init) => worker.fetch(new Request(url, init), S.env);
  return { S, who, tok, fetch, publicKey: await importPublicKeyB64(S.env.IDENTITY_PUBLIC_KEY, { subtle }) };
}

/** A later checkpoint of the character: `save` at the next save number. */
function layNewer(env, id, save) {
  const bytes = new TextEncoder().encode(JSON.stringify(save));
  env.SAVES._map.set(`newer-${id}`, bytes);
  env.DB._raw.prepare('UPDATE realm_characters SET seq = seq + 1, obj = ?, bytes = ? WHERE id = ?').run(`newer-${id}`, bytes.byteLength, id);
}

/** Spends the account's seat reads with its own token, as any holder of it can, until the service refuses one. */
async function spend(fetch, tok) {
  for (let i = 0; i < 100; i++) {
    const res = await fetch('https://accounts.invalid/v1/gs/seat', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ tok }) });
    if (res.status === 429) return;
  }
  assert.fail('the service never refused a read');
}

const nowS = () => Math.floor(Date.now() / 1000);

/** A fetch that answers `ms` later. */
const slowly = (fetch, ms) => (u, i) => new Promise((r) => setTimeout(r, ms)).then(() => fetch(u, i));

/** A server with no walls to speak of, reading seats with `seatOf`. */
const plainServer = (publicKey, seatOf, logs) => createGameServer({ port: 0, publicKey, placeOf: () => ({ collider: new Collider(() => -Infinity) }), seatOf, log: (l) => logs.push(l) });

test('sheet: a seat with no record stands at the level its token signs beside its arms, every skill at the class rule for it', () => {
  assert.equal(sheetLevel({}), 1, 'a token that signs no level');
  assert.equal(sheetLevel({ cl: 20 }), 1, "a level with no arms beside it is a birth's word, not the judge's");
  assert.equal(sheetLevel({ cl: 20, wa: ELVEN_ARMS }), 20);
  assert.equal(sheetLevel({ cl: 1000, wa: ELVEN_ARMS }), LEVEL_CAP, "held to the game's cap");
  const { sheet, over } = claimedSheet(SIGNED, null);
  assert.deepEqual(over, []);
  assert.equal(sheet.level, 12);
  assert.equal(sheet.peer, true, "another machine's player, so no fold meant for the local one runs");
  for (const id of [SKILLS.LongBlade, SKILLS.HandToHand, SKILLS.CriticalStrike, SKILLS.Dodging]) assert.equal(skillValue(sheet, id), skillsLevel(12));
  assert.ok(skillsLevel(12) > skillValue(stockSheet(), SKILLS.Dodging), "not the stock sheet's");
  assert.equal(weaponOf(sheet), null, 'no claim, no weapon');
  assert.equal(skillValue(claimedSheet({}, null).sheet, SKILLS.Dodging), skillsLevel(1));
  const attributes = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];
  assert.deepEqual(attributes.map((k) => liveStat(sheet, k)), [50, 0, 0, 50, 0, 0, 0, 50], "the stock sheet's attributes, as the page says");
});

test('sheet: a claim under the raised sheet stands, one over it is held there, and a weapon past the signed arms is taken down to them', () => {
  const claim = readGsSheet(CLAIM);
  assert.deepEqual(claim, CLAIM);
  const { sheet, over } = claimedSheet(SIGNED, claim);
  assert.equal(skillValue(sheet, SKILLS.LongBlade), skillsLevel(12), "the weapon skill held to the level's rule");
  assert.deepEqual([SKILLS.HandToHand, SKILLS.CriticalStrike, SKILLS.Dodging].map((id) => skillValue(sheet, id)), [40, 20, 70], 'the lower ones stand');
  assert.deepEqual(['strength', 'agility', 'luck'].map((k) => liveStat(sheet, k)), [50, 45, 50]);
  const w = weaponOf(sheet);
  assert.deepEqual([w.templateIndex, w.material], [LONGSWORD, WEAPON_MATERIALS.Iron], 'a Daedric blade held to Iron, within the Elven arms the token signs');
  assert.ok(over.some((o) => o.includes('material 9 > 0')) && over.some((o) => o.startsWith('strength 80')) && over.some((o) => o.startsWith(`skill ${SKILLS.LongBlade} 95`)), over.join('; '));
  const unsigned = claimedSheet({ cl: 12 }, claim).sheet;
  assert.equal(weaponOf(unsigned), null, 'no arms signed: a bare hand');
  assert.equal(unsigned.level, 1);
  assert.equal(skillValue(unsigned, SKILLS.HandToHand), skillsLevel(1), "and every claim held to level 1's rule");
  assert.equal(weaponOf(claimedSheet(SIGNED, readGsSheet({ ...CLAIM, w: [WEAPONS.Long_Bow, 0] })).sheet), null, 'a bow strikes no melee blow');
  assert.equal(weaponOf(claimedSheet({ ...SIGNED, wa: [0, 0] }, claim).sheet), null, 'arms of none: a bare hand');
  // The token signs reach, not material, so a claim's material never goes past Iron.
  const steel = (template, bow = 0) => /** @type {[number, 0|1]} */ ([armsTop(template, WEAPON_MATERIALS.Steel), bow]);
  const held = (wa, weapon) => weaponOf(claimedSheet({ ...SIGNED, wa }, readGsSheet({ ...CLAIM, w: weapon })).sheet);
  const silver = held(steel(LONGSWORD), [LONGSWORD, WEAPON_MATERIALS.Silver]);
  assert.deepEqual([silver.templateIndex, silver.material], [LONGSWORD, WEAPON_MATERIALS.Iron], "Silver has Steel's reach, but a Steel pack gets no Silver blade");
  const dagger = held(steel(WEAPONS.Dai_Katana), [WEAPONS.Dagger, WEAPON_MATERIALS.Daedric]);
  assert.deepEqual([dagger.templateIndex, dagger.material], [WEAPONS.Dagger, WEAPON_MATERIALS.Iron], "a Steel Dai-Katana's reach is no Daedric dagger");
  assert.equal(held(steel(WEAPONS.Long_Bow, 1), [WEAPONS.Saber, WEAPON_MATERIALS.Daedric]), null, "a pack with a bow may owe its reach to the bow: a bare hand");
  const bad = [null, 5, { sk: [1, 2, 3], st: [1, 2, 3] }, { sk: [1, 2, 3, 4], st: [1, 2, 300] }, { sk: [1, 2, 3, -4], st: [1, 2, 3] },
    { sk: [1, 2, 3, 4], st: [1, 2, 3], w: [LONGSWORD, 10] }, { sk: [1, 2, 3, 4], st: [1, 2, 3.5] }, { sk: [1, 2, 3, 4], st: [1, 2, 3], w: [LONGSWORD] }];
  for (const raw of bad) assert.equal(readGsSheet(raw), null, JSON.stringify(raw));
});

test('sheet: a record wins over any claim, and a record handed in late takes the seat over unless it has left', async () => {
  const record = { sheet: stockSheet() };
  const seat = { name: 'Tester', sheet: null, left: false };
  const lines = [];
  standSheet(seat, { who: SIGNED, hello: { sheet: CLAIM }, read: { record }, log: (l) => lines.push(l) });
  assert.equal(seat.sheet, record.sheet);
  assert.deepEqual(lines, [], 'a seat with a record says nothing');
  let arrive;
  const late = new Promise((resolve) => (arrive = resolve));
  standSheet(seat, { who: SIGNED, hello: { sheet: CLAIM }, read: { record: null, late }, log: (l) => lines.push(l) });
  assert.equal(seat.sheet.level, 12, 'the claimed sheet stands meanwhile');
  assert.match(lines[0], /^sheet: Tester has no record, stood at level 12, held: /);
  arrive({ record });
  await late;
  await new Promise((r) => setImmediate(r));
  assert.equal(seat.sheet, record.sheet, 'the late record took over');
  const gone = { name: 'Gone', sheet: null, left: false };
  let after;
  standSheet(gone, { who: {}, hello: {}, read: { record: null, late: new Promise((resolve) => (after = resolve)) }, log: () => {} });
  const had = gone.sheet;
  gone.left = true;
  after({ record });
  await new Promise((r) => setImmediate(r));
  assert.equal(gone.sheet, had, 'a seat that left keeps what it had');
  // A judged seat on a kept record whose read is refused late goes to the stock sheet.
  const kept = { sheet: raisedSheet(30) };
  const onKept = { name: 'Kept', sheet: null, left: false };
  standSheet(onKept, { who: SIGNED, hello: { sheet: CLAIM }, read: { record: kept, late: Promise.resolve({ record: null, hidden: null, refused: true }) }, log: () => {} });
  assert.equal(onKept.sheet, kept.sheet, 'the kept record stands while the service has not answered');
  await new Promise((r) => setImmediate(r));
  assert.equal(onKept.sheet.level, 1, 'a late refusal: the stock sheet');
  assert.equal(weaponOf(onKept.sheet), null);
});

test('seat: the read keeps the record it read while the service gives no answer, and hands a slow answer in late', async () => {
  const { who, tok, fetch } = await stood(realSave());
  let down = false;
  const seatOf = createSeatSource({ url: 'https://accounts.invalid', fetch: (u, i) => (down ? Promise.reject(new Error('down')) : fetch(u, i)) });
  const first = await seatOf(tok, who.character, null);
  assert.ok(first.record?.sheet);
  down = true;
  const kept = await seatOf(tok, who.character, null);
  assert.equal(kept.record, first.record, 'the service is down: the record this server read stands');
  assert.equal(await seatOf(tok, null, null), null, 'nothing kept for no character');
  const slow = createSeatSource({ url: 'https://accounts.invalid', waitMs: 30, fetch: slowly(fetch, 300) });
  const t0 = Date.now();
  const read = await slow(tok, who.character, null);
  assert.ok(Date.now() - t0 < 250, 'the hello does not wait on a slow service');
  assert.equal(read.record, null);
  const late = await read.late;
  assert.equal(skillValue(late.record.sheet, SKILLS.Running), 41, 'the record came late, restored');
  const refused = createSeatSource({ url: 'https://accounts.invalid', waitMs: 30, fetch: slowly(async () => new Response('', { status: 429 }), 100) });
  assert.deepEqual(await (await refused(tok, who.character, null)).late, { record: null, hidden: null, refused: true }, 'a late refusal hands in no record, and says so');
});

test('seat: a refusal or an error answer stands no kept record, since a client can make the service refuse its read', async () => {
  const { who, tok, fetch } = await stood(realSave());
  let status = 0;
  const seatOf = createSeatSource({ url: 'https://accounts.invalid', fetch: (u, i) => (status ? Promise.resolve(new Response('', { status })) : fetch(u, i)) });
  const first = await seatOf(tok, who.character, null);
  assert.ok(first.record?.sheet, 'read and kept');
  status = 503;
  assert.deepEqual(await seatOf(tok, who.character, null), { record: null, hidden: null, refused: true }, 'an error answer is no record');
  status = 0;
  await spend(fetch, tok);
  assert.deepEqual(await seatOf(tok, who.character, null), { record: null, hidden: null, refused: true }, 'the client spent its reads: the kept record does not stand');
});

test('seat: a slow read of an older save never takes the place of a newer one kept', async () => {
  const { S, who, tok, fetch } = await stood(realSave(41));
  let calls = 0;
  let down = false;
  let release;
  const gate = new Promise((resolve) => (release = resolve));
  const seatOf = createSeatSource({
    url: 'https://accounts.invalid',
    waitMs: 10_000,
    fetch: async (u, i) => {
      if (down) throw new Error('down');
      const res = await fetch(u, i);
      if (calls++ === 0) await gate;
      return res;
    },
  });
  const older = seatOf(tok, who.character, null);
  assert.ok(await until(() => calls === 1), 'the first read has its answer in hand');
  layNewer(S.env, who.character, realSave(55));
  const newer = await seatOf(tok, who.character, null);
  assert.equal(skillValue(newer.record.sheet, SKILLS.Running), 55, 'the second read has the newer save');
  release();
  assert.equal((await older).record, newer.record, 'the older answer lands last, and the newer record stands for it');
  down = true;
  assert.equal((await seatOf(tok, who.character, null)).record, newer.record, 'and the newer one is kept');
});

test('seat: a late answer of the save already kept leaves the sheet as it is, and says nothing', async () => {
  const { who, tok, fetch } = await stood(realSave());
  let slow = false;
  const seatOf = createSeatSource({ url: 'https://accounts.invalid', waitMs: 30, fetch: (u, i) => (slow ? slowly(fetch, 200)(u, i) : fetch(u, i)) });
  const first = await seatOf(tok, who.character, null);
  slow = true;
  const read = await seatOf(tok, who.character, null);
  assert.equal(read.record, first.record, 'the kept record stands meanwhile');
  const lines = [];
  const seat = { name: 'Aldric', sheet: null, left: false };
  standSheet(seat, { who: {}, hello: {}, read, log: (l) => lines.push(l) });
  assert.equal((await read.late).record, first.record, 'the service answered the same save');
  await new Promise((r) => setImmediate(r));
  assert.equal(seat.sheet, first.record.sheet);
  assert.deepEqual(lines, [], 'no line says a record came');
});

test('sheet: a judged character whose read is refused stands on the stock sheet, and one not answered on the raised sheet', async () => {
  const arms = armsTop(LONGSWORD, WEAPON_MATERIALS.Steel);
  const { who, tok, fetch, publicKey } = await stood(realSave(), { level: 12, arms });
  const claims = (await verifyToken(tok, publicKey, { subtle, nowS: nowS() })).claims;
  assert.deepEqual([claims.rc, claims.cl, claims.wa], [1, 12, [arms, 0]], 'the token signs a judged record');
  const all = { sk: [100, 100, 100, 100], st: [100, 100, 100], w: [LONGSWORD, WEAPON_MATERIALS.Daedric] };
  const standOn = (read, lines = []) => {
    const seat = { name: 'Aldric', sheet: null, left: false };
    standSheet(seat, { who: claims, hello: { sheet: all }, read, log: (l) => lines.push(l) });
    return seat.sheet;
  };
  await spend(fetch, tok);
  const lines = [];
  const refused = standOn(await createSeatSource({ url: 'https://accounts.invalid', fetch })(tok, who.character, null), lines);
  assert.equal(refused.level, 1, 'not the level the token signs');
  assert.equal(weaponOf(refused), null, 'bare hands, whatever the claim');
  for (const id of [SKILLS.LongBlade, SKILLS.HandToHand, SKILLS.CriticalStrike, SKILLS.Dodging]) assert.equal(skillValue(refused, id), skillValue(stockSheet(), id));
  assert.equal(liveStat(refused, 'strength'), 50);
  assert.ok(lines.some((l) => l === "sheet: Aldric's read was refused, so it stands on the stock sheet"), lines.join('\n'));
  const down = standOn(await createSeatSource({ url: 'https://accounts.invalid', fetch: () => Promise.reject(new Error('down')) })(tok, who.character, null));
  assert.equal(down.level, 12, 'a read the service did not answer: the raised sheet');
  assert.equal(skillValue(down, SKILLS.Dodging), skillsLevel(12));
  const broken = standOn(await createSeatSource({ url: 'https://accounts.invalid', fetch: async () => Response.json({ seq: 5, save: '{' }) })(tok, who.character, null));
  assert.equal(broken.level, 12, 'a save that does not restore: the raised sheet');
});

test("game server: a realm record wins over the hello's claim, and a record the service answers after the welcome becomes the seat's sheet", async (t) => {
  const { who, tok, fetch, publicKey } = await stood(realSave());
  const logs = [];
  const gs = await plainServer(publicKey, createSeatSource({ url: 'https://accounts.invalid', fetch }), logs);
  t.after(() => gs.close());
  const a = opened(gs.port, { t: 'hello', tok, room: ROOM, sheet: { sk: [1, 1, 1, 1], st: [1, 1, 1], w: [LONGSWORD, 9] } });
  assert.equal((await a.welcome).t, 'welcome');
  const seat = gs.rooms.get(ROOM).players.get(who.id);
  assert.equal(skillValue(seat.sheet, SKILLS.Running), 41, "the record's sheet");
  assert.equal(skillValue(seat.sheet, SKILLS.Dodging), 22, "not the claim's 1");
  assert.ok(!logs.some((l) => l.startsWith('sheet: ')), logs.join('\n'));
  a.ws.close();

  // A fresh server keeps nothing, and its service answers later than a hello waits.
  const slowGs = await plainServer(publicKey, createSeatSource({ url: 'https://accounts.invalid', waitMs: 100, fetch: slowly(fetch, 600) }), logs);
  t.after(() => slowGs.close());
  const b = opened(slowGs.port, { t: 'hello', tok, room: ROOM, sheet: { sk: [9, 9, 9, 9], st: [9, 9, 9] } });
  await b.welcome;
  const slowSeat = slowGs.rooms.get(ROOM).players.get(who.id);
  assert.equal(skillValue(slowSeat.sheet, SKILLS.Dodging), 9, 'welcomed on its claim, under the raised sheet');
  assert.ok(await until(() => skillValue(slowSeat.sheet, SKILLS.Running) === 41), "the record came and is the seat's sheet");
  assert.equal(skillValue(slowSeat.sheet, SKILLS.Dodging), 22);
  assert.ok(logs.some((l) => l.includes('came after the welcome')), logs.join('\n'));
  b.ws.close();
});

test("client host: the hello claims the player's own skills, attributes and weapon in hand, as the server reads them", async () => {
  const entity = stockSheet();
  entity.peer = false;
  const blade = createWeapon(LONGSWORD, 3, () => 0.5);
  entity.items = [blade];
  equipItem(entity, blade, EQUIP_SLOTS.RightHand);
  entity.stats.strength = 64;
  class FakeSocket {
    static last = null;
    constructor() {
      this.sent = [];
      FakeSocket.last = this;
    }
    send(s) {
      this.sent.push(JSON.parse(s));
    }
    close() {}
  }
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const motor = new PlayerMotor(colliderOfPlace({ v: 1, room: ROOM, buckets: [{ key: 'floor', tris: floor }] }), { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  const session = { room: ROOM, mintToken: async () => 'tok' };
  createGsShadowHost(motor, () => session, null, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => 0, log: () => {}, entity });
  motor.update(1 / 60, STILL, 0);
  await new Promise((r) => setImmediate(r));
  FakeSocket.last.onopen();
  const hello = FakeSocket.last.sent[0];
  assert.equal(hello.t, 'hello');
  assert.deepEqual(hello.sheet, gsSheetOf(entity));
  assert.deepEqual(hello.sheet, { sk: [30, 30, 30, 30], st: [64, 50, 50], w: [LONGSWORD, 3] });
  assert.deepEqual(readGsSheet(hello.sheet), hello.sheet, 'the server reads what the client sends');
});

/** A server running the cemetery's foes, and a seat of `who` welcomed there on the claim `sheet`, its body placed. */
async function foesSeat(t, who, sheet, opts = {}) {
  const { privateKey, publicKey } = await keys();
  const logs = [];
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => dungeonLevel(files, CEMETERY), log: (l) => logs.push(l), foes: true, ...opts });
  t.after(() => gs.close());
  const tok = await tokenOf(privateKey, who);
  const s = opened(gs.port, { t: 'hello', tok, room: CEMETERY, id: 'relay0001', sheet });
  await s.welcome;
  s.ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [0, 0, 0], w: null, anchor: true, free: true, a: 0 }));
  return { gs, logs, ...s };
}

test("foes: a foe's blow at a seat with no record, and that seat's own melee blow, are rolled from the sheet it stood on", { skip }, async (t) => {
  const { gs } = await foesSeat(t, SIGNED, CLAIM);
  const room = gs.rooms.get(CEMETERY);
  const seat = room.players.get('acct-one');
  await room.foes.ready;
  assert.ok(await until(() => seat.shadow?.anchored), 'the body stands');
  assert.equal(seat.sheet.level, 12);
  assert.equal(skillValue(seat.sheet, SKILLS.Dodging), 70);
  const rolled = [];
  registerFormulaOverride('calculateAttackDamage', (attacker, target, o) => (rolled.push({ attacker, target, weapon: o.weapon }), 4));
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const foes = room.foes;
  for (const other of foes.foes) other.dead = other !== foes.foes[0];
  const f = foes.foes[0];
  const at = seat.shadow.motor.pos;
  foes.level = { ...foes.level, collider: new Collider(() => -Infinity) };
  f.ai.feet[0] = at[0] + 0.2;
  f.ai.feet[1] = at[1];
  f.ai.feet[2] = at[2];
  f.trailN = 0;
  f.ai._dist = 0.2;
  f.ai.inSight = true;
  foes.blow(f, seat, 1000);
  assert.equal(rolled.at(-1).target, seat.sheet, "the foe's blow lands on the seat's sheet");
  assert.equal(foes.hit(seat, { i: 0, kind: 'melee', dmg: 0 }, 1000), 4);
  assert.equal(rolled.at(-1).attacker, seat.sheet, "and the seat's blow is rolled from it");
  assert.deepEqual([rolled.at(-1).weapon.templateIndex, rolled.at(-1).weapon.material], [LONGSWORD, WEAPON_MATERIALS.Iron], 'with its weapon held to Iron and its arms');
});

test('foes: on the real formula, a seat stood at its level lands more blows on a foe, and takes fewer, than the stock sheet', { skip }, async () => {
  // A room of many kinds, summed over one foe of each: some kinds (a bat) strike as often whatever the sheet.
  const foes = new RoomFoes({ level: dungeonLevel(files, 'dungeon:m187853213'), rolls: seeded() });
  await foes.stand(12);
  const kinds = [...new Map(foes.foes.map((f) => [f.t, f.entity])).values()];
  assert.ok(kinds.length >= 4, `the room stands many kinds: ${kinds.length}`);
  const raised = claimedSheet(SIGNED, null).sheet;
  const landed = (attacker, target) => {
    const rolls = seeded(11);
    let n = 0;
    for (let i = 0; i < 400; i++) if (calculateAttackDamage(attacker, target, { rolls }) > 0) n++;
    return n;
  };
  const sum = (count) => kinds.reduce((n, foe) => n + count(foe), 0);
  const byStock = sum((foe) => landed(stockSheet(), foe));
  const byRaised = sum((foe) => landed(raised, foe));
  assert.ok(byRaised > byStock, `the raised sheet lands ${byRaised}, the stock ${byStock}`);
  const onStock = sum((foe) => landed(foe, stockSheet()));
  const onRaised = sum((foe) => landed(foe, raised));
  assert.ok(onRaised < onStock, `the foes land ${onRaised} on the raised sheet, ${onStock} on the stock`);
});

test('game server: a room worker stands a seat with no record on its claim at its signed level', { skip }, async (t) => {
  const { logs } = await foesSeat(t, SIGNED, CLAIM, { workers: 1, setup: { arena2: ARENA2 } });
  assert.ok(await until(() => logs.some((l) => l.includes('sheet: Tester has no record, stood at level 12, held: ')), 15_000), logs.join('\n'));
  assert.ok(logs.some((l) => l.includes('material 9 > 0') && l.includes('strength 80 > 50')), "the worker read the hello's claim and the token's arms");
});

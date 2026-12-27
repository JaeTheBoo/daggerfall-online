// The Firmament on the game server: a seat's read carries the character's sky (the tree packed), and its record plays
// under it as its page does (game-server/src/character.js wearSky): the fold's attributes and motor stats, the guards
// the door claims, the kill heal and regeneration the count credits, the cast's price and the layer's health.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { recordStats, wearSky, createSeatSource, stockSheet } from '../../game-server/src/character.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { guardBookOf, guardState, allow, GUARD } from '../../game-server/src/seatGuards.js';
import { wearLayer } from '../../game-server/src/seatLayer.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { liveStat } from '../../src/systems/statMods.js';
import { treeStats, unpackTree } from '../../src/net/firmament/firmamentLaw.js';
import { skyWith } from '../../tools/lib/playSky.mjs';
import { renownBonus } from '../../src/net/renown.js';
import { GS_DOOR_STEP, gsDoorRoll } from '../../src/net/gsWire.js';

const ARENA2 = process.env.ARENA2_PATH;
/** GS_PASS_KEY, which only the relay and the game server hold: the home answers only a read sealed under it. */
const PASS_KEY = 'ab'.repeat(32);
/** A seat's nonce, as the game server mints one for each seat (game-server/src/seats.js). */
const SEAT = '0123456789abcdef';
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

const record = async () => recordStats(await characterSave(ARENA2, { name: 'Ann', kind: 'fighter', level: 10 }), { arena2: ARENA2 });

test('sky: a record under its sky has the stars\' attributes and motor stats, and none once the sky is gone', { skip }, async () => {
  const read = await record();
  const before = { speed: read.speed, running: read.running, str: liveStat(read.sheet, 'strength') };
  const firm = skyWith([['speed', 1], ['speed', 1], ['speed', 1], ['strength', 1]]);
  const sky = treeStats(unpackTree(firm));
  assert.ok(sky.speed > 5, `the stars give more Speed than the claim's allowance: ${JSON.stringify(sky)}`);
  assert.equal(wearSky(read, firm), read);
  assert.ok(read.speed > before.speed, `the record's motor speed is read again under the sky: ${before.speed} -> ${read.speed}`);
  assert.ok(liveStat(read.sheet, 'strength') > before.str, 'and its Strength holds the stars\'');
  wearSky(read, null);
  assert.equal(read.speed, before.speed, 'no sky, no stars');
  assert.equal(liveStat(read.sheet, 'strength'), before.str);
});

test('sky: the guard book allows the sky\'s share off a blow and a spell, its evasion on the blow\'s roll, its kill heal and regeneration', { skip }, async () => {
  const read = await record();
  read.sheet.servedSky = Object.freeze({ blowTaken: -10, spellTaken: -5, evade: 6, killHeal: 3, hpRegen: 4 });
  const book = guardBookOf(read.sheet);
  assert.deepEqual(book.sky, { blow: 10, spell: 5, regen: 4 });
  assert.equal(book.evaders.get(GUARD.sky), 0.06);
  assert.equal(book.kill, 3);
  const blow = (over = {}) => ({ w: 1, d: 50, raw: 50, foe: 'f1', at: 1000, hp: 200, max: 200, ...over });
  assert.equal(allow(guardState(), book, blow(), [[GUARD.sky, 5]], []).kept, 5, 'a tenth of a blow of 50');
  assert.equal(allow(guardState(), book, blow({ spell: true }), [[GUARD.sky, 5]], []).kept, 3.5, 'a spell keeps the spell channel\'s share: 2.5 and the carry');
  let ev = 0;
  while (gsDoorRoll(ev, GUARD.sky) >= 0.06) ev++;
  assert.equal(allow(guardState(), book, blow({ ev }), [[GS_DOOR_STEP.evade, GUARD.sky]], []).kept, 50, 'an evasion its roll passed');
  let miss = 0;
  while (gsDoorRoll(miss, GUARD.sky) < 0.06) miss++;
  assert.equal(allow(guardState(), book, blow({ ev: miss }), [[GS_DOOR_STEP.evade, GUARD.sky]], []).kept, 0, 'one its roll failed');
  read.sheet.servedSky = null;
  assert.equal(guardBookOf(read.sheet).sky.blow, 0, 'no sky, no share');
});

test('sky: the cast\'s price and the layer\'s health are the stars\'', { skip }, async () => {
  const read = await record();
  const { spellsByIndex } = await magicFiles({ arena2: ARENA2 });
  const shock = spellsByIndex.get(8);
  const full = calculateCastCost(shock, read.sheet, { online: true }).sp;
  read.sheet.servedSky = Object.freeze({ castCost: 20, hp: 40 });
  assert.ok(calculateCastCost(shock, read.sheet, { online: true }).sp < full, 'the sky\'s discount off the price');
  const seat = { sheet: read.sheet, sheetFrom: 'record', renown: 10 };
  wearLayer(seat);
  assert.equal(read.sheet.maxHealth, read.sheet.rawMaxHealth + renownBonus(10).hp + (read.sheet.evenHp ?? 0) + 40, 'Renown\'s, the floor\'s and the sky\'s');
});

test('sky: the seat source puts the sky the home or the service hands it on the record, and a new sky on a kept one', { skip }, async () => {
  const save = await characterSave(ARENA2, { name: 'Ann', kind: 'fighter', level: 10 });
  const firm = skyWith([['speed', 1], ['speed', 1]]);
  let home = { held: true, seq: 1, rev: 'r1', save, firm };
  let service = { seq: 2, save, firm };
  const asked = [];
  const fetch = async (url, init) => {
    const body = JSON.parse(init.body);
    const door = String(url).includes('/v1/gs/seat') ? 'service' : 'home';
    asked.push(door);
    const answer = door === 'service' ? service : body.rev === home.rev ? { ...home, save: undefined } : home;
    return { ok: true, status: 200, json: async () => answer };
  };
  const ci = `r${'b'.repeat(20)}`;
  const fromHome = createSeatSource({ url: 'http://svc', homeUrl: 'http://home', arena2: ARENA2, fetch, passKey: PASS_KEY });
  const readHome = () => fromHome('tok', ci, null, SEAT, 'acct-a');
  const first = await readHome();
  assert.equal(first.record.sheet.skyFirm, firm, 'the home\'s sky');
  home = { ...home, firm: undefined };
  const again = await readHome();
  assert.equal(again.record, first.record, 'the same save, kept');
  assert.equal(again.record.sheet.servedSky, null, 'its sky gone with the home\'s word');
  assert.deepEqual(asked, ['home', 'home'], 'both skies are the home\'s: the service, which still has one, is not asked');
  const fromService = createSeatSource({ url: 'http://svc', arena2: ARENA2, fetch });
  assert.equal((await fromService('tok', ci)).record.sheet.skyFirm, firm, 'the service\'s sky');
  service = { seq: 2, firm: undefined };
  assert.equal((await fromService('tok', ci)).record.sheet.servedSky, null, 'and a kept record without it');
});

test('sky: the count credits the sky\'s regeneration a magic round, as its page\'s round heals it', () => {
  const credit = (sky) => {
    const room = { log: () => {}, key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
    room.vitals = new RoomVitals(room, { mode: 'enforce' });
    const sheet = Object.assign(stockSheet(), { level: 5, maxHealth: 100, health: 100, servedPlayer: true, servedSky: sky });
    const seat = { account: 'acct-a', ci: 'r1', name: 'Ann', sheet, sheetFrom: 'record', level: 5, send: () => {} };
    const L = room.vitals.ledger(seat, 0);
    L.credit = 0;
    room.vitals._accrue(L, 1000);
    return L.credit;
  };
  const round = 1000 / CLASSIC_MINUTES_PER_SECOND;
  // a tenth of a per cent of the maximum for each point of the channel, each round of the second
  assert.ok(Math.abs(credit(Object.freeze({ hpRegen: 10 })) - credit(null) - (100 * 10) / round) < 1e-9);
});

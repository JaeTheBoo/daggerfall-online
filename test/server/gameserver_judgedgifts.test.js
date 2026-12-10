// A session's hours, judged, on the count of its character's live seat under GS_VITALS=all (game-server/src/
// judgedGifts.js): a quest's TrainPc and a hall's session spend three hours on the character's clock, and its page runs
// their magic rounds. The judge's answer gives the seat those rounds (actJudge.js onGift, seatWords.js). A page that ran
// them before the answer came is cut, then given it back. And a Renown level signed while the player stands in the
// room reaches its seat (seatRenown.js), so the count stands at the maximum the page shows.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { WebSocket } from 'ws';
import { RoomVitals, VIT_DUE_MS } from '../../game-server/src/seatVitals.js';
import { judgedGift, notePast } from '../../game-server/src/judgedGifts.js';
import { seatWord, renowned, SEAT_WORDS } from '../../game-server/src/seatWords.js';
import { RENOWN_HEAD, RENOWN_FRAME_MAX, renownHearer } from '../../game-server/src/seatRenown.js';
import { sessionMinutes } from '../../game-server/src/actVerdict.js';
import { CharacterSeats } from '../../game-server/src/rooms.js';
import { WORD, DRAIN } from '../../game-server/src/pool.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { createLevelSource } from '../../game-server/src/levels.js';
import { recordStats } from '../../game-server/src/character.js';
import { ROUND_S, roundGift, poolBookOf } from '../../game-server/src/poolCount.js';
import { readGsVit, readGsGain } from '../../src/net/gsWire.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { createGsRenownUp } from '../../src/net/gsRenownUp.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { buildCustomCareer } from '../../src/systems/customClass.js';
import { chooseMartialPath } from '../../src/systems/martialPaths.js';
import { martialRound } from '../../src/systems/martialPowers.js';
import { lootRound } from '../../src/systems/loot/lootPowers.js';
import { legendaryById, applyRarity } from '../../src/systems/loot/lootRarity.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { computeEnchantmentMods } from '../../src/systems/enchantments.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { maxFatigue, FATIGUE_LOSS } from '../../src/systems/statMods.js';
import { TRAINING_HOURS } from '../../src/systems/guild/guildServiceActions.js';
import { RR_INTENSIVE_DAYS } from '../../src/systems/roleplayRealism/rrRealism.js';
import { mintToken, mintRenownOrder, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { renownBonus } from '../../src/net/renown.js';
import { setRenownLayer } from '../../src/systems/renownLayer.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ROUND_MS = ROUND_S * 1000;
const STATS = { strength: 60, intelligence: 70, willpower: 60, agility: 60, endurance: 50, personality: 40, speed: 50, luck: 50 };
const { BluntWeapon, HandToHand, Mysticism, Thaumaturgy, Restoration, Axe, Archery } = SKILLS;
const MAJORS = [BluntWeapon, HandToHand, Mysticism, Thaumaturgy, Restoration, Axe, Archery];
const MINORS = [SKILLS.Dodging, SKILLS.Medical, SKILLS.Etiquette, SKILLS.Streetwise, SKILLS.Lockpicking, SKILLS.Swimming];
const lcg = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);
/** The online page's mods and rounds, worked out as the page works them. */
function online(fn) {
  const had = globalThis.location;
  globalThis.location = { search: '?online' };
  try {
    return fn();
  } finally {
    if (had === undefined) delete globalThis.location;
    else globalThis.location = had;
  }
}

/** A level-20 brawler (Grit: health and fatigue each round) wearing the Ring of Artaeum (magicka each round), and the
 *  record the server restores of it. */
async function brawler() {
  const data = { ...playerEntity };
  delete data.equip;
  const p = structuredClone(data);
  createCharacter(p, buildCustomCareer({ name: 'Knight', hp: 12, stats: STATS, skills: [...MAJORS, ...MINORS] }), -1, { rolls: () => 0.5 });
  p._online = true;
  p.level = 20;
  for (const id of [BluntWeapon, HandToHand, Mysticism, Thaumaturgy]) {
    p.skills[id] = 100;
    masterSkill(p, id);
    p.skills[id] = 150;
  }
  assert.ok(chooseMartialPath(p, 'brawler').ok);
  const rec = legendaryById('ring-of-artaeum');
  const ring = Object.assign(applyRarity(mintCondition({ group: rec.group, templateIndex: rec.templates[0], name: 'X', flags: 0 }), 'legendary', lcg(1), [rec]), { isIdentified: true });
  p.items.push(ring);
  equipItem(p, ring);
  online(() => {
    computeEnchantmentMods(p);
    computeEntityMods(p);
  });
  const { sheet } = await recordStats(JSON.stringify(snapshotPlayer(p)), { arena2: ARENA2 });
  [p.health, p.magicka, p.fatigue] = [p.maxHealth, p.maxMagicka, maxFatigue(p)];
  return { p, sheet };
}

/** A hostile foe beside the seat: the room is no place to rest, so no rest pays what the hours give. */
const near = () => ({ dead: false, ai: { isHostile: true, feet: [1, 0, 1] } });

/** A room counting `sheet`'s seat under `mode`, a foe beside it, the page host of `p` beside it. */
function table(p, sheet, mode = 'all') {
  const lines = [];
  const room = { log: (l) => lines.push(l), key: 'dungeon:test', nowMs: 0, foes: [near()], rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode });
  const down = [];
  const seat = { account: 'acct-p', ci: 'r1', name: 'Hero', rid: 'relay0001', roomKey: room.key, sheet, sheetFrom: 'record', level: sheet.level, sent: down, send: (f) => down.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  room.vitals.join(seat, { vt: true, signed: sheet.level }, 0);
  const rooms = new Map([[room.key, { foes: room }]]);
  let clock = 0;
  const up = [];
  const host = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (f) => up.push(f) > 0, entity: p, now: () => clock, timers: { setTimeout: () => 1, clearTimeout() {} } });
  host.welcome(true);
  let seen = 0;
  /** The page's report at `t`, read by the server; the page applies each cut, and each gain as its door restores one. */
  const report = (t) => {
    clock = t;
    room.nowMs = t;
    const before = up.length;
    host.pump(t);
    for (const f of up.slice(before)) room.vitals.report(seat, readGsVit(f), t);
    answers();
  };
  const answers = () => {
    for (const f of down.slice(seen)) {
      if (f.t === 'vit') host.apply(f);
      const g = f.t === 'gain' ? readGsGain(f) : null;
      if (g) [p.health, p.fatigue, p.magicka] = [Math.min(p.maxHealth, p.health + g.h), Math.min(maxFatigue(p), p.fatigue + g.f), Math.min(p.maxMagicka, p.magicka + g.m)];
    }
    seen = down.length;
  };
  /** The judge's answer reaches the seat at `t`, as the main thread hands it on. */
  const judged = (t, minutes) => {
    room.nowMs = t;
    const took = seatWord(rooms, seat, { k: 'gift', minutes });
    answers();
    return took;
  };
  const cuts = () => down.filter((f) => f.t === 'vit' && (f.c || f.cm || f.cf));
  return { room, seat, rooms, report, judged, cuts, down, lines };
}

/** The page's three hours: a magic round a minute, as its tick runs them (worldTick.js runMagicRoundsFor), then TrainPc's
 *  fatigue (DFU TrainPc.cs, DefaultFatigueLoss * 180). */
function threeHours(p, { loss = true } = {}) {
  online(() => {
    for (let k = 0; k < TRAINING_HOURS * 60; k++) {
      martialRound(p);
      lootRound(p);
    }
  });
  if (loss) p.fatigue = Math.max(0, p.fatigue - FATIGUE_LOSS.Default * 180);
}

/** The page hurt and drained, and the count settled on it. */
function hurt(p, report) {
  [p.health, p.magicka, p.fatigue] = [Math.round(p.maxHealth * 0.3), Math.round(p.maxMagicka * 0.1), Math.round(maxFatigue(p) * 0.6)];
  report(10);
  report(300);
}

test('judged gifts: a session spends its three hours, an intensive one its four days more, a lesson TrainPc’s three; no other act any (mutants: the lesson’s, the session’s, the intensive days)', () => {
  assert.equal(sessionMinutes('lesson', {}), 180);
  assert.equal(sessionMinutes('train', { g: 'Akatosh', k: Archery }), 180);
  assert.equal(sessionMinutes('train', { x: 1 }), 180 + RR_INTENSIVE_DAYS * 24 * 60);
  assert.equal(sessionMinutes('train', { x: 0 }), 180);
  for (const k of ['journey', 'raise', 'repair', 'curseSpells', undefined]) assert.equal(sessionMinutes(k, { x: 1 }), 0, String(k));
});

test('judged gifts: TrainPc through the home - its page ran the hours before the lesson’s answer, was cut, and is given its rounds back by the gift; without the gift it stays cut (mutants: the gift not credited, nothing given back, the gain not sent)', { skip }, async () => {
  for (const gift of [true, false]) {
    const { p: q, sheet } = await brawler();
    const book = poolBookOf(sheet);
    assert.ok(book.round.h.pct > 0 && book.round.f.pct > 0 && book.round.m.pct > 0, 'Grit and the Wellspring give each round');
    const { report, judged, cuts, seat } = table(q, sheet);
    hurt(q, report);
    assert.deepEqual(cuts(), [], 'the hurt is the page’s own loss');
    const was = [q.health, q.magicka];
    threeHours(q);
    const healed = [q.health, q.magicka];
    assert.ok(healed[0] > was[0] + q.maxHealth * 0.3 && healed[1] > was[1] + q.maxMagicka * 0.3, `the rounds healed the page far past the bank: ${was} to ${healed}`);
    report(550);
    assert.ok(cuts().length >= 2, 'before the answer, the rise is past what the server can account for: cut');
    assert.ok(q.health < healed[0] && q.magicka < healed[1], 'and the page shows the cut');
    if (gift) {
      assert.equal(judged(900, 180), true);
      report(1150);
      assert.ok(Math.abs(q.health - healed[0]) <= 1 && Math.abs(q.magicka - healed[1]) <= 1, `the lesson’s rounds given back: ${[q.health, q.magicka]} of ${healed}`);
      assert.ok(Math.abs(seat.vitals.hp - q.health) < 1 && Math.abs(seat.vitals.m.v - q.magicka) < 1, 'and the count holds what the page shows');
      const n = cuts().length;
      report(1400);
      assert.equal(cuts().length, n, 'nothing more is cut');
    } else {
      report(1150);
      assert.ok(q.health < healed[0] - 1, 'no gift, no rounds: the page stays cut');
    }
  }
});

test('judged gifts: a hall’s session - its answer comes first, and the hours its page runs after it are paid, nothing cut (mutants: the round gifts not credited)', { skip }, async () => {
  const { p, sheet } = await brawler();
  const { report, judged, cuts, seat } = table(p, sheet);
  hurt(p, report);
  assert.equal(judged(400, 180), true);
  threeHours(p, { loss: false });
  const healed = [p.health, p.magicka, p.fatigue];
  report(650);
  assert.deepEqual(cuts(), [], 'the session’s rounds were the server’s to give');
  assert.deepEqual([p.health, p.magicka, p.fatigue], healed);
  assert.ok(Math.abs(seat.vitals.hp - p.health) < 1 && Math.abs(seat.vitals.f.v - p.fatigue) < 1);
});

test('judged gifts: a gift gives back no more than its rounds and nothing cut before VIT_DUE_MS; a dead count, a seat the room does not count, and minutes that are no count take nothing (mutants: the gift’s bound, the window, the dead count, a left seat, a word of no kind)', { skip }, async () => {
  const { p, sheet } = await brawler();
  const { report, judged, cuts, seat, room, rooms } = table(p, sheet);
  hurt(p, report);
  // a page that fills itself whole, past what any rounds give
  [p.health, p.magicka] = [p.maxHealth, p.maxMagicka];
  report(550);
  const cut = seat.vitals.hp;
  assert.ok(cuts().length >= 1 && p.health < p.maxHealth);
  // a bank the count holds besides pays the page's next rise, not what was cut
  seat.vitals.credit += 5;
  const book = poolBookOf(sheet);
  // a few minutes' rounds, which give less than the page took
  const most = roundGift(book.round.h, cut, seat.vitals.max, 5 * ROUND_S);
  assert.ok(cut + most < p.maxHealth - 2, `${cut} ${most} ${p.maxHealth}`);
  judged(800, 5);
  report(1050);
  assert.ok(p.health > cut && p.health <= cut + most + 1, `given back no more than the rounds: ${p.health} from ${cut}, ${most} at most`);
  // a cut older than the window is not the gift's
  [p.health] = [p.maxHealth];
  report(2000);
  const later = p.health;
  judged(2000 + VIT_DUE_MS + 1, 180);
  report(2000 + VIT_DUE_MS + 250);
  assert.ok(p.health <= later + 1, 'a rise cut before the window stays cut');
  // words that give nothing
  for (const bad of [0, -5, 1.5, '180', null, Infinity]) assert.equal(judgedGift(room.vitals, seat, { minutes: bad }), false, String(bad));
  seat.vitals.dead = true;
  assert.equal(judgedGift(room.vitals, seat, { minutes: 180 }), false, 'a dead count takes no rounds');
  seat.vitals.dead = false;
  seat.unserved = true;
  assert.equal(judgedGift(room.vitals, seat, { minutes: 180 }), false, 'nor a seat the room does not count');
  seat.unserved = false;
  assert.equal(seatWord(new Map(), { left: false, roomKey: 'nowhere' }, { k: 'gift', minutes: 180 }), false, 'nor one in a room with no count');
  seat.left = true;
  assert.equal(seatWord(rooms, seat, { k: 'gift', minutes: 180 }), false, 'nor a seat that has left');
  seat.left = false;
  assert.equal(seatWord(rooms, seat, { k: 'staff', minutes: 180 }), false, 'a word of no kind a seat takes');
  assert.equal(seatWord(rooms, seat, { k: 'gift', minutes: 180 }), true, 'where the seat takes a gift');
  assert.deepEqual(SEAT_WORDS, ['gift', 'renown', 'journey']);
});

test('judged gifts: where the server only measures, it cuts nothing and gives nothing back; a rise noted lapses past the window (mutants: the measure arm)', { skip }, async () => {
  const { p, sheet } = await brawler();
  const { report, judged, cuts, down } = table(p, sheet, 'measure');
  hurt(p, report);
  threeHours(p);
  report(550);
  judged(800, 180);
  assert.deepEqual([cuts().length, down.filter((f) => f.t === 'gain').length], [0, 0]);
  const holder = {};
  notePast(holder, 0, 5);
  notePast(holder, 10, 0);
  notePast(holder, VIT_DUE_MS + 1, 3);
  assert.deepEqual(holder.pasts, [VIT_DUE_MS + 1, 3], 'one older than the window goes, and nothing is noted for nothing');
});

test('judged gifts: the character table hands the server’s word to the live seat alone (mutants: the word dropped)', () => {
  const t = new CharacterSeats();
  const heard = [];
  assert.equal(t.word('r1', { k: 'gift', minutes: 180 }), false, 'no seat, no word');
  t.take('r1', { close() {} }, () => {}, null, null, (w) => heard.push(w));
  assert.equal(t.word('r1', { k: 'gift', minutes: 180 }), true);
  t.take('r2', { close() {} }, () => {});
  assert.equal(t.word('r2', { k: 'gift', minutes: 180 }), false, 'a seat taken with no ear');
  assert.deepEqual(heard, [{ k: 'gift', minutes: 180 }]);
});

test('renown: a level signed mid-room lays its layer on the record and keeps the count at its fraction; only a rise (mutants: the rise, the books, the fraction)', { skip }, async () => {
  const { p, sheet } = await brawler();
  const { report, seat, room } = table(p, sheet);
  seat.renown = 1;
  hurt(p, report);
  const [hp, max] = [seat.vitals.hp, seat.vitals.max];
  const book = seat.vitals.book;
  assert.equal(renowned(seat, 30, room.vitals), true);
  assert.equal(seat.renown, 30);
  assert.ok(renownBonus(30).hp > 0 && sheet.renownHp >= renownBonus(30).hp, 'the record wears the layer the level lays');
  // the page's own layer at the same level: the count stands at the maximum it shows
  setRenownLayer(p, 30);
  assert.ok(seat.vitals.max > max && Math.abs(seat.vitals.max - p.maxHealth) < 1, `the maximum rose with the page's: ${max} to ${seat.vitals.max}, the page ${p.maxHealth}`);
  assert.equal(seat.vitals.hp, Math.round((hp * seat.vitals.max) / max), 'health kept at its fraction');
  assert.ok(Math.abs(seat.vitals.hp - p.health) <= 1, `as the page keeps it: ${seat.vitals.hp} and ${p.health}`);
  assert.notEqual(room.vitals._book(seat.vitals, seat), book, 'the record’s books are read again');
  assert.equal(renowned(seat, 30, room.vitals), false, 'the same level is no rise');
  assert.equal(renowned(seat, 12, room.vitals), false, 'nor a lower one');
  assert.equal(renowned(seat, 2.5, room.vitals), false);
  assert.equal(seat.renown, 30);
});

test('renown: the main thread reads only a renown frame, believes an order signed for the seat’s own account, and only a rise (mutants: the head, the account, the rise, the signature)', async () => {
  const { subtle } = globalThis.crypto;
  const keys = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const other = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const publicKey = keys.publicKey;
  const nowS = Math.floor(Date.now() / 1000);
  const said = [];
  const hear = renownHearer({ who: { s: 'acct-a', lv: 5 }, publicKey, subtle, nowS: () => nowS, word: (w) => said.push(w) });
  const frame = async (s, lv, key = keys.privateKey) => JSON.stringify({ t: 'renown', order: await mintRenownOrder({ s, lv }, key, { subtle, nowS }) });
  const settle = () => new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(hear(JSON.stringify({ t: 'vit', n: 1 })), false, 'any other frame goes on to the seat’s thread');
  assert.ok((await frame('acct-a', 6)).startsWith(RENOWN_HEAD));
  assert.equal(hear(await frame('acct-b', 9)), true);
  await settle();
  assert.equal(hear(await frame('acct-a', 9, other.privateKey)), true);
  await settle();
  assert.equal(hear(await frame('acct-a', 4)), true);
  await settle();
  assert.deepEqual(said, [], 'another account’s, another key’s, and a level under the token’s are not believed');
  assert.equal(hear(await frame('acct-a', 9)), true);
  await settle();
  assert.equal(hear(await frame('acct-a', 9)), true);
  await settle();
  assert.deepEqual(said, [{ k: 'renown', lv: 9 }], 'a rise, once');
  assert.equal(hear(`${RENOWN_HEAD}"order":"${'x'.repeat(RENOWN_FRAME_MAX)}"}`), true, 'one too long is taken and let go');
  assert.equal(hear(`${RENOWN_HEAD}"order":5}`), true);
  await settle();
  assert.equal(said.length, 1);
});

test('renown, the page: the held order goes up a socket once a level, and again on a new socket (mutants: the level told)', () => {
  const up = createGsRenownUp();
  const sent = [];
  const send = (f) => sent.push(f);
  assert.equal(up.pump(null, send), false);
  assert.equal(up.pump({ order: 'tok-7', lv: 7 }, send), true);
  assert.equal(up.pump({ order: 'tok-7', lv: 7 }, send), false, 'once a level');
  assert.equal(up.pump({ order: 'tok-5', lv: 5 }, send), false, 'nor a lower one');
  assert.equal(up.pump({ order: 5, lv: 9 }, send), false);
  up.welcome();
  assert.equal(up.pump({ order: 'tok-7', lv: 7 }, send), true, 'a new socket is told again');
  assert.deepEqual(sent, [{ t: 'renown', order: 'tok-7' }, { t: 'renown', order: 'tok-7' }]);
});

test('judged gifts and renown over a real socket: the judge’s gift reaches the seat of its character, and a signed Renown level raises the seat’s (mutants: the gift unwired, the renown unread)', { skip }, async (t) => {
  const { subtle } = globalThis.crypto;
  const keys = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const publicKey = await importPublicKeyB64(Buffer.from(new Uint8Array(await subtle.exportKey('raw', keys.publicKey))).toString('base64url'), { subtle });
  const ROOT = new URL('../../', import.meta.url);
  const CEMETERY = 'dungeon:m131233';
  const gs = await createGameServer({ port: 0, host: '127.0.0.1', publicKey, placeOf: createLevelSource(ARENA2, ROOT, { reach: 'all' }), log() {}, workers: 0, setup: { reach: 'all' }, reportMs: Infinity, enforce: true, foes: true, vitals: 'all' });
  t.after(() => gs.close());
  const CI = `r${'a'.repeat(20)}`;
  const nowS = Math.floor(Date.now() / 1000);
  const tok = await mintToken({ s: 'acct-g', n: 'Gale', k: 'linked', ad: 'gs', rc: 1, ci: CI, lv: 3 }, keys.privateKey, { subtle, nowS });
  const ws = new WebSocket(`ws://127.0.0.1:${gs.port}/play`);
  t.after(() => ws.terminate());
  await new Promise((resolve, reject) => ws.once('open', resolve).once('error', reject));
  const frames = [];
  const welcome = new Promise((resolve) => ws.on('message', (data) => (frames.push(JSON.parse(String(data))), frames.at(-1).t === 'welcome' && resolve(undefined))));
  ws.send(JSON.stringify({ t: 'hello', tok, room: CEMETERY, stats: { speed: 50, running: 30, swimming: 30 }, vt: 1 }));
  await welcome;
  const until = async (ok) => {
    for (let k = 0; k < 200 && !ok(); k++) await new Promise((resolve) => setTimeout(resolve, 10));
    return ok();
  };
  const room = gs.rooms.get(CEMETERY);
  assert.ok(await until(() => [...room.players.values()].length === 1));
  const seat = [...room.players.values()][0];
  assert.equal(seat.renown, 3);
  ws.send(JSON.stringify({ t: 'vit', n: 1, w: 0, h: 40, hm: 100 }));
  assert.ok(await until(() => seat.vitals?.heard === true), 'its first report counted');
  // a Regenerate running far longer than the hours: they run out three hours of it, credited
  const now = room.foes.nowMs;
  [seat.vitals.credit, seat.vitals.regenTo, seat.vitals.regenPerS] = [0, now + 1e9, 0.001];
  assert.equal(gs.judged(CI, { minutes: 180 }), true, 'the gift reaches the live seat');
  assert.ok(seat.vitals.credit > 0 && Math.abs(seat.vitals.regenTo - (now + 1e9 - 180 * ROUND_MS)) < 1e-6, `and its count is credited the rounds: ${seat.vitals.credit}`);
  assert.equal(gs.judged(`r${'b'.repeat(20)}`, { minutes: 180 }), false, 'a character with no seat hears nothing');
  ws.send(JSON.stringify({ t: 'renown', order: await mintRenownOrder({ s: 'acct-g', lv: 12 }, keys.privateKey, { subtle, nowS }) }));
  assert.ok(await until(() => seat.renown === 12), `the seat stands at the signed level: ${seat.renown}`);
  assert.equal(ws.readyState, ws.OPEN, 'and the frame closed nothing');
});

test('judged gifts across the room workers: a seat on a worker is posted the word as an entry of its own, which its worker hands to the seat (mutants: the post, the entry)', () => {
  const pool = readFileSync(new URL('../../game-server/src/pool.js', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const worker = readFileSync(new URL('../../game-server/src/roomWorker.js', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  assert.ok(WORD > DRAIN, 'a kind of entry of its own');
  assert.ok(pool.includes('word: (/** @type {any} */ word) => {\n          if (sockets.has(id)) post(WORD, word);'), 'the seat’s proxy posts it, held with its frames while its join waits');
  assert.ok(worker.includes('else if (kind === WORD) seatWord(rooms, seats.get(id), q[i + 2]);'), 'and its worker hands it to the seat');
});

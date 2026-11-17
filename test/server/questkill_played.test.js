// A quest's kill, from the blow to the gold: a Fighters Guild quest that places one beast in a house (M0B00Y06) and
// pays when the home's record holds its kill. Over the real judge, the real home, a real game server room and the
// page's own foe pool, with the home's line for each kill a quest counted.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { questRead } from '../../game-server/src/questRolls.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { questKeyOf, questBookOf } from '../../src/net/realm/questBook.js';
import { standHome } from '../homeHarness.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const withJudge = (/** @type {any} */ env) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const ANIMAL = 'M0B00Y06';
const RODENTS = 'M0B00Y15';
const [BEAR, TIGER, SPIDER, HARPY, RAT, BAT] = [4, 5, 6, 13, 0, 3];
const FEED = 'f'.repeat(16);
const HALL = 'interior:m206728581.111';
const HOUSE = 'interior:m206728581.50528777.i4fa97eb136e0a7d1.80a0a8bf';
const STREET = 'world:6,9';

/** A home that holds the rules, and a page's words to it. */
async function stood() {
  const H = await standHome('on', { goldPieces: 100 });
  withJudge(H.env);
  let q = 0;
  let s = 0;
  const lines = /** @type {string[]} */ ([]);
  const logged = async (/** @type {() => Promise<any>} */ run) => {
    const was = console.log;
    console.log = (/** @type {any} */ l) => lines.push(String(l));
    try {
      return await run();
    } finally {
      console.log = was;
    }
  };
  const take = (/** @type {string} */ script) =>
    logged(async () => {
      const n = questBookHeld(H.home.held)?.n ?? 0;
      await H.send({ t: 'quest', q: ++q, k: 'take', s: script, n, f: 0, rp: 1000 });
      const r = H.ws.last('quested');
      assert.equal(r.ok, true, JSON.stringify(r));
      return { n, gold: /** @type {number} */ (Object.values(r.gold)[0]), sym: Object.keys(r.gold)[0], s: script };
    });
  const killed = (/** @type {number} */ t, more = {}) => logged(() => H.home._events(FEED, [{ s: ++s, ci: H.a.character, k: 'kill', t, l: 9, ...more }]));
  const claim = (/** @type {any} */ tk) =>
    logged(async () => {
      await H.send({ t: 'gain', q: ++q, cs: [{ i: U(++q), k: 'quest', key: questKeyOf(tk.s, tk.n, tk.sym), c: tk.gold }] });
      return H.ws.last('gained').rs[0];
    });
  const end = (/** @type {string} */ script, ok = 1) =>
    logged(async () => {
      await H.send({ t: 'quest', q: ++q, k: 'end', s: script, ok });
      return H.ws.last('quested');
    });
  const walk = async (/** @type {string} */ from, /** @type {string} */ to) => {
    await H.home._seat(from, false);
    await H.home._seat(to, true);
  };
  const purse = () => H.home._goldHeld(H.home.held);
  const takes = () => (questBookOf(questBookHeld(H.home.held))?.t ?? []).map((t) => ({ s: t.s, n: t.n, w: t.w ?? 0, fo: t.fo ?? [], kt: t.kt ?? [], paid: (t.g ?? []).map((g) => g[2]) }));
  return { H, take, killed, claim, end, walk, purse, takes, lines };
}

test('Q1: the steps of both scripts name foe kinds by the game\'s own numbers, which a server foe carries as `t`', { skip }, () => {
  const ask = { sd: '0123456789abcdef', n: 6, lv: 5, f: 0, rp: 1000 };
  const a = questRead({ s: ANIMAL, ...ask });
  const r = questRead({ s: RODENTS, ...ask });
  assert.deepEqual(a.facts.foes, { _bear_: BEAR, _tiger_: TIGER, _harpy_: HARPY, _spider_: SPIDER });
  assert.deepEqual(a.steps, { _gold_: [['k6', 'q'], ['k5', 'q'], ['k13', 'q'], ['k4', 'q']] }, 'any ONE of the four, then the questor\'s seat');
  assert.deepEqual(r.steps, { _reward_: [['k0', 'q'], ['k3', 'q']] }, 'ONE rat or ONE bat, not four: the count is not held');
});

test('HOME, the plain path: the house\'s kill told with the foe\'s kind, the claim at the hall is paid (so the home\'s own rule is not the fault when the kill arrives before the claim)', { skip }, async () => {
  const { H, take, killed, claim, end, walk, purse, takes, lines } = await stood();
  await H.home._seat(HALL, true);
  const tk = await take(ANIMAL);
  await walk(HALL, STREET);
  await walk(STREET, HOUSE);
  await killed(SPIDER);
  assert.deepEqual(takes().map((t) => t.kt), [[SPIDER]]);
  await walk(HOUSE, STREET);
  await walk(STREET, HALL);
  const paid = await claim(tk);
  assert.deepEqual([paid.c, paid.why ?? null], [tk.gold, null], lines.join('\n'));
  assert.equal((await end(ANIMAL)).ok, true);
  assert.equal(purse(), 100 + tk.gold);
  assert.equal(lines.some((l) => /unproved|kept: waits/.test(l)), false, lines.join('\n'));
});

test('HOME, the log\'s own lines: with NO kill event before the claim and the end, the home says exactly what the beta said; and the kill arriving after the end pays nothing', { skip }, async () => {
  const { H, take, killed, claim, end, walk, purse, takes, lines } = await stood();
  await H.home._seat(HALL, true);
  const tk = await take(ANIMAL);
  await walk(HALL, HOUSE);
  await walk(HOUSE, HALL);
  assert.equal((await claim(tk)).why, 'kept');
  assert.equal((await end(ANIMAL)).ok, true);
  assert.ok(lines.some((l) => l.includes(`gold of ${questKeyOf(ANIMAL, tk.n, '_gold_')} kept: waits for k6; kills held []`)), lines.join('\n'));
  assert.ok(lines.some((l) => l.includes(`${ANIMAL} ended won with ${tk.gold} gold of _gold_ unproved: waited for k6; kills held []`)), lines.join('\n'));
  // "waits for k6" names the first of four ways: it does not say the beast was a spider
  await killed(TIGER);
  assert.deepEqual(takes(), [], 'the take went with its end: a late kill finds nothing to count for');
  assert.equal(purse(), 100);
});

test('Q3, the other door: an OPEN take of another script that counts the kind (M0B00Y07: tiger, bear) swallows it too', { skip }, async () => {
  const { H, take, killed, claim, walk, takes } = await stood();
  await H.home._seat(HALL, true);
  await take('M0B00Y07');
  const b = await take(ANIMAL);
  await walk(HALL, HOUSE);
  await killed(BEAR);
  await walk(HOUSE, HALL);
  assert.deepEqual(takes().map((t) => [t.s, t.kt]), [['M0B00Y07', [BEAR]], [ANIMAL, []]]);
  assert.equal((await claim(b)).why, 'kept');
});

test('Q4: why M0B00Y15 always proves: ANY rat or bat the server tells counts, quest foe or not, wherever it dies, and one is enough', { skip }, async () => {
  const { H, take, killed, claim, walk } = await stood();
  await H.home._seat(HALL, true);
  const tk = await take(RODENTS);
  await walk(HALL, STREET);
  // one street rat, no quest's foe, never in the house
  await killed(RAT);
  await walk(STREET, HALL);
  assert.equal((await claim(tk)).c, tk.gold, 'paid on one rat');
});

// ---------------------------------------------------------------------------------------------------------------------
// BOTH ENDS: the page's own pool with a real quest behaviour on a marker's foe, the led host, a real seat of a realm
// character in a real room of a house entered as a private copy, and the events its room tells the home.
const { loadGameFiles } = await import('../../game-server/src/levels.js');
const { interiorLevel } = await import('../../game-server/src/interiors.js');
const { RoomTable } = await import('../../game-server/src/rooms.js');
const { seatPlayer, seatFrame, seatLeave } = await import('../../game-server/src/seats.js');
const { questStepsWanted } = await import('../../src/net/realm/questBook.js');
const { floorLanding } = await import('../../src/player/enterExit.js');
const { createExteriorFoes } = await import('../../src/scenes/exteriorFoes.js');
const { createGsLedHost, ledMarks } = await import('../../src/scenes/gsLedHost.js');
const { _resetServedSwings } = await import('../../src/scenes/gsBlowHost.js');
const { audio } = await import('../../src/systems/audio.js');
const { QuestResourceBehaviour } = await import('../../src/systems/quest/resourceBehaviour.js');
const { Quest } = await import('../../src/systems/quest/quest.js');
const { Foe } = await import('../../src/systems/quest/foe.js');
const { questKillsSeen } = await import('../../server/src/homeQuests.js');
const { questTaken, questStepsDone } = await import('../../src/net/realm/questBook.js');
const { ownEventValid } = await import('../../src/net/realm/ownedFields.js');

const files = skip ? null : loadGameFiles(ARENA2);
const ROOT = new URL('../../', import.meta.url);
/** Tigonus, a jeweller's in Daggerfall's own layout, entered as a private copy (an instance). */
const SHOP = 'interior:m56939654.65792';
const COPY = `${SHOP}.i4fa97eb136e0a7d1.80a0a8bf`;
const ME = 'mac-0001';
const CI = `r${'a'.repeat(20)}`;
const AT = [300, 4, -120];

function craftCfg() {
  const b = new Uint8Array(74);
  const v = new DataView(b.buffer);
  b[10] = 0x08;
  v.setUint16(52, 4, true);
  const attrs = [40, 50, 50, 85, 50, 50, 90, 55];
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, attrs[i], true);
  return b;
}
function craftMonsterBsa(records) {
  const dataLen = records.reduce((a, [, b]) => a + b.length, 0);
  const out = new Uint8Array(4 + dataLen + 18 * records.length);
  const v = new DataView(out.buffer);
  v.setInt16(0, records.length, true);
  v.setUint16(2, 0x0100, true);
  let pos = 4;
  for (const [, bytes] of records) {
    out.set(bytes, pos);
    pos += bytes.length;
  }
  for (const [name, bytes] of records) {
    for (let i = 0; i < name.length; i++) out[pos + i] = name.charCodeAt(i);
    v.setInt32(pos + 14, bytes.length, true);
    pos += 18;
  }
  return out;
}
const bsa = craftMonsterBsa([['ENEMY000.CFG', craftCfg()], ['ENEMY006.CFG', craftCfg()]]);
const stubTex = { getSize: () => ({ width: 64, height: 100 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 8, getFrameCount: () => 1 };
const playerEntity = () => ({
  level: 1, reflexes: 2, health: 500, maxHealth: 500, skills: new Array(40).fill(20), skillUses: new Array(40).fill(0), items: [], activeEffects: [],
  stats: { strength: 50, agility: 50, luck: 50, speed: 50, endurance: 50, willpower: 50, intelligence: 50, personality: 50 }, career: {}, isPlayer: true,
});
const poolRig = (extra = {}) => ({
  renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch: () => {}, textures: new Map() },
  collider: {
    raycast: () => Infinity, heightAt: () => 0, raycastHit: () => ({ dist: Infinity, normal: null }), sphereOverlaps: () => false,
    capsuleCast: () => ({ dist: Infinity, key: null }), sphereCast: () => ({ dist: Infinity, key: null }), move: (feet) => feet, groundNormal: () => [0, 1, 0],
  },
  fetchBytes: async (n) => {
    if (n === 'MONSTER.BSA') return bsa;
    throw new Error(`no ${n} in this pin`);
  },
  getTexture: async () => stubTex,
  uploadRecordFrame: () => {},
  currentMinute: () => 0,
  currentPixelKey: () => '3,12',
  audio: null,
  rolls: () => 0.01,
  rand: () => 0.01,
  ...extra,
});
function weaponOver(reach) {
  return {
    strikingWeapon: { name: 'Saber', templateIndex: 120, material: 0, group: 'Weapons' },
    machine: { state: 2 },
    onAttackResult: () => {},
    resolveHit(live, _player, _canSee, _rolls, _back, _say, _poison, { served } = {}) {
      return reach.filter((f) => live.includes(f)).map((foe) => (served?.(foe) ? { foe, damage: 0, served: true } : { foe, damage: 9999 }));
    },
  };
}
function floorOf(level) {
  const box = level.collider.bounds();
  for (let dx = 0; dx <= 4; dx += 0.5) {
    for (const s of [1, -1]) {
      const at = floorLanding(level.collider, [(box.min[0] + box.max[0]) / 2 + s * dx, box.max[1], (box.min[2] + box.max[2]) / 2]);
      if (at) return at;
    }
  }
  return null;
}
const settle = () => new Promise((r) => setTimeout(r, 30));

/** The quest's Foe as the page's machine holds it, and a behaviour on it as the interior's marker walk mints one. */
function questSpider() {
  // the judge's reader loads the quest tables the Foe's line reads
  questRead({ s: ANIMAL, sd: '0123456789abcdef', n: 6, lv: 5, f: 0, rp: 1000 });
  const killedTold = [];
  const quest = new Quest({ hooks: { questFoeKilled: (_q, foe, n) => killedTold.push([foe.symbol.name, n]) } });
  quest.questName = ANIMAL;
  const foe = new Foe(quest, 'Foe _spider_ is Spider');
  quest.addResource(foe);
  const machine = { beat: 0, getQuest: (uid) => (uid === quest.uid ? quest : null), _registerBehaviour() {} };
  const behaviour = new QuestResourceBehaviour(machine);
  behaviour.assignResource(foe);
  return { quest, foe, behaviour, killedTold };
}

/** The page and the server stood together in the house's private copy. */
async function bothEnds(t) {
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  audio.play3d = () => {};
  audio.playOneShot = () => {};
  t.after(() => Object.assign(audio, was));
  _resetServedSwings();
  const level = await interiorLevel(files, COPY, ROOT, undefined, { foes: true });
  assert.ok(level?.location, 'the private copy of a house is a room the server stands foes in');
  const spot = floorOf(level);
  const lines = [];
  const events = [];
  const rooms = new RoomTable({ placeOf: () => level, log: (l) => lines.push(l), onEvent: (ev) => events.push(ev) });
  const clock = { now: 1000 };
  let page = () => {};
  const heard = [];
  const conn = { send: (f) => (heard.push(f), page(f)), close: (_c, why) => lines.push(`closed: ${why}`), open: () => true };
  const seat = seatPlayer({ rooms, conn, roomKey: COPY, who: { s: 'acct', n: 'Tester', rc: 1, ci: CI }, hello: { tok: 't', id: ME }, log: (l) => lines.push(l), clock: () => clock.now, foes: true });
  await seat.welcomed;
  assert.ok(seat.events, 'a realm character\'s seat tells its home');
  seat.shadow = { anchored: true, motor: { pos: [...spot], height: 1.8 }, yaw: 0, queue: [], level, step() {}, push() {}, act() {}, pick() {}, summary: () => 'a stood body', unsettled: false };
  const room = rooms.get(COPY);
  await room.foes.ready;
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe, onPlayerHurt: () => {} }));
  const sent = [];
  const link = { up: true };
  const host = createGsLedHost({ mode: 'interior' }, {
    send: (f) => (link.up ? (sent.push(f), seatFrame(rooms, seat, JSON.stringify(f)), true) : false),
    selfId: () => ME, frameOf: () => ({ at: AT }), now: () => clock.now, log: () => {},
  });
  t.after(() => host.stop());
  page = (f) => {
    if (!link.up) return;
    if (f.t === 'stood') host.stood(f);
    else if (f.t === 'foes') host.foes(f.data);
    else if (f.t === 'blow') host.blow(f);
    else if (f.t === 'harm') host.harm(f);
  };
  const onPage = (p) => [p[0] + AT[0], p[1] + AT[1], p[2] + AT[2]];
  const me = onPage(spot);
  const senses = { candidates: () => [], playerEntity: pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true };
  const frame = () => pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses);
  const swing = (f) => pool.resolvePlayerHit(weaponOver([f]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
  return { level, spot, lines, events, rooms, seat, room, pool, host, sent, heard, clock, link, onPage, me, frame, swing };
}

test('BOTH ENDS, the plain path: a marker\'s quest foe in a house\'s private copy is asked for with its kind and `q`, held, felled by the server\'s count, and its kill is told the home with that kind', { skip }, async (t) => {
  const B = await bothEnds(t);
  const { clock, room, pool, host, sent, events, seat } = B;
  const { foe, behaviour, killedTold } = questSpider();
  // the interior's marker walk stands the foe as the room is built, before the server's welcome (worldModes.js standFoe)
  const f = await pool.spawnFoe(SPIDER, B.onPage([B.spot[0] + 1, B.spot[1], B.spot[2]]), { feetGiven: true, questBehaviour: behaviour, questMarker: true });
  assert.ok(f && f.questBehaviour === behaviour && f._questMarker === true);
  assert.deepEqual(ledMarks(f), { q: 1 });
  assert.equal(host.door.held(f), false, 'not held: no welcome yet');
  host.welcome(true, COPY);
  B.frame();
  host.pump(clock.now);
  await settle();
  const ask = sent.find((x) => x.t === 'stand');
  assert.deepEqual([ask.m, ask.q, ask.ld], [SPIDER, 1, 1], 'asked with the page\'s kind, as a quest\'s, as led');
  assert.equal(host.door.held(f), true, B.lines.join('\n'));
  const theirs = room.foes.rest.get(f._gs);
  assert.deepEqual([theirs.t, theirs.quest, theirs.led], [SPIDER, true, true], 'the server\'s foe carries the same kind number');
  room.step((clock.now += 150));
  room.step((clock.now += 150));
  assert.equal(f.entity.health, theirs.entity.health);
  // the fight: the server rolls every swing
  theirs.entity.health = Math.min(theirs.entity.health, 3);
  for (let k = 0; k < 60 && !theirs.dead; k++) {
    room.step((clock.now += 1500));
    B.swing(f);
    B.frame();
  }
  assert.equal(theirs.dead, true);
  room.step((clock.now += 150));
  B.frame();
  B.frame();
  assert.equal(f.dead, true, 'dead on the page by the server\'s word');
  assert.deepEqual([foe.killCount, killedTold.length], [1, 1], 'and the page\'s quest counts it');
  const kills = events.filter((ev) => ev.k === 'kill');
  assert.deepEqual(kills.map((ev) => [ev.ci, ev.t, ev.as ?? 0, ev.nb ?? 0]), [[CI, SPIDER, 0, 0]], 'ONE kill told, of kind 6, to this character');
  assert.ok(kills.every((ev) => ownEventValid({ s: 1, ...ev })), 'the home\'s law takes it');
  // and the home's book counts it for the take
  const read = questRead({ s: ANIMAL, sd: '0123456789abcdef', n: 6, lv: 5, f: 0, rp: 1000 });
  const book = questTaken({ sd: '0123456789abcdef', n: 6 }, { s: ANIMAL, n: 6, at: 0, gold: read.gold, foes: read.foes, steps: read.steps, room: HALL });
  const after = questKillsSeen(book, kills.map((ev) => ev.t));
  assert.equal(questStepsDone(after.t[0], '_gold_', [HALL]), true);
  assert.match(room.foes.summary(seat), /blows landed, 0 refused/);
});


/** The home's book for a take of the script, and what it says after the kills the room told. */
function bookAfter(events) {
  const read = questRead({ s: ANIMAL, sd: '0123456789abcdef', n: 8, lv: 5, f: 0, rp: 1000 });
  const book = questTaken({ sd: '0123456789abcdef', n: 8 }, { s: ANIMAL, n: 8, at: 0, gold: read.gold, foes: read.foes, steps: read.steps, room: HALL });
  const after = questKillsSeen(book, events.filter((ev) => ev.k === 'kill' || ev.k === 'beside').map((ev) => ev.t));
  return questStepsWanted(after.t[0], '_gold_', [HALL]);
}

// The uses the relay's referees count in the rooms no game server seats (server/src/refereeCredit.js): a believed
// cast earns its school, a relay foe's blow in reach its target's Dodging, and a melee blow on a boss's back its
// Backstabbing, sent beside the swings as `x`. A siege's fight and a gate's court over the real Room and its fake
// sockets (test/fakeRoom.mjs); the gate's through a character's home under `skills:server` (test/skillHome.mjs).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { REFEREE_SKILLS, CAST_CREDIT_FLOOR_S, CAST_CREDIT_BANK, backTurned } from '../../src/net/refereeUses.js';
import { creditCast, creditDodge, creditBlow, creditBossBlow, creditUses, flushCredits, BLOW_KINDS } from '../../server/src/refereeCredit.js';
import { CAST_FLOOR_S, CAST_BANK } from '../../game-server/src/spells.js';
import { isBackFacing } from '../../src/characters/enemy/enemyMotor.js';
import { SKILLS } from '../../src/systems/skills.js';
import { ownEventValid } from '../../src/net/realm/ownedFields.js';
import { ownUsesOf } from '../../src/net/realm/ownUses.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { fakeRoom, fakeRooms } from '../fakeRoom.mjs';
import { stood, usesOf, sheetOf } from '../skillHome.mjs';
import { siegeRoomKey, SIEGE_UNITS_PER_M, siegeNpcAt, SIEGE_NPC } from '../../src/net/siege/siegeRef.js';
import { mintSiegeOrder } from '../../src/net/identityToken.js';
import { GATE_BRAIN_V } from '../../src/net/wire.js';
import { gateTimes, gateRoomKey } from '../../src/net/gate/gateLaw.js';
import { COURT_CENTRE, HIT_KINDS } from '../../src/net/gate/gateBrain.js';

const { subtle } = globalThis.crypto;
const CI = 'r00000000000000000b01';
const quiet = async (fn) => {
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    return await fn();
  } finally {
    Object.assign(console, keep);
  }
};

/** A stand-in for the homes, with the asks it heard. */
function homes() {
  const asked = [];
  const CHARACTERS = {
    idFromName: (n) => n,
    get: (n) => ({
      fetch: async (req) => {
        asked.push([n, await req.json()]);
        return new Response(JSON.stringify({ ok: true, applied: 1 }));
      },
    }),
  };
  return { CHARACTERS, asked };
}

test('referee uses beside the swings: the skills are the page\'s, the cast pace the game server\'s, and the back is the page\'s eight-way rule', () => {
  for (const [name, n] of Object.entries(REFEREE_SKILLS)) assert.equal(n, SKILLS[name], name);
  assert.equal(CAST_CREDIT_FLOOR_S, CAST_FLOOR_S);
  assert.equal(CAST_CREDIT_BANK, CAST_BANK);
  for (let y = -6.4; y <= 6.4; y += 0.37)
    for (let x = -3; x <= 3; x += 0.5)
      for (let z = -3; z <= 3; z += 0.5) if (x || z) assert.equal(backTurned(y, 0.5, -0.25, x, z), isBackFacing(y, [0.5, 0, -0.25], [x, 0, z]), `${y} ${x} ${z}`);
});

test('a room gathers a cast\'s school at the cast pace, a dodge and a backstab beside the swings, and hands them to the home as `x` (mutants: the cast bank; the heal\'s school; the backstab dropped; the others never sent)', async () => {
  const { CHARACTERS, asked } = homes();
  const room = { env: { CHARACTERS } };
  const a = { sub: 'acct-a', ci: CI, id: 'peer-a' };
  const took = [0, 10, 20, 30].map((t) => creditCast(room, a, false, 1000 + t, 30));
  assert.deepEqual(took, [true, true, false, false], `two banked casts, then one a ${CAST_CREDIT_FLOOR_S} s`);
  assert.equal(creditCast(room, a, true, 1000 + CAST_CREDIT_FLOOR_S * 1000, 30), true, 'a heal at the floor');
  assert.equal(creditDodge(room, a, 50), true);
  assert.equal(creditBlow(room, a, BLOW_KINDS.Melee, 123, 1000, 20, true), true, 'a blow from behind');
  assert.equal(creditBlow(room, a, BLOW_KINDS.Shaft, 130, 9000, 20, true), true, 'a shaft is no backstab');
  assert.equal(creditCast(room, { sub: 'acct-x' }, false, 1000, 1), false, 'no realm character');
  assert.equal(creditDodge({ env: {} }, a, 1), false, 'no homes');
  clearTimeout(room._refCredits.timer);
  await flushCredits(room);
  assert.equal(asked.length, 1);
  const [ev] = asked[0][1].evs;
  const S = SKILLS;
  assert.deepEqual(ev.x, [[S.Destruction, 30], [S.Destruction, 30], [S.Restoration, 30], [S.Dodging, 50], [S.Backstabbing, 20]]);
  assert.deepEqual(ev.c, [[S.LongBlade, 20], [S.Archery, 20]]);
  assert.deepEqual(ev.u, { [S.Destruction]: 2, [S.Restoration]: 1, [S.Dodging]: 1, [S.Backstabbing]: 1, [S.LongBlade]: 1, [S.Archery]: 1, [S.CriticalStrike]: 2 });
  assert.ok(ownEventValid(ev), 'the home takes it');
  // a batch of the others alone, and the home's law of them
  creditDodge(room, a, 5);
  clearTimeout(room._refCredits.timer);
  await flushCredits(room);
  assert.deepEqual([asked[1][1].evs[0].c, asked[1][1].evs[0].x], [undefined, [[S.Dodging, 5]]]);
  assert.ok(ownEventValid(asked[1][1].evs[0]));
  assert.equal(ownEventValid({ ...ev, x: [[S.Mercantile, 5]] }), false, 'a skill no referee credits');
  assert.equal(ownEventValid({ ...ev, x: [] }), false);
  const own = { skills: { val: new Array(35).fill(20), ma: [], uses: new Array(35).fill(0) } };
  assert.deepEqual(ownUsesOf(own, { ...asked[1][1].evs[0] }, Date.now()), { [S.Dodging]: 1 }, 'weighed as a swing\'s credit is');
  assert.deepEqual(creditUses([], [[S.Dodging, 1]]), { [S.Dodging]: 1 }, 'no Critical Strike with no swing');
  assert.equal(await creditBossBlow(room, a, BLOW_KINDS.Spell, 99_000, 10), true, 'a spell on a boss is a cast');
  clearTimeout(room._refCredits.timer);
});

const SK = 5024, SW = 20, M = SIEGE_UNITS_PER_M, SB = 1_800_000_000, T = SB * 1000;
const SF = [[0, 40], [40, 0], [-40, 0], [0, -20], [0, -40], [0, 80], [0, -60]].map(([x, z]) => [x * M, z * M]);
const LOOK = { race: 'Nord', gender: 'male', faceIndex: 0, items: [{ templateIndex: 123, group: 'Weapons', equipSlot: 19, material: 9 }] };

test('a siege: a defender\'s cast on the Rebel Captain earns Destruction, his blows in reach its Dodging; a cast from where he could never answer, and a heal on him, earn nothing (mutants: the cast credited; the dodge credited)', async () => {
  const realNow = Date.now;
  let clock = T - 5 * 60_000;
  Date.now = () => clock;
  try {
    const r = fakeRoom(siegeRoomKey(SK, SW), { now: () => clock });
    const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    r.env.GATE_SIGNING_KEY = Buffer.from(await subtle.exportKey('pkcs8', kp.privateKey)).toString('base64');
    const { CHARACTERS, asked } = homes();
    r.env.CHARACTERS = CHARACTERS;
    const at = (x, z = 0) => ({ x: x * M, y: 0, z: z * M, yaw: 0, pitch: 0 });
    const say = (ws, o) => r.raw(ws, JSON.stringify({ t: 'siege', ...o }));
    const sp = await mintSiegeOrder({ s: 'acct-peer-0002', sk: SK, sw: SW, sd: 'defend', st: 'crown', sn: 'revolt', sb: SB, se: SB + 7200, sf: SF }, (await r.signer()).privateKey, { subtle, nowS: Math.floor(clock / 1000) });
    clock += 100;
    const d = r.connect();
    await r.hello(d, 'peer-0002', at(0), { lv: 10, look: LOOK, sp, rc: 1, ci: CI });
    await say(d, { k: 'in' });
    const until = async (ms) => {
      while (r.alarm.at != null && r.alarm.at <= ms) {
        clock = Math.max(clock, r.alarm.at);
        r.alarm.at = null;
        await r.fire();
      }
      clock = Math.max(clock, ms);
    };
    await until(T + 1000);
    const cap = r.room._siege.battle.npcs[0];
    const K = SIEGE_NPC.captain;
    const place = (x, z) => { r.room._siege.fighters[d.att.sub].pose = at(x, z); };
    // the cheat's: a cast from far past his leash, and a heal on him
    place(cap.post[0] / M + K.leashM + K.landM + 5, cap.post[1] / M);
    await say(d, { k: 'cast', to: 'n0', d: 40 });
    const [cx, cz] = siegeNpcAt(cap, clock);
    place(cx / M + 1, cz / M);
    await say(d, { k: 'cast', to: 'n0', d: 40, h: 1 });
    assert.equal(r.room._refCredits?.xdue?.get(CI), undefined, 'nothing from where he could never answer, nor for a heal on him');
    // the honest cast, in reach
    await say(d, { k: 'cast', to: 'n0', d: 40 });
    assert.ok(cap.hp < cap.max, 'it landed');
    // he comes for his striker and strikes it
    for (let i = 0; i < 40 && !(r.room._refCredits.xdue.get(CI) ?? []).some(([s]) => s === SKILLS.Dodging); i++) {
      const [nx, nz] = siegeNpcAt(cap, clock);
      place(nx / M + 1, nz / M);
      await until(clock + 500);
    }
    clearTimeout(r.room._refCredits.timer);
    await flushCredits(r.room);
    const x = asked.filter(([ci]) => ci === CI).flatMap(([, ask]) => ask.evs.flatMap((ev) => ev.x ?? []));
    assert.deepEqual(x.find(([s]) => s === SKILLS.Destruction), [SKILLS.Destruction, cap.lv], 'the cast, at his level');
    assert.deepEqual(x.find(([s]) => s === SKILLS.Dodging), [SKILLS.Dodging, cap.lv], 'his blow in reach');
    assert.equal(x.filter(([s]) => s === SKILLS.Destruction).length, 1, 'one cast');
  } finally {
    Date.now = realNow;
  }
});

test("a siege: an attacker's cast on a defender earns Destruction at the defender's level, a heal on that foe nothing", async () => {
  const realNow = Date.now;
  let clock = T - 5 * 60_000;
  Date.now = () => clock;
  try {
    const r = fakeRoom(siegeRoomKey(SK, SW), { now: () => clock });
    const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    r.env.GATE_SIGNING_KEY = Buffer.from(await subtle.exportKey('pkcs8', kp.privateKey)).toString('base64');
    const { CHARACTERS, asked } = homes();
    r.env.CHARACTERS = CHARACTERS;
    const at = (x, z = 0) => ({ x: x * M, y: 0, z: z * M, yaw: 0, pitch: 0 });
    const say = (ws, o) => r.raw(ws, JSON.stringify({ t: 'siege', ...o }));
    const order = async (s, sd) => mintSiegeOrder({ s, sk: SK, sw: SW, sd, st: 'crown', sn: 'siege', sb: SB, se: SB + 7200, sf: SF }, (await r.signer()).privateKey, { subtle, nowS: Math.floor(clock / 1000) });
    const CA = 'r00000000000000000b02';
    clock += 100;
    const d = r.connect();
    await r.hello(d, 'peer-0002', at(0), { lv: 10, look: LOOK, sp: await order('acct-peer-0002', 'defend'), rc: 1, ci: CI });
    await say(d, { k: 'in' });
    const a = r.connect();
    await r.hello(a, 'peer-0003', at(2), { lv: 4, look: LOOK, sp: await order('acct-peer-0003', 'attack'), rc: 1, ci: CA });
    await say(a, { k: 'in' });
    const until = async (ms) => {
      while (r.alarm.at != null && r.alarm.at <= ms) {
        clock = Math.max(clock, r.alarm.at);
        r.alarm.at = null;
        await r.fire();
      }
      clock = Math.max(clock, ms);
    };
    await until(T + 1000);
    const F = r.room._siege.fighters;
    assert.deepEqual([F[d.att.sub]?.side, F[a.att.sub]?.side], ['defend', 'attack'], 'two sides stand');
    F[d.att.sub].pose = at(0);
    F[a.att.sub].pose = at(2);
    const was = F[d.att.sub].hp;
    // a heal on a foe is kept by the sides' rule, and earns nothing
    await say(a, { k: 'cast', to: d.att.id, d: 40, h: 1 });
    assert.equal(r.room._refCredits?.xdue?.get(CA), undefined, 'no heal on a foe');
    await say(a, { k: 'cast', to: d.att.id, d: 40 });
    assert.ok(F[d.att.sub].hp < was, 'the cast landed on the defender');
    clearTimeout(r.room._refCredits.timer);
    await flushCredits(r.room);
    const x = asked.filter(([ci]) => ci === CA).flatMap(([, ask]) => ask.evs.flatMap((ev) => ev.x ?? []));
    assert.deepEqual(x, [[SKILLS.Destruction, 10]], "one cast, at the defender's level");
  } finally {
    Date.now = realNow;
  }
});

test('skills:server, a gate: a blow on the Warden\'s back earns Backstabbing beside the blade, one at his face none; a spell Destruction; a mate\'s heal its healer Restoration; the home folds them into the save; a blow from out of his reach earns nothing (mutants: the Warden\'s blows uncredited; the back read)', async (t) => {
  t.after(() => holdAllSkills(false));
  const H = await stood('skills:server');
  const a = await H.player('Brakka');
  const { home, ws } = await H.hello(a);
  const base = sheetOf(ws.ready());
  const DAY = 200;
  const TT = gateTimes(DAY);
  const realNow = Date.now;
  let clock = TT.openAt + 1000;
  Date.now = () => clock;
  try {
    await quiet(async () => {
      const W = fakeRooms({ now: () => clock });
      const F = W.room(gateRoomKey(DAY));
      F.room.env.CHARACTERS = H.env.CHARACTERS;
      F.room.env.VAULT_KEY = H.env.VAULT_KEY;
      const pose = (x, z) => ({ x: COURT_CENTRE[0] + x, y: 0, z: COURT_CENTRE[2] + z, yaw: 0, pitch: 0 });
      const own = async (peer, p, who) => { const s = F.connect(); clock += 10; await F.hello(s, peer, p, who); return s; };
      const say = (s, o) => F.raw(s, JSON.stringify({ t: 'gate', ...o }));
      const me = await own('peer-0001', pose(0, 3), { charLevel: 10, rc: 1, ci: a.character, look: LOOK });
      const mate = await own('peer-0002', pose(1, 3), { charLevel: 10 });
      await say(me, { k: 'in', lv: 10, bv: GATE_BRAIN_V });
      await say(mate, { k: 'in', lv: 10, bv: GATE_BRAIN_V });
      const f = F.room._fight;
      f.pos = [0, 0];
      f.shieldUntil = 0;
      f.yaw = 0;   // facing the fighter at (0, 3): no backstab
      clock += 1000;
      await say(me, { k: 'hit', q: 1, d: 5, r: HIT_KINDS.Melee });
      f.yaw = Math.PI;   // his back to it
      clock += 1000;
      await say(me, { k: 'hit', q: 2, d: 5, r: HIT_KINDS.Melee });
      clock += 1000;
      await say(me, { k: 'hit', q: 3, d: 5, r: HIT_KINDS.Spell });
      // the mate is healed by this fighter's spell
      clock += 1000;
      await say(mate, { k: 'heal', h: [['peer-0001', 20]] });
      // the cheat's: a blow from far out of his reach lands nothing and earns nothing
      F.room._all().get(me).pose = pose(0, 40);
      clock += 1000;
      await say(me, { k: 'hit', q: 4, d: 5, r: HIT_KINDS.Melee });
      const due = F.room._refCredits;
      assert.ok(due, 'credited');
      clearTimeout(due.timer);
      const S = SKILLS;
      assert.deepEqual(due.due.get(a.character), [[S.LongBlade, 10], [S.LongBlade, 10]], 'two blows of the blade it holds');
      assert.deepEqual(due.xdue.get(a.character), [[S.Backstabbing, 10], [S.Destruction, 10], [S.Restoration, 10]], 'his back once, the spell, the heal');
      await flushCredits(F.room);
    });
    // the home folds the server's count into the save at the next checkpoint
    await H.ck(home, ws, 1, base, 0);
    const save = JSON.parse(home.held.save);
    for (const s of [SKILLS.Backstabbing, SKILLS.Destruction, SKILLS.Restoration]) assert.ok(usesOf(save, s) > usesOf(base, s), `${s} rose by the relay's count`);
  } finally {
    Date.now = realNow;
  }
});

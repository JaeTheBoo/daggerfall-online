// A member's blow on an Elite Breach's bodies through the game server (server/src/egBlows.js): each body as the game
// server names it, on the stand-in its page makes; and a breach over the real Room with BOSS_BLOWS at `server`, a
// member's shafts claiming 50,000 at Hall 1's adds, against the same claims under `page`.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossBody } from '../../src/net/bossBlowLaw.js';
import { createBossBlows, bossBodyOf, EG_OBJECT_MOBILE } from '../../game-server/src/bossBlows.js';
import { egBlowBody, egEchoed } from '../../server/src/egBlows.js';
import { spellKey } from '../../src/net/gsWire.js';
import { SPELL } from '../../tools/lib/playKinds.mjs';
import { bossTraitsOf } from '../../src/systems/bossTraits.js';
import { egBossLook, egBossName, EG_BOSS_KEYS } from '../../src/net/eliteGates/egLords.js';
import { egKindLook } from '../../src/net/eliteGates/egLegion.js';
import { EG_ROLE } from '../../src/net/eliteGates/egBodies.js';
import { SOCIAL_ROOM, EG_KEY, validEgIn, validEgOut } from '../../src/net/wire.js';
import { egRoomKey, egHallOf, egSpecForget, EG_SEALED_MS, EG_GATHER_MS } from '../../src/net/eliteGates/egLaw.js';
import { EG_ECHO_Q, EG_V_BY_KEY } from '../../src/net/eliteGates/egVestige.js';
import { mintEgOrder } from '../../src/net/identityToken.js';
import { realmToDungeon } from '../../src/net/superDungeon/sdBrain.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { createEgLink } from '../../src/net/eliteGates/egLink.js';
import { fakeRooms } from '../fakeRoom.mjs';
import { egGive8 } from '../egGive8.mjs';
import { characterSave } from '../../tools/lib/playStage.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = ARENA2 && existsSync(ARENA2) ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const { subtle } = globalThis.crypto;
const KEY = 'k'.repeat(40);
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const seeded = (seed) => () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296);
const T0 = 1_800_000_000_000;
const EB = '0123456789abcdef';
const SITE = { px: 300, py: 200, x: 1000, y: 0, z: 2000, yaw: 0 };
const egAt = (sx, z) => { const [x, y, dz] = realmToDungeon(sx, 0, z); return { x, y, z: dz, yaw: 0, pitch: 0 }; };

test('a breach\'s bodies as the game server names them, on the stand-ins their page makes: a lord by its number and its twin\'s part with its page\'s two traits, an add by the mobile its kind wears in the hall\'s band, an object an unarmoured crystal; a blow\'s frame carries its terms and a miss; the welcome says who rolls (mutants: the bodies; the lord\'s look; the traits; the wire; the word)', () => {
  const twin = EG_BOSS_KEYS.indexOf('twins');
  assert.deepEqual(egBlowBody({ i: 4, role: EG_ROLE.lord, k: twin, pt: 1 }, 0), { k: 'l', b: 'eg', m: twin * 2 + 1, i: 4 });
  assert.notEqual(egKindLook(1, 1).mobile, egKindLook(1, 0).mobile, 'a kind whose look the band changes');
  assert.deepEqual(egBlowBody({ i: 9, role: EG_ROLE.add, k: 1 }, 1), { k: 'g', b: 'eg', m: egKindLook(1, 1).mobile, i: 9 });
  assert.deepEqual(egBlowBody({ i: 12, role: EG_ROLE.obj, t: 'rift' }, 0), { k: 'o', b: 'eg', i: 12 });
  for (const t of [{ k: 'l', b: 'eg', m: 63, i: 1 }, { k: 'g', b: 'eg', m: 4095, i: 2 }, { k: 'o', b: 'eg', i: 3 }]) assert.deepEqual(readBossBody(t), t);
  assert.equal(readBossBody({ k: 'l', b: 'eg', m: 64 }), null);
  const lord = bossBodyOf(new Map(), { k: 'l', b: 'eg', m: twin * 2 + 1, i: 4 });
  assert.deepEqual([lord.name, lord.mobileType, lord.hostI], [egBossName('twins', 1), egBossLook('twins', 1).mobile, 4], 'the page\'s look and name');
  assert.equal(bossTraitsOf(lord).length, 2, 'its two traits');
  const add = bossBodyOf(new Map(), { k: 'g', b: 'eg', m: egKindLook(2, 3).mobile, i: 9 });
  assert.deepEqual([add.mobileType, add.hostI, bossTraitsOf(add).length], [egKindLook(2, 3).mobile, 9, 0]);
  const obj = bossBodyOf(new Map(), { k: 'o', b: 'eg', i: 12 });
  assert.deepEqual([obj.mobileType, obj.armor, obj.skills, obj.crystalC], [EG_OBJECT_MOBILE, 100, 0, 12]);
  assert.deepEqual(validEgIn({ k: 'hit', i: 3, q: 1, d: 0, r: HIT_KINDS.Shaft }), { k: 'hit', i: 3, q: 1, d: 0, r: HIT_KINDS.Shaft }, 'a miss');
  assert.deepEqual(validEgIn({ k: 'hit', i: 3, q: 1, d: 9, r: HIT_KINDS.Melee, sw: 2 }), { k: 'hit', i: 3, q: 1, d: 9, r: HIT_KINDS.Melee, sw: 2 }, 'a swing\'s way');
  assert.equal(validEgIn({ k: 'hit', i: 3, q: 1, d: 9, r: HIT_KINDS.Shaft, sp: [1, 2] }), null, 'a shaft named a spell');
  const link = createEgLink({ now: () => 0 });
  assert.equal(link.served(), false);
  link.word({ k: 'st', b: EB, bb: 1 });
  assert.equal(link.served(), true);
  link.forget();
  assert.equal(link.served(), false);
});

/** A breach opened by its one member and walked into Hall 1's trial. */
async function breach(mode, { ci = CI(2), judge = true, kind = 'ranger' } = {}) {
  let clock = T0;
  Date.now = () => clock;
  const W = fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} });
  const hub = /** @type {any} */ (W.room(SOCIAL_ROOM));
  const mac = hub.connect();
  await hub.hello(mac, 'peer-mac', null, { name: 'Mac', acct: 'acct-mac', asecret: 'secret-of-acct-mac', kind: 'linked' });
  const order = await mintEgOrder({ o: 'egopen', s: 'acct-mac', eb: EB, ez: 'z'.repeat(20) }, (await hub.signer()).privateKey, { subtle, nowS: Math.floor(clock / 1000) });
  await hub.raw(mac, JSON.stringify({ t: 'eg', k: 'open', z: order, site: SITE }));
  const eg = /** @type {any} */ (W.room(egRoomKey(EB)));
  const save = await characterSave(ARENA2, { name: kind, kind, level: 20, spells: [SPELL.wizardsFire] });
  const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(7) });
  const asked = [], rolls = [];
  Object.assign(eg.env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: async (req) => { const m = await req.json(); return new Response(JSON.stringify(m.t === 'rec' && n === ci ? { held: true, seq: 1, rev: REV(1), ...(m.rev === REV(1) ? {} : { save }) } : { ok: true, applied: 1 })); } }) },
    ...(judge ? { JUDGE: { fetch: async (req) => { const ask = readBossAsk(await req.json()); asked.push(ask); const out = ask ? await boss.answer(ask) : { ok: false }; for (const [, d] of out.d ?? []) rolls.push(d); return new Response(JSON.stringify(out)); } } } : {}),
  });
  const held = () => eg.room._eg ?? eg.store.get(EG_KEY);
  const beat = async (ms) => {
    const end = clock + ms;
    while (eg.alarm.at != null && eg.alarm.at <= end) { clock = Math.max(clock, eg.alarm.at); await eg.fire(); }
    clock = end;
  };
  egGive8(eg.store.get(EG_KEY).seed, [1]);
  const spec = egHallOf(eg.store.get(EG_KEY).seed, 1);
  clock += EG_SEALED_MS;
  await beat(1000);
  const ws = eg.connect();
  await eg.hello(ws, 'peer-mac', egAt(spec.x0 + spec.arrive.x, spec.arrive.z), { kind: 'linked', tokenSub: 'acct-mac', charLevel: 20, ...(ci ? { ci, rc: 1 } : {}) });
  const admit = await mintEgOrder({ o: 'egadmit', s: 'acct-mac', eb: EB, ez: 'a'.repeat(20) }, (await eg.signer()).privateKey, { subtle, nowS: Math.floor(clock / 1000) });
  await eg.raw(ws, JSON.stringify({ t: 'eg', k: 'in', z: admit, lv: 20, bv: 2 }));
  await eg.pose(ws, egAt(spec.x0 + spec.arrive.x, spec.arrive.z));
  await beat(EG_GATHER_MS + 1000);
  assert.equal(held()?.sg, 'trial', 'the hall woke');
  const welcome = ws.sent.find((w) => w.t === 'eg' && w.k === 'st');
  let q = 1, echoed = 0;
  /** `n` blows `o` on the adds, each from `off` metres before one, each followed by `echo` Echoes (true for one): what
   *  landed on them (the Echoes' own in `echoed`). */
  const strike = async (n, o, { off = 1.5, echo = 0 } = {}) => {
    let landed = 0;
    for (let i = 0; i < n; i++) {
      await beat(1500);
      const live = held().F.bodies.filter((t) => t.hp > 0 && !(t.fl & (2 | 16 | 128)));
      const adds = live.filter((t) => t.role === 1);
      const tgt = echo ? [...(adds.length ? adds : live)].sort((a, b) => b.hp - a.hp)[0] : adds[0] ?? live[0];   // an Echo's on one its cast leaves standing
      if (!tgt) break;
      const yw = tgt.yaw ?? 0;
      await eg.pose(ws, egAt(spec.x0 + tgt.x - Math.sin(yw) * off, tgt.z - Math.cos(yw) * off));
      const was = tgt.hp;
      const at = q++;
      await eg.raw(ws, JSON.stringify({ t: 'eg', k: 'hit', i: tgt.i, q: at, r: HIT_KINDS.Shaft, ...o }));
      const mid = tgt.hp;
      for (let k = 0; k < Number(echo); k++) await eg.raw(ws, JSON.stringify({ t: 'eg', k: 'hit', i: tgt.i, q: at + EG_ECHO_Q, r: HIT_KINDS.Shaft, ...o }));
      echoed += mid - Math.max(0, tgt.hp);
      landed += was - Math.max(0, tgt.hp);
    }
    return landed;
  };
  /** The member's own record in the breach, and its book as the game server folded it. */
  const member = () => held()?.mem?.[ws.att.sub];
  const book = () => boss.sheets.get(ci)?.sheet?.spells ?? [];
  return { eg, ws, asked, rolls, strike, welcome, echoed: () => echoed, member, book };
}

test('a member\'s shafts on Hall 1\'s adds under BOSS_BLOWS=server land what her record rolls, where under `page` the claim filled the purse; a miss is rolled; a shaft from beyond the hall\'s reach is never asked; an Echo is never asked; a socket with no character, an unnamed spell, or no game server lands nothing; under `log` the page\'s number lands and the roll is asked beside it (mutants: the roll asked; judged first; the answer landed; the echo asked twice; the word unwired)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    const page = await breach(null);
    assert.equal(page.welcome?.bb, undefined);
    const claimed = await page.strike(5, { d: 50_000 });
    egSpecForget();
    const server = await breach('server');
    assert.equal(validEgOut(server.welcome)?.bb, 1, 'the welcome says the game server rolls');
    const rolled = await server.strike(5, { d: 50_000 });
    const sum = server.rolls.reduce((s, d) => s + d, 0);
    t.diagnostic(`5 shafts claiming 50,000: the page's ${claimed}, the server's ${rolled} of ${sum} rolled`);
    assert.ok(claimed > 0 && rolled < claimed && rolled <= sum + 1e-9, `the record's rolls (${rolled}), not the claim (${claimed})`);
    assert.deepEqual([server.asked.length, server.asked[0].f, ['l', 'g', 'o'].includes(server.asked[0].blows[0].t.k)], [5, `eg:${EB}`, true]);
    const n0 = server.asked.length;
    await server.strike(1, { d: 0 });
    assert.equal(server.asked.length, n0 + 1, 'an honest miss is the game server\'s to roll');
    await server.strike(1, { d: 50_000 }, { echo: true });
    assert.equal(server.asked.length, n0 + 2, 'an Echo is never asked');
    assert.equal(server.echoed(), 0, 'a shaft\'s Echo, from one who holds no Arcane Echo: nothing');
    await server.strike(1, { d: 500, r: HIT_KINDS.Spell });
    assert.equal(server.asked.length, n0 + 2, 'an unnamed spell: never asked');
    assert.deepEqual([await server.strike(1, { d: 50_000 }, { off: 60 }), server.asked.length], [0, n0 + 2], 'from beyond reach: never asked');
    await server.strike(1, { d: 50_000, r: HIT_KINDS.Melee }, { off: 9 });
    assert.equal(server.asked.length, n0 + 2, 'a swing from beyond its reach: never asked');
    egSpecForget();
    const stranger = await breach('server', { ci: null });
    assert.deepEqual([await stranger.strike(2, { d: 50_000 }), stranger.asked.length], [0, 0], 'no character: nothing');
    egSpecForget();
    const away = await breach('server', { judge: false });
    assert.equal(await away.strike(2, { d: 50_000 }), 0, 'no game server: nothing');
    egSpecForget();
    const log = await breach('log');
    const logged = await log.strike(1, { d: 50_000 });
    for (let i = 0; i < 200 && log.asked.length < 1; i++) await new Promise((res) => setTimeout(res, 10));   // the ask beside it is not awaited
    assert.ok(logged > 0 && log.asked.length === 1, 'the page\'s number lands, the roll asked beside it');
  } finally {
    egSpecForget();
    Date.now = realNow;
    Object.assign(console, keep);
  }
});

test('an Arcane Echo under BOSS_BLOWS=server: its holder\'s damage spell echoes once a cast when this server\'s die falls under its chance, whatever the page sends; one who holds none, a shaft, or a die over the chance lands nothing (mutants: held; a spell; the die; once a cast; kept)', { skip: NO_DATA }, async () => {
  const realNow = Date.now, realDie = Math.random;
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  const ECHO = EG_V_BY_KEY.echo;
  try {
    /** A `kind` who holds Arcane Echo at `rank` (none at 0) strikes the adds `n` times, each blow's Echo sent `times`. */
    const casts = async (rank, die, n, times, r = HIT_KINDS.Spell, kind = 'mage') => {
      egSpecForget();
      const c = await breach('server', { kind });
      c.member().vs = rank ? [[ECHO.id, rank]] : [];
      await c.strike(1, { d: 0 });
      const sp = r === HIT_KINDS.Spell ? { sp: [0, spellKey(c.book()[0])] } : {};
      Math.random = () => die;
      const landed = await c.strike(n, { d: 50_000, r, ...sp }, { echo: times });
      Math.random = realDie;
      return { landed, echoed: c.echoed(), asked: c.asked.length };
    };
    const honest = await casts(3, ECHO.v[2] - 0.01, 2, 1);
    assert.ok(honest.landed > 0 && honest.echoed > 0, `under its chance, each cast's Echo lands (${honest.echoed})`);
    assert.equal(honest.asked, 3, 'an Echo is never asked');
    const four = await casts(3, ECHO.v[2] - 0.01, 2, 4);
    assert.ok(Math.abs(four.echoed - honest.echoed) <= 1, `sent four times, it lands once (${four.echoed} against ${honest.echoed})`);
    assert.equal((await casts(3, ECHO.v[2], 2, 1)).echoed, 0, 'at its chance or over it: none');
    assert.equal((await casts(0, 0, 2, 1)).echoed, 0, 'one who holds no Arcane Echo: none');
    const shafts = await casts(3, 0, 2, 1, HIT_KINDS.Shaft, 'ranger');
    assert.ok(shafts.landed > 0 && shafts.echoed === 0, `a ranger's shafts land (${shafts.landed}), and a shaft is no spell: no Echo`);
  } finally {
    Math.random = realDie;
    egSpecForget();
    Date.now = realNow;
    Object.assign(console, keep);
  }
});

test('the Echo\'s die: a holder\'s cast echoes at its Arcane Echo\'s chance, rolled once a cast for every body it met; one who holds none never (mutants: the chance; once a cast)', () => {
  const ECHO = EG_V_BY_KEY.echo;
  const B = { mem: { a: { vs: [[ECHO.id, 2]] }, b: { vs: [] } } };
  const room = {};
  let echoes = 0, n = 0;
  for (let q = 0; q < 1000; q++) echoes += egEchoed(room, B, 'a', q, () => q / 1000) ? 1 : 0;
  assert.equal(echoes, Math.round(ECHO.v[1] * 1000), 'its chance, on the die');
  const fresh = {};
  assert.equal(egEchoed(fresh, B, 'a', 5, () => 0.01), true);
  assert.equal(egEchoed(fresh, B, 'a', 5, () => { n++; return 0.99; }), true, 'a cast rolled once: the same answer for its next body');
  assert.equal(n, 0, 'and not rolled again');
  assert.equal(egEchoed(room, B, 'b', 1, () => 0), false, 'holds none');
});

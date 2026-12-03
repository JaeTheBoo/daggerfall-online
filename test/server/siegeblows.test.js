// A blow on a siege's own fighters through the game server (server/src/siegeBlows.js, game-server/src/siegeBlows.js):
// the Rebel Captain as body `n`, rolled on the striker's record as its page rolls a blow between players, against the
// neutral stand-in; and a revolt over the real Room with BOSS_BLOWS at `server`, an honest swing and a cheating claim,
// against the same blows under `page`.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossBody } from '../../src/net/bossBlowLaw.js';
import { SIEGE_DMG_WIRE_MAX, validSiegeIn } from '../../src/net/wire.js';
import { createBossBlows, bowOf, DRAW_MS_MOST } from '../../game-server/src/bossBlows.js';
import { siegeStrike, siegeCast } from '../../game-server/src/siegeBlows.js';
import { siegeNpcBody } from '../../server/src/siegeBlows.js';
import { duelAttackerOf, duelWeaponOf, duelStandIn, resolveDuelStrike, duelSpellOf } from '../../src/combat/duelCombat.js';
import { siegeSpellNumbers, siegeCastClamp } from '../../src/combat/siegeCombat.js';
import { spellKey } from '../../src/net/gsWire.js';
import { SPELL } from '../../tools/lib/playKinds.mjs';
import { mintSiegeOrder } from '../../src/net/identityToken.js';
import { siegeRoomKey, SIEGE_UNITS_PER_M, siegeNpcAt } from '../../src/net/siege/siegeRef.js';
import { fakeRoom } from '../fakeRoom.mjs';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { createWeapon } from '../../src/combat/enemyEquipment.js';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = ARENA2 && existsSync(ARENA2) ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const { subtle } = globalThis.crypto;
const KEY = 'k'.repeat(40);
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const seeded = (seed) => () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296);
const SK = 5024, SW = 20, SB = 1_800_000_000, T = SB * 1000;
const SM = SIEGE_UNITS_PER_M;
const sgAt = (x, z = 0) => ({ x: x * SM, y: 0, z: z * SM, yaw: 0, pitch: 0 });
const FIELD = [[0, 40], [40, 0], [-40, 0], [0, -20], [0, -40], [0, 80], [0, -60]].map(([x, z]) => [x * SM, z * SM]);
const LOOK = { race: 'Nord', gender: 'male', faceIndex: 0, items: [{ templateIndex: 123, group: 'Weapons', equipSlot: 19, material: 9 }] };

test('a siege\'s fighter as the game server names it, struck as its page strikes one: the Captain by his kind\'s code and his number; the record\'s blow rolled as a blow between players on the neutral stand-in (mutants: the body; the roll)', { skip: NO_DATA }, async () => {
  assert.deepEqual(siegeNpcBody({ id: 'n0', kind: 'captain' }), { k: 'n', b: 'sg', m: 3, i: 0 });
  assert.deepEqual(siegeNpcBody({ id: 'n7', kind: 'rebel' }), { k: 'n', b: 'sg', m: 2, i: 7 });
  assert.deepEqual(readBossBody({ k: 'n', b: 'sg', m: 3, i: 0 }), { k: 'n', b: 'sg', m: 3, i: 0 });
  assert.equal(readBossBody({ k: 'n', b: 'sg', m: 0 }), null, 'a kind the siege fields');
  const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(3) });
  await boss.answer({ f: 't', saves: [{ ci: CI(1), rev: REV(1), save: await characterSave(ARENA2, { name: 'fighter', kind: 'fighter', level: 10 }), firm: null }], blows: [], hurts: [] });
  const sheet = boss.sheets.get(CI(1)).sheet;
  const weapon = sheet.items.find((i) => i?.group === 'Weapons' && i.equipSlot != null) ?? null;
  const a = seeded(9), b = seeded(9);
  const mine = [], page = [];
  for (let i = 0; i < 40; i++) {
    mine.push(siegeStrike(sheet, 'melee', weapon, 0, a));
    const w = duelWeaponOf(weapon);
    page.push(resolveDuelStrike({ by: 'melee', a: duelAttackerOf(sheet, weapon), ...(w ? { w } : {}) }, duelStandIn(), { rolls: b }).dmg);
  }
  assert.deepEqual(mine, page, 'the page\'s own roll, on the record');
  assert.ok(mine.some((d) => d > 0), 'it lands');
  // a ranger's shaft on the Captain is rolled as a shaft, its bow the record's, its draw the bridge's clock
  const rb = createBossBlows({ arena2: ARENA2, rolls: seeded(5) });
  await rb.answer({ f: 't', saves: [{ ci: CI(3), rev: REV(3), save: await characterSave(ARENA2, { name: 'ranger', kind: 'ranger', level: 10 }), firm: null }], blows: [], hurts: [] });
  const rs = rb.sheets.get(CI(3)).sheet;
  const shot = (await rb.answer({ f: 't', saves: [], blows: [{ q: 0, s: 'a', ci: CI(3), r: 1, t: { k: 'n', b: 'sg', m: 3, i: 0 }, at: 5_000_000 }], hurts: [] })).d[0][1];
  assert.equal(shot, siegeStrike(rs, 'arrow', bowOf(rs), DRAW_MS_MOST, seeded(5)), 'a shaft\'s roll');
  assert.notEqual(siegeStrike(rs, 'arrow', bowOf(rs), DRAW_MS_MOST, seeded(5)), siegeStrike(rs, 'melee', bowOf(rs), DRAW_MS_MOST, seeded(5)), 'never a swing\'s');
});

/** A revolt's pass: the holder's defender a metre from the Captain; `ci` its character, or none; `kind` and `spells` its record's. */
async function revolt(mode, { ci = CI(2), judge = true, kind = 'fighter', spells = [] } = {}) {
  let clock = T - 5 * 60_000;
  Date.now = () => clock;
  const r = /** @type {any} */ (fakeRoom(siegeRoomKey(SK, SW), { now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} }));
  const kp = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  r.env.GATE_SIGNING_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString('base64');
  // the record holds the blade its look shows and its swings name
  const save = await characterSave(ARENA2, { name: 'defender', kind, level: 10, spells, kit: { worn: [createWeapon(LOOK.items[0].templateIndex, LOOK.items[0].material, () => 0.5)] } });
  const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(7) });
  const asked = [];
  Object.assign(r.env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: async (req) => { const m = await req.json(); return new Response(JSON.stringify(m.t === 'rec' && n === ci ? { held: true, seq: 1, rev: REV(1), ...(m.rev === REV(1) ? {} : { save }) } : { ok: true, applied: 1 })); } }) },
    ...(judge ? { JUDGE: { fetch: async (req) => { const ask = readBossAsk(await req.json()); asked.push(ask); return new Response(JSON.stringify(ask ? await boss.answer(ask) : { ok: false })); } } } : {}),
  });
  const say = (ws, o) => r.raw(ws, JSON.stringify({ t: 'siege', ...o }));
  const sp = await mintSiegeOrder({ s: 'acct-peer-0002', sk: SK, sw: SW, sd: 'defend', st: 'crown', sn: 'revolt', sb: SB, se: SB + 7200, sf: FIELD }, (await r.signer()).privateKey, { subtle, nowS: Math.floor(clock / 1000) });
  clock += 100;
  const d = r.connect();
  await r.hello(d, 'peer-0002', sgAt(0), { lv: 10, look: LOOK, sp, ...(ci ? { ci, rc: 1 } : {}) });
  await say(d, { k: 'in' });
  const b = r.room._siege?.battle;
  assert.equal(b?.kind, 'revolt', 'a revolt stood');
  while (r.alarm.at != null && r.alarm.at <= T + 1000) {
    clock = Math.max(clock, r.alarm.at);
    r.alarm.at = null;
    await r.fire();
  }
  clock = Math.max(clock, T + 1000);
  const cap = b.npcs[0], me = r.room._siege.fighters[d.att.sub];
  /** `n` blows each claiming `dmg`, from `off` metres beyond the Captain: what he took. */
  const strike = async (n, dmg, { off = 1, k = 'blow', x = {} } = {}) => {
    const was = cap.hp;
    for (let i = 0; i < n && !cap.down; i++) {
      clock += 1500;
      const [cx, cz] = siegeNpcAt(cap, clock);
      me.pose = sgAt(cx / SM, cz / SM + off);
      await say(d, k === 'cast' ? { k, to: cap.id, d: dmg, ...x } : { k, to: cap.id, w: 123, m: 9, d: dmg, r: 0, ...x });
    }
    return was - cap.hp;
  };
  return { r, cap, asked, strike, boss };
}

test('the Rebel Captain under BOSS_BLOWS=server: a defender claiming the wire\'s most a blow lands what its record rolls, where under `page` five blows fell him; an honest miss is rolled; a swing out of reach is never asked; a cast naming no spell, a socket with no character, or no game server, lands nothing; under `log` the page\'s number lands and the roll is asked beside it (mutants: the roll asked; judged first; the answer judged)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    const page = await revolt(null);
    const capped = await page.strike(5, SIEGE_DMG_WIRE_MAX);
    assert.equal(page.cap.down, true, 'the page\'s numbers fell him');
    const server = await revolt('server');
    const rolled = await server.strike(5, SIEGE_DMG_WIRE_MAX);
    t.diagnostic(`5 blows claiming ${SIEGE_DMG_WIRE_MAX}: the page's ${capped}, the server's ${rolled}`);
    assert.ok(rolled > 0 && rolled < capped / 2 && !server.cap.down, `the record's rolls (${rolled}), not the clip the page's claim took (${capped})`);
    assert.deepEqual([server.asked.length, server.asked[0].f, server.asked[0].blows[0].t], [5, `sg:${siegeRoomKey(SK, SW)}`, { k: 'n', b: 'sg', m: 3, i: 0 }]);
    const n0 = server.asked.length;
    await server.strike(1, 0);
    assert.equal(server.asked.length, n0 + 1, 'an honest miss is the game server\'s to roll');
    assert.deepEqual([await server.strike(1, SIEGE_DMG_WIRE_MAX, { off: 9 }), server.asked.length], [0, n0 + 1], 'a swing from out of reach: never asked');
    assert.deepEqual([await server.strike(2, 200, { k: 'cast' }), server.asked.length], [0, n0 + 1], 'a cast naming no spell: nothing, never asked');
    await server.strike(1, 0, { x: { sw: 2, oh: 1 } });
    const said = server.asked.at(-1).blows[0];
    assert.deepEqual([said.sw, said.oh, said.hw], [2, 1, [123, 9]], 'a swing\'s way, its off hand and its piece go to the game server');
    const stranger = await revolt('server', { ci: null });
    assert.deepEqual([await stranger.strike(3, SIEGE_DMG_WIRE_MAX), stranger.asked.length], [0, 0], 'no character: nothing');
    const away = await revolt('server', { judge: false });
    assert.equal(await away.strike(3, SIEGE_DMG_WIRE_MAX), 0, 'no game server: nothing');
    const log = await revolt('log');
    const logged = await log.strike(1, SIEGE_DMG_WIRE_MAX);
    for (let i = 0; i < 200 && log.asked.length < 1; i++) await new Promise((res) => setTimeout(res, 10));   // the ask beside it is not awaited
    assert.ok(logged > 100 && log.asked.length === 1, 'the page\'s number lands, the roll asked beside it');
  } finally {
    Date.now = realNow;
    Object.assign(console, keep);
  }
});

test('a cast on a siege\'s fighter, rolled on the record: the spell its book names counted on the neutral stand-in as its page counts it, paid from its magicka; a spell its book lacks, a round or a piece\'s cast lands nothing (mutants: the cast rolled; its stand-in)', { skip: NO_DATA }, async () => {
  const save = await characterSave(ARENA2, { name: 'mage', kind: 'mage', level: 10, spells: [SPELL.wizardsFire, SPELL.shock] });
  const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(5) });
  await boss.answer({ f: 't', saves: [{ ci: CI(4), rev: REV(4), save, firm: null }], blows: [], hurts: [] });
  const sheet = boss.sheets.get(CI(4)).sheet;
  const fire = sheet.spells.findIndex((s) => s && duelSpellOf(s));
  const sp = sheet.spells[fire];
  const cast = (o, at = 5_000_000) => boss.answer({ f: 't', saves: [], blows: [{ q: 0, s: 'a', ci: CI(4), r: 2, t: { k: 'n', b: 'sg', m: 3, i: 0 }, at, ...o }], hurts: [] }).then((a) => a.d[0][1]);
  const page = siegeCastClamp(siegeSpellNumbers(sp, 10, duelStandIn(), sheet, { rolls: seeded(5) }).harm, false);
  assert.ok(page > 0, 'the page counts a harm');
  const worn = { kind: 'marker' };
  sheet.activeEffects = [worn];
  assert.equal(await cast({ sp: [fire, spellKey(sp)] }), page, 'the page\'s own count, on the record');
  assert.deepEqual(sheet.activeEffects, [worn], 'counted on the stand-in, never on the caster');
  assert.equal(siegeCast(sheet, sp, seeded(5)), page);
  const m = boss.counts.get(CI(4))?.m;
  assert.ok(m && m.v < m.max, 'its magicka paid');
  assert.equal(await cast({ sp: [fire, (spellKey(sp) + 1) >>> 0] }, 5_010_000), 0, 'a spell its book does not hold');
  assert.equal(await cast({ rd: 1 }, 5_020_000), 0, 'a round of a harm no stand-in carries');
  assert.equal(await cast({ it: { p: 0, s: 7 } }, 5_030_000), 0, 'a piece\'s cast its frame never names');
  // the wire: a cast names its spell only on one of the relay's own fighters, and never a heal
  assert.deepEqual(validSiegeIn({ k: 'cast', to: 'n0', d: 5, sp: [1, 9] }), { k: 'cast', to: 'n0', d: 5, h: 0, sp: [1, 9] });
  assert.equal(validSiegeIn({ k: 'cast', to: 'n0', d: 5, h: 1, sp: [1, 9] }), null);
  assert.equal(validSiegeIn({ k: 'cast', to: 'peer-0003', d: 5, sp: [1, 9] }), null);
  assert.equal(validSiegeIn({ k: 'cast', to: 'n0', d: 5, sp: [1] }), null);
});

test('the Rebel Captain under BOSS_BLOWS=server, a mage\'s casts: a cast naming its spell lands what its record counts, whatever it claims; one out of a spell\'s reach is never asked; one naming a spell its book lacks lands nothing (mutants: judged first)', { skip: NO_DATA }, async () => {
  const realNow = Date.now;
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    const mage = await revolt('server', { kind: 'mage', spells: [SPELL.wizardsFire, SPELL.shock] });
    await mage.strike(1, 0);   // a swing, so the bridge folds the record
    const sheet = mage.boss.sheets.get(CI(2)).sheet;
    const at = sheet.spells.findIndex((s) => s && duelSpellOf(s));
    const sp = [at, spellKey(sheet.spells[at])];
    const n0 = mage.asked.length;
    const landed = await mage.strike(3, SIEGE_DMG_WIRE_MAX, { k: 'cast', x: { sp } });
    assert.equal(mage.asked.length, n0 + 3, 'each cast asked');
    assert.ok(landed > 0 && landed < SIEGE_DMG_WIRE_MAX, `the record's count (${landed}), not the claim`);
    assert.deepEqual([await mage.strike(1, SIEGE_DMG_WIRE_MAX, { k: 'cast', x: { sp }, off: 80 }), mage.asked.length], [0, n0 + 3], 'out of reach: never asked');
    assert.equal(await mage.strike(2, SIEGE_DMG_WIRE_MAX, { k: 'cast', x: { sp: [at, (sp[1] + 1) >>> 0] } }), 0, 'a spell its book does not hold');
  } finally {
    Date.now = realNow;
    Object.assign(console, keep);
  }
});

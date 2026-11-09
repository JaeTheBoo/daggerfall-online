// The skill uses the relay's referees count (server/src/refereeCredit.js, src/net/refereeUses.js): a believed blow
// earns its striker's realm character a credit, the weapon's skill and Critical Strike, through one bucket a striker
// across all its targets, and each room hands the credits, with their targets' levels, to the homes once a
// REFEREE_SEND_MS.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { swingSkillOf, takeSwingCredit, drawSwingCredits, pairedHands, SWING_SKILLS, WEAPON_SKILLS, SWING_CREDIT_BANK, SWING_FLOOR_S, SWING_PAIR_FLOOR_S, HOME_SWING_BANK, REFEREE_CREDITS_MAX } from '../../src/net/refereeUses.js';
import { creditBlow, flushCredits, blowSkillOf, creditUses, targetLevelOf, leadWeaponOf, creditDragonBlow, BLOW_KINDS, REFEREE_SEND_MS } from '../../server/src/refereeCredit.js';
import { DRAGON_CHALLENGE_LEVEL } from '../../server/src/dragonFights.js';
import { DWARVEN_DRAGON_ROW } from '../../src/characters/dwarvenDragon.js';
import { MELEE_NUM_FRAMES } from '../../src/characters/weaponStates.js';
import { DUAL } from '../../src/combat/twoHands/handsLaw.js';
import { boutLevelOf } from '../../src/net/arena/arenaBrain.js';
import { weaponSkillUsed } from '../../src/characters/weapons.js';
import { SKILLS } from '../../src/systems/skills.js';
import { SIEGE_HIT, ROYAL_RING, SIEGE_UNITS_PER_M } from '../../src/net/siege/siegeRef.js';
import { ARENA_HIT, ARENA_FLOOR_CENTRE, ARENA_TICK_MS, arenaBoutRoom } from '../../src/net/arena/arenaLaw.js';
import { callMs, COUNT_MS } from '../../src/systems/arena/arenaBout.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { attackSkillOf } from '../../src/scenes/hostCombat.js';
import { ownEventValid } from '../../src/net/realm/ownedFields.js';
import { fakeRoom } from '../fakeRoom.mjs';

const CI = 'r00000000000000000a01';
const { subtle } = globalThis.crypto;

test("referee uses: the weapons' skills and the swing's are the page's, and every referee numbers a blow's kinds alike", () => {
  for (let t = 0; t < 1024; t++) assert.equal(swingSkillOf(t), weaponSkillUsed(t) ?? null, `template ${t}`);
  assert.equal(swingSkillOf(-1), SKILLS.HandToHand, 'bare hands');
  assert.equal(swingSkillOf(-1), attackSkillOf(null), "as the page's tally counts no weapon");
  assert.equal(swingSkillOf(null), null);
  for (const [name, n] of Object.entries(SWING_SKILLS)) assert.equal(n, SKILLS[name], name);
  assert.ok(Object.values(WEAPON_SKILLS).every((s) => Object.values(SWING_SKILLS).includes(s)));
  for (const kinds of [SIEGE_HIT, ARENA_HIT, HIT_KINDS]) assert.deepEqual({ ...kinds }, { ...BLOW_KINDS });
  assert.equal(blowSkillOf(BLOW_KINDS.Shaft, null), SKILLS.Archery, 'a shaft is the bow');
  assert.equal(blowSkillOf(BLOW_KINDS.Melee, 123), SKILLS.LongBlade);
});

test("referee uses: a pair's floor is the page's flurry, and the home's bank holds the two hands and a relay batch of a pair's swings", () => {
  assert.equal(SWING_PAIR_FLOOR_S, (SWING_FLOOR_S * (MELEE_NUM_FRAMES.StrikeDown - DUAL.FLURRY_FROM_FRAME)) / MELEE_NUM_FRAMES.StrikeDown);
  assert.ok(Math.abs(SWING_FLOOR_S / SWING_PAIR_FLOOR_S - 1.25) < 1e-9, 'a held button swings 1.25 times as often');
  assert.ok(HOME_SWING_BANK >= SWING_CREDIT_BANK + REFEREE_SEND_MS / 1000 / SWING_PAIR_FLOOR_S);
  assert.ok(HOME_SWING_BANK < SWING_CREDIT_BANK + REFEREE_SEND_MS / 1000 / SWING_PAIR_FLOOR_S + 1);
  assert.ok(REFEREE_CREDITS_MAX >= HOME_SWING_BANK, 'a batch names every credit a room can take');
  assert.equal(pairedHands(-1, -1), true, 'the fists');
  assert.equal(pairedHands(123, 116), true, 'a weapon in each hand');
  assert.equal(pairedHands(123, -1), false);
  assert.equal(pairedHands(-1, 116), false);
  assert.equal(DRAGON_CHALLENGE_LEVEL, DWARVEN_DRAGON_ROW.level, "the dragon teaches at its row's level, as the page's stand-in");
});

test('referee uses: a bucket gives what it holds, comes back one a floor up to its cap, and a time behind it refills nothing', () => {
  const bank = { n: SWING_CREDIT_BANK, at: 0 };
  let n = 0;
  for (let i = 0; i < 100; i++) if (takeSwingCredit(bank, i * 10)) n++;
  assert.equal(n, SWING_CREDIT_BANK + Math.floor((99 * 10) / 1000 / SWING_FLOOR_S), 'a second of blows earns its floor');
  const pair = { n: 0, at: 0 };
  assert.equal(drawSwingCredits(pair, 1000, 9, SWING_PAIR_FLOOR_S, HOME_SWING_BANK), Math.floor(1 / SWING_PAIR_FLOOR_S));
  const home = { n: 0, at: 10_000 };
  assert.equal(drawSwingCredits(home, 5_000, 5, SWING_PAIR_FLOOR_S, HOME_SWING_BANK), 0, 'a time behind refills nothing');
  assert.equal(home.at, 10_000, 'and leaves the bucket on its time');
  assert.equal(drawSwingCredits(home, 1e9, 99, SWING_PAIR_FLOOR_S, HOME_SWING_BANK), HOME_SWING_BANK, 'never past the cap');
  assert.equal(drawSwingCredits({ n: 3.5, at: 0 }, 0, 2.9), 2, 'whole credits, whole asks');
});

/** A relay room's stand-in, with the homes' asks it heard. */
function roomOf() {
  const asked = [];
  const env = {
    CHARACTERS: {
      idFromName: (n) => n,
      get: (n) => ({
        fetch: async (req) => {
          asked.push([n, await req.json()]);
          return new Response(JSON.stringify({ ok: true, applied: 1 }));
        },
      }),
    },
  };
  return { room: { env }, asked };
}

test("referee uses: a room gathers each realm character's credits, each with its target's level, and hands them to its home once, marked as the relay's and stamped with its time", async () => {
  const { room, asked } = roomOf();
  const a = { sub: 'acct-a', ci: CI, id: 'peer-a' };
  assert.equal(creditBlow(room, a, BLOW_KINDS.Melee, 123, 1000, 12), true);
  assert.equal(creditBlow(room, a, BLOW_KINDS.Shaft, 130, 1000, 40), true, 'another target draws the same bank');
  assert.equal(creditBlow(room, a, BLOW_KINDS.Melee, 123, 1000, 12), false, 'past the bank, whatever the target');
  assert.equal(creditBlow(room, a, BLOW_KINDS.Spell, null, 9000, 12), false, 'a spell earns nothing here');
  assert.equal(creditBlow(room, { sub: 'acct-x' }, BLOW_KINDS.Melee, 123, 1000, 12), false, 'a striker with no realm character');
  assert.equal(creditBlow({ env: {} }, a, BLOW_KINDS.Melee, 123, 1000, 12), false, 'a relay with no homes');
  assert.ok(room._refCredits.timer, `handed on within ${REFEREE_SEND_MS} ms`);
  clearTimeout(room._refCredits.timer);
  const before = Date.now();
  await flushCredits(room);
  assert.equal(asked.length, 1);
  const [ci, ask] = asked[0];
  assert.equal(ci, CI);
  const [ev] = ask.evs;
  assert.ok(ev.m >= before && ev.m <= Date.now(), 'sent at the relay time');
  assert.deepEqual(ask, {
    t: 'rel',
    evs: [{ ci: CI, k: 'use', u: { [SKILLS.LongBlade]: 1, [SKILLS.Archery]: 1, [SKILLS.CriticalStrike]: 2 }, r: 1, m: ev.m, c: [[SKILLS.LongBlade, 12], [SKILLS.Archery, 40]] }],
  });
  assert.ok(ask.evs.every(ownEventValid));
  await flushCredits(room);
  assert.equal(asked.length, 1, 'once');
  assert.deepEqual(creditUses([[-1, 3], [SKILLS.Axe, 3]]), { [SKILLS.CriticalStrike]: 2, [SKILLS.Axe]: 1 }, 'an unnamed weapon counts Critical Strike alone');
});

test("referee uses: a striker's bank refills at a pair's floor when its look holds a weapon in each hand or none, else at one weapon's", () => {
  const sword = { group: 'Weapons', templateIndex: 123, equipSlot: 19 };
  const dagger = { group: 'Weapons', templateIndex: 116, equipSlot: 21 };
  const kept = (/** @type {any[]} */ items) => {
    const { room } = roomOf();
    room._looks = new Map([['peer-a', { items }]]);
    const a = { sub: 'acct-a', ci: CI, id: 'peer-a' };
    let n = 0;
    for (let t = 0; t <= 10_000; t += 10) if (creditBlow(room, a, BLOW_KINDS.Melee, 123, t, 5)) n++;
    clearTimeout(room._refCredits.timer);
    return n;
  };
  const pair = SWING_CREDIT_BANK + Math.floor(10 / SWING_PAIR_FLOOR_S);
  assert.equal(kept([sword, dagger]), pair, 'a pair');
  assert.equal(kept([]), pair, 'the fists');
  assert.equal(kept([sword]), SWING_CREDIT_BANK + Math.floor(10 / SWING_FLOOR_S), 'one weapon');
  const shield = { group: 'Armor', templateIndex: 109, equipSlot: 21 };
  assert.equal(kept([sword, shield]), SWING_CREDIT_BANK + Math.floor(10 / SWING_FLOOR_S), 'a sword and a shield');
});

test("referee uses: a credit names the struck player's signed character level where the relay holds it, else its referee's; an arena bout's foe its own", () => {
  assert.equal(targetLevelOf({ cl: 33 }, 7), 33);
  assert.equal(targetLevelOf({}, 7), 7, 'no signed level: the Renown its referee fights it at');
  assert.equal(targetLevelOf(null, 'x'), 0);
  assert.equal(targetLevelOf({ cl: 0 }, 7.9), 7);
  const st = { ai: [{ id: 'a0', level: 18 }], f: [{ id: 'p0', lv: 4, cl: 21 }, { id: 'p1', lv: 9, cl: null }] };
  assert.equal(boutLevelOf(st, 'a0'), 18);
  assert.equal(boutLevelOf(st, 'p0'), 21);
  assert.equal(boutLevelOf(st, 'p1'), 9);
  assert.equal(boutLevelOf(st, 'zz'), 0);
});

test("referee uses: a duel's believed strike earns its striker's realm character, a miss as a hit, and a striker with none earns nothing", async () => {
  const M = SIEGE_UNITS_PER_M;
  const realNow = Date.now;
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  try {
    const r = fakeRoom('world:3,12', { now: () => clock });
    const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    r.env.GATE_SIGNING_KEY = Buffer.from(await subtle.exportKey('pkcs8', kp.privateKey)).toString('base64');
    const { room: stand, asked } = roomOf();
    r.env.CHARACTERS = stand.env.CHARACTERS;
    const P = (x) => ({ x: 1000 * M + x * M, y: 0, z: 1000 * M, yaw: 0, pitch: 0 });
    const look = (items = []) => ({ race: 'Nord', gender: 'male', faceIndex: 0, items });
    const sword = [{ templateIndex: 123, group: 'Weapons', equipSlot: 19, material: 9 }];
    const say = (ws, d) => r.raw(ws, JSON.stringify({ t: 'duel', data: d }));
    const a = r.connect();
    await r.hello(a, 'peer-0001', P(-2), { lv: 10, look: look(sword), rc: 1, ci: CI, wa: [16, 0] });
    const b = r.connect();
    await r.hello(b, 'peer-0002', P(2), { lv: 10, look: look() });
    const S = 'duel123456';
    await say(a, { to: 'peer-0002', s: S, k: 'ask' });
    await say(b, { to: 'peer-0001', s: S, k: 'yes' });
    await say(a, { to: 'peer-0002', s: S, k: 'start', c: [1000 * M, 0, 1000 * M] });
    clock += ROYAL_RING.countdownMs + 1;
    await say(a, { to: 'peer-0002', s: S, k: 'strike', n: 1, by: 'melee', p: [P(-2).x, 0, P(-2).z], d: 5, w: { t: 123, m: 9, c: 100 } });
    clock += 1000;
    await say(a, { to: 'peer-0002', s: S, k: 'strike', n: 2, by: 'melee', p: [P(-2).x, 0, P(-2).z], d: 0, w: { t: 123, m: 9, c: 100 } });
    clock += 300;
    await say(b, { to: 'peer-0001', s: S, k: 'strike', n: 1, by: 'melee', p: [P(2).x, 0, P(2).z], d: 5 });
    const c = r.room._refCredits;
    assert.ok(c, 'the strike was credited');
    clearTimeout(c.timer);
    await flushCredits(r.room);
    assert.deepEqual(
      asked.map(([ci, ask]) => [ci, ask.evs[0].u, ask.evs[0].c]),
      [[CI, { [SKILLS.LongBlade]: 2, [SKILLS.CriticalStrike]: 2 }, [[SKILLS.LongBlade, 10], [SKILLS.LongBlade, 10]]]],
      "the Dai-Katana its look holds, hit and miss, on its partner's level, and nothing for the fists of a striker with no realm character",
    );
  } finally {
    Date.now = realNow;
  }
});

test("referee uses: an arena blow of nothing in reach that names its weapon earns, as the page counts a swing that connects; a whiff and a blow out of reach earn nothing", async () => {
  const realNow = Date.now;
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  try {
    const step = (ms) => (clock += ms);
    const R = fakeRoom(arenaBoutRoom('00000000000000aa'), { now: () => clock });
    const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    R.env.GATE_SIGNING_KEY = Buffer.from(await subtle.exportKey('pkcs8', kp.privateKey)).toString('base64');
    R.env.CHARACTERS = roomOf().room.env.CHARACTERS;
    const C = ARENA_FLOOR_CENTRE;
    const here = { x: C[0] - 6, y: 0.3, z: C[2], yaw: 0, pitch: 0, mv: 0 };
    const p = R.connect();
    const word = (w) => R.raw(p, JSON.stringify({ t: 'arena', ...w }));
    await R.hello(p, 'fight-ceryn', here, { name: 'Ceryn', kind: 'linked', tokenSub: 'acct-ceryn', rc: 1, ci: CI });
    await word({ k: 'in', r: 'f', tier: 0, bout: 1, lv: 6, mh: 90, z: 'feedc0de00000001' });
    const total = callMs({ fighters: Array(2) }) + 300 + COUNT_MS + 600;
    for (let t = 0; t < total; t += ARENA_TICK_MS) {
      step(ARENA_TICK_MS);
      await R.fire();
    }
    const due = () => R.room._refCredits?.due.get(CI) ?? [];
    await word({ k: 'hit', i: 'a0', d: 0, r: 0, w: 116, m: 1, q: 1 });
    assert.equal(due().length, 0, 'out of reach across the sand');
    const blows = () => p.sent.filter((m) => m.t === 'arena' && m.k === 'blow').length;
    for (let t = 0; t < 6000 && !blows(); t += ARENA_TICK_MS) {
      step(ARENA_TICK_MS);
      await R.pose(p, here);
      await R.fire();
    }
    assert.ok(blows(), 'the Rogue came into reach');
    step(400);
    await R.pose(p, here);
    await word({ k: 'hit', i: 'a0', d: 0, r: 0, q: 2 });
    assert.equal(due().length, 0, 'a whiff names no weapon, and the page counts none');
    step(400);
    await R.pose(p, here);
    await word({ k: 'hit', i: 'a0', d: 0, r: 0, w: 116, m: 1, q: 3 });
    assert.deepEqual(due().map(([s]) => s), [blowSkillOf(BLOW_KINDS.Melee, 116)], 'a miss in reach, with its weapon');
    clearTimeout(R.room._refCredits.timer);
  } finally {
    Date.now = realNow;
  }
});

test("referee uses: a melee blow on the dragon counts the weapon in the lead hand of its striker's look, read from storage after a wake; a shaft counts Archery", async () => {
  const { room } = roomOf();
  const look = { items: [{ templateIndex: 123, group: 'Weapons', equipSlot: 19, material: 9 }, { templateIndex: 115, group: 'Weapons', equipSlot: 21, material: 0 }] };
  const stored = new Map([['look:peer-0001', look]]);
  room._looks = new Map();
  room.state = { storage: { get: async (k) => stored.get(k) } };
  const a = { id: 'peer-0001', ci: CI };
  assert.equal(await leadWeaponOf(room, a), 123, 'the lead hand, read from storage');
  assert.equal(room._looks.get('peer-0001'), look, 'and kept');
  assert.equal(await leadWeaponOf(room, { id: 'peer-0002' }), null, 'no look');
  room._looks.set('peer-0003', { items: [] });
  assert.equal(await leadWeaponOf(room, { id: 'peer-0003' }), -1, 'an empty hand');
  const now = 1_000_000;
  assert.equal(await creditDragonBlow(room, a, BLOW_KINDS.Melee, now, DRAGON_CHALLENGE_LEVEL), true);
  assert.equal(await creditDragonBlow(room, a, BLOW_KINDS.Shaft, now + 5000, DRAGON_CHALLENGE_LEVEL), true);
  clearTimeout(room._refCredits.timer);
  assert.deepEqual(room._refCredits.due.get(CI), [
    [SKILLS.LongBlade, DRAGON_CHALLENGE_LEVEL],
    [SWING_SKILLS.Archery, DRAGON_CHALLENGE_LEVEL],
  ]);
});

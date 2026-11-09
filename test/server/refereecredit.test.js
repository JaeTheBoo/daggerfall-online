// The skill uses the relay's referees count (server/src/refereeCredit.js, src/net/refereeUses.js): a believed blow
// earns its striker's realm character the weapon's skill and Critical Strike, through a bucket per target, and each
// room hands them to the homes once a REFEREE_SEND_MS.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { refereeUses, swingSkillOf, takeSwingCredit, SWING_SKILLS, WEAPON_SKILLS, SWING_CREDIT_BANK, SWING_FLOOR_S, CREDIT_TARGETS_MAX } from '../../src/net/refereeUses.js';
import { creditBlow, flushCredits, blowSkillOf, BLOW_KINDS, REFEREE_SEND_MS } from '../../server/src/refereeCredit.js';
import { weaponSkillUsed } from '../../src/characters/weapons.js';
import { SKILLS } from '../../src/systems/skills.js';
import { SIEGE_HIT, ROYAL_RING, SIEGE_UNITS_PER_M } from '../../src/net/siege/siegeRef.js';
import { ARENA_HIT } from '../../src/net/arena/arenaLaw.js';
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

test("referee uses: a striker's credits on one target bank two and come back one a SWING_FLOOR_S; each target keeps its own, the newest CREDIT_TARGETS_MAX", () => {
  const credits = new Map();
  const t0 = 50_000;
  assert.deepEqual(refereeUses(credits, 'b', SKILLS.LongBlade, t0), { [SKILLS.CriticalStrike]: 1, [SKILLS.LongBlade]: 1 });
  assert.ok(refereeUses(credits, 'b', SKILLS.LongBlade, t0));
  assert.equal(refereeUses(credits, 'b', SKILLS.LongBlade, t0), null, 'the bank of two, spent');
  assert.deepEqual(refereeUses(credits, 'c', null, t0), { [SKILLS.CriticalStrike]: 1 }, 'another target, its own; an unnamed weapon counts Critical Strike alone');
  assert.ok(refereeUses(credits, 'b', SKILLS.LongBlade, t0 + SWING_FLOOR_S * 1000 + 1), 'one back after SWING_FLOOR_S');
  for (let i = 0; i < CREDIT_TARGETS_MAX; i++) refereeUses(credits, `t${i}`, null, t0);
  assert.equal(credits.size, CREDIT_TARGETS_MAX);
  assert.equal(credits.has('b'), false, 'the target struck least lately is let go');
  const bank = { n: SWING_CREDIT_BANK, at: 0 };
  let n = 0;
  for (let i = 0; i < 100; i++) if (takeSwingCredit(bank, i * 10)) n++;
  assert.equal(n, SWING_CREDIT_BANK + Math.floor((99 * 10) / 1000 / SWING_FLOOR_S), 'a second of blows earns its floor');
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

test("referee uses: a room gathers each realm character's believed blows and hands them to its home once, marked as the relay's", async () => {
  const { room, asked } = roomOf();
  const a = { sub: 'acct-a', ci: CI };
  assert.equal(creditBlow(room, a, 'b', BLOW_KINDS.Melee, 123, 1000), true);
  assert.equal(creditBlow(room, a, 'b', BLOW_KINDS.Shaft, 130, 1000), true);
  assert.equal(creditBlow(room, a, 'b', BLOW_KINDS.Melee, 123, 1000), false, 'past the bank');
  assert.equal(creditBlow(room, a, 'c', BLOW_KINDS.Spell, null, 1000), false, 'a spell earns nothing here');
  assert.equal(creditBlow(room, { sub: 'acct-x' }, 'b', BLOW_KINDS.Melee, 123, 1000), false, 'a striker with no realm character');
  assert.equal(creditBlow({ env: {} }, a, 'b', BLOW_KINDS.Melee, 123, 1000), false, 'a relay with no homes');
  assert.ok(room._refCredits.timer, `handed on within ${REFEREE_SEND_MS} ms`);
  clearTimeout(room._refCredits.timer);
  await flushCredits(room);
  assert.equal(asked.length, 1);
  const [ci, ask] = asked[0];
  assert.equal(ci, CI);
  assert.deepEqual(ask, { t: 'rel', evs: [{ ci: CI, k: 'use', u: { [SKILLS.LongBlade]: 1, [SKILLS.Archery]: 1, [SKILLS.CriticalStrike]: 2 }, r: 1 }] });
  assert.ok(ask.evs.every(ownEventValid));
  await flushCredits(room);
  assert.equal(asked.length, 1, 'once');
});

test("referee uses: a duel's believed strike earns its striker's realm character, and a striker with none earns nothing", async () => {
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
    clock += 300;
    await say(b, { to: 'peer-0001', s: S, k: 'strike', n: 1, by: 'melee', p: [P(2).x, 0, P(2).z], d: 5 });
    const c = r.room._refCredits;
    assert.ok(c, 'the strike was credited');
    clearTimeout(c.timer);
    await flushCredits(r.room);
    assert.deepEqual(
      asked.map(([ci, ask]) => [ci, ask.evs[0].u]),
      [[CI, { [SKILLS.LongBlade]: 1, [SKILLS.CriticalStrike]: 1 }]],
      'the Dai-Katana its look holds, and nothing for the fists of a striker with no realm character',
    );
  } finally {
    Date.now = realNow;
  }
});

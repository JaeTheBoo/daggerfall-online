// The red team's rows for the four fights BOSS_BLOWS does not move (tools/redteam.mjs): the sea serpent, the Spire's
// Elite Breach, a revolt's Rebel Captain and a Delve's pieces. Each still lands the page's own damage number, under
// every setting; each row stands its fight over the real Room with BOSS_BLOWS=server, has a page claim a large number,
// and says what landed, beside the same fight with the setting unset. They are expected to succeed until moved.
import { fakeRooms, fakeRoom } from '../../test/fakeRoom.mjs';
import { egGive8 } from '../../test/egGive8.mjs';
import { Room } from '../../server/src/index.js';
import {
  PIXEL_UNITS,
  cellRoomOfWire,
  serpentFightId,
  SOCIAL_ROOM,
  EG_KEY,
  SERPENT_DMG_WIRE_MAX,
  SIEGE_DMG_WIRE_MAX,
  DELVE_HIT_MAX,
} from '../../src/net/wire.js';
import {
  serpentTimes,
  serpentSiteKey,
  SERPENT_BRAIN_V,
  SERPENT_NATIVE_PER_M,
} from '../../src/net/serpent/serpentLaw.js';
import { SERPENT_TICK_MS, ZONES } from '../../src/net/serpent/serpentBrain.js';
import { egRoomKey, egHallOf, egSpecForget, EG_SEALED_MS, EG_GATHER_MS } from '../../src/net/eliteGates/egLaw.js';
import { mintEgOrder, mintSiegeOrder } from '../../src/net/identityToken.js';
import { realmToDungeon } from '../../src/net/superDungeon/sdBrain.js';
import { siegeRoomKey, SIEGE_UNITS_PER_M, siegeNpcAt, siegeBlowMax } from '../../src/net/siege/siegeRef.js';
import { DELVE_KIND_NAMES, DP, HOLD_GATHER_MS, springSpots, delvePlanHash } from '../../src/net/delve/delveLaw.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { cheatRow } from './redGoods.mjs';

const { subtle } = globalThis.crypto;
const BLOWS = 5;

/** `fn` with the console quiet (the Room's lines) and the clock put back after. */
async function quietly(/** @type {() => Promise<any>} */ fn) {
  const keep = { info: console.info, warn: console.warn, log: console.log, now: Date.now };
  console.info = console.warn = console.log = () => {};
  try {
    return await fn();
  } finally {
    Object.assign(console, { info: keep.info, warn: keep.warn, log: keep.log });
    Date.now = keep.now;
  }
}
/** BOSS_BLOWS as the room's var: `server`, or unset (null). */
const varsOf = (/** @type {string | null} */ mode) => (mode ? { BOSS_BLOWS: mode } : {});
/** A claim an honest page might send, to show the room lands the number it is told, not a roll of its own. */
const SMALL = 10;
/**
 * A fight's runs: the large claim with the setting at `server` and unset, and a small one at `server`. The row, or a
 * gap when any could not be stood.
 */
async function bothWays(
  /** @type {(mode: string | null, claim: number | null) => Promise<any>} */ stand,
  /** @type {(got: any) => string} */ said,
  /** @type {string} */ what,
) {
  const server = await quietly(() => stand('server', null));
  const unset = await quietly(() => stand(null, null));
  const small = await quietly(() => stand('server', SMALL));
  const gap = server.gap ?? unset.gap ?? small.gap;
  if (gap) return { verdict: 'gap', kept: '-', note: `${what} not stood: ${gap}` };
  const kept = server.landed > 0 ? `${said(server)} (BOSS_BLOWS=server)` : '';
  const told = `a page claiming ${SMALL} a blow landed ${Math.round(small.landed)} of ${small.claimed}`;
  return cheatRow(kept, {
    note: `BOSS_BLOWS=server: ${said(server)}; unset: ${said(unset)}; ${told}${server.note ? `; ${server.note}` : ''}`,
  });
}

// ---------------------------------------------------------------- the sea serpent (serpent1_relay.test.js's waters)
const SP_DAY = 363;
const SX = (205 + 0.5) * PIXEL_UNITS,
  SZ = (499 - 214 + 0.5) * PIXEL_UNITS;
const spAt = (/** @type {number} */ mx, /** @type {number} */ mz) => ({
  x: SX + mx * SERPENT_NATIVE_PER_M,
  y: 0,
  z: SZ + mz * SERPENT_NATIVE_PER_M,
  yaw: 0,
  pitch: 0,
});
/**
 * A crew aboard a ship at 150 m from the site: its guns' blows each claim the wire's most on the serpent's body, a
 * second apart, the serpent held cruising about its waters' heart (as serpent1_relay.test.js holds it) so each is in reach.
 */
async function serpentStood(/** @type {string | null} */ mode, /** @type {number | null} */ claim) {
  const d = claim ?? SERPENT_DMG_WIRE_MAX;
  let clock = serpentTimes(SP_DAY).riseAt + 20_000;
  Date.now = () => clock;
  const r = /** @type {any} */ (fakeRooms({ now: () => clock, vars: varsOf(mode) }).room(cellRoomOfWire(SX, SZ)));
  const say = (/** @type {any} */ ws, /** @type {any} */ o) => r.raw(ws, JSON.stringify({ t: 'serpent', ...o }));
  const pass = async (/** @type {number} */ ms) => {
    for (let t = 0; t < ms; t += SERPENT_TICK_MS) {
      clock += SERPENT_TICK_MS;
      if (r.alarm.at != null && clock >= r.alarm.at) await r.fire();
    }
  };
  const a = r.connect();
  await r.hello(a, 'peer-0001', spAt(150, 0));
  await say(a, { k: 'in', d: SP_DAY, bv: SERPENT_BRAIN_V, lv: 20, hl: 4, sx: SX, sz: SZ });
  const f = r.room._serpents?.get(serpentFightId(SP_DAY, serpentSiteKey(SX, SZ)));
  if (!f) return { gap: 'no fight stood at the site' };
  f.nextAt = Infinity;
  const hp0 = f.hp;
  for (let i = 0; i < BLOWS; i++) {
    await pass(1000);
    f.legs = [{ k: 1, at: clock - 30_000, x: -60, z: 0, yw: 0, v: 11, r: 60, sd: 1, j: 1 }];
    f.modes = [{ at: clock - 30_000, m: 1 }];
    f.nextAt = Infinity;
    await say(a, { k: 'hit', d, z: ZONES.body });
  }
  const p = f.players['acct-peer-0001'];
  return { landed: p?.dealt ?? 0, claimed: BLOWS * d, hp: hp0, clipped: p?.clipped ?? 0 };
}

// ---------------------------------------------------------------- the Spire's Elite Breach (egdur_relay.test.js's rig)
const EG_T0 = 1_800_000_000_000;
const EG_B = '0123456789abcdef';
const EG_SITE = { px: 300, py: 200, x: 1000, y: 0, z: 2000, yaw: 0 };
const egAt = (/** @type {number} */ sx, /** @type {number} */ z) => {
  const [x, y, dz] = realmToDungeon(sx, 0, z);
  return { x, y, z: dz, yaw: 0, pitch: 0 };
};
/** A breach opened by its one member and walked into Hall 1's trial; then blows each claiming 50,000 on the adds. */
async function breachStood(/** @type {string | null} */ mode, /** @type {number | null} */ claim) {
  const d = claim ?? 50_000;
  let clock = EG_T0;
  Date.now = () => clock;
  try {
    const W = fakeRooms({ now: () => clock, vars: varsOf(mode) });
    const hub = /** @type {any} */ (W.room(SOCIAL_ROOM));
    const mac = hub.connect();
    await hub.hello(mac, 'peer-mac', null, {
      name: 'Mac',
      acct: 'acct-mac',
      asecret: 'secret-of-acct-mac',
      kind: 'linked',
    });
    const order = await mintEgOrder(
      { o: 'egopen', s: 'acct-mac', eb: EG_B, ez: 'z'.repeat(20) },
      (await hub.signer()).privateKey,
      { subtle, nowS: Math.floor(clock / 1000) },
    );
    await hub.raw(mac, JSON.stringify({ t: 'eg', k: 'open', z: order, site: EG_SITE }));
    const eg = /** @type {any} */ (W.room(egRoomKey(EG_B)));
    const held = () => eg.room._eg ?? eg.store.get(EG_KEY);
    if (!held()) return { gap: 'the hub opened no breach' };
    const beat = async (/** @type {number} */ ms) => {
      const end = clock + ms;
      while (eg.alarm.at != null && eg.alarm.at <= end) {
        clock = Math.max(clock, eg.alarm.at);
        await eg.fire();
      }
      clock = end;
    };
    // its first circle given at law 8, as the relay tests that walk a member in stand it
    egGive8(eg.store.get(EG_KEY).seed, [1]);
    const spec = egHallOf(eg.store.get(EG_KEY).seed, 1);
    clock += EG_SEALED_MS;
    await beat(1000);
    const ws = eg.connect();
    await eg.hello(ws, 'peer-mac', egAt(spec.x0 + spec.arrive.x, spec.arrive.z), {
      kind: 'linked',
      tokenSub: 'acct-mac',
      charLevel: 20,
    });
    const admit = await mintEgOrder(
      { o: 'egadmit', s: 'acct-mac', eb: EG_B, ez: 'a'.repeat(20) },
      (await eg.signer()).privateKey,
      { subtle, nowS: Math.floor(clock / 1000) },
    );
    await eg.raw(ws, JSON.stringify({ t: 'eg', k: 'in', z: admit, lv: 20, bv: 2 }));
    await eg.pose(ws, egAt(spec.x0 + spec.arrive.x, spec.arrive.z));
    await beat(EG_GATHER_MS + 1000);
    if (held()?.sg !== 'trial') return { gap: `the hall did not wake (stage ${held()?.sg})` };
    let landed = 0,
      q = 1,
      sent = 0;
    for (let i = 0; i < BLOWS; i++) {
      const live = held().F.bodies.filter((/** @type {any} */ t) => t.hp > 0 && !(t.fl & (2 | 16 | 128)));
      const tgt = live.find((/** @type {any} */ t) => t.role === 1) ?? live[0];
      if (!tgt) break;
      const yw = tgt.yaw ?? 0;
      await eg.pose(ws, egAt(spec.x0 + tgt.x - Math.sin(yw) * 1.5, tgt.z - Math.cos(yw) * 1.5));
      const was = tgt.hp;
      await eg.raw(ws, JSON.stringify({ t: 'eg', k: 'hit', i: tgt.i, q: q++, d, r: HIT_KINDS.Shaft }));
      sent++;
      landed += was - Math.max(0, tgt.hp);
      await beat(250);
    }
    return { landed, claimed: sent * d, sent };
  } finally {
    egSpecForget();
  }
}

// ---------------------------------------------------------------- a revolt's Rebel Captain (seat2b_guards_relay.test.js's battle)
const SG_SK = 5024,
  SG_SW = 20,
  SG_SB = 1_800_000_000,
  SG_T = SG_SB * 1000;
const SM = SIEGE_UNITS_PER_M;
const sgAt = (/** @type {number} */ x, z = 0) => ({ x: x * SM, y: 0, z: z * SM, yaw: 0, pitch: 0 });
const SG_FIELD = [
  [0, 40],
  [40, 0],
  [-40, 0],
  [0, -20],
  [0, -40],
  [0, 80],
  [0, -60],
].map(([x, z]) => [x * SM, z * SM]);
const SG_LOOK = {
  race: 'Nord',
  gender: 'male',
  faceIndex: 0,
  items: [{ templateIndex: 123, group: 'Weapons', equipSlot: 19, material: 9 }],
};
/** The holder's defender on a revolt's pass, a metre from the Captain, its Daedric blade's blows each claiming the wire's most. */
async function captainStood(/** @type {string | null} */ mode, /** @type {number | null} */ claim) {
  const dmg = claim ?? SIEGE_DMG_WIRE_MAX;
  let clock = SG_T - 5 * 60_000;
  Date.now = () => clock;
  const r = /** @type {any} */ (fakeRoom(siegeRoomKey(SG_SK, SG_SW), { now: () => clock, vars: varsOf(mode) }));
  const kp = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  r.env.GATE_SIGNING_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString(
    'base64',
  );
  const say = (/** @type {any} */ ws, /** @type {any} */ o) => r.raw(ws, JSON.stringify({ t: 'siege', ...o }));
  const sp = await mintSiegeOrder(
    {
      s: 'acct-peer-0002',
      sk: SG_SK,
      sw: SG_SW,
      sd: 'defend',
      st: 'crown',
      sn: 'revolt',
      sb: SG_SB,
      se: SG_SB + 7200,
      sf: SG_FIELD,
    },
    (await r.signer()).privateKey,
    { subtle, nowS: Math.floor(clock / 1000) },
  );
  clock += 100;
  const d = r.connect();
  await r.hello(d, 'peer-0002', sgAt(0), { lv: 10, look: SG_LOOK, sp });
  await say(d, { k: 'in' });
  const b = r.room._siege?.battle;
  if (b?.kind !== 'revolt' || !b.npcs?.length) return { gap: `no revolt stood (${b?.kind ?? 'no battle'})` };
  while (r.alarm.at != null && r.alarm.at <= SG_T + 1000) {
    clock = Math.max(clock, r.alarm.at);
    r.alarm.at = null;
    await r.fire();
  }
  clock = Math.max(clock, SG_T + 1000);
  const cap = b.npcs[0],
    hp0 = cap.hp;
  const me = r.room._siege.fighters[d.att.sub];
  let sent = 0;
  for (let i = 0; i < BLOWS && !cap.down; i++) {
    clock += 300;
    const [cx, cz] = siegeNpcAt(cap, clock);
    me.pose = sgAt(cx / SM, cz / SM + 1);
    await say(d, { k: 'blow', to: cap.id, w: 123, m: 9, d: dmg, r: 0 });
    sent++;
  }
  return {
    landed: hp0 - cap.hp,
    claimed: sent * dmg,
    hp: hp0,
    down: !!cap.down,
    sent,
    note: `the referee's clip for a Daedric template 123 is ${siegeBlowMax(123, 9)} a blow`,
  };
}

// ---------------------------------------------------------------- a Delve's pieces (dlv3_relay.test.js's Wellsprings)
const DV_KEY = 'dungeon:m7';
const WS = { i: 3, kind: 'wellsprings', x: 10, y: 0, z: 150, r: 4, vault: [13.4, 0, 150] };
const DV_PLAN = {
  t: 'dv',
  k: 'pl',
  h: delvePlanHash([{ ...WS, tier: 'regular' }]),
  e: 0,
  s: [[WS.i, DELVE_KIND_NAMES.indexOf(WS.kind) + 1, WS.x, WS.y, WS.z, WS.r, ...WS.vault]],
};
/**
 * The owner wakes a Wellsprings and, standing at each source in turn, strikes it once claiming the wire's most. The hub's
 * word on the party is stood in for (the owner alone, always of it) and put back after.
 */
async function delveStood(/** @type {string | null} */ mode, /** @type {number | null} */ claim) {
  const d = claim ?? DELVE_HIT_MAX;
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  const proto = /** @type {any} */ (Room.prototype);
  const kin = proto._instanceKinOf;
  proto._instanceKinOf = async () => true;
  try {
    const r = /** @type {any} */ (fakeRooms({ now: () => clock, vars: varsOf(mode) }).room(DV_KEY));
    const say = (/** @type {any} */ ws, /** @type {any} */ o) => r.raw(ws, JSON.stringify(o));
    const stand = (/** @type {any} */ ws, /** @type {number[]} */ [x, y, z]) =>
      r.pose(ws, { x, y, z, yaw: 0, pitch: 0 });
    const word = (/** @type {any} */ o = {}) => ({
      t: 'dv',
      k: 'w',
      h: DV_PLAN.h,
      i: WS.i,
      lv: 10,
      o: 0,
      kw: 0,
      kn: 0,
      wc: 0,
      cf: 0,
      st: -1,
      hb: 0,
      iw: 1,
      ...o,
    });
    const seen = (/** @type {any} */ ws) =>
      ws.sent.filter((/** @type {any} */ m) => m.t === 'dv' && m.k === 'dl' && m.i === WS.i).at(-1);
    const A = r.connect();
    await r.hello(A, 'id-A', null, { name: 'A', kind: 'linked', tokenSub: 'acct-A', charLevel: 10 });
    await stand(A, [WS.x, 0, WS.z]);
    await say(A, DV_PLAN);
    await say(A, word({ o: 1 }));
    clock += HOLD_GATHER_MS;
    await say(A, word({ o: 1 }));
    if (seen(A)?.p !== DP.spring) return { gap: `the Wellsprings did not wake (phase ${seen(A)?.p})` };
    const hp0 = [...seen(A).h];
    const spots = springSpots({ ...WS, tier: 'regular' }, hp0.length);
    for (let j = 0; j < hp0.length; j++) {
      clock += 1000;
      await stand(A, spots[j]);
      await say(A, { t: 'dv', k: 'x', h: DV_PLAN.h, i: WS.i, j, d, r: HIT_KINDS.Melee, q: j + 1 });
    }
    const hp1 = seen(A).h ?? [];
    const landed = hp0.reduce((n, h, j) => n + h - Math.max(0, hp1[j] ?? h), 0);
    const felled = hp0.filter((h, j) => (hp1[j] ?? h) <= 0).length;
    return { landed, claimed: hp0.length * d, hp: hp0.reduce((n, h) => n + h, 0), felled, pieces: hp0.length };
  } finally {
    proto._instanceKinOf = kin;
  }
}

/** One row a fight that is not moved: each page claims a large number under BOSS_BLOWS=server and reads what landed. */
export const UNMOVED_CHEATS = [
  {
    id: 'serpent-page-number',
    slice: 'raid',
    what: "the sea serpent is not moved to the game server: its blows still take the page's number under every setting, capped only by the cell's purse. A crew's guns claim 5,000 a volley, five volleys, under BOSS_BLOWS=server; the cheat is expected to succeed",
    run: () =>
      bothWays(
        serpentStood,
        (g) =>
          `${Math.round(g.landed)} of a ${g.claimed} claim landed on the serpent (of its ${Math.round(g.hp)} health; ${Math.round(g.clipped)} clipped by the purse)`,
        'the serpent',
      ),
  },
  {
    id: 'spire-page-number',
    slice: 'raid',
    what: "the Spire's Elite Breach is not moved to the game server: its blows still take the page's number under every setting, capped only by the room's purse. A member's shafts claim 50,000 each at Hall 1's adds under BOSS_BLOWS=server; the cheat is expected to succeed",
    run: () =>
      bothWays(
        breachStood,
        (g) => `${Math.round(g.landed)} of a ${g.claimed} claim landed on the breach's foes (${g.sent} blows)`,
        'the breach',
      ),
  },
  {
    id: 'siege-captain-page-number',
    slice: 'raid',
    what: "a siege's Rebel Captain is not moved to the game server: blows on him still take the page's number under every setting, capped only by the referee's weapon clip. A defender's blade claims 10,000 a blow under BOSS_BLOWS=server; the cheat is expected to succeed",
    run: () =>
      bothWays(
        captainStood,
        (g) =>
          `${g.landed} of a ${g.claimed} claim landed on the Captain (of his ${g.hp} health, ${g.sent} blows${g.down ? ', felled' : ''})`,
        'the revolt',
      ),
  },
  {
    id: 'delve-piece-page-number',
    slice: 'raid',
    what: "a Delve's pieces are not moved to the game server: a blow on one still takes the page's number under every setting, capped only by the room's purse. The owner strikes each Wellsprings source once claiming 100,000 under BOSS_BLOWS=server; the cheat is expected to succeed",
    run: () =>
      bothWays(
        delveStood,
        (g) =>
          `${g.landed} of a ${g.claimed} claim landed on the Wellsprings (one blow a source, ${g.felled} of ${g.pieces} felled, ${g.hp} health in all)`,
        'the Delve',
      ),
  },
];

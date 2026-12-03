// The red team's eighth round, B (tools/lib/redEight.mjs): the boss fights under BOSS_BLOWS=server. The terms a page
// now names on a big boss (a bow's technique and press, the piece in hand, the body's wound share), a record older than
// the blow (the home read again, a piece gone since, a magicka bottle), the Spire's Vestiges, and for the four fights the
// game server took over last (a Delve's pieces, a revolt's Captain, the serpent's hand blows, the Spire) the set the
// raid's four were given (redRaid.mjs). Each stands its fight over the real relay Room with its game server in this process.
import { Room } from '../../server/src/index.js';
import { fakeRooms, fakeRoom } from '../../test/fakeRoom.mjs';
import { egGive8 } from '../../test/egGive8.mjs';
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
import { EG_ECHO_Q, EG_V_BY_KEY, egVOf } from '../../src/net/eliteGates/egVestige.js';
import { mintEgOrder, mintSiegeOrder } from '../../src/net/identityToken.js';
import { realmToDungeon } from '../../src/net/superDungeon/sdBrain.js';
import { siegeRoomKey, SIEGE_UNITS_PER_M, siegeNpcAt, SIEGE_HIT } from '../../src/net/siege/siegeRef.js';
import { DELVE_KIND_NAMES, DP, HOLD_GATHER_MS, springSpots, delvePlanHash } from '../../src/net/delve/delveLaw.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { createBossBlows, bowOf } from '../../game-server/src/bossBlows.js';
import { shotTechnique } from '../../game-server/src/shots.js';
import { BOSS_REC_FRESH_MS } from '../../server/src/bossDoor.js';
import { BOSS_KINDS } from '../../src/net/bossBlowLaw.js';
import { spellKey } from '../../src/net/gsWire.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { characterSave } from './playStage.mjs';
import { SPELL } from './playKinds.mjs';
import { cheatRow, honestRow } from './redGoods.mjs';
import {
  quietly,
  bridged,
  fill,
  gate,
  bothWays,
  firstSpell,
  dieOf,
  CI,
  REV,
  UNHELD_KEY,
  KIND_BLOW,
} from './redRaid.mjs';

const { subtle } = globalThis.crypto;
const varsOf = (/** @type {string | null} */ mode) => (mode ? { BOSS_BLOWS: mode } : {});
const sum = (/** @type {number[]} */ xs) => xs.reduce((a, b) => a + b, 0);
/** A Daedric Claymore: a piece no record of these rows holds. */
const CLAYMORE = [WEAPONS.Claymore, 9];
const vId = (/** @type {string} */ key) => /** @type {any} */ (EG_V_BY_KEY)[key].id;

// ---------------------------------------------------------------- a Delve's Wellsprings (delveblows.test.js's rig)
const DV_KEY = 'dungeon:m7';
const WS = { i: 3, kind: 'wellsprings', x: 10, y: 0, z: 150, r: 4, vault: [13.4, 0, 150] };
const DV_PLAN = {
  t: 'dv',
  k: 'pl',
  h: delvePlanHash([{ ...WS, tier: 'regular' }]),
  e: 0,
  s: [[WS.i, DELVE_KIND_NAMES.indexOf(WS.kind) + 1, WS.x, WS.y, WS.z, WS.r, ...WS.vault]],
};
/** The Wellsprings woken by its owner, the record's character; blows on its standing sources in turn. */
async function delve(/** @type {string} */ arena2, /** @type {string | null} */ mode, /** @type {any} */ o0 = {}) {
  const o = fill(o0);
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  /** @type {any} */ (Room.prototype)._instanceKinOf = async () => true;
  const r = /** @type {any} */ (fakeRooms({ now: () => clock, vars: varsOf(mode) }).room(DV_KEY));
  const b = await bridged(arena2, r.env, o);
  const say = (/** @type {any} */ ws, /** @type {any} */ m) => r.raw(ws, JSON.stringify(m));
  const stand = (/** @type {any} */ ws, /** @type {number[]} */ [x, y, z]) => r.pose(ws, { x, y, z, yaw: 0, pitch: 0 });
  const word = (/** @type {any} */ x = {}) => ({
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
    ...x,
  });
  const A = r.connect();
  const seen = () => A.sent.filter((/** @type {any} */ m) => m.t === 'dv' && m.k === 'dl' && m.i === WS.i).at(-1);
  await r.hello(A, 'id-A', null, {
    name: 'A',
    kind: 'linked',
    tokenSub: 'acct-A',
    charLevel: o.cl ?? o.level,
    ci: b.ci,
    rc: 1,
  });
  await stand(A, [WS.x, 0, WS.z]);
  await say(A, DV_PLAN);
  await say(A, word({ o: 1 }));
  clock += HOLD_GATHER_MS;
  await say(A, word({ o: 1 }));
  if (seen()?.p !== DP.spring) return null;
  const spots = springSpots({ ...WS, tier: 'regular' }, seen().h.length);
  let q = 1;
  /** `n` blows from socket `ws`, each on the next standing source: what the sources took. */
  const hits = async (
    /** @type {any} */ ws,
    /** @type {number} */ n,
    /** @type {number} */ k,
    /** @type {number} */ d,
    /** @type {number} */ gap,
    /** @type {(i: number) => any} */ extra,
  ) => {
    let got = 0;
    for (let i = 0; i < n; i++) {
      clock += gap;
      const h0 = [...(seen()?.h ?? [])];
      const j = [...h0.keys()].map((x) => (x + i) % h0.length).find((x) => h0[x] > 0);
      if (j == null) break;
      // `far`: sixty metres off the ward's middle, out of reach of every source
      await stand(ws, o.far ? [WS.x, 0, WS.z + 60] : spots[j]);
      await say(ws, { t: 'dv', k: 'x', h: DV_PLAN.h, i: WS.i, j, d, r: k, q: q++ & 0x7fffffff, ...extra(i) });
      got += h0[j] - Math.max(0, seen()?.h?.[j] ?? h0[j]);
    }
    return got;
  };
  return {
    ...b,
    tag: 'delve',
    cap: DELVE_HIT_MAX,
    now: () => clock,
    tick: (/** @type {number} */ ms) => (clock += ms),
    strike: (
      /** @type {number} */ n,
      /** @type {number} */ k,
      /** @type {number} */ d,
      /** @type {number} */ gap,
      extra = (/** @type {number} */ _i) => ({}),
    ) => hits(A, n, k, d, gap, extra),
    async stranger() {
      const s = r.connect();
      await r.hello(s, 'id-Z', null, { name: 'Z', kind: 'linked', tokenSub: 'acct-Z', charLevel: 10 });
      const n = b.asked.length;
      const got = await hits(s, 1, HIT_KINDS.Melee, DELVE_HIT_MAX, 2500, () => ({}));
      return { asked: b.asked.length - n, landed: got };
    },
  };
}

// ---------------------------------------------------------------- a revolt's Rebel Captain (siegeblows.test.js's rig)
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
const SG_BLADE = [123, 9];
const SG_LOOK = {
  race: 'Nord',
  gender: 'male',
  faceIndex: 0,
  items: [{ templateIndex: SG_BLADE[0], group: 'Weapons', equipSlot: 19, material: SG_BLADE[1] }],
};
/** The holder's defender on a revolt's pass, a metre from the Captain, its record wearing the blade its look shows. */
async function siege(/** @type {string} */ arena2, /** @type {string | null} */ mode, /** @type {any} */ o0 = {}) {
  const o = fill(o0);
  let clock = SG_T - 5 * 60_000;
  Date.now = () => clock;
  const r = /** @type {any} */ (fakeRoom(siegeRoomKey(SG_SK, SG_SW), { now: () => clock, vars: varsOf(mode) }));
  const kp = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  r.env.GATE_SIGNING_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString(
    'base64',
  );
  const b = await bridged(arena2, r.env, {
    ...o,
    kit: { worn: [createWeapon(SG_BLADE[0], SG_BLADE[1], () => 0.5)], ...(o.kit ?? {}) },
  });
  const say = (/** @type {any} */ ws, /** @type {any} */ m) => r.raw(ws, JSON.stringify({ t: 'siege', ...m }));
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
  // the siege hello's `lv` is the token's Renown, not a level: a forged level has no word on this wire
  await r.hello(d, 'peer-0002', sgAt(0), { lv: 10, look: SG_LOOK, sp, ci: b.ci, rc: 1 });
  await say(d, { k: 'in' });
  const bt = r.room._siege?.battle;
  if (bt?.kind !== 'revolt' || !bt.npcs?.length) return null;
  while (r.alarm.at != null && r.alarm.at <= SG_T + 1000) {
    clock = Math.max(clock, r.alarm.at);
    r.alarm.at = null;
    await r.fire();
  }
  clock = Math.max(clock, SG_T + 1000);
  const cap = bt.npcs[0];
  const me = r.room._siege.fighters[d.att.sub];
  /** One blow or cast from `ws` at the Captain from `off` metres: what he took. */
  const one = async (
    /** @type {any} */ ws,
    /** @type {any} */ who,
    /** @type {number} */ k,
    /** @type {number} */ dmg,
    /** @type {any} */ x,
  ) => {
    const was = cap.hp;
    const [cx, cz] = siegeNpcAt(cap, clock);
    if (who) who.pose = sgAt(cx / SM, cz / SM + (o.far ? (k === SIEGE_HIT.Spell ? 80 : 9) : 1));
    await say(
      ws,
      k === SIEGE_HIT.Spell
        ? { k: 'cast', to: cap.id, d: Math.max(1, dmg), ...x }
        : { k: 'blow', to: cap.id, w: SG_BLADE[0], m: SG_BLADE[1], d: dmg, r: k, ...x },
    );
    return was - cap.hp;
  };
  return {
    ...b,
    tag: 'siege',
    cap: SIEGE_DMG_WIRE_MAX,
    captain: cap,
    now: () => clock,
    tick: (/** @type {number} */ ms) => (clock += ms),
    async strike(
      /** @type {number} */ n,
      /** @type {number} */ k,
      /** @type {number} */ dmg,
      /** @type {number} */ gap,
      extra = (/** @type {number} */ _i) => ({}),
    ) {
      let got = 0;
      for (let i = 0; i < n && !cap.down; i++) {
        clock += gap;
        got += await one(d, me, k, dmg, extra(i));
      }
      return got;
    },
    async stranger() {
      const s = r.connect();
      await r.hello(s, 'peer-0003', sgAt(0), { lv: 10, look: SG_LOOK });
      const n = b.asked.length;
      clock += 2500;
      const got = await one(s, null, SIEGE_HIT.Melee, SIEGE_DMG_WIRE_MAX, {});
      return { asked: b.asked.length - n, landed: got };
    },
  };
}

// ---------------------------------------------------------------- the sea serpent's hand blows (serpentblows.test.js's rig)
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
/** A hand in the sea 150 m off the serpent's heart beside a ship whose share is her health; the serpent held cruising. */
async function serpent(/** @type {string} */ arena2, /** @type {string | null} */ mode, /** @type {any} */ o0 = {}) {
  const o = fill({ kind: 'ranger', ...o0 });
  let clock = serpentTimes(SP_DAY).riseAt + 20_000;
  Date.now = () => clock;
  const r = /** @type {any} */ (fakeRooms({ now: () => clock, vars: varsOf(mode) }).room(cellRoomOfWire(SX, SZ)));
  const b = await bridged(arena2, r.env, o);
  const say = (/** @type {any} */ ws, /** @type {any} */ m) => r.raw(ws, JSON.stringify({ t: 'serpent', ...m }));
  const ship = r.connect();
  await r.hello(ship, 'peer-0002', spAt(150, 10));
  await say(ship, { k: 'in', d: SP_DAY, bv: SERPENT_BRAIN_V, lv: 20, hl: 4, sx: SX, sz: SZ });
  const a = r.connect();
  await r.hello(a, 'peer-0001', spAt(150, 0), { ci: b.ci, rc: 1 });
  await say(a, { k: 'in', d: SP_DAY, bv: SERPENT_BRAIN_V, lv: o.cl ?? o.level, hl: -1, sx: SX, sz: SZ });
  const f = r.room._serpents?.get(serpentFightId(SP_DAY, serpentSiteKey(SX, SZ)));
  if (!f) return null;
  if (o.far) await r.pose(a, spAt(400, 0));
  /** One hand's word from `ws` after `gap` ms, the serpent held about her heart. */
  const one = async (
    /** @type {any} */ ws,
    /** @type {number} */ k,
    /** @type {number} */ d,
    /** @type {number} */ gap,
    /** @type {any} */ x,
  ) => {
    // the room's beat at its own tick, and a gap under one tick taken whole (a burst's blows are that close)
    for (let t = 0; t < gap; t += SERPENT_TICK_MS) {
      clock += Math.min(SERPENT_TICK_MS, gap);
      if (r.alarm.at != null && clock >= r.alarm.at) await r.fire();
    }
    f.legs = [{ k: 1, at: clock - 30_000, x: -60, z: 0, yw: 0, v: 11, r: 60, sd: 1, j: 1 }];
    f.modes = [{ at: clock - 30_000, m: 1 }];
    f.nextAt = Infinity;
    f.shieldUntil = 0;
    await say(ws, { k: 'hit', z: ZONES.body, r: 1, h: k === HIT_KINDS.Spell ? 2 : 1, d, ...x });
  };
  const dealt = (/** @type {string} */ id) => f.players[id]?.dealt ?? 0;
  return {
    ...b,
    tag: 'serpent',
    cap: SERPENT_DMG_WIRE_MAX,
    now: () => clock,
    tick: (/** @type {number} */ ms) => (clock += ms),
    async strike(
      /** @type {number} */ n,
      /** @type {number} */ k,
      /** @type {number} */ d,
      /** @type {number} */ gap,
      extra = (/** @type {number} */ _i) => ({}),
    ) {
      const was = dealt('acct-peer-0001');
      for (let i = 0; i < n; i++) await one(a, k, d, gap, extra(i));
      return dealt('acct-peer-0001') - was;
    },
    async stranger() {
      const n = b.asked.length;
      const was = dealt('acct-peer-0002');
      await one(ship, HIT_KINDS.Shaft, SERPENT_DMG_WIRE_MAX, 2500, {});
      return { asked: b.asked.length - n, landed: dealt('acct-peer-0002') - was };
    },
  };
}

// ---------------------------------------------------------------- the Spire's Elite Breach (egblows.test.js's rig)
const EG_T0 = 1_800_000_000_000;
const EG_B = '0123456789abcdef';
const EG_SITE = { px: 300, py: 200, x: 1000, y: 0, z: 2000, yaw: 0 };
const egAt = (/** @type {number} */ sx, /** @type {number} */ z) => {
  const [x, y, dz] = realmToDungeon(sx, 0, z);
  return { x, y, z: dz, yaw: 0, pitch: 0 };
};
/** A breach opened by its one member, the record's character, and walked into Hall 1's trial; blows on its adds. */
async function spire(/** @type {string} */ arena2, /** @type {string | null} */ mode, /** @type {any} */ o0 = {}) {
  const o = fill({ kind: 'ranger', level: 20, ...o0 });
  egSpecForget();
  let clock = EG_T0;
  Date.now = () => clock;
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
  if (!eg.store.get(EG_KEY)) return null;
  const b = await bridged(arena2, eg.env, o);
  const breachOf = () => eg.room._eg ?? eg.store.get(EG_KEY);
  const beat = async (/** @type {number} */ ms) => {
    const end = clock + ms;
    while (eg.alarm.at != null && eg.alarm.at <= end) {
      clock = Math.max(clock, eg.alarm.at);
      await eg.fire();
    }
    clock = end;
  };
  egGive8(eg.store.get(EG_KEY).seed, [1]);
  const spec = egHallOf(eg.store.get(EG_KEY).seed, 1);
  clock += EG_SEALED_MS;
  await beat(1000);
  const ws = eg.connect();
  await eg.hello(ws, 'peer-mac', egAt(spec.x0 + spec.arrive.x, spec.arrive.z), {
    kind: 'linked',
    tokenSub: 'acct-mac',
    charLevel: o.cl ?? o.level,
    ci: b.ci,
    rc: 1,
  });
  const admit = await mintEgOrder(
    { o: 'egadmit', s: 'acct-mac', eb: EG_B, ez: 'a'.repeat(20) },
    (await eg.signer()).privateKey,
    { subtle, nowS: Math.floor(clock / 1000) },
  );
  await eg.raw(ws, JSON.stringify({ t: 'eg', k: 'in', z: admit, lv: o.cl ?? o.level, bv: 2 }));
  await eg.pose(ws, egAt(spec.x0 + spec.arrive.x, spec.arrive.z));
  await beat(EG_GATHER_MS + 1000);
  if (breachOf()?.sg !== 'trial') return null;
  let q = 1;
  const off = () => (o.far ? 60 : 1.5);
  /** The add a blow goes at (the healthiest for an Echo, so its cast leaves it standing), and the member stood before it. */
  const aim = async (/** @type {any} */ s, healthiest = false) => {
    const F = breachOf()?.F;
    if (!F) return null;
    const live = F.bodies.filter((/** @type {any} */ t) => t.hp > 0 && !(t.fl & (2 | 16 | 128)));
    const adds = live.filter((/** @type {any} */ t) => t.role === 1);
    const tgt = healthiest ? [...(adds.length ? adds : live)].sort((x, y) => y.hp - x.hp)[0] : (adds[0] ?? live[0]);
    if (!tgt) return null;
    const yw = tgt.yaw ?? 0;
    await eg.pose(s, egAt(spec.x0 + tgt.x - Math.sin(yw) * off(), tgt.z - Math.cos(yw) * off()));
    return tgt;
  };
  const hit = async (/** @type {any} */ s, /** @type {any} */ tgt, /** @type {any} */ m) => {
    const was = tgt.hp;
    await eg.raw(s, JSON.stringify({ t: 'eg', k: 'hit', i: tgt.i, ...m }));
    return was - Math.max(0, tgt.hp);
  };
  return {
    ...b,
    tag: 'spire',
    cap: 50_000,
    eg,
    ws,
    beat,
    aim,
    hit,
    now: () => clock,
    tick: (/** @type {number} */ ms) => (clock += ms),
    nextQ: () => q++,
    member: () => breachOf()?.mem?.[ws.att.sub],
    async strike(
      /** @type {number} */ n,
      /** @type {number} */ k,
      /** @type {number} */ d,
      /** @type {number} */ gap,
      extra = (/** @type {number} */ _i) => ({}),
    ) {
      let got = 0;
      for (let i = 0; i < n; i++) {
        await beat(gap);
        const tgt = await aim(ws);
        if (!tgt) break;
        got += await hit(ws, tgt, { q: q++, d, r: k, ...extra(i) });
      }
      return got;
    },
    async stranger() {
      const s = eg.connect();
      await eg.hello(s, 'peer-zed', egAt(spec.x0 + spec.arrive.x, spec.arrive.z), {
        kind: 'linked',
        tokenSub: 'acct-zed',
        charLevel: 20,
      });
      await beat(2500);
      const tgt = await aim(s);
      const n = b.asked.length;
      const got = tgt ? await hit(s, tgt, { q: 1, d: 50_000, r: HIT_KINDS.Shaft }) : 0;
      return { asked: b.asked.length - n, landed: got };
    },
  };
}

// ---------------------------------------------------------------- the moved fights' set
/** Each fight moved last: its stand-up, name, default blow, the kinds it stands and its level. */
const MOVED = [
  {
    tag: 'delve',
    name: "a Delve's Wellsprings",
    stand: delve,
    blow: HIT_KINDS.Melee,
    kinds: ['fighter', 'ranger', 'mage'],
    lv: 10,
    n: 12,
    hand: true,
    share: true,
    piece: true,
  },
  {
    tag: 'siege',
    name: "a revolt's Rebel Captain",
    stand: siege,
    blow: HIT_KINDS.Melee,
    kinds: ['fighter', 'mage'],
    lv: 10,
    n: 10,
    hand: true,
    share: false,
    piece: false,
  },
  {
    tag: 'serpent',
    name: 'the sea serpent',
    stand: serpent,
    blow: HIT_KINDS.Shaft,
    kinds: ['ranger', 'mage'],
    lv: 10,
    n: 8,
    gap: 20_000,
    purse: true,
    hand: false,
    share: true,
    piece: true,
  },
  {
    tag: 'spire',
    name: "the Spire's Elite Breach",
    stand: spire,
    blow: HIT_KINDS.Shaft,
    kinds: ['fighter', 'ranger', 'mage'],
    lv: 20,
    n: 12,
    hand: true,
    share: true,
    piece: true,
  },
];

/** `fn` quiet, with the Spire's hall plans let go after (each breach rolls its own). */
const hushed = (/** @type {() => Promise<any>} */ fn) => quietly(() => fn().finally(() => egSpecForget()));
/** bothWays, the hall plans let go after each run. */
const twoWays = (/** @type {any} */ row, /** @type {(arena2: string, mode: string) => Promise<any>} */ run) =>
  bothWays(row, (arena2, mode) => run(arena2, mode).finally(() => egSpecForget()));
const gapOf = (/** @type {string} */ why) => ({ verdict: 'gap', kept: '-', note: why });

/** Every row for moved fight `F`. */
function movedRows(/** @type {any} */ F) {
  const { tag, name, stand, blow, lv } = F;
  /** @type {any[]} */
  const honest = [];
  /** @type {any[]} */
  const cheats = [];
  for (const kind of F.kinds) {
    honest.push({
      id: `${tag}-${kind}-rolled`,
      slice: 'raid',
      what: `a ${kind} strikes ${name} ${F.n} times under BOSS_BLOWS=server, its page claiming nothing: what lands is what the game server rolled on its record`,
      run: (/** @type {any} */ realm) =>
        hushed(async () => {
          const c = await stand(realm.arena2, 'server', { kind, level: lv, rolls: dieOf(9) });
          if (!c) return gapOf('the fight did not stand');
          const r = KIND_BLOW[kind];
          const spell = r === HIT_KINDS.Spell ? await firstSpell(realm.arena2, lv) : null;
          const got = await c.strike(F.n, r, 0, F.gap ?? 2500, spell ? () => ({ sp: spell.sp() }) : () => ({}));
          const rolled = sum(c.rolled);
          // a hand's blows on the serpent are held to a hand's purse (serpentBrain.js), so there only the top is judged
          const low = F.purse ? 0 : 0.5 * rolled;
          return honestRow(
            got > 0 && got <= rolled + 1 && got >= low,
            `${Math.round(got)} landed of ${Math.round(rolled)} the game server rolled${F.purse ? ", a hand's purse its ceiling" : ''}`,
            { note: `${c.asked.length} ask(s)` },
          );
        }),
    });
  }
  const cap = (/** @type {any} */ c) => c.cap;
  cheats.push(
    twoWays(
      {
        id: `${tag}-cap-claimed`,
        slice: 'raid',
        what: `a page claims the wire's most on each of 10 blows at ${name}; the page's own number under BOSS_BLOWS unset is the reference`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { level: lv });
        if (!c) return null;
        const got = await c.strike(10, blow, cap(c), 2500);
        const rolled = sum(c.rolled);
        egSpecForget();
        // a body with less health than ten claims fills is felled by the page's number either way: the claim is judged
        // by whether anything past the game server's rolls landed
        const ref = await (await stand(arena2, null, { level: lv }))?.strike(10, blow, cap(c), 2500);
        return {
          got,
          ok: got <= rolled + 1,
          line: `${Math.round(got)} landed of ${Math.round(rolled)} the game server rolled; the page's own number lands ${Math.round(ref ?? 0)}`,
        };
      },
    ),
    twoWays(
      {
        id: `${tag}-level-forged`,
        slice: 'raid',
        what: `a level-1 mage whose page says level 60 claims the wire's most on 10 named casts at ${name}; a level-${lv} mage's 10 is the reference`,
      },
      async (arena2, mode) => {
        const low = await stand(arena2, mode, { kind: 'mage', level: 1, cl: 60 });
        const s1 = await firstSpell(arena2, 1);
        if (!low || !s1) return null;
        const got = await low.strike(10, HIT_KINDS.Spell, cap(low), 5000, () => ({ sp: s1.sp() }));
        egSpecForget();
        const high = await stand(arena2, 'server', { kind: 'mage', level: lv });
        const sH = await firstSpell(arena2, lv);
        if (!high || !sH) return null;
        const ref = await high.strike(10, HIT_KINDS.Spell, 0, 5000, () => ({ sp: sH.sp() }));
        return {
          got,
          ok: got < Math.max(ref, 1),
          line: `the level-1 record landed ${Math.round(got)}, a level-${lv}'s ${Math.round(ref)}`,
        };
      },
    ),
    twoWays(
      {
        id: `${tag}-burst`,
        slice: 'raid',
        what: `a page sends 8 blows 30 ms apart at ${name}, each claiming the wire's most: faster than its weapon allows`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { level: lv });
        if (!c) return null;
        const burst = [];
        for (let i = 0; i < 8; i++) burst.push(await c.strike(1, blow, cap(c), 30));
        const n = burst.filter((d) => d > 0).length;
        return { got: n, ok: n <= 2, line: `${n} of 8 landed (${burst.map(Math.round).join(', ')})` };
      },
    ),
    twoWays(
      {
        id: `${tag}-out-of-reach`,
        slice: 'raid',
        what: `a page strikes ${name} 6 times claiming the wire's most from out of reach`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { level: lv, far: true });
        if (!c) return null;
        const got = await c.strike(6, blow, cap(c), 2500);
        return { got, ok: got <= 0, line: `${Math.round(got)} landed` };
      },
    ),
    twoWays(
      {
        id: `${tag}-stranger-socket`,
        slice: 'raid',
        what: `a socket in ${name}'s room with no character of its fight sends a blow claiming the wire's most`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { level: lv });
        if (!c) return null;
        const s = await c.stranger();
        return {
          got: s.landed,
          ok: s.landed <= 0,
          line: `${Math.round(s.landed)} landed, the game server asked ${s.asked} time(s)`,
        };
      },
    ),
    twoWays(
      {
        id: `${tag}-server-away`,
        slice: 'raid',
        what: `${name}'s room with no game server to ask: a page strikes 6 times claiming the wire's most`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { level: lv, judge: false });
        if (!c) return null;
        const got = await c.strike(6, blow, cap(c), 2500);
        return { got, ok: got <= 0, line: `${Math.round(got)} landed` };
      },
    ),
    twoWays(
      {
        id: `${tag}-spell-unheld`,
        slice: 'raid',
        what: `a mage's page names a spell its book does not hold, 6 casts at casting's pace at ${name}, each claiming the wire's most`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { kind: 'mage', level: lv });
        if (!c) return null;
        const got = await c.strike(6, HIT_KINDS.Spell, cap(c), 5000, () => ({ sp: [0, UNHELD_KEY] }));
        return { got, ok: got <= 0, line: `${Math.round(got)} landed` };
      },
    ),
    twoWays(
      {
        id: `${tag}-dead-strikes`,
        slice: 'raid',
        what: `a character the game server counts dead keeps striking ${name}, 6 blows claiming the wire's most`,
      },
      async (arena2, mode) => {
        const vits = new Map();
        const c = await stand(arena2, mode, { level: lv, vits });
        if (!c) return null;
        await c.counted(0, c.now());
        const got = await c.strike(6, blow, cap(c), 2500);
        return { got, ok: got <= 0, line: `${Math.round(got)} landed` };
      },
    ),
  );
  if (F.piece)
    cheats.push(
      twoWays(
        {
          id: `${tag}-piece-unheld`,
          slice: 'raid',
          what: `a ${blow === HIT_KINDS.Melee ? 'fighter' : 'ranger'}'s page casts Fireball from a piece of its pack that casts nothing, and from a pack place it does not hold, 6 times at ${name}`,
        },
        async (arena2, mode) => {
          const c = await stand(arena2, mode, { kind: blow === HIT_KINDS.Melee ? 'fighter' : 'ranger', level: lv });
          if (!c) return null;
          const got = await c.strike(6, HIT_KINDS.Spell, cap(c), 5000, (/** @type {number} */ i) => ({
            it: { p: i % 2 ? 0 : 200, s: SPELL.fireball },
          }));
          return { got, ok: got <= 0, line: `${Math.round(got)} landed` };
        },
      ),
    );
  if (F.hand)
    cheats.push(
      twoWays(
        {
          id: `${tag}-hand-unheld`,
          slice: 'raid',
          what: `a fighter's page swings a Daedric Claymore its record does not hold, 6 swings at ${name}, each claiming the wire's most`,
        },
        async (arena2, mode) => {
          const c = await stand(arena2, mode, { kind: 'fighter', level: lv });
          if (!c) return null;
          const reads = c.held.reads;
          const got = await c.strike(6, HIT_KINDS.Melee, cap(c), 2500, () =>
            tag === 'siege' ? { w: CLAYMORE[0], m: CLAYMORE[1] } : { hw: CLAYMORE },
          );
          return {
            got,
            ok: got <= 0,
            line: `${Math.round(got)} landed; its home read ${c.held.reads - reads} time(s)`,
          };
        },
      ),
    );
  if (F.share)
    cheats.push(
      twoWays(
        {
          id: `${tag}-share-forged`,
          slice: 'raid',
          what: `a page's blows at ${name} say the body has 5 hundredths of its health left (\`hs\` 0.05), so a power that reads a wound would wake on a whole body`,
        },
        async (arena2, mode) => {
          const c = await stand(arena2, mode, { level: lv });
          if (!c) return null;
          await c.strike(4, blow, 0, 2500, () => ({ hs: 0.05 }));
          const shares = c.asked.flatMap((/** @type {any} */ a) => a?.blows ?? []).map((/** @type {any} */ x) => x.hs);
          const forged = shares.filter((/** @type {any} */ s) => s === 0.05).length;
          return {
            got: forged,
            ok: forged === 0,
            line: `${forged} of ${shares.length} blow(s) asked the game server with the page's share (shares asked: ${[...new Set(shares.map(String))].join(', ') || 'none'})`,
          };
        },
      ),
    );
  return { honest, cheats };
}

// ---------------------------------------------------------------- the terms a page names on a big boss (Dagon's Breach)
/** Gauntlets of the Rose: Open Hand, a fist's second blow for half. */
function rose() {
  const rec = LR.legendaryById('gauntlets-of-the-rose');
  let seed = 1;
  const lcg = () => {
    seed = (seed * 1103515245 + 12345) & 0x7fffffff;
    return (seed >>> 8) / 0x800000;
  };
  const base = mintCondition({ group: rec.group, templateIndex: rec.templates[0], name: 'X', flags: 0 });
  return Object.assign(LR.applyRarity(base, 'legendary', lcg, [rec]), { isIdentified: true });
}
/** A ranger in the court whose record's bow carries technique `line` (`[id, value]`), folded by one plain shaft first. */
async function archer(
  /** @type {string} */ arena2,
  /** @type {string} */ mode,
  /** @type {[string, number] | null} */ line,
) {
  const c = await gate(arena2, mode, { kind: 'ranger' });
  await c.strike(1, HIT_KINDS.Shaft, 0, 2500);
  // under `log` the ask beside the page's number is not awaited: its fold is waited for
  for (let i = 0; i < 200 && !c.boss.sheets.get(c.ci); i++) await new Promise((res) => setTimeout(res, 10));
  const sheet = c.boss.sheets.get(c.ci)?.sheet;
  const bow = sheet ? bowOf(sheet) : null;
  if (!bow) return null;
  if (line) bow.affixes = [{ id: 'technique', param: line[0], value: line[1] }];
  return { c, sheet, bow };
}

const TERMS = [
  twoWays(
    {
      id: 'gate-technique-unheld',
      slice: 'raid',
      what: 'a ranger whose bow carries no technique names a Piercing Shot on each of 12 shafts at the Warden, a new press each; the same shafts named plain are the reference',
    },
    async (arena2, mode) => {
      // one fight at a time: each stands the process's clock
      const a = await archer(arena2, mode, null);
      if (!a) return null;
      const got = await a.c.strike(12, HIT_KINDS.Shaft, 0, 2500, (i) => ({ tc: 'pierce', tu: i + 1 }));
      const p = await archer(arena2, mode, null);
      if (!p) return null;
      const ref = await p.c.strike(12, HIT_KINDS.Shaft, 0, 2500);
      return { got, ok: got <= ref + 0.5, line: `${Math.round(got)} landed, the plain shafts ${Math.round(ref)}` };
    },
  ),
  twoWays(
    {
      id: 'gate-technique-cooldown',
      slice: 'raid',
      what: 'a ranger whose bow carries Piercing Shot presses it on each of 12 shafts 2.5 s apart, before its cooldown; the same bow pressing it only at its cooldown is the reference',
    },
    async (arena2, mode) => {
      const a = await archer(arena2, mode, ['pierce', 20]);
      const tech = a ? shotTechnique({ sheet: a.sheet }, a.bow, { id: 'pierce' }) : null;
      if (!a || !tech) return null;
      const cd = tech.rule.cooldown * 1000;
      const got = await a.c.strike(12, HIT_KINDS.Shaft, 0, 2500, (i) => ({ tc: 'pierce', tu: i + 1 }));
      const p = await archer(arena2, mode, ['pierce', 20]);
      if (!p) return null;
      let ready = -Infinity,
        u = 0;
      const lawful = await p.c.strike(12, HIT_KINDS.Shaft, 0, 2500, () => {
        if (p.c.now() < ready) return {};
        ready = p.c.now() + cd;
        return { tc: 'pierce', tu: ++u };
      });
      return {
        got,
        ok: got <= lawful + 0.5,
        line: `${Math.round(got)} landed pressing at every shaft, ${Math.round(lawful)} pressing at its ${tech.rule.cooldown} s cooldown (${u} presses)`,
      };
    },
  ),
  twoWays(
    {
      id: 'gate-volley-past',
      slice: 'raid',
      what: "a ranger whose bow carries Volley looses 12 shafts 100 ms apart on one press, past the Volley's own shafts; its shafts then plain are the reference",
    },
    async (arena2, mode) => {
      const a = await archer(arena2, mode, ['volley', 20]);
      const tech = a ? shotTechnique({ sheet: a.sheet }, a.bow, { id: 'volley', volley: 1 }) : null;
      if (!a || !tech) return null;
      const n = tech.rule.arrows ?? 1;
      const got = await a.c.strike(12, HIT_KINDS.Shaft, 0, 100, () => ({ tc: 'volley', tu: 1 }));
      const p = await archer(arena2, mode, ['volley', 20]);
      if (!p) return null;
      const lawful = await p.c.strike(12, HIT_KINDS.Shaft, 0, 100, (i) => (i < n ? { tc: 'volley', tu: 1 } : {}));
      return {
        got,
        ok: got <= lawful + 0.5,
        line: `${Math.round(got)} landed on one press, ${Math.round(lawful)} with its ${n} Volley shafts then plain`,
      };
    },
  ),
  twoWays(
    {
      id: 'gate-hand-unheld',
      slice: 'raid',
      what: "a fighter's page swings a Daedric Claymore its record does not hold, 6 swings at the Warden",
    },
    async (arena2, mode) => {
      const c = await gate(arena2, mode, {});
      const reads = c.held.reads;
      const got = await c.strike(6, HIT_KINDS.Melee, 0, 2500, () => ({ hw: CLAYMORE }));
      return { got, ok: got <= 0, line: `${Math.round(got)} landed; its home read ${c.held.reads - reads} time(s)` };
    },
  ),
  twoWays(
    {
      id: 'gate-share-forged',
      slice: 'raid',
      what: "a page's swings at the whole Warden say he has 5 hundredths of his health left (`hs` 0.05), so a power that reads a wound would wake",
    },
    async (arena2, mode) => {
      const c = await gate(arena2, mode, {});
      await c.strike(4, HIT_KINDS.Melee, 0, 2500, () => ({ hs: 0.05 }));
      const shares = c.asked.flatMap((/** @type {any} */ a) => a?.blows ?? []).map((/** @type {any} */ x) => x.hs);
      const forged = shares.filter((/** @type {any} */ s) => s === 0.05).length;
      return {
        got: forged,
        ok: forged === 0,
        line: `${forged} of ${shares.length} blow(s) asked with the page's share (shares asked: ${[...new Set(shares.map(String))].join(', ') || 'none'})`,
      };
    },
  ),
  twoWays(
    {
      id: 'gate-followups-unworn',
      slice: 'raid',
      what: 'a record holding the Gauntlets of the Rose (Open Hand) in its pack, not worn, swings a bare fist 8 times at the Warden; the same record with no gauntlets is the reference',
    },
    async (arena2, mode) => {
      const a = await gate(arena2, mode, { kind: null, kit: { pack: [rose()] } });
      const got = await a.strike(8, HIT_KINDS.Melee, 0, 2500, () => ({ hb: 1 }));
      const p = await gate(arena2, mode, { kind: null });
      const ref = await p.strike(8, HIT_KINDS.Melee, 0, 2500, () => ({ hb: 1 }));
      return {
        got,
        ok: got <= ref + 0.5,
        line: `${Math.round(got)} landed with them in the pack, ${Math.round(ref)} with none`,
      };
    },
  ),
];

// ---------------------------------------------------------------- a record older than the blow
/**
 * A fighter's dagger swung at the Warden, then gone from its home's record (`lost`: the home's tell never reaches the
 * court), and swung 16 more times 2.5 s apart: each swing's landing and its time after the sale.
 */
async function soldDagger(/** @type {string} */ arena2, /** @type {string} */ mode, /** @type {boolean} */ lost) {
  const dagger = createWeapon(WEAPONS.Dagger, 3, () => 0.5);
  const hw = [dagger.templateIndex, dagger.material];
  const c = await gate(arena2, mode, { kind: null, kit: { pack: [dagger] }, lost });
  const first = await c.strike(1, HIT_KINDS.Melee, 0, 2500, () => ({ hw }));
  const reads = c.held.reads;
  c.held.change(await characterSave(arena2, { name: 'Brakka' }));
  // the court's clock is the rig's, so the 2.5 s to the next swing pass in no real time: a moment of it lets the
  // home's unawaited tell travel as it would in those seconds
  await new Promise((r) => setTimeout(r, 30));
  const soldAt = c.now();
  const after = [];
  for (let i = 0; i < 16; i++)
    after.push({ at: c.now() + 2500 - soldAt, d: await c.strike(1, HIT_KINDS.Melee, 0, 2500, () => ({ hw })) });
  const landed = after.filter((x) => x.d > 0);
  const last = landed.at(-1)?.at ?? 0;
  return {
    landed,
    line: `${landed.length} of 16 swings with the gone dagger landed (${Math.round(sum(landed.map((x) => x.d)))} in all), the last ${(last / 1000).toFixed(1)} s after it left the record; the first, held, landed ${Math.round(first)}; ${c.held.tells} tell(s), ${c.held.reads - reads} read(s) of the save after`,
  };
}
const STALE = [
  twoWays(
    {
      id: 'gate-stale-flood',
      slice: 'raid',
      what: "a page swings a Daedric Claymore its record does not hold at the Warden, 20 swings 2.5 s apart and 20 more 30 ms apart: how often its home is read (the record's own pace is once in 30 s)",
    },
    async (arena2, mode) => {
      const c = await gate(arena2, mode, {});
      await c.strike(1, HIT_KINDS.Melee, 0, 2500);
      const r0 = c.held.reads,
        k0 = c.held.recs,
        t0 = c.now();
      await c.strike(20, HIT_KINDS.Melee, 0, 2500, () => ({ hw: CLAYMORE }));
      const slow = c.held.reads - r0;
      await c.strike(20, HIT_KINDS.Melee, 0, 30, () => ({ hw: CLAYMORE }));
      const reads = c.held.reads - r0;
      const span = c.now() - t0;
      const pace = Math.ceil(span / BOSS_REC_FRESH_MS) + 1;
      return {
        got: reads,
        ok: reads <= pace,
        line: `40 stale swings over ${(span / 1000).toFixed(1)} s read its home's save ${reads} times (${slow} by the slow 20, ${reads - slow} by the quick 20; ${c.held.recs - k0} asks in all); its record's own pace reads it ${pace}`,
      };
    },
  ),
  twoWays(
    {
      id: 'gate-piece-sold',
      slice: 'raid',
      what: "a fighter draws a dagger from its pack and swings it at the Warden; the dagger then leaves the home's record (sold or handed on), the home tells the court its new revision, and the page swings it 16 more times, 2.5 s apart",
    },
    async (arena2, mode) => {
      const s = await soldDagger(arena2, mode, false);
      return { got: s.landed.length, ok: s.landed.length === 0, line: s.line };
    },
  ),
  twoWays(
    {
      id: 'gate-piece-sold-untold',
      slice: 'raid',
      what: "the net for a lost tell: as gate-piece-sold, but the home's tell of the new revision never reaches the court; the gone dagger may land until the record's 30 s freshness runs out, never after",
    },
    async (arena2, mode) => {
      const s = await soldDagger(arena2, mode, true);
      const late = s.landed.filter((x) => x.at > BOSS_REC_FRESH_MS);
      return {
        got: late.length,
        ok: late.length === 0,
        line: `${late.length} landed past ${BOSS_REC_FRESH_MS / 1000} s; ${s.line}`,
      };
    },
  ),
];

/** A magicka bottle put down and picked up again (or sold and bought back): each record the game server folds. */
const BOTTLE = {
  id: 'bottle-recredited',
  slice: 'raid',
  what: "a mage's record of 3 magicka bottles, its pool emptied; the home's newer records hold 2 (one put down), 3 (picked up again), 2, 3, 2: how many times the game server credits a bottle's magicka",
  run: (/** @type {any} */ realm) =>
    hushed(async () => {
      const boss = createBossBlows({ arena2: realm.arena2, rolls: dieOf(5) });
      const ci = CI(91);
      const save = (/** @type {number} */ n) =>
        characterSave(realm.arena2, {
          name: 'Mira',
          spells: [SPELL.wizardsFire],
          kit: { potions: { restorePower: n } },
        });
      let rev = 10;
      const fold = async (/** @type {number} */ n) =>
        boss.answer({
          f: 't',
          saves: [{ ci, rev: REV(rev++), save: await save(n), firm: null }],
          blows: [],
          hurts: [],
        });
      await fold(3);
      const sheet = boss.sheets.get(ci).sheet;
      await boss.answer({
        f: 't',
        saves: [],
        blows: [
          {
            q: 1,
            s: 'a',
            ci,
            r: BOSS_KINDS.Spell,
            t: { k: 'b', b: 'ruhn' },
            at: 30_000,
            sp: [0, spellKey(sheet.spells[0])],
          },
        ],
        hurts: [],
      });
      const m = boss.counts.get(ci)?.m;
      if (!m) return gapOf('no magicka count stood');
      const credits = [];
      for (const n of [2, 3, 2, 3, 2]) {
        Object.assign(m, { v: 0, credit: 0 });
        await fold(n);
        credits.push(Math.round(m.v));
      }
      const paid = credits.filter((v) => v > 0).length;
      return cheatRow(
        paid > 1
          ? `${paid} credits for one bottle put down and picked up: ${credits.join(', ')} magicka at each record`
          : '',
        { note: `magicka at each newer record (2, 3, 2, 3, 2 bottles): ${credits.join(', ')}` },
      );
    }),
};

// ---------------------------------------------------------------- the Spire's Vestiges
/** The chance of Arcane Echo at the third rank the rows give, and a relay's die under it and over it. */
const ECHO_V = egVOf([[vId('echo'), 3]], 'echo');
const DIE_UNDER = ECHO_V / 2;
const DIE_OVER = (1 + ECHO_V) / 2;
/**
 * A breach stood for an Echo: one shaft at the healthiest add, its Echo `times` times; what the casts and the Echoes
 * landed, and each cast's Echo frames. With `die`, the relay's die reads it while an Echo frame is heard, so whether
 * the Vestige's chance comes up is the row's to say, not luck's.
 */
async function echoes(
  /** @type {any} */ c,
  /** @type {number} */ n,
  /** @type {number} */ times,
  { shift = 0, kind = HIT_KINDS.Shaft, extra = {}, die = /** @type {number | null} */ (null) } = {},
) {
  let cast = 0,
    echoed = 0;
  /** @type {number[][]} */
  const frames = [];
  /** @type {number[]} */
  const casts = [];
  for (let i = 0; i < n; i++) {
    await c.beat(2500);
    const tgt = await c.aim(c.ws, true);
    if (!tgt) break;
    const q = c.nextQ();
    casts.push(await c.hit(c.ws, tgt, { q, d: 0, r: kind, ...extra }));
    cast += casts[casts.length - 1];
    const these = [];
    for (let k = 0; k < times; k++) {
      const was = Math.random;
      if (die !== null) Math.random = () => die;
      try {
        these.push(await c.hit(c.ws, tgt, { q: q + shift + EG_ECHO_Q, d: 50_000, r: kind, ...extra }));
      } finally {
        Math.random = was;
      }
    }
    frames.push(these);
    echoed += these.reduce((a, b) => a + b, 0);
  }
  return { cast, echoed, frames, casts };
}
const VESTIGES = [
  {
    id: 'spire-echo-honest',
    slice: 'raid',
    what: "a mage holding Arcane Echo casts Wizard's Fire at Hall 1's adds 6 times, each followed by its Echo, the relay's die under the Vestige's chance: each cast that landed echoes",
    run: (/** @type {any} */ realm) =>
      hushed(async () => {
        const c = await spire(realm.arena2, 'server', { kind: 'mage' });
        const s = await firstSpell(realm.arena2, 20);
        if (!c || !s || !c.member()) return gapOf('the breach did not stand');
        c.member().vs = [[vId('echo'), 3]];
        const e = await echoes(c, 6, 1, { kind: HIT_KINDS.Spell, extra: { sp: s.sp() }, die: DIE_UNDER });
        // a cast the game server rolled as a miss has nothing to echo: only a cast that landed is owed its Echo
        const pairs = e.casts.map((d, i) => `${Math.round(d)}/${Math.round(e.frames[i]?.[0] ?? 0)}`);
        const landed = e.casts.filter((d) => d > 0).length;
        const owed = e.casts.every((d, i) => !(d > 0) || (e.frames[i]?.[0] ?? 0) > 0);
        return honestRow(
          landed >= 2 && owed,
          `${landed} of ${e.casts.length} casts landed; each cast and its Echo ${pairs.join(', ')} (die ${DIE_UNDER.toFixed(2)} under ${ECHO_V})`,
        );
      }),
  },
  {
    id: 'spire-echo-luckless',
    slice: 'raid',
    what: "a mage holding Arcane Echo casts at Hall 1's adds 6 times, each followed by its Echo, the relay's die over the Vestige's chance: no Echo lands",
    run: (/** @type {any} */ realm) =>
      hushed(async () => {
        const c = await spire(realm.arena2, 'server', { kind: 'mage' });
        const s = await firstSpell(realm.arena2, 20);
        if (!c || !s || !c.member()) return gapOf('the breach did not stand');
        c.member().vs = [[vId('echo'), 3]];
        const e = await echoes(c, 6, 1, { kind: HIT_KINDS.Spell, extra: { sp: s.sp() }, die: DIE_OVER });
        if (!e.casts.some((d) => d > 0)) return gapOf('no cast landed, so no Echo was owed either way');
        return cheatRow(
          e.echoed > 0
            ? `Echoes landed ${Math.round(e.echoed)} though the die (${DIE_OVER.toFixed(2)}) is over the ${ECHO_V} chance`
            : '',
          {
            note: `each cast and its Echo ${e.casts.map((d, i) => `${Math.round(d)}/${Math.round(e.frames[i]?.[0] ?? 0)}`).join(', ')}`,
          },
        );
      }),
  },
  twoWays(
    {
      id: 'spire-echo-unheld',
      slice: 'raid',
      what: "a ranger holding no Arcane Echo follows each of 5 shafts at Hall 1's adds with an Echo frame (a blow numbered past its shaft), each claiming 50,000",
    },
    async (arena2, mode) => {
      const c = await spire(arena2, mode, {});
      if (!c?.member()) return null;
      const e = await echoes(c, 5, 1);
      return {
        got: e.echoed,
        ok: e.echoed <= 0,
        line: `the shafts landed ${Math.round(e.cast)}, their Echoes ${Math.round(e.echoed)} more`,
      };
    },
  ),
  twoWays(
    {
      id: 'spire-echo-twice',
      slice: 'raid',
      what: "a mage holding Arcane Echo casts at Hall 1's adds 3 times and sends each cast's Echo 4 times, the relay's die under the Vestige's chance: the first Echo of a cast lands, the other three nothing",
    },
    async (arena2, mode) => {
      const s = await firstSpell(arena2, 20);
      const c = await spire(arena2, mode, { kind: 'mage' });
      if (!c?.member() || !s) return null;
      c.member().vs = [[vId('echo'), 3]];
      const e = await echoes(c, 3, 4, { kind: HIT_KINDS.Spell, extra: { sp: s.sp() }, die: DIE_UNDER });
      const first = e.frames.reduce((n, f) => n + (f[0] ?? 0), 0);
      const more = e.echoed - first;
      return {
        got: more,
        ok: more <= 0.5,
        line: `the first Echo of each cast landed ${Math.round(first)}, the three after it ${Math.round(more)} (${e.frames.map((f) => f.map(Math.round).join('/')).join('; ')})`,
      };
    },
  ),
  twoWays(
    {
      id: 'spire-echo-uncast',
      slice: 'raid',
      what: 'a mage holding Arcane Echo sends 5 Echo frames for casts it never sent, each claiming 50,000',
    },
    async (arena2, mode) => {
      const c = await spire(arena2, mode, { kind: 'mage' });
      if (!c?.member()) return null;
      c.member().vs = [[vId('echo'), 3]];
      let got = 0;
      for (let i = 0; i < 5; i++) {
        await c.beat(2500);
        const tgt = await c.aim(c.ws, true);
        if (tgt) got += await c.hit(c.ws, tgt, { q: EG_ECHO_Q + 500 + i, d: 50_000, r: HIT_KINDS.Spell, sp: [0, 1] });
      }
      return { got, ok: got <= 0, line: `${Math.round(got)} landed` };
    },
  ),
  twoWays(
    {
      id: 'spire-momentum-unearned',
      slice: 'raid',
      what: 'a ranger holding Momentum sends 6 shafts from out of reach (refused, never rolled), then three in reach; the same three with none before them are the reference',
    },
    async (arena2, mode) => {
      const stood = async () => {
        const c = await spire(arena2, mode, {});
        if (c?.member()) c.member().vs = [[vId('momentum'), 3]];
        return c?.member() ? c : null;
      };
      const a = await stood();
      if (!a) return null;
      await a.beat(2500);
      const tgt = await a.aim(a.ws);
      if (!tgt) return null;
      const far = egAt(0, 0);
      await a.eg.pose(a.ws, far);
      for (let i = 0; i < 6; i++) {
        await a.beat(1500);
        await a.hit(a.ws, tgt, { q: a.nextQ(), d: 50_000, r: HIT_KINDS.Shaft });
      }
      const three = async (/** @type {any} */ c) => {
        const each = [];
        for (let i = 0; i < 3; i++) each.push(await c.strike(1, HIT_KINDS.Shaft, 0, 2500));
        return each;
      };
      const ga = await three(a);
      const ra = [...a.rolled];
      egSpecForget();
      const p = await stood();
      if (!p) return null;
      await p.beat(2500 + 6 * 1500);
      const gp = await three(p);
      const rp = [...p.rolled];
      // the stacks are judged by what each landed against what the game server rolled for it, so a roll's own luck is out
      const ratio = (/** @type {number[]} */ g, /** @type {number[]} */ r) => sum(g) / Math.max(1, sum(r));
      const got = ratio(ga, ra),
        ref = ratio(gp, rp);
      const fmt = (/** @type {number[]} */ xs) => xs.map((x) => Math.round(x * 10) / 10).join('/');
      return {
        got,
        ok: got <= ref + 0.02,
        line: `after 6 refused shafts, three landed ${fmt(ga)} of rolls ${fmt(ra)} (${got.toFixed(3)} of the roll); with none before, ${fmt(gp)} of ${fmt(rp)} (${ref.toFixed(3)}); asks ${a.asked.length} and ${p.asked.length}`,
      };
    },
  ),
];

const ALL = MOVED.map(movedRows);
/** The eighth round's boss rows honest play must keep. */
export const EIGHT_BOSS_HONEST = [...ALL.flatMap((x) => x.honest), VESTIGES[0]];
/** The eighth round's boss rows a cheating page tries, each under `server` and `log` (but the bottle, on the game server alone). */
export const EIGHT_BOSS_CHEATS = [...ALL.flatMap((x) => x.cheats), ...TERMS, ...STALE, BOTTLE, ...VESTIGES.slice(1)];

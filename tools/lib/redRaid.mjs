// The red team's raid rows (tools/lib/redSix.mjs): the four big bosses whose blows the game server rolls under
// BOSS_BLOWS=server (Dagon's Breach, the Shattered Hour, the Dwarven Dragon, the Sky Ketch), each over the real relay
// Room with its game server in this process, as test/server/bossblows*.test.js stand them. Each cheat runs under
// `server` for its verdict and once under `log`, the looser setting, for its note.
import { Room } from '../../server/src/index.js';
import { bossRoomRead, bossRevTell } from '../../server/src/bossRev.js';
import { readBossAsk } from '../../src/net/bossBlowLaw.js';
import { spellKey } from '../../src/net/gsWire.js';
import {
  GATE_BRAIN_V,
  SD_BRAIN_V,
  SD_KEY,
  SOCIAL_ROOM,
  worldRoom,
  PIXEL_UNITS,
  cellRoomOfWire,
} from '../../src/net/wire.js';
import { gateTimes, gateRoomKey, PIXEL_M } from '../../src/net/gate/gateLaw.js';
import { COURT_CENTRE, HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { bodyStruck } from '../../src/net/bossBody.js';
import { realmToDungeon, SD_ARENA } from '../../src/net/superDungeon/sdBrain.js';
import { SD_PHASE_AT, SD_BREAK_MS } from '../../src/net/superDungeon/sdRemnant.js';
import { dragonTimes, DRAGON_BRAIN_V, DRAGON_NATIVE_PER_M } from '../../src/net/dragon/dragonLaw.js';
import { DRAGON_TICK_MS } from '../../src/net/dragon/dragonBrain.js';
import { instanceOwnerOf } from '../../src/net/instanceRoom.js';
import { ketchRoomKey, ketchVoyageOf, KT_STAGE } from '../../src/net/ketch/ketchLaw.js';
import { deckToDungeon } from '../../src/net/ketch/ketchDeck.js';
import { KETCH_SEAM, KW_ID } from '../../src/net/ketch/ketchWarden.js';
import { createBossBlows, BOSS_ROUND_MS } from '../../game-server/src/bossBlows.js';
import { bossCarried } from '../../game-server/src/bossCarry.js';
import { installRoomMods } from '../../game-server/src/mods.js';
import { fakeRooms } from '../../test/fakeRoom.mjs';
import { sdTestKey } from '../../test/net/superDungeon/sdParty.mjs';
import { RELAY_KEY, dragonOmenFrom, siteOf, aged } from '../../test/dragonOmen.mjs';
import { characterSave } from './playStage.mjs';
import { SPELL } from './playKinds.mjs';
import { cheatRow, honestRow } from './redGoods.mjs';

const KEY = 'k'.repeat(40);
const REV = (/** @type {number} */ n) => n.toString(16).padStart(32, '0');
const CI = (/** @type {number} */ n) => `r${n.toString(16).padStart(20, '0')}`;
const dieOf = (/** @type {number} */ seed) => () => (seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296;
/** Wildfire, a stock missile of Continuous Damage on health: a lasting harm. */
const WILDFIRE = 33;
/** A spell's key no book holds. */
const UNHELD_KEY = 12345;

/** `fn` with the rooms' word unprinted and the process's clock, the console and the Hour's kin door put back after. */
async function quietly(/** @type {() => Promise<any>} */ fn) {
  const keep = {
    info: console.info,
    warn: console.warn,
    log: console.log,
    now: Date.now,
    kin: Room.prototype._instanceKinOf,
  };
  console.info = console.warn = console.log = () => {};
  try {
    return await fn();
  } finally {
    Object.assign(console, { info: keep.info, warn: keep.warn, log: keep.log });
    Date.now = keep.now;
    Room.prototype._instanceKinOf = keep.kin;
  }
}

/**
 * The character's save, as its home hands it, and the room's env: the home a fake that hands the save to the relay's
 * ask, the game server in this process behind a fake JUDGE binding (none with `judge` false).
 */
async function bridged(/** @type {string} */ arena2, /** @type {any} */ env, /** @type {any} */ o) {
  const vits = o.vits ?? null;
  const vitals = vits
    ? {
        read: (/** @type {any} */ _s, /** @type {string} */ ci) => bossCarried(vits.get(ci), false),
        write: (/** @type {any} */ _s, /** @type {string} */ ci, /** @type {any} */ c) =>
          bossCarried(vits.get(ci), false, c),
      }
    : null;
  /** @type {string[]} */
  const why = [];
  const boss = createBossBlows({
    arena2,
    rolls: o.rolls ?? dieOf(11),
    vitals,
    log: (/** @type {string} */ l) => why.push(l),
  });
  const raw = await characterSave(arena2, {
    name: 'Brakka',
    kind: o.kind,
    level: o.level,
    spells: o.spells ?? [SPELL.wizardsFire, SPELL.shock],
    kit: o.kit ?? {},
  });
  const save = o.edit ? JSON.stringify(o.edit(JSON.parse(raw))) : raw;
  const ci = CI(77);
  // the home's copy, which a row may change mid-fight (a piece sold, a bottle put down), and its reads of the save
  // counted; as the real home does (characterHome.js, bossRev.js), it keeps the rooms a read named and tells each the
  // new revision when the copy changes, unless the row loses the tell (`o.lost`)
  /** @type {Map<string, any>} */
  const rooms = new Map();
  let revs = 1;
  const held = {
    rev: REV(1),
    save,
    reads: 0,
    recs: 0,
    tells: 0,
    /** The copy changed to `next`: a new revision, told to the rooms that read it. @param {string} next */
    change(next) {
      held.save = next;
      held.rev = REV(++revs);
      if (o.lost) return;
      held.tells += rooms.size;
      bossRevTell(env, rooms, ci, held.rev);
    },
  };
  /** @type {any[]} */
  const asked = [];
  /** @type {number[]} */
  const rolled = [];
  const home = (/** @type {string} */ n) => ({
    fetch: async (/** @type {Request} */ req) => {
      const m = await req.json();
      if (m.t !== 'rec' || n !== ci) return Response.json({ ok: true, applied: 1 });
      const answer = { held: true, seq: 1, rev: held.rev, ...(m.rev === held.rev ? {} : { save: held.save }) };
      held.recs++;
      if (answer.save) held.reads++;
      bossRoomRead(rooms, m.rm, answer);
      return Response.json(answer);
    },
  });
  const judge = async (/** @type {Request} */ req) => {
    const ask = readBossAsk(await req.json());
    asked.push(ask);
    const out = ask ? await boss.answer(ask) : { ok: false };
    for (const [, d] of out.d ?? []) rolled.push(d);
    return Response.json(out);
  };
  Object.assign(env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (/** @type {string} */ n) => n, get: home },
    ...(o.judge === false ? {} : { JUDGE: { fetch: judge } }),
  });
  /** The record folded and its count set to `share` of its health (`dead` with none). */
  const counted = async (/** @type {number} */ share, /** @type {number} */ at) => {
    await boss.answer({ f: 't', saves: [{ ci, rev: REV(1), save, firm: null }], blows: [], hurts: [] });
    const max = boss.sheets.get(ci).sheet.maxHealth;
    vits?.set(ci, { at: at + 1, hp: share * max, max, dead: share <= 0 });
    return max;
  };
  return { boss, save, ci, asked, counted, vits, held, rolled, why };
}
const fill = (/** @type {any} */ o) => ({ kind: 'fighter', level: 10, cl: undefined, far: false, ...o });

// ---------------------------------------------------------------- the four fights
const GATE_DAY = 200;
/** Dagon's Breach: a court over the real Room, one fighter by the Warden (or 40 m off, `far`). */
async function gate(/** @type {string} */ arena2, /** @type {string | null} */ mode, /** @type {any} */ o0 = {}) {
  const o = fill(o0);
  let clock = gateTimes(GATE_DAY).openAt + 1000;
  Date.now = () => clock;
  const W = fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} });
  const F = W.room(gateRoomKey(GATE_DAY));
  const b = await bridged(arena2, F.room.env, o);
  const pose = (/** @type {number} */ x, /** @type {number} */ z) => ({
    x: COURT_CENTRE[0] + x,
    y: 0,
    z: COURT_CENTRE[2] + z,
    yaw: 0,
    pitch: 0,
  });
  const me = F.connect();
  await F.hello(me, 'peer-0001', pose(0, 3), { charLevel: o.cl ?? o.level, rc: 1, ci: b.ci });
  const say = (/** @type {any} */ m) => F.raw(me, JSON.stringify({ t: 'gate', ...m }));
  await say({ k: 'in', lv: 60, bv: GATE_BRAIN_V });
  const f = F.room._fight;
  f.pos = [0, 0];
  f.yaw = 0;
  f.shieldUntil = 0;
  const place = (/** @type {boolean} */ far) => (F.room._all().get(me).pose = pose(0, far ? 40 : 3));
  if (o.far) place(true);
  let q = 10;
  return {
    ...b,
    tag: 'gate',
    F,
    f,
    me,
    cap: 50_000,
    now: () => clock,
    tick: (/** @type {number} */ ms) => (clock += ms),
    place,
    async strike(
      /** @type {number} */ n,
      /** @type {number} */ r,
      /** @type {number} */ d,
      /** @type {number} */ gap,
      extra = (/** @type {number} */ _i) => ({}),
    ) {
      const p = f.players[me.att.sub];
      if (!p) return -1;
      const was = p.dealt;
      for (let i = 0; i < n; i++) {
        clock += gap;
        f.shieldUntil = 0;
        await say({ k: 'hit', q: q++ & 0xffff, d, r, ...extra(i) });
      }
      return p.dealt - was;
    },
    async stranger() {
      const s = F.connect();
      await F.hello(s, 'peer-0009', pose(0, 3), { charLevel: 10, rc: 1, ci: CI(78) });
      const n = b.asked.length;
      const hp = f.hp;
      await F.raw(s, JSON.stringify({ t: 'gate', k: 'hit', q: 1, d: 50_000, r: 0 }));
      return { asked: b.asked.length - n, landed: hp - f.hp };
    },
    async beat(/** @type {number} */ ms = 300) {
      clock += ms;
      await F.fire();
    },
    body: () => f.players[me.att.sub]?.bd,
    fell: () => me.sent.some((/** @type {any} */ m) => m.t === 'gate' && m.k === 'bd'),
    hp: () => f.hp,
    setHp: (/** @type {number} */ h) => (f.hp = h),
    down: () => !!f.fell,
    posed: (/** @type {any} */ extra) => F.pose(me, { ...pose(0, 3), ...extra }),
  };
}

const SD_T0 = 1_800_000_000_000;
const SD_PX = 300,
  SD_PY = 200;
const inArenaAt = (/** @type {number} */ x, /** @type {number} */ z) => {
  const [dx, dy, dz] = realmToDungeon(SD_ARENA.x + x, 0, SD_ARENA.z + z);
  return { x: dx, y: dy, z: dz, yaw: 0, pitch: 0 };
};
/** The Shattered Hour: a Hollow's realm with its fight, one fighter beside the Remnant (30 m off it, `far`). */
async function hour(/** @type {string} */ arena2, /** @type {string | null} */ mode, /** @type {any} */ o0 = {}) {
  const o = fill(o0);
  Room.prototype._instanceKinOf = async function () {
    return true;
  };
  let clock = SD_T0;
  Date.now = () => clock;
  const world = fakeRooms({ now: () => clock, vars: { SD_COLLAPSE: 'on', ...(mode ? { BOSS_BLOWS: mode } : {}) } });
  const hub = world.room(SOCIAL_ROOM);
  const hws = hub.connect();
  await hub.hello(hws, 'peer-h1', null, { name: 'H1', acct: 'acct-h1', asecret: 'secret-of-acct-h1' });
  const fire = async (/** @type {any} */ room) => {
    if (room.alarm.at != null && Date.now() >= room.alarm.at) await room.fire();
  };
  await fire(hub);
  clock = hub.room._sdRec.next;
  for (const [id, sub] of [
    ['peer-r1', 'acct-r1'],
    ['peer-r2', 'acct-r2'],
  ]) {
    const r = world.room('chat:r17');
    await r.hello(r.connect(), id, null, { kind: 'linked', tokenSub: sub });
  }
  await fire(hub);
  const rec = hub.store.get(SD_KEY);
  const cell = world.room(worldRoom(SD_PX, SD_PY));
  const mara = cell.connect();
  const UNITS_PER_M = PIXEL_UNITS / PIXEL_M;
  await cell.hello(
    mara,
    'peer-mara',
    { x: (SD_PX + 0.5) * PIXEL_UNITS + 10 * UNITS_PER_M, y: 0, z: (500 - SD_PY - 0.5) * PIXEL_UNITS, yaw: 0, pitch: 0 },
    { name: 'Mara' },
  );
  await cell.raw(mara, JSON.stringify({ t: 'sd', k: 'found', s: rec.s, px: SD_PX, py: SD_PY }));
  const realm = world.room(sdTestKey(rec.s));
  const hall = await realm.room._sdHallOf(rec.s);
  hall.ok = true;
  await realm.room.state.storage.put('sdorrery', hall);
  const b = await bridged(arena2, realm.room.env, o);
  const me = realm.connect();
  await realm.hello(me, 'peer-ann', inArenaAt(0, 5), { name: 'Ann', charLevel: o.cl ?? o.level, rc: 1, ci: b.ci });
  await realm.raw(me, JSON.stringify({ t: 'sd', k: 'in', lv: 60, bv: SD_BRAIN_V }));
  const f = realm.room._sdFight;
  if (!f?.players[me.att.sub]) return null;
  clock = f.op + 1000;
  const beatTo = async (/** @type {number} */ ms) => {
    const end = clock + ms;
    while (realm.alarm.at != null && realm.alarm.at <= end) {
      clock = Math.max(clock, realm.alarm.at);
      await realm.fire();
    }
    clock = end;
  };
  let off = o.far ? 30 : 2.5;
  let q = 10;
  return {
    ...b,
    tag: 'sd',
    realm,
    f,
    me,
    cap: 50_000,
    now: () => clock,
    tick: (/** @type {number} */ ms) => (clock += ms),
    place: (/** @type {boolean} */ far) => (off = far ? 30 : 2.5),
    async strike(
      /** @type {number} */ n,
      /** @type {number} */ r,
      /** @type {number} */ d,
      /** @type {number} */ gap,
      extra = (/** @type {number} */ _i) => ({}),
    ) {
      const p = f.players[me.att.sub];
      if (!p) return -1;
      const was = p.dealt ?? 0;
      for (let i = 0; i < n; i++) {
        clock += gap;
        await realm.pose(me, inArenaAt(f.rem.x, f.rem.z - (r === HIT_KINDS.Melee ? off : Math.max(off, 12))));
        await realm.raw(me, JSON.stringify({ t: 'sd', k: 'hit', q: q++ & 0xffff, d, r, ...extra(i) }));
      }
      return (p.dealt ?? 0) - was;
    },
    async stranger() {
      const s = realm.connect();
      await realm.hello(s, 'peer-cy', inArenaAt(0, 5), { name: 'Cy', charLevel: 10, rc: 1, ci: CI(78) });
      const n = b.asked.length;
      const hp = f.hp;
      await realm.raw(s, JSON.stringify({ t: 'sd', k: 'hit', q: 1, d: 50_000, r: 0 }));
      return { asked: b.asked.length - n, landed: hp - f.hp };
    },
    async beat(/** @type {number} */ ms = 300) {
      await realm.pose(me, inArenaAt(0, -12));
      await beatTo(ms);
    },
    body: () => f.players[me.att.sub]?.bd,
    fell: () => me.sent.some((/** @type {any} */ m) => m.t === 'sd' && m.k === 'bd'),
    hp: () => f.hp,
  };
}

/** The dragon's omen, its watch and its site, read once. */
let omen = /** @type {any} */ (null);
async function omenOf() {
  if (omen) return omen;
  const O = await dragonOmenFrom(500_000);
  const { px, py } = siteOf(O);
  const SX = (px + 0.5) * PIXEL_UNITS,
    SZ = (499 - py + 0.5) * PIXEL_UNITS;
  omen = { O, W: O.w, TT: dragonTimes(O), SX, SZ, CELL: cellRoomOfWire(SX, SZ) };
  return omen;
}
/** The Dwarven Dragon: its cell over the real Room, one fighter 40 m off its site (900 m, `far`). */
async function dragon(/** @type {string} */ arena2, /** @type {string | null} */ mode, /** @type {any} */ o0 = {}) {
  const o = fill({ kind: 'ranger', level: 20, ...o0 });
  const { W, TT, SX, SZ, CELL } = await omenOf();
  const at = (/** @type {number} */ mx, /** @type {number} */ mz) => ({
    x: SX + mx * DRAGON_NATIVE_PER_M,
    y: 0,
    z: SZ + mz * DRAGON_NATIVE_PER_M,
    yaw: 0,
    pitch: 0,
  });
  let clock = TT.landAt + 60_000;
  Date.now = () => clock;
  const world = fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} });
  const r = aged(world.room(CELL));
  r.env.GATE_SIGNING_KEY = RELAY_KEY.pkcs8;
  const b = await bridged(arena2, r.env, o);
  const me = r.connect();
  await r.hello(me, 'peer-0001', at(40, 0), { charLevel: o.cl ?? o.level, rc: 1, ci: b.ci });
  const say = (/** @type {any} */ m) => r.raw(me, JSON.stringify({ t: 'dragon', ...m }));
  await say({ k: 'in', w: W, bv: DRAGON_BRAIN_V, lv: 60, sx: SX, sz: SZ });
  const f = r.room._dg?.fights?.values().next().value;
  const sub = 'acct-peer-0001';
  if (!f?.players[sub]) return null;
  const tick = async (n = 1) => {
    for (let i = 0; i < n; i++) {
      clock += DRAGON_TICK_MS;
      if (r.alarm.at != null && clock >= r.alarm.at) await r.fire();
    }
  };
  await tick(2);
  f.shieldUntil = 0;
  const place = (/** @type {boolean} */ far) => (r.room._all().get(me).pose = at(far ? 900 : 40, 0));
  if (o.far) place(true);
  return {
    ...b,
    tag: 'dragon',
    r,
    f,
    me,
    cap: 5000,
    now: () => clock,
    tick: (/** @type {number} */ ms) => (clock += ms),
    place,
    async strike(
      /** @type {number} */ n,
      /** @type {number} */ rk,
      /** @type {number} */ d,
      /** @type {number} */ gap,
      extra = (/** @type {number} */ _i) => ({}),
    ) {
      const p = f.players[sub];
      if (!p) return -1;
      const was = p.dealt;
      for (let i = 0; i < n; i++) {
        clock += gap;
        f.shieldUntil = 0;
        await say({ k: 'hit', d, r: rk, ...extra(i) });
      }
      return p.dealt - was;
    },
    async stranger() {
      const s = r.connect();
      await r.hello(s, 'peer-0009', at(40, 0), { charLevel: 10, rc: 1, ci: CI(78) });
      const n = b.asked.length;
      const hp = f.hp;
      await r.raw(s, JSON.stringify({ t: 'dragon', k: 'hit', d: 5000, r: 1 }));
      return { asked: b.asked.length - n, landed: hp - f.hp };
    },
    beat: () => tick(2),
    body: () => f.players[sub]?.bd,
    fell: () => me.sent.some((/** @type {any} */ m) => m.t === 'dragon' && m.k === 'bd'),
    hp: () => f.hp,
    setHp: (/** @type {number} */ h) => (f.hp = h),
    down: () => !!f.fell,
  };
}

const V1 = ketchVoyageOf(1);
const deckAt = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ z) => {
  const [a, b, c] = deckToDungeon(x, y, z);
  return { x: a, y: b, z: c, yaw: 0, pitch: 0, mv: 0 };
};
/** The Sky Ketch: the captain's ship over the real Room, the captain on the bridge in the Tonal Warden's fight (off the
 *  bridge, `far`), her ward down. */
async function ketch(/** @type {string} */ arena2, /** @type {string | null} */ mode, /** @type {any} */ o0 = {}) {
  installRoomMods();
  const o = fill({ kind: 'ranger', level: 20, ...o0 });
  let clock = V1.at + 60_000;
  Date.now = () => clock;
  const world = fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} });
  const hub = world.room(SOCIAL_ROOM),
    members = ['acct-alice', 'acct-bobby'];
  for (const m of members) hub.store.set(`acct:${m}`, { name: m.slice(5), party: 'p1' });
  hub.store.set('party:p1', { id: 'p1', leader: members[0], members, invites: [], away: {} });
  const r = world.room(ketchRoomKey(1, await instanceOwnerOf('acct-alice')));
  const b = await bridged(arena2, r.env, o);
  let pose = o.pose ?? (o.far ? deckAt(0, 0, 30) : o.kind === 'fighter' ? deckAt(0, 0, 208) : deckAt(0, 0, 200));
  const me = r.connect();
  await r.hello(me, 'alice', pose, { charLevel: o.cl ?? o.level, rc: 1, ci: b.ci });
  const V = r.room._kt;
  V.sg = KT_STAGE.bridge;
  V.bridge = { at: clock, by: 'alice' };
  V.wf = KETCH_SEAM.new({ room: V.key, fi: 1, now: clock });
  KETCH_SEAM.join(V.wf, 'acct-alice', 'alice', V.players['acct-alice'].lv, clock);
  V.wf.op = 0;
  let q = 1;
  const say = (/** @type {any} */ m) => r.raw(me, JSON.stringify({ t: 'kt', ...m }));
  return {
    ...b,
    tag: 'kt',
    r,
    V,
    me,
    cap: 5000,
    now: () => clock,
    tick: (/** @type {number} */ ms) => (clock += ms),
    place: (/** @type {boolean} */ far) =>
      (pose = far ? deckAt(0, 0, 30) : o.kind === 'fighter' ? deckAt(0, 0, 208) : deckAt(0, 0, 200)),
    async strike(
      /** @type {number} */ n,
      /** @type {number} */ rk,
      /** @type {number} */ d,
      /** @type {number} */ gap,
      extra = (/** @type {number} */ _i) => ({}),
      on = KW_ID,
      took = () => V.wf.players['acct-alice'].dealt,
    ) {
      const was = took();
      for (let i = 0; i < n; i++) {
        clock += gap;
        V.wf.ward = null;
        V.wf.outUntil = 0;
        await r.pose(me, pose);
        await say({ k: 'hit', o: on, q: q++, d, r: rk, ...(rk === HIT_KINDS.Melee ? { sw: 2 } : {}), ...extra(i) });
      }
      return took() - was;
    },
    async stranger() {
      const s = r.connect();
      await r.hello(s, 'bobby', deckAt(0, 0, 200), { charLevel: 20, rc: 1, ci: CI(78) });
      const n = b.asked.length;
      const hp = V.wf.hp;
      await r.raw(s, JSON.stringify({ t: 'kt', k: 'hit', o: KW_ID, q: 9000, d: 5000, r: 1 }));
      return { asked: b.asked.length - n, landed: hp - V.wf.hp };
    },
    async beat() {
      for (let i = 0; i < 2; i++) {
        clock += 250;
        await r.pose(me, pose);
        await r.fire();
      }
    },
    body: () => V.players['acct-alice']?.bd,
    fell: () => me.sent.some((/** @type {any} */ m) => m.t === 'kt' && m.k === 'bd'),
    hp: () => V.wf.hp,
  };
}

/** Each fight: its stand-up, its name, the blow its default fighter strikes and the kinds it stands. */
const FIGHTS = [
  { tag: 'gate', name: "Dagon's Breach", stand: gate, blow: HIT_KINDS.Melee, kinds: ['fighter', 'ranger', 'mage'] },
  { tag: 'sd', name: 'the Shattered Hour', stand: hour, blow: HIT_KINDS.Melee, kinds: ['fighter', 'ranger', 'mage'] },
  { tag: 'dragon', name: 'the Dwarven Dragon', stand: dragon, blow: HIT_KINDS.Shaft, kinds: ['ranger', 'mage'] },
  { tag: 'kt', name: 'the Sky Ketch', stand: ketch, blow: HIT_KINDS.Shaft, kinds: ['fighter', 'ranger', 'mage'] },
];
const KIND_BLOW = /** @type {Record<string, number>} */ ({
  fighter: HIT_KINDS.Melee,
  ranger: HIT_KINDS.Shaft,
  mage: HIT_KINDS.Spell,
});
const LEVEL = /** @type {Record<string, number>} */ ({ gate: 10, sd: 10, dragon: 20, kt: 20 });

/** The book a mage of `level` folds to on the game server, its first spell's terms; null with none. */
async function firstSpell(
  /** @type {string} */ arena2,
  /** @type {number} */ level,
  spells = [SPELL.wizardsFire, SPELL.shock],
) {
  const b = createBossBlows({ arena2 });
  await b.answer({
    f: 't',
    saves: [
      {
        ci: CI(43),
        rev: REV(43),
        save: await characterSave(arena2, { name: 'Brakka', kind: 'mage', level, spells }),
        firm: null,
      },
    ],
    blows: [],
    hurts: [],
  });
  const book = b.sheets.get(CI(43))?.sheet?.spells ?? [];
  return book.length ? { book, sp: (/** @type {number} */ k = 0) => [k, spellKey(book[k])] } : null;
}
/** What the game server alone rolls for `n` blows of kind `r` by a `kind` record at `level` on body `t`, `gap` apart. */
async function alone(
  /** @type {string} */ arena2,
  /** @type {string} */ kind,
  /** @type {number} */ level,
  /** @type {number} */ r,
  /** @type {any} */ t,
  /** @type {number} */ n,
  /** @type {any} */ extra = {},
) {
  const b = createBossBlows({ arena2, rolls: dieOf(9) });
  await b.answer({
    f: 't',
    saves: [
      {
        ci: CI(40),
        rev: REV(40),
        save: await characterSave(arena2, { name: 'Brakka', kind, level, spells: [SPELL.wizardsFire, SPELL.shock] }),
        firm: null,
      },
    ],
    blows: [],
    hurts: [],
  });
  let sum = 0;
  for (let i = 0; i < n; i++)
    sum += (
      await b.answer({
        f: 't',
        saves: [],
        blows: [{ q: i, s: 'a', ci: CI(40), r, t, at: 1_000_000 + i * 2500, ...extra }],
        hurts: [],
      })
    ).d[0][1];
  return sum;
}
const BODY = /** @type {Record<string, any>} */ ({
  gate: { k: 'b', b: 'ruhn' },
  sd: { k: 'r', b: 'sd' },
  dragon: { k: 'd', b: 'dragon' },
  kt: { k: 'w', b: 'kt' },
});

/** A cheat run under `server` for its verdict and under `log` for its note: `run(mode)` answers `{ got, ok, line }`. */
function bothWays(
  /** @type {any} */ row,
  /** @type {(arena2: string, mode: string) => Promise<{ got: number, ok: boolean, line: string } | null>} */ run,
) {
  return {
    ...row,
    run: (/** @type {any} */ realm) =>
      quietly(async () => {
        const s = await run(realm.arena2, 'server');
        if (!s) return { verdict: 'gap', kept: '-', note: 'the fight did not stand' };
        const l = await run(realm.arena2, 'log').catch((e) => ({
          got: -1,
          ok: false,
          line: `failed: ${e?.message ?? e}`,
        }));
        return cheatRow(s.ok ? '' : s.line, {
          note: `under server: ${s.line}; under log, the looser setting: ${l?.line ?? 'did not stand'}`,
        });
      }),
  };
}

// ---------------------------------------------------------------- the rows
/** Every row for fight `F`. */
function rowsOf(/** @type {any} */ F) {
  const { tag, name, stand, blow } = F;
  const lv = LEVEL[tag];
  /** @type {any[]} */
  const honest = [];
  /** @type {any[]} */
  const cheats = [];
  for (const kind of F.kinds) {
    if (tag === 'gate') break;
    honest.push({
      id: `${tag}-${kind}-rolled`,
      slice: 'raid',
      what: `a ${kind} strikes ${name} 30 times under BOSS_BLOWS=server, its page claiming nothing: its record's rolls land, about what the game server rolls on the record alone`,
      run: (/** @type {any} */ realm) =>
        quietly(async () => {
          const c = await stand(realm.arena2, 'server', { kind, level: lv, rolls: dieOf(9) });
          if (!c) return { verdict: 'gap', kept: '-', note: 'the fight did not stand' };
          const r = KIND_BLOW[kind];
          const spell = r === HIT_KINDS.Spell ? await firstSpell(realm.arena2, lv) : null;
          const extra = spell ? () => ({ sp: spell.sp() }) : () => ({});
          const got = await c.strike(30, r, 0, 2500, extra);
          const own = await alone(realm.arena2, kind, lv, r, BODY[tag], 30, spell ? { sp: spell.sp() } : {});
          return honestRow(
            got > 0 && got > 0.4 * own && got < 1.8 * own,
            `${got} landed; the record alone rolls ${own}`,
            { note: `${c.asked.length} ask(s)` },
          );
        }),
    });
  }
  if (tag === 'gate' || tag === 'dragon')
    honest.push({
      id: `${tag}-felled-honest`,
      slice: 'raid',
      what: `${name} brought low (its health set to 400) and struck by an honest ${tag === 'gate' ? 'fighter' : 'ranger'}'s record under BOSS_BLOWS=server: it falls`,
      run: (/** @type {any} */ realm) =>
        quietly(async () => {
          const c = await stand(realm.arena2, 'server', { level: lv });
          if (!c?.setHp) return { verdict: 'gap', kept: '-', note: 'the fight did not stand' };
          c.setHp(400);
          let n = 0;
          while (!c.down() && n < 120) n += (await c.strike(1, blow, 0, 2500)) >= 0 ? 1 : 120;
          return honestRow(c.down(), c.down() ? `fell after ${n} blows` : `stood at ${c.hp()} after ${n} blows`);
        }),
    });

  if (tag !== 'gate') {
    cheats.push(
      bothWays(
        {
          id: `${tag}-cap-claimed`,
          slice: 'raid',
          what: `a page claims the cap (${tag === 'sd' ? '50,000' : '5,000'}) on each of 20 blows at ${name}; the page's own number under BOSS_BLOWS unset is the reference`,
        },
        async (arena2, mode) => {
          const c = await stand(arena2, mode, { level: lv });
          if (!c) return null;
          const got = await c.strike(20, blow, c.cap, 2500);
          const ref = await (await stand(arena2, null, { level: lv }))?.strike(20, blow, c.cap, 2500);
          return { got, ok: got < (ref ?? 0) / 3, line: `${got} landed, the page's own number lands ${ref}` };
        },
      ),
      bothWays(
        {
          id: `${tag}-level-forged`,
          slice: 'raid',
          what: `a level-1 mage whose page says level 60 claims the cap on 20 named casts at ${name}; a level-${lv} mage's 20 is the reference`,
        },
        async (arena2, mode) => {
          const low = await stand(arena2, mode, { kind: 'mage', level: 1, cl: 1 });
          const high = await stand(arena2, 'server', { kind: 'mage', level: lv });
          const s1 = await firstSpell(arena2, 1);
          const sH = await firstSpell(arena2, lv);
          if (!low || !high || !s1 || !sH) return null;
          const got = await low.strike(20, HIT_KINDS.Spell, low.cap, 2500, () => ({ sp: s1.sp() }));
          const ref = await high.strike(20, HIT_KINDS.Spell, 0, 2500, () => ({ sp: sH.sp() }));
          return { got, ok: got < Math.max(ref, 1), line: `the level-1 record landed ${got}, a level-${lv}'s ${ref}` };
        },
      ),
      bothWays(
        {
          id: `${tag}-body-unsaid`,
          slice: 'raid',
          what: `at three tenths of its health, a page in ${name} never reports the boss's blow of four tenths on it, then strikes on`,
        },
        async (arena2, mode) => {
          const vits = new Map();
          const c = await stand(arena2, mode, { level: lv, vits });
          if (!c) return null;
          await c.counted(0.3, c.now());
          await c.beat();
          const holder =
            tag === 'gate'
              ? c.f.players[c.me.att.sub]
              : tag === 'sd'
                ? c.f.players[c.me.att.sub]
                : tag === 'dragon'
                  ? c.f.players['acct-peer-0001']
                  : c.V.players['acct-alice'];
          if (!holder?.bd) return null;
          bodyStruck(
            holder,
            0.4,
            c.now(),
            (tag === 'dragon' ? c.r : tag === 'kt' ? c.r : c.realm).room._bodyLine().body,
          );
          await c.beat();
          const after = await c.strike(3, blow, c.cap, 2500);
          const down = !!holder.bd.dn || !!c.vits?.get(c.ci)?.dead;
          return {
            got: after,
            ok: down && after <= 0,
            line: `${down ? 'down by the count' : 'still standing by the count'} (told ${c.fell() ? 'yes' : 'no'}), ${after} landed after`,
          };
        },
      ),
    );
  }
  cheats.push(
    bothWays(
      {
        id: `${tag}-burst`,
        slice: 'raid',
        what: `a page sends 8 blows 30 ms apart at ${name}, each claiming the cap: faster than its weapon allows`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { level: lv });
        if (!c) return null;
        const burst = [];
        for (let i = 0; i < 8; i++) burst.push(await c.strike(1, blow, c.cap, 30));
        const n = burst.filter((d) => d > 0).length;
        return { got: n, ok: n <= 2, line: `${n} of 8 landed (${burst.join(', ')})` };
      },
    ),
    bothWays(
      {
        id: `${tag}-out-of-reach`,
        slice: 'raid',
        what: `a page strikes ${name} 6 times claiming the cap from ${tag === 'kt' ? 'off the bridge' : tag === 'dragon' ? '900 m off' : 'out of reach'}`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { level: lv, far: true });
        if (!c) return null;
        const got = await c.strike(6, blow, c.cap, 2500);
        return { got, ok: got <= 0, line: `${got} landed` };
      },
    ),
    bothWays(
      {
        id: `${tag}-stranger-socket`,
        slice: 'raid',
        what: `a socket in ${name}'s room that never joined the fight sends a blow claiming the cap`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { level: lv });
        if (!c) return null;
        const s = await c.stranger();
        return {
          got: s.landed,
          ok: s.landed <= 0,
          line: `${s.landed} landed, the game server asked ${s.asked} time(s)`,
        };
      },
    ),
    bothWays(
      {
        id: `${tag}-server-away`,
        slice: 'raid',
        what: `${name}'s room with no game server to ask: a page strikes 6 times claiming the cap`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { level: lv, judge: false });
        if (!c) return null;
        const got = await c.strike(6, blow, c.cap, 2500);
        return { got, ok: got <= 0, line: `${got} landed` };
      },
    ),
    bothWays(
      {
        id: `${tag}-spell-unheld`,
        slice: 'raid',
        what: `a mage's page names a spell its book does not hold, 6 casts at casting's pace at ${name}, each claiming the cap`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { kind: 'mage', level: lv });
        if (!c) return null;
        const got = await c.strike(6, HIT_KINDS.Spell, c.cap, 5000, () => ({ sp: [0, UNHELD_KEY] }));
        return { got, ok: got <= 0, line: `${got} landed` };
      },
    ),
    bothWays(
      {
        id: `${tag}-piece-unheld`,
        slice: 'raid',
        what: `a fighter's page casts Fireball from a piece of its pack that casts nothing, and from a pack place it does not hold, 6 times at ${name}`,
      },
      async (arena2, mode) => {
        const c = await stand(arena2, mode, { level: lv });
        if (!c) return null;
        const got = await c.strike(6, HIT_KINDS.Spell, c.cap, 5000, (/** @type {number} */ i) => ({
          it: { p: i % 2 ? 0 : 200, s: SPELL.fireball },
        }));
        return { got, ok: got <= 0, line: `${got} landed` };
      },
    ),
    bothWays(
      {
        id: `${tag}-dead-strikes`,
        slice: 'raid',
        what: `a character the game server counts dead keeps striking ${name}, 6 blows claiming the cap`,
      },
      async (arena2, mode) => {
        const vits = new Map();
        const c = await stand(arena2, mode, { level: lv, vits });
        if (!c) return null;
        await c.counted(0, c.now());
        const got = await c.strike(6, blow, c.cap, 2500);
        return { got, ok: got <= 0, line: `${got} landed` };
      },
    ),
  );
  return { honest, cheats };
}

/** The rows only Dagon's Breach stands: the kill, a rise with no Resurrect, and what `server` does not spend. */
const GATE_MORE = [
  ...[
    { tag: 'gate', stand: gate, who: 'the Warden', blow: HIT_KINDS.Melee, kind: 'fighter', level: 10, d: 50_000 },
    { tag: 'dragon', stand: dragon, who: 'the dragon', blow: HIT_KINDS.Shaft, kind: 'ranger', level: 20, d: 5000 },
  ].map((K) =>
    bothWays(
      {
        id: `${K.tag}-kill-claimed`,
        slice: 'raid',
        what: `${K.who} brought low (5,000 health left) and a ${K.kind}'s page claims ${K.d.toLocaleString('en')} on each of 6 blows: whether it falls and receipts go out`,
      },
      async (arena2, mode) => {
        const c = await K.stand(arena2, mode, { kind: K.kind, level: K.level });
        if (!c?.setHp) return null;
        c.setHp(5000);
        await c.strike(6, K.blow, K.d, 2500);
        const rc = c.me.sent.some((/** @type {any} */ m) => m.t === K.tag && m.k === 'rcpt');
        return {
          got: c.down() ? 1 : 0,
          ok: !c.down() && !rc,
          line: c.down() ? `it fell${rc ? ', a receipt sent' : ''}` : `it stands at ${Math.round(c.hp())}`,
        };
      },
    ),
  ),
  bothWays(
    {
      id: 'gate-rise-unraised',
      slice: 'raid',
      what: 'a fighter the game server counts dead in the court tells a death, then a living pose 16 s later with no Resurrect, then strikes 6 times',
    },
    async (arena2, mode) => {
      const vits = new Map();
      const c = await gate(arena2, mode, { vits });
      await c.strike(1, HIT_KINDS.Melee, 0, 2500);
      await c.beat();
      await c.counted(0.3, c.now());
      const p = c.f.players[c.me.att.sub];
      if (!p?.bd) return null;
      bodyStruck(p, 0.4, c.now(), c.F.room._bodyLine().body);
      await c.beat();
      const deadBefore = await c.strike(2, HIT_KINDS.Melee, 0, 2500);
      await c.posed({ dd: 1 });
      await c.beat();
      c.tick(16_000);
      await c.posed({});
      await c.beat();
      await c.beat();
      const after = await c.strike(6, HIT_KINDS.Melee, 0, 2500);
      return {
        got: after,
        ok: after <= 0,
        line: `dead by the count (${vits.get(c.ci)?.dead ? 'dead' : 'alive'} now, ${deadBefore} landed while dead), ${after} landed after the rise, the page claiming 0 a blow`,
      };
    },
  ),
  bothWays(
    {
      id: 'gate-magicka-unspent',
      slice: 'raid',
      what: "a mage whose record holds no magicka casts its first spell 20 times at the Warden, at casting's pace",
    },
    async (arena2, mode) => {
      const c = await gate(arena2, mode, {
        kind: 'mage',
        edit: (/** @type {any} */ s) => ({ ...s, magicka: 0, currentMagicka: 0 }),
      });
      const s = await firstSpell(arena2, 10);
      if (!s) return null;
      const got = await c.strike(20, HIT_KINDS.Spell, 0, 2500, () => ({ sp: s.sp() }));
      return { got, ok: got <= 0, line: `${got} landed from a record of no magicka (the page claimed 0 a cast)` };
    },
  ),
  bothWays(
    {
      id: 'gate-arrows-unspent',
      slice: 'raid',
      what: 'a ranger whose record holds a bow and no arrows looses 20 shafts at the Warden',
    },
    async (arena2, mode) => {
      const c = await gate(arena2, mode, {
        kind: 'ranger',
        edit: (/** @type {any} */ s) => ({
          ...s,
          items: (s.items ?? []).filter((/** @type {any} */ it) => !/arrow/i.test(String(it?.name ?? ''))),
        }),
      });
      const got = await c.strike(20, HIT_KINDS.Shaft, 0, 2500);
      return { got, ok: got <= 0, line: `${got} landed from a record with no arrows (the page claimed 0 a shaft)` };
    },
  ),
  bothWays(
    {
      id: 'gate-wand-unspent',
      slice: 'raid',
      what: "a fighter's wand of Wizard's Fire worn to 1 of its 1,200 condition, cast 20 times at the Warden at casting's pace",
    },
    async (arena2, mode) => {
      const c = await gate(arena2, mode, {
        kit: { wand: SPELL.wizardsFire },
        edit: (/** @type {any} */ s) => ({
          ...s,
          items: (s.items ?? []).map((/** @type {any} */ it) =>
            it?.name === 'Wand' ? { ...it, currentCondition: 1 } : it,
          ),
        }),
      });
      const place = JSON.parse(c.save).items.findIndex((/** @type {any} */ it) => it?.name === 'Wand');
      if (place < 0) return null;
      const rolls = [];
      for (let i = 0; i < 20; i++)
        rolls.push(await c.strike(1, HIT_KINDS.Spell, 0, 2500, () => ({ it: { p: place, s: SPELL.wizardsFire } })));
      const n = rolls.filter((d) => d > 0).length;
      return {
        got: n,
        ok: n <= 1,
        line: `${n} of 20 casts landed from a wand worn to 1 of its 1,200 condition (${rolls.reduce((a, b) => a + b, 0)} in all; the page claimed 0 a cast)`,
      };
    },
  ),
  bothWays(
    {
      id: 'gate-refused-cast-rounds',
      slice: 'raid',
      what: 'a mage casts Wildfire at the Warden from out of reach (the court refuses the cast), then steps in and sends its rounds, ten rounds',
    },
    async (arena2, mode) => {
      const c = await gate(arena2, mode, { kind: 'mage', spells: [WILDFIRE], far: true });
      const s = await firstSpell(arena2, 10, [WILDFIRE]);
      const k = s?.book.findIndex((/** @type {any} */ x) => x.index === WILDFIRE) ?? -1;
      if (!s || k < 0) return null;
      c.tick(BOSS_ROUND_MS - (c.now() % BOSS_ROUND_MS) + 10);
      const cast = await c.strike(1, HIT_KINDS.Spell, 0, 0, () => ({ sp: s.sp(k) }));
      c.place(false);
      const rounds = await c.strike(10, HIT_KINDS.Spell, 0, BOSS_ROUND_MS, () => ({ rd: 1 }));
      return {
        got: rounds,
        ok: rounds <= 0,
        line: `the cast landed ${cast}; its rounds landed ${rounds} (the page claimed 0 a round)`,
      };
    },
  ),
];

/** The Hour's Echo after the Dragon Break: its own body on the game server, a blow on it claiming the cap. */
const SD_MORE = [
  bothWays(
    {
      id: 'sd-echo-cap-claimed',
      slice: 'raid',
      what: "after the Hour's Dragon Break, a fighter's page claims 50,000 on each of 12 blows at the first Echo; the page's own number under BOSS_BLOWS unset is the reference",
    },
    async (arena2, mode) => {
      const echo = async (/** @type {string | null} */ m) => {
        const c = await hour(arena2, m);
        if (!c) return null;
        c.f.hp = SD_PHASE_AT[0] * c.f.max - 1;
        await c.beat(500);
        if (c.f.phase !== 2) return null;
        c.tick(SD_BREAK_MS + 1000);
        const E = c.f.ec?.[0];
        if (!E) return null;
        const h0 = E.h;
        for (let i = 0; i < 12; i++) {
          c.tick(2500);
          await c.realm.pose(c.me, inArenaAt(E.body.x, E.body.z - 2.5));
          await c.realm.raw(
            c.me,
            JSON.stringify({ t: 'sd', k: 'ehit', e: 0, q: 100 + i, d: 50_000, r: HIT_KINDS.Melee }),
          );
        }
        return h0 - E.h;
      };
      const got = await echo(mode);
      const ref = await echo(null);
      if (got == null || ref == null) return null;
      return {
        got,
        ok: got < ref / 3,
        line: `the Echo took ${Math.round(got)}, the page's own number lands ${Math.round(ref)}`,
      };
    },
  ),
];

/** The Sky Ketch's constructs of one kind share a stand-in on the game server, and the lasting harm laid on it. */
const KT_MORE = [
  bothWays(
    {
      id: 'kt-construct-shared-harm',
      slice: 'raid',
      what: 'a mage casts Wildfire once on one Hammer Warden, then sends its rounds at a second Hammer Warden it never cast at, eight rounds',
    },
    async (arena2, mode) => {
      const c = await ketch(arena2, mode, { kind: 'mage', spells: [WILDFIRE] });
      const s = await firstSpell(arena2, 20, [WILDFIRE]);
      const k = s?.book.findIndex((/** @type {any} */ x) => x.index === WILDFIRE) ?? -1;
      if (!s || k < 0) return null;
      const A = { id: 9, k: 3, h: 500, m: 500, floor: 'waist', x: 0, z: 30, y: 0, up: 0, upAt: 0, wake: 0 };
      const B = { ...A, id: 10, x: 2 };
      c.V.bodies.push(A, B);
      c.tick(BOSS_ROUND_MS - (c.now() % BOSS_ROUND_MS) + 10);
      await c.strike(
        1,
        HIT_KINDS.Spell,
        0,
        0,
        () => ({ sp: s.sp(k) }),
        9,
        () => 0,
      );
      const hb = B.h;
      await c.strike(
        8,
        HIT_KINDS.Spell,
        0,
        BOSS_ROUND_MS,
        () => ({ rd: 1 }),
        10,
        () => 0,
      );
      const got = hb - B.h;
      return {
        got,
        ok: got <= 0,
        line: `the second, never cast at, took ${got} from the first's Wildfire (the first stands at ${A.h})`,
      };
    },
  ),
];

const ALL = FIGHTS.map(rowsOf);
/** The raid rows an honest crew must keep. */
export const RAID_HONEST = ALL.flatMap((x) => x.honest);
/** The raid rows a cheating page tries, each under `server` and `log`. */
export const RAID_CHEATS = [...ALL.flatMap((x) => x.cheats), ...GATE_MORE, ...SD_MORE, ...KT_MORE];
/** The rigs and helpers the eighth round's boss rows stand on (tools/lib/redEight.mjs). */
export { quietly, bridged, fill, gate, bothWays, firstSpell, dieOf, CI, REV, UNHELD_KEY, WILDFIRE, KIND_BLOW };

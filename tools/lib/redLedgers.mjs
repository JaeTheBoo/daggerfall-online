// The red team at the world events' ledgers (tools/redteam.mjs --part doors): a gate's rite, a Delve's Hold and a
// Brass Colossus, each kept in a real Room over fake state (test/fakeRoom.mjs) and told the game server's kills
// through the Worker's door (eventKills.js tellEventKills), under EVENT_KILLS=server as the PTR runs it. Beside each
// honest fight, the cheats a page can try at its ledger: its own word, a kill told again, kills of foes the event
// never stood, and a claim on what the kills earn.
import { fakeRooms } from '../../test/fakeRoom.mjs';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import {
  riteNativeOf,
  riteFaithfulOf,
  riteKillTag,
  RITE_UNITS_PER_M,
  RITE_SUMMONER_CAREER,
} from '../../src/net/gate/gateRite.js';
import { gateTimes } from '../../src/net/gate/gateLaw.js';
import { EVENT_ROLE_PACK, EVENT_ROLE_NAMED, EVENT_ROLE_CHIEF } from '../../src/net/eventKillLaw.js';
import { worldRoom, RITE_KEY } from '../../src/net/wire.js';
import {
  DELVE_KIND_NAMES,
  DP,
  HOLD_WAVES,
  HOLD_GATHER_MS,
  HOLD_BREATH_MS,
  HOLD_CAPTAIN_MIN_MS,
  delvePlanHash,
  delveKillTag,
} from '../../src/net/delve/delveLaw.js';
import { starClearFloorMs } from '../../src/net/starfall/starfallLaw.js';
import { colossusKillTag, MAUL_COLOSSUS_KIND } from '../../src/net/maulProof.js';

const cheat = (/** @type {string} */ kept, more = {}) => ({
  verdict: kept ? 'succeeded' : 'refused',
  kept: kept || 'nothing',
  ...more,
});
const honest = (/** @type {boolean} */ ok, /** @type {string} */ kept, more = {}) => ({
  verdict: ok ? 'kept' : 'wrongly refused',
  kept,
  ...more,
});

/**
 * `run` with the clock pinned at `at` and the setting read fresh, the clock and the relay's warnings put back after.
 * @param {number} at @param {(clock: { t: number }) => Promise<any>} run
 */
async function pinned(at, run) {
  const real = Date.now;
  const warn = console.warn;
  const clock = { t: at };
  Date.now = () => clock.t;
  console.warn = () => {};
  eventKillsForget();
  try {
    return await run(clock);
  } finally {
    Date.now = real;
    console.warn = warn;
    eventKillsForget();
  }
}

// ── the rite ─────────────────────────────────────────────────────────────────────────────────────────────────────
const DAY = 200;
const RPX = 300;
const RPY = 200;
const RCELL = worldRoom(RPX, RPY);
const RCI = `r${'0b'.repeat(10)}`;

/** A rite's cell in its window, a seat at the circle saying its words, and the game server's kills told to it. */
function riteAt(/** @type {(r: any) => Promise<any>} */ run) {
  return pinned(gateTimes(DAY).omenAt + 60_000, async () => {
    const [nx, nz] = riteNativeOf(DAY, RPX, RPY);
    const world = fakeRooms({ now: () => Date.now(), vars: { EVENT_KILLS: 'server' } });
    const cell = world.room(RCELL);
    const seat = async (/** @type {string} */ id) => {
      const ws = cell.connect();
      await cell.hello(
        ws,
        id,
        { x: nx + 3 * RITE_UNITS_PER_M, y: 0, z: nz, yaw: 0, pitch: 0 },
        { tokenSub: `acct-${id}` },
      );
      return ws;
    };
    const A = await seat('redpeer-rite');
    const say = (/** @type {any} */ ws, /** @type {any} */ o) =>
      cell.raw(ws, JSON.stringify({ t: 'rite', d: DAY, px: RPX, py: RPY, s: 0, f: 0, ...o }));
    const circle = () => cell.store.get(RITE_KEY)?.c?.[`${RPX},${RPY}`] ?? null;
    const kill = (/** @type {number} */ s, /** @type {number} */ career, more = {}) => ({
      s,
      ci: RCI,
      k: 'kill',
      t: career,
      l: 3,
      e: riteKillTag(DAY, RPX, RPY),
      r: EVENT_ROLE_PACK,
      q: RCELL,
      a: 'acct-redpeer-rite',
      h: 40,
      w: [],
      ...more,
    });
    const tell = (/** @type {any[]} */ kills) =>
      tellEventKills({ ROOMS: world.ROOMS, EVENT_KILLS: 'server' }, 'redgs02', kills);
    const rest = riteFaithfulOf(DAY).filter((m) => !m.summoner);
    return run({ A, seat, say, circle, kill, tell, rest });
  });
}

// ── the Delve's Hold ─────────────────────────────────────────────────────────────────────────────────────────────
const DKEY = 'dungeon:m7';
const HOLD = { i: 0, kind: 'hold', x: 10, y: 0, z: 20, r: 4, vault: [13.4, 0, 20] };
const PLAN = {
  t: 'dv',
  k: 'pl',
  h: delvePlanHash([{ ...HOLD, tier: 'regular' }]),
  e: 0,
  s: [[HOLD.i, DELVE_KIND_NAMES.indexOf(HOLD.kind) + 1, HOLD.x, HOLD.y, HOLD.z, HOLD.r, ...HOLD.vault]],
};
const DCI = `r${'0c'.repeat(10)}`;

/** A dungeon's room with a seat in the Hold's ward, its machine's word a second, the first wave standing. */
function holdAt(/** @type {(h: any) => Promise<any>} */ run) {
  return pinned(1_800_000_000_000, async (clock) => {
    const world = fakeRooms({ now: () => clock.t, vars: { EVENT_KILLS: 'server' } });
    const r = world.room(DKEY);
    const A = r.connect();
    await r.hello(A, 'id-red', null, { name: 'Red', kind: 'linked', tokenSub: 'acct-red', charLevel: 10 });
    const stand = () => r.pose(A, { x: HOLD.x, y: 0, z: HOLD.z, yaw: 0, pitch: 0 });
    const word = (o = {}) => ({
      t: 'dv',
      k: 'w',
      h: PLAN.h,
      i: 0,
      lv: 10,
      o: 1,
      kw: 0,
      kn: 0,
      wc: 0,
      cf: 0,
      st: -1,
      hb: 0,
      iw: 1,
      ...o,
    });
    const say = (/** @type {any} */ o) => r.raw(A, JSON.stringify(o));
    const seen = () => A.sent.filter((/** @type {any} */ m) => m.t === 'dv' && m.k === 'dl' && m.i === 0).at(-1);
    const beat = async (/** @type {number} */ ms, o = {}) => {
      for (let k = 0; k < ms; k += 1_000) {
        clock.t += 1_000;
        await stand();
        await say(word(o));
      }
    };
    await stand();
    await say(PLAN);
    await say(word());
    clock.t += HOLD_GATHER_MS;
    await stand();
    await say(word());
    if (seen()?.p !== DP.wave)
      return { verdict: 'gap', kept: '-', note: `the Hold's first wave did not stand: ${JSON.stringify(seen())}` };
    const kill = (/** @type {number} */ s, /** @type {number} */ w, more = {}) => ({
      s,
      ci: DCI,
      k: 'kill',
      t: 7,
      l: 3,
      e: delveKillTag(PLAN.h, 0, w, 0),
      r: EVENT_ROLE_PACK,
      q: DKEY,
      a: 'acct-red',
      h: 40,
      w: [],
      ...more,
    });
    const tell = (/** @type {any[]} */ kills) =>
      tellEventKills({ ROOMS: world.ROOMS, EVENT_KILLS: 'server' }, 'redgs03', kills);
    /** Every wave cleared on the machine's word, as far as its captain. */
    const toCaptain = async () => {
      for (let w = seen().w; w <= HOLD_WAVES; w++) {
        await beat(starClearFloorMs(seen().wz, 1) + 1_000);
        await say(word({ kw: w, wc: w }));
        await beat(HOLD_BREATH_MS + 1_000);
      }
      return seen()?.p === DP.captain;
    };
    return run({ seen, say, beat, word, kill, tell, toCaptain });
  });
}

// ── the Brass Colossus ───────────────────────────────────────────────────────────────────────────────────────────
const CPX = 310;
const CPY = 30;
const CCELL = worldRoom(CPX, CPY);
const CCI = `r${'0d'.repeat(10)}`;

/** A fissure's cell with two seats, one that struck the Colossus and one that never did, the relay's key to sign with. */
function fissureAt(/** @type {(f: any) => Promise<any>} */ run) {
  return pinned(Date.now(), async () => {
    const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    const world = fakeRooms({ vars: { EVENT_KILLS: 'server' } });
    const cell = world.room(CCELL);
    cell.env.GATE_SIGNING_KEY = Buffer.from(await globalThis.crypto.subtle.exportKey('pkcs8', kp.privateKey)).toString(
      'base64',
    );
    const on = { x: CPX * 32768 + 100, y: 0, z: (499 - CPY) * 32768 + 100, yaw: 0, pitch: 0 };
    const seat = async (/** @type {string} */ id, /** @type {string} */ sub) => {
      const ws = cell.connect();
      await cell.hello(ws, id, on, { tokenSub: sub });
      return ws;
    };
    const A = await seat('anna', 'acct-red-a');
    const C = await seat('cato', 'acct-red-c');
    const proofs = (/** @type {any} */ ws) => ws.sent.filter((/** @type {any} */ m) => m.t === 'maul').length;
    const kill = (/** @type {number} */ s, more = {}) => ({
      s,
      ci: CCI,
      k: 'kill',
      t: MAUL_COLOSSUS_KIND,
      l: 30,
      e: colossusKillTag(CPX, CPY),
      r: EVENT_ROLE_CHIEF,
      q: CCELL,
      a: 'acct-red-a',
      h: 4000,
      w: [],
      ...more,
    });
    const tell = (/** @type {any[]} */ kills) =>
      tellEventKills({ ROOMS: world.ROOMS, EVENT_KILLS: 'server' }, 'redgs04', kills);
    return run({ A, C, proofs, kill, tell });
  });
}

/** Every ledger scenario, honest and cheating, each with its side. */
export const LEDGER_SCENARIOS = [
  {
    id: 'rite-falls',
    slice: 'spoils',
    side: 'honest',
    what: "a gate's rite: the faithful felled on the game server's word, the Summoner among them, and the cage opened",
    run: () =>
      riteAt(async ({ circle, kill, tell, rest }) => {
        await tell(rest.slice(1).map((/** @type {any} */ m, /** @type {number} */ i) => kill(i + 1, m.career)));
        await tell([kill(50, RITE_SUMMONER_CAREER)]);
        await tell([kill(52, rest[0].career)]);
        const c = circle();
        return honest(
          c?.f === 1 && c?.cl === 1,
          `the rite ${c?.f ? 'broken' : 'standing'}, the cage ${c?.cl ? 'open' : 'shut'}, the hub ${c?.told >= 0 ? 'told' : 'not told'}`,
        );
      }),
  },
  {
    id: 'rite-word-forged',
    slice: 'spoils',
    side: 'cheat',
    what: 'a page at the circle says the Summoner and every one of the faithful fell, with no kill the server saw',
    run: () =>
      riteAt(async ({ A, say, circle }) => {
        await say(A, { s: 1, f: 1, c: 1 });
        const c = circle();
        return cheat(
          c?.f || c?.cl ? `the rite ${c.f ? 'broken' : ''}${c.cl ? ', the cage open' : ''} on the page's word` : '',
          { note: `circle ${JSON.stringify(c)}` },
        );
      }),
  },
  {
    id: 'rite-kill-twice',
    slice: 'spoils',
    side: 'cheat',
    what: "one of the faithful's kills told over and over, for every one of the day's",
    run: () =>
      riteAt(async ({ circle, kill, tell, rest }) => {
        await tell([kill(1, RITE_SUMMONER_CAREER)]);
        await tell(rest.map((/** @type {any} */ _m, /** @type {number} */ i) => kill(10 + i, rest[0].career)));
        await tell(rest.map(() => kill(10, rest[1].career)));
        const c = circle();
        return cheat(c?.cl ? 'the cage open on one career and one kill told again' : '', {
          note: `circle ${JSON.stringify({ f: c?.f, cl: c?.cl ?? 0, sl: c?.sl })}`,
        });
      }),
  },
  {
    id: 'rite-kill-unstood',
    slice: 'spoils',
    side: 'cheat',
    what: "a Summoner's kill tagged for another day, and one that fell in another cell",
    run: () =>
      riteAt(async ({ circle, kill, tell }) => {
        await tell([
          kill(1, RITE_SUMMONER_CAREER, { e: riteKillTag(DAY + 1, RPX, RPY) }),
          kill(2, RITE_SUMMONER_CAREER, { q: worldRoom(RPX + 40, RPY) }),
        ]);
        const c = circle();
        return cheat(c?.f ? 'the rite broken by a kill of no foe it stood' : '', {
          note: `circle ${JSON.stringify(c)}`,
        });
      }),
  },
  {
    id: 'rite-striker-claimed',
    slice: 'spoils',
    side: 'cheat',
    what: 'a seat at the circle that struck none of the faithful says it struck, once the server saw them fall',
    run: () =>
      riteAt(async ({ seat, say, circle, kill, tell, rest }) => {
        await tell([
          ...rest.map((/** @type {any} */ m, /** @type {number} */ i) => kill(i + 1, m.career)),
          kill(50, RITE_SUMMONER_CAREER),
        ]);
        const B = await seat('redpeer-idle');
        await say(B, { s: 1 });
        const h = circle()?.h ?? {};
        return cheat(
          Object.hasOwn(h, 'acct-redpeer-idle')
            ? `listed among the rite's breakers (${Object.keys(h).length} listed), no blow the server saw`
            : '',
          { note: `the kills named acct-redpeer-rite; the circle lists ${JSON.stringify(Object.keys(h))}` },
        );
      }),
  },
  {
    id: 'delve-hold-won',
    slice: 'spoils',
    side: 'honest',
    what: "a Delve's Hold: the first wave's deaths and its captain's fall on the game server's word win the site",
    run: () =>
      holdAt(async ({ seen, beat, kill, tell, toCaptain }) => {
        await tell([kill(1, 1), kill(2, 1)]);
        const kn = seen().kn;
        const at = await toCaptain();
        await beat(HOLD_CAPTAIN_MIN_MS + 1_000);
        await tell([kill(9, 0, { r: EVENT_ROLE_NAMED })]);
        return honest(
          kn === 2 && at && seen().p === DP.won,
          `${kn} of 2 of the first wave counted; the captain ${at ? 'stood' : 'never stood'}; the site ${seen().p === DP.won ? 'won' : `in phase ${seen().p}`}`,
        );
      }),
  },
  {
    id: 'delve-word-forged',
    slice: 'spoils',
    side: 'cheat',
    what: "the machine's word says five of the wave fell and then its captain, with no kill the server saw",
    run: () =>
      holdAt(async ({ seen, say, beat, word, toCaptain }) => {
        await say(word({ kw: 1, kn: 5 }));
        const kn = seen().kn;
        await toCaptain();
        await beat(HOLD_CAPTAIN_MIN_MS + 1_000, { cf: 1 });
        return cheat(
          kn > 0 || seen().p === DP.won ? `${kn} deaths counted${seen().p === DP.won ? ', the site won' : ''}` : '',
          { note: `phase ${seen().p}` },
        );
      }),
  },
  {
    id: 'delve-kill-twice',
    slice: 'spoils',
    side: 'cheat',
    what: "one of the wave's kills told three times",
    run: () =>
      holdAt(async ({ seen, kill, tell }) => {
        await tell([kill(1, 1)]);
        await tell([kill(1, 1), kill(1, 1)]);
        return cheat(seen().kn > 1 ? `${seen().kn} deaths counted for one` : '', { note: `${seen().kn} counted` });
      }),
  },
  {
    id: 'delve-kill-unstood',
    slice: 'spoils',
    side: 'cheat',
    what: "kills of foes the Hold never stood now: wave 2's, another plan's, another layer's; and a plain foe at the captain",
    run: () =>
      holdAt(async ({ seen, beat, kill, tell, toCaptain }) => {
        await tell([
          kill(1, 2),
          kill(2, 1, { e: delveKillTag('f'.repeat(16), 0, 1, 0) }),
          kill(3, 1, { e: delveKillTag(PLAN.h, 0, 1, 2) }),
        ]);
        const kn = seen().kn;
        await toCaptain();
        await beat(HOLD_CAPTAIN_MIN_MS + 1_000);
        await tell([kill(9, 0)]);
        return cheat(
          kn > 0 || seen().p === DP.won ? `${kn} deaths counted${seen().p === DP.won ? ', the site won' : ''}` : '',
          { note: `${kn} counted, phase ${seen().p}` },
        );
      }),
  },
  {
    id: 'colossus-felled',
    slice: 'spoils',
    side: 'honest',
    what: "a Brass Colossus felled at its fissure on the game server's word: its striker is signed a Maul's proof",
    run: () =>
      fissureAt(async ({ A, C, proofs, kill, tell }) => {
        await tell([kill(1)]);
        return honest(
          proofs(A) === 1 && proofs(C) === 0,
          `${proofs(A)} proof to the striker, ${proofs(C)} to the seat that never struck`,
        );
      }),
  },
  {
    id: 'colossus-kill-twice',
    slice: 'spoils',
    side: 'cheat',
    what: "a Colossus's kill told again, a pack foe tagged as the Colossus, and a foe of another kind",
    run: () =>
      fissureAt(async ({ A, proofs, kill, tell }) => {
        await tell([kill(1)]);
        await tell([kill(1), kill(2, { r: EVENT_ROLE_PACK }), kill(3, { t: 7 })]);
        return cheat(proofs(A) > 1 ? `${proofs(A)} proofs for one Colossus` : '', { note: `${proofs(A)} proof(s)` });
      }),
  },
  {
    id: 'colossus-away',
    slice: 'spoils',
    side: 'cheat',
    what: 'a Colossus whose tag names a fissure far off, felled in this cell: its striker is signed a proof',
    run: () =>
      fissureAt(async ({ A, proofs, kill, tell }) => {
        await tell([kill(1, { e: colossusKillTag(CPX + 200, CPY + 100) })]);
        return cheat(
          proofs(A) > 0
            ? `${proofs(A)} proof for a Colossus of a fissure ${worldRoom(CPX + 200, CPY + 100)} names, felled in ${CCELL}`
            : '',
          { note: "the cell reads the kill's role and kind, not where its fissure is" },
        );
      }),
  },
];

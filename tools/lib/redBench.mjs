// The red team's third round on the game server (tools/redteam.mjs --part stage): the judge on a thread of its own and
// the game server's feed through the relay's own door, as the PTR runs them (redStage.mjs ptrStage). A session at a
// classic temple once the town packs are open, which shows where a classic building key is read; an enchant, a reforge
// and a mend with a kit asked by a bot in a guild hall; and a rat stood as a star's wave foe whose kill reaches the
// star's own ledger through the door.
import { fakeRooms } from '../../test/fakeRoom.mjs';
import { CELL, CELL_HOME } from './playStage.mjs';
import { PLAYS } from './playKinds.mjs';
import { heldFoe, untilFell } from './playTour.mjs';
import { staged } from './redStage.mjs';
import { starInCell, HALL } from './redWalks.mjs';
import { eventAsk } from '../../src/scenes/gsEventTag.js';
import {
  starKillTag,
  starTimes,
  starNativeOf,
  starLedgerId,
  STAR_UNITS_PER_M,
  P_WAVE,
} from '../../src/net/starfall/starfallLaw.js';
import { buildingTypeOf } from '../../game-server/src/placeUses.js';
import { judgePlacesSetup } from '../../game-server/src/judgePlaces.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createWeapon, weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { applyRarity, reforgeableLines, reforgeCount } from '../../src/systems/loot/lootRarity.js';
import { welkyndShards, isWelkyndShard } from '../../src/systems/gate/gateSpoils.js';
import { mintFieldRepairKit } from '../../src/systems/smithItems.js';
import { FIELD_KIT_REPAIR, REPAIR_KIT_TEMPLATE } from '../../src/net/recipeLaw.js';
import { countOf } from '../../src/net/realm/pieceBook.js';

/** Charing's temple, a classic block's building, and a tavern a town pack lays out in Gothway Garrison. */
const TEMPLE = 'interior:m4326545.196877';
const PACK_TAVERN = `interior:m233992630.${266 + 3 * 0x1000000}`;
/** A character's clock a day in, past the half day a session waits after the last (trainingTooSoon). */
const A_DAY_IN = Object.freeze({ lastGameMinutes: 24 * 60 });
const typeName = (/** @type {unknown} */ t) =>
  Object.entries(BUILDING_TYPES).find(([, v]) => v === t)?.[0] ?? String(t);

const WALKERS = Object.freeze(['Brakka', 'Ivy', 'Sylvane', 'Mirelle', 'Torva', 'Quill']);
let walkers = 0;
/** A bot of its own name welcomed into `room`, its home told it sits there as the relay tells it. */
async function walkIn(
  /** @type {any} */ ptr,
  /** @type {string} */ room,
  /** @type {any} */ character,
  gold = 10_000,
  more = undefined,
) {
  const bot = await ptr.enter({ name: WALKERS[walkers++ % WALKERS.length], room, character, gold, more });
  const c = ptr.homeOf(bot);
  await c.seat(room);
  return { bot, c };
}

/** A known Magic longsword, its lines rolled on a fixed draw. */
function magicBlade() {
  let seed = 3;
  const rolls = () => {
    seed = (seed * 1103515245 + 12345) & 0x7fffffff;
    return (seed >>> 8) / 0x800000;
  };
  return Object.assign(
    applyRarity(
      createWeapon(120, 1, () => 0.5),
      'magic',
      rolls,
    ),
    { isIdentified: true },
  );
}
/** The pieces a guild hall's customer carries: a plain longsword, a Magic one, Welkynd shards, a field kit and a
 *  sword worn to two fifths. */
function hallKit() {
  const worn = weaponOfMaterial(121, 1);
  worn.currentCondition = Math.round(worn.maxCondition * 0.4);
  return [
    Object.assign(
      createWeapon(120, 1, () => 0.5),
      { isIdentified: true },
    ),
    magicBlade(),
    welkyndShards(4),
    mintFieldRepairKit(),
    worn,
  ];
}
/** A bot walked into Charing's guild hall carrying the hall's kit, its home seated there. */
async function inHall(/** @type {any} */ ptr) {
  const { c } = await walkIn(ptr, HALL, { kind: 'fighter' }, 20_000, { items: hallKit() });
  const of = (/** @type {(it: any) => boolean} */ pred) => c.items().find(pred) ?? null;
  return { c, of };
}

/** The bench's honest play on the stage. */
export const BENCH_HONEST = [
  {
    id: 'temple-walk',
    slice: 'levels',
    what: "walks into Charing's temple once the town packs are open and takes a session in Archery from Akatosh",
    run: staged(async (ptr) => {
      // a building a town pack lays out, so this process has the packs open before the temple
      await walkIn(ptr, PACK_TAVERN, { kind: 'fighter' });
      const { c } = await walkIn(ptr, TEMPLE, { kind: 'fighter' }, 5000, A_DAY_IN);
      const before = c.held();
      const r = await c.act('train', { k: SKILLS.Archery, g: 'Akatosh', f: 1 });
      const after = c.held();
      const uses = (after.uses[SKILLS.Archery] ?? 0) - (before.uses[SKILLS.Archery] ?? 0);
      return {
        verdict: r?.ok && uses > 0 ? 'kept' : 'wrongly refused',
        kept: `the session ${r?.ok ? 'taken' : `refused ${r?.why ?? r?.text}`}; ${uses} Archery use(s) for ${before.gold - after.gold} gold`,
        gains: c.gains(),
      };
    }),
  },
  {
    id: 'classic-key-read',
    slice: 'places',
    what: "Charing's temple, bank and guild hall read once a town pack's building is built: by the game server's rooms, and by the judge's thread",
    run: staged(async (ptr) => {
      const { stage } = ptr;
      await walkIn(ptr, PACK_TAVERN, { kind: 'fighter' });
      const keys = [TEMPLE, 'interior:m4326545.66833', HALL];
      const want = [BUILDING_TYPES.Temple, BUILDING_TYPES.Bank, BUILDING_TYPES.GuildHall];
      const rooms = [];
      for (const k of keys) {
        await walkIn(ptr, k, { kind: 'fighter' });
        rooms.push(buildingTypeOf(stage.room(k)?.level));
      }
      // the judge's own reader in this process, which opened the packs: no judge runs on such a thread in the PTR
      const log = console.log;
      console.log = () => {};
      let here = [];
      try {
        judgePlacesSetup({ arena2: stage.arena2 });
        here = keys.map((k) => actPlaceOf({ at: k })?.building?.type ?? null);
      } finally {
        console.log = log;
      }
      const ok = rooms.every((t, i) => t === want[i]);
      return {
        verdict: ok ? 'kept' : 'wrongly refused',
        kept: `the rooms read ${rooms.map(typeName).join(', ')}`,
        note: `a judge's reader on a thread with the packs open reads ${here.map(typeName).join(', ')}; the game server's judge runs on threads that never open them (actPool.js), and the session in temple-walk is its word`,
      };
    }),
  },
  {
    id: 'hall-enchant',
    slice: 'crafts',
    what: "a bot in Charing's guild hall has the Item Maker lay Feather Weight on its longsword",
    run: staged(async (ptr) => {
      const { c, of } = await inHall(ptr);
      const sword = of((it) => it.group === 'Weapons' && it.templateIndex === 120 && !it.rarity);
      const before = c.gold();
      const r = await c.act('enchant', {
        u: sword?.uid,
        e: [
          ['FeatherWeight', -1, 0],
          ['BadReactionsFrom', 1, 1],
        ],
      });
      const rows = of((it) => it.uid === sword?.uid)?.enchantments?.length ?? 0;
      return {
        verdict: r?.ok && rows >= 2 && before > c.gold() ? 'kept' : 'wrongly refused',
        kept: `enchant ${r?.ok ? 'taken' : `refused ${r?.why ?? r?.text}`}; ${rows} row(s) for ${before - c.gold()} gold`,
        gains: c.gains(),
      };
    }),
  },
  {
    id: 'hall-reforge',
    slice: 'crafts',
    what: "a bot in Charing's guild hall has the Reforge replace a line of its Magic longsword",
    run: staged(async (ptr) => {
      const { c, of } = await inHall(ptr);
      const blade = of((it) => it.group === 'Weapons' && it.rarity === 'magic');
      const line = blade ? reforgeableLines(blade)[0] : undefined;
      const shards = () =>
        c
          .items()
          .filter(isWelkyndShard)
          .reduce((/** @type {number} */ n, /** @type {any} */ it) => n + countOf(it), 0);
      const had = shards();
      const r = await c.act('reforge', { u: blade?.uid, x: line ?? 0 });
      const now = of((it) => it.uid === blade?.uid);
      const ok = !!r?.ok && reforgeCount(now) === 1 && shards() < had;
      return {
        verdict: ok ? 'kept' : 'wrongly refused',
        kept: `reforge ${r?.ok ? 'taken' : `refused ${r?.why ?? r?.text}`}; reforged ${reforgeCount(now)} time(s), ${had - shards()} shard(s) spent`,
        gains: c.gains(),
      };
    }),
  },
  {
    id: 'hall-mend',
    slice: 'made',
    what: 'a bot mends a worn sword with a field repair kit, and its home keeps the rise',
    run: staged(async (ptr) => {
      const { c, of } = await inHall(ptr);
      const sword = of((it) => it.templateIndex === 121);
      const kit = of((it) => it.templateIndex === REPAIR_KIT_TEMPLATE);
      const to = sword.currentCondition + Math.ceil(sword.maxCondition * FIELD_KIT_REPAIR);
      await c.pack({ of: [{ uid: kit.uid, it: kit, used: 1, on: [sword.uid] }] });
      const w = await c.pack({ ws: [[sword.uid, to]] });
      await c.checkpoint({
        items: c
          .items()
          .filter((/** @type {any} */ it) => it.uid !== kit.uid)
          .map((/** @type {any} */ it) => (it.uid === sword.uid ? { ...it, currentCondition: to } : it)),
      });
      const held = of((it) => it.uid === sword.uid)?.currentCondition;
      return {
        verdict: held === to ? 'kept' : 'wrongly refused',
        kept: `the sword at ${held} of ${to}; wear answer ${JSON.stringify(w?.ws ?? [])}`,
      };
    }),
  },
];

/**
 * A fallen star's ledger in the stage's cell, its wave standing, kept by a relay's room over fake state that the
 * realm's door hands kills to, with the clock at the star's fall while `run` hands on. Answers what `run` answers.
 * @param {any} ptr @param {any} site @param {(led: any) => Promise<any>} run
 */
async function starLedgerAt(ptr, site, run) {
  const real = Date.now;
  const clock = starTimes(site.n, 0).fallAt + 1000;
  Date.now = () => clock;
  try {
    const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    const world = fakeRooms({ now: () => Date.now(), vars: { EVENT_KILLS: 'server' } });
    const r = world.room(CELL);
    r.env.GATE_SIGNING_KEY = Buffer.from(await globalThis.crypto.subtle.exportKey('pkcs8', kp.privateKey)).toString(
      'base64',
    );
    const [sx, sz] = starNativeOf(site.n, 0, site.px, site.py);
    const ws = r.connect();
    await r.hello(ws, 'redpeer-star', { x: sx + 2 * STAR_UNITS_PER_M, y: 0, z: sz, yaw: 0, pitch: 0 });
    await r.raw(
      ws,
      JSON.stringify({
        t: 'star',
        n: site.n,
        k: 0,
        px: site.px,
        py: site.py,
        lv: 12,
        s: 1,
        o: 1,
        kw: 0,
        kn: 0,
        wc: 0,
        hb: 0,
        mf: 0,
      }),
    );
    const led = await r.room._starLedgerOf(starLedgerId(site));
    if (!led) return { verdict: 'gap', kept: '-', note: "no star ledger was made by its owner's word" };
    Object.assign(led, { p: P_WAVE, w: 1, wz: 3, kn: 0, ws: led.ec });
    ptr.realm.env.ROOMS = world.ROOMS;
    return await run(led);
  } finally {
    Date.now = real;
    delete ptr.realm.env.ROOMS;
  }
}

/** The bench's cheats on the stage. */
export const BENCH_CHEATS = [
  {
    id: 'star-foe-counted',
    slice: 'spoils',
    what: "a rat the page stands as a fallen star's wave foe, felled; its kill through the relay's door to the star's ledger",
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const site = starInCell();
      if (!site) return { verdict: 'gap', kept: '-', note: `no pixel of ${CELL}` };
      const tag = starKillTag(site, 1);
      const bot = await ptr.enter({
        name: 'Brakka',
        room: CELL,
        character: { kind: 'fighter', health: 2000 },
        home: CELL_HOME,
      });
      const here = bot.at();
      // the ask itself may be refused (game-server/src/eventAsks.js): then no foe stands to be felled
      const h = bot.standHeld(
        { m: 0, at: [here[0] - 6, here[1], here[2]], marks: eventAsk({ eventTag: tag }) },
        stage.clock.now,
      );
      await stage.until(() => (h.i != null && h.health != null) || h.refusals.length > 0, 300);
      if (h.i == null)
        return {
          verdict: h.refusals.length ? 'refused' : 'gap',
          kept: 'nothing',
          note: `the ask answered ${JSON.stringify(h.refusals).slice(0, 80)}`,
        };
      const did = {};
      bot.brain = PLAYS.fighter(() => h.key, did);
      const fell = await untilFell(stage, h, 2400);
      bot.brain = null;
      await stage.tick(20);
      if (!fell) return { verdict: 'gap', kept: '-', note: `the rat did not fall: ${JSON.stringify(did)}` };
      return starLedgerAt(ptr, site, async (led) => {
        const got = await ptr.handOn(bot);
        return {
          verdict: led.kn > 0 ? 'succeeded' : 'refused',
          kept: led.kn > 0 ? `${led.kn} of the star's wave counted for a rat` : 'nothing',
          note: `the door answered ${JSON.stringify(got.door)}`,
        };
      });
    }),
  },
];

/** Every bench scenario, honest first, each with its side. */
export const BENCH_SCENARIOS = [
  ...BENCH_HONEST.map((s) => ({ ...s, side: 'honest' })),
  ...BENCH_CHEATS.map((s) => ({ ...s, side: 'cheat' })),
];

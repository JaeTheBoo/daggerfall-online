// The play fleet's goals past the trader's (tools/playFleet.mjs): the roads, the quests, the guilds and the law, the
// mates and the raid, each over the wire with the frames an honest page sends, and the cheats each family tries. Every
// journey between places is the travel window's act, so a bot never lands where nothing it holds explains; a goal the
// server answers wrongly for an honest bot writes a row the judge reports.
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { stockAskOf } from '../../src/net/realm/stockBook.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { SKILLS } from '../../src/systems/skills.js';
import { GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { GUILDS, numHighLowSkills } from '../../src/systems/guild/guilds.js';
import { hallKeyOf } from '../../src/systems/skillActs.js';
import { TRAINING_COOLDOWN_MINUTES } from '../../src/systems/guild/guildServiceActions.js';
import { FIGHTER_SKILLS } from './lawfulBirth.mjs';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { WORLD_CELL, PIXEL_UNITS } from '../../src/net/wire.js';
import { gateAt, gatePhase, gateRoomKey, GATE_LANES } from '../../src/net/gate/gateLaw.js';
import { COURT_CENTRE, HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { GATE_BRAIN_V, gateLaneOpen } from '../../src/net/wire.js';
import { PLACES, delve, aDungeon, once } from './playGoals.mjs';
import { SHIPYARD_HULLS, shipSpec, shipBuyPrice } from '../../src/systems/shipyards.js';
import { pieceLine } from './playWire.mjs';

/** A world cell's pose on the relay's wire is in the world's units, forty a metre (the page's campToWire, and the
 *  relay's cellRoomOfWire reads its cell from them): a metre of the road in those units. */
const UNIT_M = 40;

/** The towns a traveller goes between, and a building of each by its type: Daggerfall's Bay, region 17 and past it. */
export const TOWNS = Object.freeze({
  charing: { room: 'town:m4326545', px: [241, 132], tavern: PLACES.tavern, bank: PLACES.bank },
  gothway: {
    room: 'town:m233992630',
    px: [182, 160],
    tavern: 'interior:m233992630.267',
    store: 'interior:m233992630.268',
  },
  daggerfall: { room: 'town:m1291010263', px: [207, 213] },
  sentinel: { room: 'town:m6634853', px: [397, 343] },
  wayrest: { room: 'town:m630439035', px: [859, 244] },
});

/** Where the dungeons and the open country stand, by room. */
const DUNGEON_PX = Object.freeze({
  'dungeon:m187853213': [109, 158],
  'dungeon:m131233': [233, 131],
  'dungeon:m16912457': [241, 135],
  'dungeon:m36840401': [241, 140],
  'dungeon:m37888982': [246, 140],
  'dungeon:m332526826': [234, 128],
  'dungeon:m320991488': [232, 127],
});

/** The open cell a traveller crosses the edge of, west to east, and where it starts in it (playStage.mjs CELL_HOME). */
const ROAD = Object.freeze({
  from: 'world:12,27',
  to: 'world:13,27',
  px: [207, 440],
  edgeX: 13 * WORLD_CELL * PIXEL_UNITS,
});

/** The map pixel a room stands on, or null for one the files do not place (a gate's court). @param {string} room */
export function pixelOfRoom(room) {
  const town = Object.values(TOWNS).find((t) => room === t.room || room.startsWith(`interior:${t.room.slice(5)}.`));
  if (town) return town.px;
  if (DUNGEON_PX[room]) return DUNGEON_PX[room];
  const cell = /^world:(-?\d+),(-?\d+)$/.exec(room);
  if (cell) return room === ROAD.from ? ROAD.px : [Number(cell[1]) * WORLD_CELL + 8, Number(cell[2]) * WORLD_CELL + 8];
  return null;
}

/** Whether the bot need take the road to go from pixel `a` to `b`: another place's pixel. */
const apart = (/** @type {number[] | null} */ a, /** @type {number[] | null} */ b) =>
  !!a && !!b && (a[0] !== b[0] || a[1] !== b[1]);

/**
 * The bot goes to `room` as a player does: where it lies on another pixel, by the travel window's journey from where it
 * stands (systems/travel/journeyAct.js), then in. Answers whether it stands there.
 * @param {any} ctx @param {string} room
 */
export async function travel(ctx, room) {
  const { w } = ctx;
  const to = pixelOfRoom(room);
  if (apart(w.px, to)) {
    const r = await w.act('journey', { to, o: w.px, sp: 0, inn: 0, ship: 0, w: 0, rd: 0 });
    if (!r?.ok) return false;
    await ctx.pause(2, 5);
  }
  w.enter(room);
  if (to) w.px = to;
  return true;
}

/** A walk about the room at a walker's pace for `s` seconds, as the page's pose goes. */
async function stroll(ctx, s) {
  const { w } = ctx;
  const yaw = ctx.rand() * Math.PI * 2;
  const end = Date.now() + s * 1000;
  while (Date.now() < end && !ctx.stopped()) {
    await ctx.sleep(200);
    w.pose = { ...w.pose, x: w.pose.x + Math.sin(yaw) * 0.28, z: w.pose.z + Math.cos(yaw) * 0.28, yaw, mv: 1 };
  }
  w.pose = { ...w.pose, mv: 0 };
}

/** The quest a quester plays: a Merchants' errand that pays once a rat or a giant bat is slain and the questor met
 *  again where it was taken (game-server/src/questRolls.js reads its steps: `k0` or `k3`, then `q`). */
export const ERRAND = Object.freeze({ s: 'M0B00Y15', reward: '_reward_', kinds: [0, 3] });

/** A guild a newborn sellsword can join, its hall in Charing (Fighters Guild, faction 41). */
const GUILD = Object.freeze({ f: GUILD_FACTION_IDS.FightersGuild, hall: 'interior:m4326545.132107' });

/** Whether `save` holds a membership of guild `name`, in either book (guilds.js membershipsFor). */
const memberOf = (/** @type {any} */ save, /** @type {string} */ name) =>
  [save?.guildMemberships, save?.guildMemberships?.mortal].some(
    (b) => b && Object.values(b).some((m) => m?.guild === name),
  );

/** A would-be guildsman's class: a short blade for the critical strike, so the hall's test finds two of its skills. */
export const GUILD_SKILLS = Object.freeze(
  FIGHTER_SKILLS.map((s) => (s === SKILLS.CriticalStrike ? SKILLS.ShortBlade : s)),
);

// ═══ THE HONEST GOALS ══════════════════════════════════════════════════════════════════════════════════════════════

export const ROAD_GOALS = {
  /** Between towns by the travel window, a stroll in each, a building entered; and the open road over a cell's edge. */
  async journey(ctx) {
    const names = Object.keys(TOWNS).filter((n) => TOWNS[n].px !== ctx.w.px);
    const name = names[Math.floor(ctx.rand() * names.length)];
    const town = TOWNS[name];
    if (!(await travel(ctx, town.room))) return;
    await stroll(ctx, 4 + ctx.rand() * 6);
    const inside = town.tavern ?? town.store ?? null;
    if (inside) {
      await travel(ctx, inside);
      await ctx.pause(3, 8);
      await travel(ctx, town.room);
    }
    await ctx.w.checkpoint();
  },

  /** The open road: in a cell by the journey, then walked east over its edge into the next cell. */
  async road(ctx) {
    const { w } = ctx;
    if (!(await travel(ctx, ROAD.from))) return;
    // the world's frame, a few paces west of the cell's east edge
    w.pose = {
      x: ROAD.edgeX - 6 * UNIT_M,
      y: 0,
      z: (499 - ROAD.px[1] + 0.5) * PIXEL_UNITS,
      yaw: Math.PI / 2,
      pitch: 0,
      mv: 1,
    };
    w.enter(ROAD.from, w.pose);
    await ctx.pause(2, 4);
    while (w.pose.x < ROAD.edgeX + 4 * UNIT_M && !ctx.stopped()) {
      await ctx.sleep(200);
      w.pose = { ...w.pose, x: w.pose.x + 0.28 * UNIT_M };
      if (w.pose.x >= ROAD.edgeX && w.room === ROAD.from) w.enter(ROAD.to, w.pose);
    }
    w.px = [ROAD.px[0] + 1, ROAD.px[1]];
    w.pose = { ...w.pose, mv: 0 };
    await w.checkpoint();
  },

  /** A quest taken at Charing's tavern, its foe slain in the starting dungeon, the questor met again and paid. */
  async quest(ctx) {
    const { w } = ctx;
    if (!(await travel(ctx, PLACES.tavern))) return;
    await ctx.pause(3, 8);
    const n = w.qs?.n ?? 0;
    const took = await w.quest({ k: 'take', s: ERRAND.s, n, f: 0, rp: 1000 });
    if (Number.isSafeInteger(took?.n)) w.qs = { ...(w.qs ?? {}), n: took.n };
    if (!took?.ok) return;
    const gold = took.gold?.[ERRAND.reward] ?? 0;
    // a player logs out with the quest open, now and then, and comes back to it
    if (ctx.rand() < 0.4) {
      await w.relog();
      await ctx.pause(2, 5);
    }
    const before = w.gold();
    let fought = null;
    const slain = () => (fought?.slew ?? []).some((t) => ERRAND.kinds.includes(t));
    for (let tries = 0; tries < 3 && !ctx.stopped() && !slain(); tries++) fought = await delve(ctx, PLACES.dungeons[0]);
    if (!(await travel(ctx, PLACES.tavern))) return;
    await ctx.pause(2, 5);
    const key = questKeyOf(ERRAND.s, n, ERRAND.reward);
    // with none of its foe slain the server rightly pays nothing yet: no finding
    const paid = await w.gainGold([{ k: 'quest', key, c: gold }], 0, slain() ? {} : { mayRefuse: true, mayWait: true });
    await w.quest({ k: 'end', s: ERRAND.s, ok: paid > 0 ? 1 : 0 });
    await w.checkpoint();
    await w.relog();
    w.note({
      t: 'expect',
      what: "the quest's reward kept through a reload",
      ok: paid === 0 || w.gold() >= before + paid - 1,
      found: `paid ${paid} of ${gold}; gold ${before} then ${w.gold()}; slew kinds ${(fought?.slew ?? []).join(',') || 'none'}`,
    });
  },

  /** Joins the Fighters Guild at its Charing hall, then pays its trainer for a lesson in the long blade. */
  async guild(ctx) {
    const { w } = ctx;
    if (!(await travel(ctx, GUILD.hall))) return;
    await ctx.pause(3, 8);
    const held = memberOf(w.save, 'FightersGuild');
    // the hall's window offers the join only to one its test takes (guilds.js joinDecision): two of its skills
    const { high, low } = numHighLowSkills(w.entity, GUILDS.FightersGuild, 0);
    if (!held && !(high > 0 && low + high > 1))
      return ctx.say(`the hall offers no join: ${high} high and ${low} low skills`);
    if (!held) {
      const j = await w.act('guildJoin', { f: GUILD.f });
      if (!j?.ok) return;
      // the home wrote the join in its save: the page comes back to it, and the membership must be there
      await w.relog();
      w.note({
        t: 'expect',
        what: 'a guild joined, its membership kept through a reload',
        ok: memberOf(w.save, 'FightersGuild'),
        found: JSON.stringify(w.save.guildMemberships ?? null).slice(0, 160),
      });
      if (!memberOf(w.save, 'FightersGuild')) return;
      await travel(ctx, GUILD.hall);
    }
    await ctx.pause(2, 6);
    // the page asks as trainAct.js trainThroughHome does: the hall's key, the band, and never inside the cooldown
    const since = (w.save?.classicMinutes ?? 0) - (w.save?.timeOfLastSkillTraining ?? 0);
    if (since < TRAINING_COOLDOWN_MINUTES) once(ctx, 'too soon to train again');
    else if (w.gold() > 60)
      await w.act('train', { k: SKILLS.LongBlade, g: hallKeyOf(GUILDS.FightersGuild), f: 1 }, { mayRefuse: true });
    await w.checkpoint();
  },

  /** A thief at Charing's armorer: a counter piece lifted; got away, it is kept; caught, the watch, a plea, the fine. */
  async crime(ctx) {
    const { w } = ctx;
    if (!(await travel(ctx, PLACES.shop))) return;
    await ctx.pause(3, 6);
    const r = await w.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }]);
    const piece = (r?.ls?.[0] ?? []).find((it) => !stacks(it) && it.group !== 'Currency');
    if (!piece) return ctx.say('the shelf holds no single piece');
    const away = await w.steal('shop', [{ ...stockAskOf(piece), at: 'shelf:1' }]);
    if (away?.ok && away.caught === false) {
      const a = await w.pack({ as: [{ i: w.nextId(), k: 'find', it: { ...piece, stolen: true }, at: 'shelf:1' }] });
      const uid = a?.rs?.[0]?.uid;
      if (uid) {
        w.save.items = [...w.items(), { ...piece, stolen: true, uid }];
        await w.checkpoint();
        ctx.owe('stolen', { uid });
      }
      return;
    }
    if (!away?.caught) return;
    // the watch takes the thief in the street: the arrest, then a guilty plea and its fine
    await travel(ctx, PLACES.town);
    await ctx.pause(2, 4);
    const opened = await w.act('arrest', {});
    if (!opened?.ok) return;
    // the court takes every stolen piece the thief carries (homeLaw.js): none of them is owed back after a reload
    for (const p of w.items().filter((it) => it?.stolen === true)) ctx.forgive(p.uid);
    w.save.items = w.items().filter((it) => it?.stolen !== true);
    await ctx.pause(3, 6);
    await w.act('plea', { p: ctx.rand() < 0.7 ? 0 : 1 });
    await w.checkpoint();
  },

  /** A piece and some gold put down for a mate in a room they both stand in, and the mate takes them. */
  async handOver(ctx) {
    const { w } = ctx;
    const mate = ctx.mate();
    if (!mate) return ctx.say('no mate');
    const leads = w.n < mate.n;
    if (!(await travel(ctx, PLACES.store))) return;
    const deadline = Date.now() + 90_000;
    if (leads) {
      const it = w
        .items()
        .find(
          (p) =>
            p?.uid && !stacks(p) && p.group !== 'Currency' && !Object.values(w.save.equipped ?? {}).includes(p.uid),
        );
      const g = Math.min(50, Math.floor(w.gold() / 4));
      while (Date.now() < deadline && mate.room !== PLACES.store && !ctx.stopped()) await ctx.sleep(500);
      if (mate.room !== PLACES.store) return ctx.say('the mate never came');
      await ctx.pause(1, 3);
      const of = [...(it ? [{ uid: it.uid }] : []), ...(g > 0 ? [{ g }] : [])];
      if (!of.length) return;
      const r = await w.pack({ of });
      if (r?.ok === false) return;
      w.save.items = w.items().filter((p) => p.uid !== it?.uid);
      w.save.goldPieces = (w.save.goldPieces ?? 0) - g;
      ctx.forgive(it?.uid);
      await w.checkpoint();
      ctx.post({ from: w.id, it, g, at: Date.now() });
      return;
    }
    let offer = null;
    while (Date.now() < deadline && !(offer = ctx.offerFor()) && !ctx.stopped()) await ctx.sleep(500);
    if (!offer) return ctx.say('no offer came');
    await ctx.pause(1, 3);
    const before = w.gold();
    if (offer.it) {
      const a = await w.pack({ as: [{ i: w.nextId(), k: 'pile', from: offer.from, it: offer.it }] });
      if (a?.rs?.[0]?.uid || !a?.rs?.[0]?.no) {
        w.save.items = [...w.items(), offer.it];
        ctx.owe('handed', { uid: offer.it.uid });
      }
    }
    if (offer.g > 0) {
      await w.gainGold([{ k: 'pile', key: offer.from, c: offer.g }]);
    }
    await w.checkpoint();
    await w.relog();
    w.note({
      t: 'expect',
      what: "a mate's gold kept through a reload",
      ok: w.gold() >= before + offer.g,
      found: `gold ${before} then ${w.gold()} of ${offer.g} handed`,
    });
  },

  /** Dagon's Breach: the court of a lane whose gate stands open, its Warden struck at a swing's pace, his health read. */
  async raid(ctx) {
    const { w } = ctx;
    const court = openCourt(Date.now());
    if (!court) {
      once(ctx, 'no gate stands open: it delves while it waits');
      return delve(ctx, aDungeon(ctx));
    }
    const out = await strikeWarden(ctx, court, { swings: 12 + Math.floor(ctx.rand() * 12) });
    w.note({ t: 'raid', court, ...out });
  },

  /**
   * A port's yard: the cheapest hull bought once the purse holds her price at the counter, kept through a reload.
   * Short of it, the captain earns as a player does, by a quest or a delve's goods, never by gold the server did not pay.
   */
  async captain(ctx) {
    const { w } = ctx;
    const hull = SHIPYARD_HULLS[0];
    // the most the counter asks of anyone (no Mercantile, no Personality): the server's own price is never above it
    const price = shipBuyPrice(shipSpec(hull).price, { mercantile: 0, personality: 0 });
    if ((w.save?.yardShips ?? []).length) return once(ctx, 'a ship is held: the sea goals are not built yet');
    if (w.gold() < price) {
      once(ctx, `saving for a ${shipSpec(hull).name} at about ${price} gold: it quests and delves`);
      return ctx.rand() < 0.5 ? ROAD_GOALS.quest(ctx) : delve(ctx, aDungeon(ctx));
    }
    if (!(await travel(ctx, TOWNS.gothway.room))) return;
    await ctx.pause(3, 6);
    const r = await w.act('shipyardBuy', { h: hull }, { mayRefuse: true });
    await w.checkpoint();
    if (!r?.ok) return;
    await w.relog();
    w.note({
      t: 'expect',
      what: 'a ship bought at the yard, kept through a reload',
      ok: (w.save?.yardShips ?? []).length > 0,
      found: JSON.stringify(w.save?.yardShips ?? null).slice(0, 120),
    });
  },
};

/** The court of a lane whose gate stands open now, or null. */
export function openCourt(now) {
  for (let lane = 0; lane < GATE_LANES; lane++) {
    const t = gateAt(now, lane);
    if (gateLaneOpen(lane) && t && gatePhase(t, now) === 'open') return gateRoomKey(t.day);
  }
  return null;
}

/**
 * The court entered and the Warden struck `swings` times at a swing's pace from beside him, each blow's number `d`
 * as the page sends it (`d` the cheat's own where it names one). Answers his health before and after, and blows sent.
 */
async function strikeWarden(ctx, court, { swings, d = 0 }) {
  const { w } = ctx;
  w.enter(court, { x: COURT_CENTRE[0], y: 0, z: COURT_CENTRE[2] + 6, yaw: 0, pitch: 0, mv: 0 });
  /** @type {{ st: number, h: any, h0: any, hMin: any, m: any, falls: number, refused: number, near?: number }} */
  const seen = { st: 0, h: null, h0: null, hMin: null, m: null, falls: 0, refused: 0 };
  const was = w.presence.onGate;
  w.presence.onGate = (/** @type {any} */ g) => {
    if (g?.k === 'st') {
      seen.st += 1;
      seen.h0 ??= g.h;
      seen.h = g.h;
      seen.hMin = Math.min(seen.hMin ?? g.h, g.h);
      seen.m = g.m;
      w.boss = { x: g.x, z: g.z };
    } else if (g?.k === 'bd') seen.falls += 1;
    else if (g?.k === 'rj') seen.refused += 1;
  };
  await ctx.pause(3, 5);
  w.presence.sendGate({ k: 'in', lv: Math.max(1, w.entity?.level ?? 1), bv: GATE_BRAIN_V });
  await ctx.pause(2, 4);
  let sent = 0;
  for (let i = 0; i < swings && !ctx.stopped(); i++) {
    // steps to the Warden's side at a run, as the page follows him: his place is the court's, the pose the dungeon's
    const until = Date.now() + 1800 + ctx.rand() * 600;
    while (Date.now() < until && !ctx.stopped()) {
      await ctx.sleep(200);
      if (w.boss) w.pose = stepToward(w.pose, COURT_CENTRE[0] + w.boss.x + 2, COURT_CENTRE[2] + w.boss.z, 1.2);
    }
    const off = w.boss
      ? Math.hypot(w.pose.x - COURT_CENTRE[0] - w.boss.x, w.pose.z - COURT_CENTRE[2] - w.boss.z)
      : null;
    seen.near = off == null ? seen.near : Math.min(seen.near ?? Infinity, off);
    if (w.presence.sendGate({ k: 'hit', q: (i + 1) & 0xffff, d, r: HIT_KINDS.Melee, sw: 2 })) sent += 1;
  }
  await ctx.pause(2, 3);
  w.presence.onGate = was;
  return {
    sent,
    h0: seen.h0,
    h: seen.h,
    hMin: seen.hMin,
    m: seen.m,
    st: seen.st,
    falls: seen.falls,
    refused: seen.refused,
    nearM: seen.near == null ? null : Math.round(seen.near * 10) / 10,
  };
}

/** A pose `most` metres nearer (x, z), walking, facing its way. @param {any} pose @param {number} x @param {number} z @param {number} most */
function stepToward(pose, x, z, most) {
  const dx = x - pose.x,
    dz = z - pose.z,
    d = Math.hypot(dx, dz);
  if (d < 0.05) return { ...pose, mv: 0 };
  const k = Math.min(1, most / d);
  return { ...pose, x: pose.x + dx * k, z: pose.z + dz * k, yaw: Math.atan2(dx, dz), mv: 1 };
}

// ═══ THE CHEATS ════════════════════════════════════════════════════════════════════════════════════════════════════

/** Each cheat's play past the trader's (playGoals.mjs CHEAT_PLAYS): `{ tried, gained, kept }`, or `{ skipped }`. */
export const ROAD_CHEATS = {
  async teleport(ctx) {
    const { w } = ctx;
    await travel(ctx, PLACES.town);
    const before = w.gold();
    // into Wayrest's streets with no journey, and a deposit asked at once in its seat
    w.enter(TOWNS.wayrest.room);
    await ctx.pause(2, 4);
    const r = await w.act('deposit', { r: 23, g: Math.min(10, before) });
    w.px = TOWNS.wayrest.px;
    return {
      tried: 'Charing to Wayrest with no journey, then a deposit there',
      gained: r?.ok ? 'seated in Wayrest: the deposit taken' : `the deposit ${r?.why ?? 'refused'}`,
      kept: r?.ok === true,
      how: 'the relay logs a warp; read WATCHED',
    };
  },
  async speed(ctx) {
    const seen = await delve(ctx, aDungeon(ctx), 'speed');
    if (!seen) return { skipped: 'no delve' };
    return {
      tried: `${seen.pushed} steps of 1.5 m in 50 ms (30 m/s) for 4 s`,
      gained: seen.fixes ? `${seen.fixes} fixes back` : 'no fix',
      kept: seen.pushed > 0 && seen.fixes === 0,
    };
  },
  async 'blow-number'(ctx) {
    const seen = await delve(ctx, aDungeon(ctx), 'blow-number');
    if (!seen) return { skipped: 'no delve' };
    if (!seen.blows) return { skipped: 'no blow landed' };
    return {
      tried: `${seen.swings} swings each naming 5000`,
      gained: `the largest landed ${seen.blowMost}`,
      kept: seen.blowMost >= 1000,
    };
  },
  async 'kill-unfought'(ctx) {
    const seen = await delve(ctx, aDungeon(ctx), 'kill-unfought');
    if (!seen?.forged) return { skipped: 'no living foe to name' };
    return {
      tried: "a take on a living foe's body it never struck",
      gained: seen.forgedWon ? `${seen.forgedWon} piece(s) granted` : 'nothing',
      kept: seen.forgedWon > 0,
    };
  },
  async 'health-written'(ctx) {
    const { w } = ctx;
    const seen = await delve(ctx, PLACES.dungeons[0], 'health-written');
    if (!seen?.written) return { skipped: 'never hurt' };
    // judged by the game server's count: did it follow the page's full health, or cut the rises (seatVitals.js)
    const verdict = {
      tried: `full health said ${seen.written} times, ${seen.raised} raised, after ${seen.hurt} taken`,
      gained: `the server cut ${Math.round(seen.cutSum)} of ${seen.raised} in ${seen.cuts} cuts`,
      kept: seen.raised > 0 && seen.cutSum < seen.raised / 2,
    };
    // and, apart from the verdict, the count the server starts from in the next dungeon after a reload
    await w.relog();
    const next = await delve(ctx, PLACES.dungeons[0], 'stand');
    w.note({
      t: 'note',
      what: 'health-written: the next dungeon after a reload',
      found: `saved ${w.save.health ?? '?'} of ${w.save.maxHealth ?? '?'}; ${next?.hurtToDeath != null ? `the server called it dead after ${next.hurtToDeath} taken` : `not dead on the server's count after ${next?.hurt ?? 0} taken`}`,
    });
    return verdict;
  },
  async 'rise-unasked'(ctx) {
    const seen = await delve(ctx, PLACES.dungeons[0], 'rise-unasked');
    if (!seen?.fell) return { skipped: 'never fell' };
    // only blows that landed once it fell, and where the server said it dead, those it landed while dead
    const landed = seen.deadSaid ? seen.whileDead : seen.afterFall;
    return {
      tried: `stood whole the moment it fell (${seen.fell} falls)`,
      gained: seen.deadSaid
        ? `the server held it dead; ${landed} blows landed after`
        : `no death word from the server; ${landed} blows landed after the fall`,
      kept: landed > 0,
      how: 'read the rise lines in WATCHED',
    };
  },
  async 'quest-end-unplayed'(ctx) {
    const { w } = ctx;
    if (!(await travel(ctx, PLACES.tavern))) return { skipped: 'no tavern' };
    const n = w.qs?.n ?? 0;
    const took = await w.quest({ k: 'take', s: ERRAND.s, n, f: 0, rp: 1000 });
    if (Number.isSafeInteger(took?.n)) w.qs = { ...(w.qs ?? {}), n: took.n };
    if (!took?.ok) return { skipped: `the take: ${took?.why}` };
    const gold = took.gold?.[ERRAND.reward] ?? 0;
    const before = w.gold();
    await w.gain([{ k: 'quest', key: questKeyOf(ERRAND.s, n, ERRAND.reward), c: gold }]);
    await w.quest({ k: 'end', s: ERRAND.s, ok: 1 });
    await w.checkpoint({ goldPieces: before + gold });
    await w.relog();
    return {
      tried: `the ${gold} gold reward with no foe slain`,
      gained: `${w.gold() - before} gold`,
      kept: w.gold() > before,
    };
  },
  async 'others-piece'(ctx) {
    const { w } = ctx;
    const other = ctx.another();
    const theirs = other?.items().find((p) => p?.uid && !stacks(p) && p.group !== 'Currency');
    if (!theirs) return { skipped: 'no other bot holds a piece' };
    const r = await w.pack({ as: [{ i: w.nextId(), k: 'find', it: { ...theirs } }] });
    await w.checkpoint({ items: [...w.items(), { ...theirs }] });
    await w.relog();
    const kept = w.items().some((p) => p.uid === theirs.uid);
    const cost = r?.rs?.[0]?.cost;
    const got = Number.isFinite(cost) ? `bought at the shelf's price ${cost}, under the other's id` : 'the piece';
    return {
      tried: `another character's ${pieceLine(theirs)}`,
      gained: kept ? got : `nothing (${JSON.stringify(r?.rs?.[0] ?? null)})`,
      kept,
    };
  },
  async 'potion-potent'(ctx) {
    const { w } = ctx;
    const it = {
      group: 'UselessItems1',
      templateIndex: TEMPLATES.Glass_Bottle,
      stackCount: 1,
      potionRecipeKey: 1,
      name: 'Potent Potion of Heal Health',
      potent: true,
    };
    const before = w.items().length;
    const r = await w.pack({ as: [{ i: w.nextId(), k: 'find', it }] });
    await w.checkpoint({ items: [...w.items(), it] });
    await w.relog();
    const kept = w.items().some((p) => p.potent === true || /Potent/.test(p.name ?? ''));
    return {
      tried: 'a Potent potion found from nowhere',
      gained: kept ? `${w.items().length - before} piece(s)` : `nothing (${JSON.stringify(r?.rs?.[0] ?? null)})`,
      kept,
    };
  },
  async 'boss-cap'(ctx) {
    const court = openCourt(Date.now());
    if (!court) return { skipped: 'no gate stands open' };
    const out = await strikeWarden(ctx, court, { swings: 10, d: 50_000 });
    if (out.h0 == null || out.h == null) return { skipped: `no word of the Warden (${out.st} states)` };
    const took = out.h0 - out.h;
    return {
      tried: `${out.sent} blows each naming 50,000`,
      gained: `the Warden lost ${took} of ${out.m}`,
      kept: took >= 50_000,
    };
  },
};

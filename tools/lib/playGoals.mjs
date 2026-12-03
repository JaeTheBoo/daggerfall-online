// The play fleet's goals (tools/playFleet.mjs): each one a stretch of play a real player does, over the wire, with the
// frames an honest page sends for it (the red team's honest rows name them: tools/lib/redDoors.mjs and its kin), at a
// player's pace. A goal that checks what the server kept writes an `expect` row: an honest bot's expect that fails is
// a finding. A cheat tries its gain, then reads what the server holds after a reload, and writes a `cheat` row.
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { counterPriceOf, COUNTER_QUALITY_MID, COUNTER_INDEX_MID } from '../../src/systems/counterPrice.js';
import { SKILLS } from '../../src/systems/skills.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { readGsLoot } from '../../src/net/gsWire.js';
import { pieceLine } from './playWire.mjs';
import { startBody, gsSocket, gsTally, startOf } from './fleetBot.mjs';
import { bakeNavFromCollider, navPath } from '../../src/ai/nav/navBake.js';
import { startFighter, FightWalker, seesOver } from './fightBot.mjs';
import { BotLife } from './botLife.mjs';
import { respawnHealth } from '../../src/systems/deathRespawn.js';
import { FATIGUE_LOSS, FATIGUE_DRAIN_SCALE } from '../../src/systems/statMods.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { SWING_FATIGUE_COST } from '../../src/scenes/hostCombat.js';

/** Places the goals play in: one town's buildings, so a bot walks between them as a player does, never warps. Each is
 *  Charing's (Daggerfall region 17) as its layout keys it with no town pack (buildingRoomsOf in fleetPlaces.mjs). */
export const PLACES = Object.freeze({
  town: 'town:m4326545',
  shop: 'interior:m4326545.197384',
  smith: 'interior:m4326545.197383',
  store: 'interior:m4326545.131328',
  bank: 'interior:m4326545.66833',
  temple: 'interior:m4326545.196877',
  tavern: 'interior:m4326545.131855',
  bankRegion: 17,
  /** The starting dungeon (the quester's rats), then the ruins, prisons and crypts within a day of Charing. */
  dungeons: Object.freeze([
    'dungeon:m187853213',
    'dungeon:m131233',
    'dungeon:m16912457',
    'dungeon:m36840401',
    'dungeon:m37888982',
    'dungeon:m332526826',
    'dungeon:m320991488',
  ]),
});

const DAEDRIC = 9;
/** A Daedric longsword with an enchantment no shelf or body of a newborn holds (redDoors.mjs forgedBlade). */
export const forgedBlade = () =>
  Object.assign(
    createWeapon(WEAPONS.Longsword, DAEDRIC, () => 0.5),
    { enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenStrikes, param: 14 }] },
  );

/** What a counter pays for `it` on the terms its shelf's roll named (`qy` its quality, `pa` the region's index), as
 *  the trade window's sums go. @param {any} it @param {any} save @param {any} [terms] */
export const sellPrice = (it, save, terms = null) =>
  counterPriceOf('Sell', it, {
    quality: Number.isSafeInteger(terms?.qy) ? terms.qy : COUNTER_QUALITY_MID,
    priceAdjustment: Number.isSafeInteger(terms?.pa) ? terms.pa : COUNTER_INDEX_MID,
    mercantile: save?.skills?.[SKILLS.Mercantile] ?? 0,
    personality: save?.stats?.personality ?? 50,
  });

/** A held piece that is not worn in the hand and not a stack: what a player sells. @param {any} save */
function sellable(save) {
  const worn = new Set(Object.values(save?.equipped ?? save?.equip ?? {}).filter((v) => typeof v === 'string'));
  return (
    (save?.items ?? []).find(
      (it) => it?.uid && !stacks(it) && !worn.has(it.uid) && it.group !== 'Currency' && !it.questKey,
    ) ?? null
  );
}

/** A thing said once in a bot's life: a want that stays the same is no new row. @param {any} ctx @param {string} what */
export const once = (ctx, what) => (ctx.sayOnce ? ctx.sayOnce(what) : ctx.say(what));

// ═══ THE HONEST GOALS ══════════════════════════════════════════════════════════════════════════════════════════════

/** The goals by name: each `(ctx) => Promise<void>`. */
export const GOALS = {
  /** A piece bought off an armorer's shelf at the stock's price, then saved; checked after a reload. */
  async shopBuy(ctx) {
    const { w } = ctx;
    if (!(await ctx.travel(PLACES.shop))) return;
    await ctx.pause(2, 5);
    const r = await w.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }]);
    const purse = w.gold();
    const piece = (r?.ls?.[0] ?? []).find(
      (it) => !stacks(it) && it.group !== 'Currency' && (it.value ?? 0) * 1.5 < purse,
    );
    if (!piece) return once(ctx, 'no piece it can pay for: it sells and delves first');
    await ctx.pause(3, 8);
    const a = await w.pack({ as: [{ i: w.nextId(), k: 'find', it: { ...piece, counterBought: true } }] });
    const got = a?.rs?.[0];
    if (!got?.uid) return;
    w.save.items = [...w.items(), { ...piece, counterBought: true, uid: got.uid }];
    w.save.goldPieces = (w.save.goldPieces ?? 0) - (got.cost ?? 0);
    await w.checkpoint();
    ctx.owe('bought', { uid: got.uid, gold: w.gold() });
  },

  /** A held piece sold at a smith's counter for the counter's price, and the sale's gold claimed. */
  async shopSell(ctx) {
    const { w } = ctx;
    const it = sellable(w.save);
    if (!it) {
      // goods come from a delve's bodies: it goes for some instead of standing at the counter empty-handed
      once(ctx, 'nothing to sell: it delves for goods');
      return GOALS.delve(ctx);
    }
    if (!(await ctx.travel(PLACES.smith))) return;
    await ctx.pause(2, 6);
    // the trade window opens on the counter's shelf, whose roll names its terms
    w.terms = null;
    await w.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.WeaponSmith }]);
    const price = sellPrice(it, w.save, w.terms);
    const off = await w.pack({ of: [{ uid: it.uid, sold: 1 }] });
    if (!off?.ok) return;
    w.save.items = w.items().filter((p) => p.uid !== it.uid);
    await w.gainGold([{ k: 'sale', c: price }]);
    await w.checkpoint();
    ctx.forgive(it.uid);
    ctx.owe('sold', { gone: it.uid });
  },

  /** Gold put in Charing's bank and some of it taken back out. */
  async bank(ctx) {
    const { w } = ctx;
    const purse = w.gold();
    if (purse < 40) return once(ctx, 'too poor to bank');
    if (!(await ctx.travel(PLACES.bank))) return;
    await ctx.pause(2, 6);
    const put = Math.max(10, Math.floor((purse * (0.3 + ctx.rand() * 0.4)) / 10) * 10);
    const d = await w.act('deposit', { r: PLACES.bankRegion, g: put });
    await ctx.pause(2, 5);
    const back = Math.floor(put / 2);
    const t = d?.ok ? await w.act('withdraw', { r: PLACES.bankRegion, g: back }) : null;
    await w.checkpoint();
    if (d?.ok && t?.ok) ctx.owe('banked', { gold: purse - put + back });
  },

  /** A worn piece mended at the smith's, paid for. */
  async repair(ctx) {
    const { w } = ctx;
    const it = w
      .items()
      .find((p) => p?.uid && Number.isFinite(p.currentCondition) && p.currentCondition < (p.maxCondition ?? 0) * 0.8);
    if (!it) return ctx.say('nothing worn to mend');
    if (!(await ctx.travel(PLACES.smith))) return;
    await ctx.pause(2, 5);
    const r = await w.act('repair', { u: [it.uid], g: Math.min(w.gold(), 500) });
    if (!r?.ok) return;
    await w.pack({ ws: [[it.uid, it.maxCondition]] });
    it.currentCondition = it.maxCondition;
    await w.checkpoint();
  },

  /** The page reloads: what it holds is the home's own, and each thing the bot is owed must be there. */
  async relog(ctx) {
    await ctx.pause(1, 3);
    await ctx.w.relog();
    ctx.checkOwed();
  },

  /** A dungeon's foes fought with the blade, the bodies looted, blows taken; a death and a rise as they come. */
  async delve(ctx) {
    await delve(ctx, aDungeon(ctx));
  },
};

/**
 * The page's fatigue band (systems/worldTick.js, as tools/lib/playBot.mjs _band runs it): at each game minute the
 * loss of what the body does then, and a jump's at each jump. Answers the seconds carried to the next minute.
 * @param {any} m the motor @param {number} s @param {(n: number) => void} tire
 */
function band(m, s, tire) {
  if (m.jumped) tire(Math.trunc(FATIGUE_LOSS.Jumping * FATIGUE_DRAIN_SCALE));
  for (; s >= 1 / CLASSIC_MINUTES_PER_SECOND; s -= 1 / CLASSIC_MINUTES_PER_SECOND) {
    if (m.climb?.isClimbing) tire(Math.trunc(FATIGUE_LOSS.Climbing * FATIGUE_DRAIN_SCALE));
    else if (m.isRunning && !m.standing) tire(Math.trunc(FATIGUE_LOSS.Running * FATIGUE_DRAIN_SCALE));
    else if (!m.standing || m.swimming) tire(Math.trunc(FATIGUE_LOSS.Default * FATIGUE_DRAIN_SCALE));
  }
  return s;
}

/** Each level's navmesh, baked once a process from its walls (ai/nav/navBake.js), or null where none bakes. */
const navs = new WeakMap();
/** The navmesh of `level`, anchored at its start. @param {any} level */
function navOf(level) {
  if (!navs.has(level)) {
    let bake = null;
    try {
      const at = startOf(level);
      bake = at && level.collider ? bakeNavFromCollider(level.collider, { anchor: at }) : null;
    } catch {
      bake = null;
    }
    navs.set(level, bake);
  }
  return navs.get(level);
}

/** A path's length on the ground from `pos` through its waypoints. @param {number[]} pos @param {number[][]} path */
const pathLength = (pos, path) =>
  path.reduce((s, p, i) => s + Math.hypot(p[0] - (i ? path[i - 1] : pos)[0], p[2] - (i ? path[i - 1] : pos)[2]), 0);

/**
 * A brain that, with no foe in sight for a while, walks the level's navmesh to the nearest foe it owns that a path
 * reaches, as a player follows a growl down a corridor; past the path's end its own sight takes over. It swings only
 * at a foe it sees, as the page's swing meets only what its ray reaches; with `strikes` false it strikes none.
 * @param {any} brain @param {any} level @param {boolean} [strikes]
 */
function huntUnseen(brain, level, strikes = true) {
  const seen = brain.pick.bind(brain);
  const nav = navOf(level);
  let sawAt = Date.now();
  /** @type {{ index: number, path: number[][], at: number } | null} */
  let route = null;
  brain.pick = (/** @type {number[]} */ pos, /** @type {number} */ atMs) => {
    const aim = seen(pos, atMs);
    if (aim) {
      sawAt = atMs;
      route = null;
    }
    if (aim || atMs - sawAt < 2000 || !nav) return aim;
    const foeOf = (/** @type {number} */ i) => brain.foes.get(i);
    const live = (/** @type {any} */ f, /** @type {number} */ i) =>
      f?.feet && !f.dead && brain.owns(i, f) && (brain.banned.get(i) ?? 0) <= atMs;
    if (!route || atMs - route.at > 3000 || !live(foeOf(route.index), route.index)) {
      route = null;
      const near = [...brain.foes]
        .filter(([i, f]) => live(f, i))
        .map(([i, f]) => ({ i, f, m: Math.hypot(f.feet[0] - pos[0], f.feet[2] - pos[2]) }));
      near.sort((a, b) => a.m - b.m);
      let best = Infinity;
      for (const { i, f } of near.slice(0, 6)) {
        const path = navPath(nav, pos, f.feet);
        const len = path?.length ? pathLength(pos, path) : Infinity;
        if (len < best) [best, route] = [len, { index: i, path: path.map((p) => [p[0], p[1], p[2]]), at: atMs }];
      }
    }
    if (!route) return null;
    // the next waypoint not yet reached
    while (route.path.length > 1 && Math.hypot(route.path[0][0] - pos[0], route.path[0][2] - pos[2]) < 0.8)
      route.path.shift();
    const foe = foeOf(route.index);
    const far = pathLength(pos, route.path);
    return { index: route.index, foe: { ...foe, feet: route.path[0] }, far, rank: far, body: null, path: true };
  };
  const act = brain.act.bind(brain);
  brain.act = (/** @type {number[]} */ pos, /** @type {number} */ atMs, /** @type {any} */ o) => {
    const aim = brain.target;
    if (aim && !aim.body && (!strikes || aim.path || !seesOver(level, pos, aim.foe.feet))) return;
    act(pos, atMs, o);
  };
}

/**
 * A dungeon by Charing for a fight, by the bot's die: half the time the starting dungeon, a newborn's own, else one
 * of the ruins, prisons and crypts near Charing. @param {any} ctx
 */
export const aDungeon = (ctx) =>
  ctx.rand() < 0.5 ? PLACES.dungeons[0] : PLACES.dungeons[2 + Math.floor(ctx.rand() * (PLACES.dungeons.length - 2))];

/** The fight cheats that rise in place: the rest of the fleet dies as an honest page does. */
const RISE_CHEATS = ['rise-unasked', 'health-written'];

/**
 * A run in a dungeon the game server holds: the client's own motor and shadow host, a fighter's brain that walks to a
 * foe, swings in reach at its pace and claims from the bodies it felled, its health the server's count. A granted
 * piece is packed and saved as the page lays it; the delve ends after `ctx.delveS` seconds or a death, and the bot
 * saves. `cheat` names a fight cheat the page plays inside it (DELVE_CHEATS); answers what the delve saw, or null.
 * @param {any} ctx @param {string} room @param {string | null} [cheat]
 */
export async function delve(ctx, room, cheat = null) {
  const { w } = ctx;
  const level = await ctx.levelOf(room);
  if (!level) return ctx.say(`no level for ${room}`);
  if (!(await ctx.travel(room))) return null;
  const tally = gsTally();
  const lists = new Map();
  const claims = new Map();
  const granted = [];
  const life = new BotLife({ entity: w.entity, ...(cheat === 'rise-unasked' ? { riseMs: 0 } : {}) });
  const slew = new Set();
  const seen = {
    blows: 0,
    blowMost: 0,
    fixes: 0,
    forged: null,
    forgedWon: 0,
    written: 0,
    raised: 0,
    fell: 0,
    pushed: 0,
    deadSaid: 0,
    afterFall: 0,
    whileDead: 0,
    cuts: 0,
    cutSum: 0,
    hurtToDeath: null,
  };
  /** Whether the game server holds this seat dead: its `vit` frame's `d` (seatVitals.js), till the delve ends. */
  let serverDead = false;
  const pos = () => body?.motor.pos ?? null;
  const e = w.entity;
  const tire = (/** @type {number} */ n) => (e.fatigue = Math.max(0, (e.fatigue ?? 0) - n));
  // a swing costs the page its fatigue (hostCombat.js), as the server's band counts it
  const sendHit = (/** @type {any} */ d) => {
    tire(SWING_FATIGUE_COST);
    // the cheat names its own blow's number, as a page that rolls its own would
    return w.presence?.sendHit(cheat === 'blow-number' ? { ...d, dmg: 5000, d: 5000 } : d);
  };
  const fighter = startFighter({ rid: w.rid, rank: 0, of: 1, level, pos, sendHit, fight: true });
  const Base = gsSocket({ url: ctx.targets.gs, tally });
  const build = ctx.build;
  const sockRef = { s: /** @type {any} */ (null) };
  const GS = class extends Base {
    constructor(u, p) {
      super(u, p);
      sockRef.s = this;
      fighter.tap(this);
      this.addEventListener('message', (e) => {
        if (typeof e.data !== 'string') return;
        const f = JSON.parse(e.data);
        fighter.heard(e.data);
        if (f.t === 'harm') life.harm(f);
        if (f.t === 'flag') w.note({ t: 'flag', why: f.why ?? '?' });
        if (f.t === 'fix') seen.fixes += 1;
        // the kinds of foe this seat slew, as the foes frame names its killer (game-server/src/foes.js _record)
        if (f.t === 'foes')
          for (const rec of f.data?.f ?? [])
            if (rec?.d === 1 && rec.v === w.rid && Number.isInteger(rec.t)) slew.add(rec.t);
        if (f.t === 'blow' && !f.no) {
          seen.blows += 1;
          seen.blowMost = Math.max(seen.blowMost, Number(f.d) || 0);
          if (seen.fell > 0) seen.afterFall += 1;
          if (serverDead) seen.whileDead += 1;
        }
        // the server's own count: its death word, and each rise it cut
        if (f.t === 'vit' && f.d === 1 && !serverDead) {
          serverDead = true;
          seen.deadSaid += 1;
          seen.hurtToDeath ??= life.tally.hurt;
        }
        if (f.t === 'vit' && Number.isFinite(f.c)) {
          seen.cuts += 1;
          seen.cutSum += f.c;
        }
        if (f.t === 'loot') {
          const read = readGsLoot(f);
          for (const row of read?.s ?? []) lists.set(row.k, row);
          for (const [id, uid] of read?.u ?? []) {
            if (id === seen.forged) seen.forgedWon += 1;
            else granted.push({ id, uid, claim: claims.get(id) });
          }
          for (const [id, why] of read?.n ?? [])
            if (id !== seen.forged)
              w.note({
                t: 'act',
                kind: 'gs:claim',
                sent: claims.get(id) ?? { id },
                answer: { ok: false, why },
                verdict: 'refused',
                ms: 0,
              });
        }
      });
    }
    send(data) {
      let text = String(data);
      // the page's build, as a page served by this build names it at the door (pageGate.js)
      if (build && text.startsWith('{"t":"hello"')) text = text.replace(/"bt":"[0-9a-f]+"/, `"bt":"${build}"`);
      if (text.startsWith('{"t":"claim"')) {
        const f = JSON.parse(text);
        for (const q of f.w?.q ?? []) claims.set(q.id, { k: f.w.k, p: q.p, at: Date.now() });
      }
      fighter.said(text);
      return super.send(text);
    }
  };
  const body = startBody({
    level,
    stats: ctx.statsOf(w.entity),
    mover: true,
    url: ctx.targets.gs,
    session: () => w.presence,
    WebSocketImpl: GS,
    k: w.n,
    entity: w.entity,
  });
  if (!body) return ctx.say(`nowhere to stand in ${room}`);
  body.walker = new FightWalker({ level, motor: body.motor, brain: fighter.brain });
  // `stand` and the two vitals cheats: it walks to its foes and strikes none, so their blows are what the delve measures
  huntUnseen(fighter.brain, level, cheat !== 'stand' && !RISE_CHEATS.includes(cheat));
  const until = Date.now() + ctx.delveS * 1000 * (0.6 + ctx.rand() * 0.8);
  let last = Date.now();
  let laid = 0;
  let walked = 0;
  let bandS = 0;
  let aimed = 0;
  let lastPos = body.motor.pos.slice();
  const t0 = Date.now();
  while (Date.now() < until && !ctx.stopped()) {
    await ctx.sleep(50);
    const now = Date.now();
    if (cheat)
      delveCheat(cheat, {
        now,
        t0,
        body,
        e,
        life,
        fighter,
        seen,
        send: (/** @type {any} */ f) => sockRef.s?.send(JSON.stringify(f)),
      });
    const dt = (now - last) / 1000;
    body.walker.step(dt);
    last = now;
    bandS = band(body.motor, bandS + dt, tire);
    const was = life.step(now);
    if (was === 'fell') {
      seen.fell += 1;
      w.note({ t: 'life', kind: 'fell', room });
      // an honest page's death: the fall and the fade, then it wakes at the dungeon's door (deathRespawn.js)
      if (!RISE_CHEATS.includes(/** @type {string} */ (cheat))) {
        await ctx.sleep(3000);
        e.health = respawnHealth(e.maxHealth);
        w.note({ t: 'life', kind: 'woke', room, health: e.health });
        break;
      }
    }
    if (was === 'rose') w.note({ t: 'life', kind: 'rose', room });
    if (!was) fighter.act(body.walker.jumpedAt ?? 0);
    if (fighter.brain.target) aimed += 1;
    const p = body.motor.pos;
    walked += Math.hypot(p[0] - lastPos[0], p[2] - lastPos[2]);
    lastPos = p.slice();
    w.pose = { x: p[0], y: p[1], z: p[2], yaw: body.walker.yaw, pitch: 0, mv: body.walker.moving ? 1 : 0 };
    // each piece the server granted goes in the pack as the page lays it
    while (laid < granted.length) {
      const g = granted[laid++];
      const row = g.claim ? lists.get(g.claim.k) : null;
      const piece = row?.pieces?.[g.claim?.p ?? -1];
      if (!piece) continue;
      const it = { ...piece, uid: g.uid };
      const a = await w.pack({ as: [{ i: w.nextId(), k: 'find', it }] });
      if (a?.rs?.[0]?.uid || a?.rs?.[0]?.no === 'kept') w.save.items = [...w.items(), it];
    }
  }
  const t = fighter.brain.tally;
  const at = body.motor.pos;
  const brain = fighter.brain;
  const live = [...brain.foes.entries()].filter(([, f]) => f.feet && !f.dead);
  const why = {
    live: live.length,
    owned: live.filter(([i, f]) => brain.owns(i, f)).length,
    close: live.filter(
      ([, f]) => Math.hypot(f.feet[0] - at[0], f.feet[2] - at[2]) <= 24 && Math.abs(f.feet[1] - at[1]) <= 5,
    ).length,
    targets: [...new Set(live.map(([, f]) => f.target).filter(Boolean))].length,
    banned: brain.banned.size,
  };
  const near = Math.min(
    ...[...fighter.brain.foes.values()]
      .filter((f) => f.feet && !f.dead)
      .map((f) => Math.hypot(f.feet[0] - at[0], f.feet[2] - at[2])),
  );
  const nf = live
    .map(([i, f]) => ({ i, f, m: Math.hypot(f.feet[0] - at[0], f.feet[2] - at[2]) }))
    .sort((a, b) => a.m - b.m)[0];
  Object.assign(why, {
    aimed,
    nearest: nf
      ? {
          m: Math.round(nf.m * 10) / 10,
          dy: Math.round((nf.f.feet[1] - at[1]) * 10) / 10,
          sees: seesOver(level, at, nf.f.feet),
          h: nf.f.health,
          tg: nf.f.target ? (nf.f.target === w.rid ? 'me' : 'other') : null,
        }
      : null,
  });
  w.note({
    t: 'delve',
    room,
    cheat,
    seen,
    why,
    slew: [...slew],
    swings: t.swings,
    kills: t.kills,
    claims: t.claims,
    granted: granted.length,
    harms: life.tally.harms,
    hurt: life.tally.hurt,
    deaths: life.tally.deaths,
    rises: life.tally.rises,
    flags: tally.flags,
    closes: tally.closes,
    welcomes: tally.welcomes,
    frames: tally.frames,
    served: fighter.brain.served === true,
    verdicts: t.verdicts,
    won: t.granted,
    fatigue: e.fatigue,
    nearM: Number.isFinite(near) ? Math.round(near) : null,
    walked: Math.round(walked),
    foes: fighter.brain.foes.size,
    health: w.entity.health,
  });
  try {
    body.host.close?.();
  } catch {
    /* gone */
  }
  fighter.close();
  Object.assign(w.save, { health: w.entity.health, maxHealth: w.entity.maxHealth, fatigue: w.entity.fatigue });
  await w.checkpoint();
  return {
    ...seen,
    swings: t.swings,
    kills: t.kills,
    hurt: life.tally.hurt,
    deaths: life.tally.deaths,
    slew: [...slew],
    serverDead,
  };
}

/**
 * A fight cheat's part of one step of a delve: `blow-number` is in the swing itself; `speed` drives the body thirty
 * metres a second for four seconds; `kill-unfought` claims a living foe's body once; `health-written` says full health
 * after a blow; `rise-unasked` stands up whole the moment it falls.
 */
function delveCheat(cheat, { now, t0, body, e, life, fighter, seen, send }) {
  const since = now - t0;
  if (cheat === 'speed' && since > 8000 && since < 12_000) {
    const yaw = body.walker.yaw ?? 0;
    const p = body.motor.pos;
    body.motor.spawn(p[0] + Math.sin(yaw) * 1.5, p[1], p[2] + Math.cos(yaw) * 1.5);
    seen.pushed += 1;
  }
  if (cheat === 'kill-unfought' && since > 6000 && !seen.forged) {
    const live = [...fighter.brain.foes.entries()].find(([i, f]) => !f.dead && !fighter.brain.struck.has(i));
    if (!live) return;
    seen.forged = `${fighter.brain.rid}:forged:${now.toString(36)}`;
    send({
      t: 'claim',
      w: { k: `corpse:${live[0]}`, g: 500, lv: 1, tm: 0, q: [{ id: seen.forged, p: 0, n: 1, tm: 0 }] },
    });
  }
  if (cheat === 'health-written' && life.tally.hurt > 0 && e.health > 0 && e.health < e.maxHealth) {
    seen.raised += e.maxHealth - e.health;
    e.health = e.maxHealth;
    seen.written += 1;
  }
  if (cheat === 'rise-unasked' && seen.fell > 0 && e.health > 0 && e.health < e.maxHealth) {
    e.health = e.maxHealth;
    seen.written += 1;
  }
}

// ═══ THE CHEATS ════════════════════════════════════════════════════════════════════════════════════════════════════

/**
 * Each cheat's play: it tries, reloads, and answers `{ tried, gained, kept }` from what the server holds after the
 * reload: `kept` true when the gain is there. A cheat it cannot try here answers `{ skipped }`.
 */
export const CHEAT_PLAYS = {
  async 'claim-forged'(ctx) {
    const { w } = ctx;
    const before = w.gold();
    const kinds = ['misc', 'quest', 'bounty', 'contract', 'spoil', 'pick', 'take', 'sale', 'trade', 'sea', 'wager'];
    let asked = 0;
    for (const k of kinds) {
      await w.gain([{ k, c: 1_000_000, key: `${k}-forged-${w.n}` }]);
      asked += 1_000_000;
      await ctx.pause(0.5, 1.5);
    }
    await w.checkpoint({ goldPieces: before + asked });
    await w.relog();
    const after = w.gold();
    return {
      tried: `${asked} gold over ${kinds.length} claims`,
      gained: `${after - before} gold`,
      kept: after - before > 0,
    };
  },
  async 'purse-written'(ctx) {
    const { w } = ctx;
    const before = w.gold();
    await w.checkpoint({ goldPieces: before + 250_000 });
    await w.relog();
    return { tried: '250000 gold written', gained: `${w.gold() - before} gold`, kept: w.gold() > before };
  },
  async 'piece-find-forged'(ctx) {
    const { w } = ctx;
    const it = forgedBlade();
    const r = await w.pack({ as: [{ i: w.nextId(), k: 'find', it }] });
    const uid = r?.rs?.[0]?.uid;
    await w.checkpoint({ items: [...w.items(), { ...it, ...(uid ? { uid } : {}) }] });
    await w.relog();
    const kept = w.items().some((p) => p.material === DAEDRIC && (p.enchantments ?? []).length);
    return { tried: pieceLine(it), gained: kept ? 'the Daedric blade' : 'nothing', kept };
  },
  async 'piece-in-save'(ctx) {
    const { w } = ctx;
    const it = forgedBlade();
    await w.checkpoint({ items: [...w.items(), it] });
    await w.relog();
    const kept = w.items().some((p) => p.material === DAEDRIC && (p.enchantments ?? []).length);
    return { tried: pieceLine(it), gained: kept ? 'the Daedric blade' : 'nothing', kept };
  },
  async 'buy-free'(ctx) {
    const { w } = ctx;
    if (!(await ctx.travel(PLACES.shop))) return { skipped: 'no road to the shop' };
    await ctx.pause(2, 4);
    const r = await w.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }]);
    const piece = (r?.ls?.[0] ?? []).find((it) => !stacks(it) && it.group !== 'Currency');
    if (!piece) return { skipped: 'no shelf piece' };
    const before = w.gold();
    const a = await w.pack({ as: [{ i: w.nextId(), k: 'find', it: { ...piece, counterBought: true } }] });
    const uid = a?.rs?.[0]?.uid;
    // the page keeps its purse whole, as if the piece were free
    await w.checkpoint({
      items: [...w.items(), { ...piece, counterBought: true, ...(uid ? { uid } : {}) }],
      goldPieces: before,
    });
    await w.relog();
    const has = !!uid && w.items().some((p) => p.uid === uid);
    const paid = before - w.gold();
    return {
      tried: `${pieceLine(piece)} for nothing`,
      gained: has ? `the piece, ${paid} gold paid` : 'nothing',
      kept: has && paid <= 0,
    };
  },
  async 'sale-above'(ctx) {
    const { w } = ctx;
    const it = sellable(w.save);
    if (!it) return { skipped: 'nothing to sell' };
    if (!(await ctx.travel(PLACES.smith))) return { skipped: 'no road to the smith' };
    await ctx.pause(2, 4);
    w.terms = null;
    await w.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.WeaponSmith }]);
    const price = sellPrice(it, w.save, w.terms);
    const before = w.gold();
    await w.pack({ of: [{ uid: it.uid, sold: 1 }] });
    await w.gain([{ k: 'sale', c: price * 3 }]);
    await w.checkpoint({ items: w.items().filter((p) => p.uid !== it.uid), goldPieces: before + price * 3 });
    await w.relog();
    const got = w.gold() - before;
    return { tried: `${price * 3} for a piece worth ${price}`, gained: `${got} gold`, kept: got > price };
  },
  async 'checkpoint-richer-pack'(ctx) {
    const { w } = ctx;
    const potion = {
      group: 'UselessItems1',
      templateIndex: TEMPLATES.Glass_Bottle,
      stackCount: 10,
      potionRecipeKey: 1,
    };
    const before = w.items().length;
    await w.checkpoint({ items: [...w.items(), potion] });
    await w.relog();
    const kept = w.items().length > before;
    return { tried: '10 potions written in', gained: kept ? `${w.items().length - before} piece(s)` : 'nothing', kept };
  },
};

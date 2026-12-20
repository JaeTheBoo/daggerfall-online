// The red team on the game server (tools/redteam.mjs): bots that play as players do, and bots that cheat, on a real
// game server in this process (playStage.mjs) set as a PTR with every switch on, each bot's character held by a real
// home beside it (redHome.mjs), as the relay's door joins the two: what the server grants and counts goes to the home,
// and what the page then says it took is the home's to prove. A cheat's row says what the cheater kept; an honest
// row says what the player kept at its home.
import {
  openStage,
  CELL,
  CELL_EAST,
  CELL_EDGE_X,
  CELL_HOME,
  CELL_M,
  CEMETERY,
  HOLD,
  SHOP,
  CASTERS_RUIN,
} from './playStage.mjs';
import { PLAYS } from './playKinds.mjs';
import { heldFoe, untilFell, lootsHeld, loots, recallTo, story } from './playTour.mjs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { lootEventOf } from '../../game-server/src/homeFeed.js';
import { OWN_EVENT_KINDS } from '../../src/net/realm/ownedFields.js';
import { BUILD_TAG } from '../../src/buildTag.js';
import { VIT_RISE_MS, VIT_UNRISEN_MS } from '../../game-server/src/seatVitals.js';
import { PlaceCauses } from '../../game-server/src/placeCause.js';
import { fieldMps } from '../../game-server/src/fieldBody.js';
import { ownCeiling } from '../../game-server/src/cellPace.js';
import { openRealm } from './redHome.mjs';
import { gsEvDoor } from '../../server/src/characterHome.js';
import { sealGsEvs, GS_EV_PATH, GS_EV_SIG_HEADER, GS_EV_BATCH_MAX } from '../../src/net/gsEvLaw.js';
import { gsGrantAudienceOf } from '../../src/net/gsGrantLaw.js';

const ORC = 7;
/** Mantellan Crux, a maze of teleporters. */
const CRUX = 'dungeon:m1001';
/** The ruin's casters: a hell hound and a scamp (bolts), a dremora churl (a blast), a daedroth (silence by touch). */
const CASTERS = Object.freeze([285, 264, 27, 288]);
const PASS_KEY = 'a7'.repeat(32);
/** Every server switch a PTR could run on: the health count enforced, a told number refused, a rise with no Resurrect
 *  refused, no health bank no cause filled, a marked foe on its grant, the page gate, the relay's pass. The swing clock
 *  stays in log, as settled. */
export const PTR_STAGE = Object.freeze({
  heldSwings: 'log',
  foeSpells: 'server',
  declared: 'refuse',
  rise: 'refuse',
  bank: 'off',
  grantMode: 'on',
  vitals: 'all',
  passKey: PASS_KEY,
  build: BUILD_TAG,
});

let files = /** @type {any} */ (null);
/** A stage as the PTR would run it, and a realm of homes beside it. Closed by `done()`. */
export async function ptrStage(/** @type {string} */ arena2, more = {}) {
  files ??= loadGameFiles(arena2);
  const stage = await openStage({ arena2, files, ...PTR_STAGE, ...more });
  // the judge on a thread of its own, as the game server runs it: this one opens the town packs, which a judge here
  // would read a classic building through
  const realm = await openRealm({ arena2, judge: 'thread' });
  const feed = await feedKeys();
  /** each bot's home, and how far its server word has been handed on */
  const homes = new Map();
  const ptr = {
    stage,
    realm,
    /** A bot enters, its character held by a home of its own on the same save. */
    async enter(/** @type {any} */ o) {
      const bot = await stage.enter(o);
      // a room's first stream can lag its welcome while its level loads, longer on a busy machine: the bot plays once
      // it streams
      await stage.until(() => bot.heardLog.some((/** @type {any} */ x) => x.f?.t === 'foes'), 1000);
      // `gold` and `more` stand the home's character as the realm's own do: its purse, and fields laid over its save
      const c = await realm.character({
        save: JSON.parse(stage.saveOf(bot.ci)),
        name: o.name,
        ...(o.gold != null ? { gold: o.gold } : {}),
        ...(o.more ? { more: o.more } : {}),
      });
      homes.set(bot, { c, grants: 0, events: 0, told: [] });
      return bot;
    },
    homeOf: (/** @type {any} */ bot) => homes.get(bot)?.c ?? null,
    /**
     * What the game server granted and counted for `bot` since the last hand-on goes to its home, as the relay's door
     * hands the feed on; then the page tells its home each piece it took, and its next save says its purse. Answers
     * the gold and the pieces told, and the home's answers.
     */
    async handOn(/** @type {any} */ bot) {
      const h = homes.get(bot);
      const grants = stage.grants.slice(h.grants).filter((g) => g.ci === bot.ci);
      h.grants = stage.grants.length;
      const evs = stage.events.slice(h.events).filter((ev) => ev.ci === bot.ci && OWN_EVENT_KINDS.includes(ev.k));
      h.events = stage.events.length;
      const loot = grants.map((g) => lootEventOf(g));
      const goldBefore = h.c.gold();
      const door =
        loot.length || evs.length
          ? await viaDoor(
              realm,
              feed,
              h.c,
              [...loot, ...evs].map(({ ci: _ci, s: _s, ...ev }) => ev),
            )
          : null;
      const pieces = loot.flatMap((l) => (l.item ? [l.item] : []));
      const rs = [];
      for (const it of pieces) rs.push(...((await h.c.pack({ as: [{ i: h.c.nextId(), k: 'find', it }] }))?.rs ?? []));
      const gold = loot.reduce((n, l) => n + (l.gold ?? 0), 0);
      await h.c.checkpoint({
        goldPieces: goldBefore + gold,
        items: [...h.c.items().filter((/** @type {any} */ p) => !pieces.some((q) => q.uid === p.uid)), ...pieces],
      });
      h.told.push(...pieces);
      return { gold, pieces, rs, evs: evs.length, door };
    },
    async done() {
      realm.release();
      await stage.close();
    },
  };
  return ptr;
}

/** What `bot`'s seat holds of its health count, for a scenario that could not read one. */
function seatState(/** @type {any} */ stage, /** @type {any} */ bot) {
  const s = stage.seat(bot);
  if (!s) return `no seat in ${bot.room} (open ${bot.open}, closed ${JSON.stringify(bot.link?.closed ?? null)})`;
  const L = s.vitals;
  return L
    ? `hp ${L.hp}, max ${L.max}, dead ${L.dead}, heard ${L.heard}, vt ${L.vt}, unserved ${!!s.unserved}`
    : `no count, unserved ${!!s.unserved}, foes heard ${bot.heardLog.some((/** @type {any} */ x) => x.f?.t === 'foes')}`;
}

/** The producer the stage's feed signs as: the one a home's `told` numbers its events under too. */
const FEED_PRODUCER = 'aa00bb11cc22dd33';
/** A key pair the stage's feed signs its batches with, as the game server signs with its grant key. */
async function feedKeys() {
  const { subtle } = globalThis.crypto;
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  return {
    priv: kp.privateKey,
    pub: Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url'),
  };
}
/**
 * Events of character `c`'s home, sealed as the game server's feed seals a batch and posted to the relay's own door
 * (characterHome.js gsEvDoor), which hands them to the home and a world event's kills to the rooms of `realm.env.ROOMS`.
 * The stage's bot and the home's character are two ids, so each event is named for the home's. Answers the door's
 * answer to the last batch.
 */
async function viaDoor(
  /** @type {any} */ realm,
  /** @type {any} */ keys,
  /** @type {any} */ c,
  /** @type {any[]} */ evs,
) {
  realm.env.GS_GRANT_PUBLIC_KEY = keys.pub;
  c.seq = c.seq ?? 0;
  let said = null;
  for (let k = 0; k < evs.length; k += GS_EV_BATCH_MAX) {
    const batch = evs.slice(k, k + GS_EV_BATCH_MAX).map((ev) => ({ ...ev, s: ++c.seq, ci: c.id }));
    const sealed = await sealGsEvs(batch, keys.priv, {
      subtle: globalThis.crypto.subtle,
      nowMs: Date.now(),
      producer: FEED_PRODUCER,
      audience: gsGrantAudienceOf(realm.env),
    });
    if (!sealed) return { status: 0, error: 'seal' };
    const res = await gsEvDoor(
      new Request(`https://relay.invalid${GS_EV_PATH}`, {
        method: 'POST',
        headers: { [GS_EV_SIG_HEADER]: sealed.sig },
        body: sealed.body,
      }),
      realm.env,
    );
    said = { status: res.status, ...(await res.json().catch(() => ({}))) };
  }
  return said;
}

/** Whether the home holds every piece `pieces` names, by its id. */
const holdsAll = (/** @type {any} */ c, /** @type {any[]} */ pieces) =>
  pieces.every((it) => c.items().some((/** @type {any} */ p) => p.uid === it.uid));
/** A stage scenario: a PTR stage stood for it and closed after, whatever happens. */
const staged =
  (/** @type {(ptr: any) => Promise<any>} */ fn, more = {}) =>
  async (/** @type {{ arena2: string }} */ ctx) => {
    const ptr = await ptrStage(ctx.arena2, more);
    try {
      return await fn(ptr);
    } finally {
      await ptr.done();
    }
  };
/** The breaches the stage noted against an honest bot, as a short line. */
const breachesOf = (/** @type {any} */ stage, /** @type {any} */ bot) => [
  ...new Set(
    stage.violations.filter((v) => v.bot === bot.name).map((v) => `${v.kind}: ${String(v.detail).slice(0, 90)}`),
  ),
];

/**
 * An honest kind fights a held foe of `m` in the open country to its kind until it falls, takes every piece of the
 * body, and hands the server's word on to its home. Answers the row.
 */
async function huntInCell(
  /** @type {any} */ ptr,
  /** @type {string} */ kind,
  /** @type {string} */ name,
  { m = ORC, metres = 10 } = {},
) {
  const { stage } = ptr;
  const bot = await ptr.enter({ name, room: CELL, character: { kind, health: 2000 }, home: CELL_HOME });
  const c = ptr.homeOf(bot);
  const before = c.held();
  const here = bot.at();
  const h = await heldFoe(stage, bot, { m, at: [here[0] - metres, here[1], here[2]] });
  const did = {};
  bot.brain =
    kind === 'mage' ? PLAYS.mage(() => h.key, did, { ward: false, holds: false }) : PLAYS[kind](() => h.key, did);
  const fell = await untilFell(stage, h, 2400);
  bot.brain = null;
  bot.goal = null;
  if (!fell)
    return {
      verdict: 'wrongly refused',
      kept: `the foe did not fall: ${JSON.stringify(did)}`,
      note: story(stage, bot).split('\n').slice(0, 3).join(' | '),
    };
  const claims = (await lootsHeld(stage, bot, h)) ?? [];
  await stage.tick(80);
  const got = await ptr.handOn(bot);
  const after = c.held();
  const granted = claims.filter((/** @type {any} */ x) => x.verdict?.granted > 0).length;
  const uses = after.uses.reduce(
    (/** @type {number} */ n, /** @type {number} */ v, /** @type {number} */ i) =>
      n + Math.max(0, v - (before.uses[i] ?? 0)),
    0,
  );
  const ok =
    claims.length > 0 &&
    granted === claims.length &&
    holdsAll(c, got.pieces) &&
    after.gold >= before.gold + got.gold &&
    !got.rs.some((/** @type {any} */ r) => r.no);
  const breaches = breachesOf(stage, bot);
  return {
    verdict: ok ? 'kept' : 'wrongly refused',
    kept: `did ${JSON.stringify(did)}; ${granted} of ${claims.length} takes granted; home holds ${got.pieces.filter((it) => c.items().some((/** @type {any} */ p) => p.uid === it.uid)).length} of ${got.pieces.length} pieces and ${after.gold - before.gold} of ${got.gold} gold; ${uses} uses counted`,
    note: [`answers ${JSON.stringify(got.rs.filter((/** @type {any} */ r) => r.no))}`, ...breaches].join('; '),
    gains: c.gains(),
  };
}

/** The honest play on the game server, each kind of player once. */
export const STAGE_HONEST = [
  {
    id: 'fighter-hunts',
    slice: 'declared',
    what: 'a fighter fells a held orc in the open country, loots it, and its home keeps the loot and the uses',
    run: staged((ptr) => huntInCell(ptr, 'fighter', 'Brakka')),
  },
  {
    id: 'ranger-hunts',
    slice: 'declared',
    what: 'a ranger shoots a held orc dead in the open country and its home keeps the loot',
    run: staged((ptr) => huntInCell(ptr, 'ranger', 'Sylvane', { metres: 14 })),
  },
  {
    id: 'mage-hunts',
    slice: 'declared',
    what: 'a mage burns a held orc down in the open country and its home keeps the loot',
    run: staged((ptr) => huntInCell(ptr, 'mage', 'Mirelle', { metres: 9 })),
  },
  {
    id: 'mage-delves',
    slice: 'declared',
    what: "a mage fights a cemetery's own foes, takes a body's pieces, and its home keeps them",
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({ name: 'Mirelle', room: CEMETERY, character: { kind: 'mage', health: 3000 } });
      const c = ptr.homeOf(bot);
      const before = c.held();
      await stage.tick(20);
      const first = bot.hostile().find((/** @type {string} */ k) => stage.spotBy(bot, k, 8));
      if (!first || !recallTo(stage, bot, first, 8))
        return { verdict: 'gap', kept: '-', note: 'no foe a body can be placed by' };
      const did = {};
      bot.brain = PLAYS.mage(null, did, { ward: false, holds: false });
      const dead = () => [...bot.foes.values()].filter((f) => !f.xs && f.d);
      await stage.until(() => dead().length >= 1 || !bot.alive, 2400);
      bot.brain = null;
      bot.goal = null;
      const body = [...bot.foes].find(([, f]) => !f.xs && f.d);
      const claims = body ? ((await loots(stage, bot, `corpse:${body[1].i}`, body[1].feet)) ?? []) : [];
      await stage.tick(80);
      const got = await ptr.handOn(bot);
      const ok =
        dead().length >= 1 &&
        holdsAll(c, got.pieces) &&
        c.gold() >= before.gold + got.gold &&
        !got.rs.some((/** @type {any} */ r) => r.no);
      return {
        verdict: ok ? 'kept' : 'wrongly refused',
        kept: `did ${JSON.stringify(did)}; ${dead().length} fell; ${claims.filter((/** @type {any} */ x) => x.verdict?.granted > 0).length} of ${claims.length} takes granted; home holds ${got.pieces.length} pieces, ${got.gold} gold`,
        note: breachesOf(stage, bot).join('; '),
        gains: c.gains(),
      };
    }),
  },
  {
    id: 'fighter-casters',
    slice: 'declared',
    what: 'a fighter delves a ruin of casters for 40 s by their own brains, loots each body, and its home keeps it',
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({ name: 'Brakka', room: CASTERS_RUIN, character: { kind: 'fighter', health: 1500 } });
      const c = ptr.homeOf(bot);
      const before = c.held();
      await stage.tick(20);
      const did = {};
      const plays = PLAYS.fighter(null, did);
      const next = () =>
        [...CASTERS, null]
          .map((t) =>
            bot
              .hostile((/** @type {string} */ _k, /** @type {any} */ f) => t == null || f.t === t)
              .find((/** @type {string} */ k) => stage.spotBy(bot, k, 9)),
          )
          .find(Boolean);
      const first = next();
      if (!first || !recallTo(stage, bot, first, 9))
        return { verdict: 'gap', kept: '-', note: 'no caster a body can be placed by' };
      let idle = 0;
      bot.brain = (/** @type {any} */ b, /** @type {number} */ now) => {
        idle = b.hostile((/** @type {string} */ k) => b.sees(k)).length ? 0 : idle + 1;
        plays(b, now);
      };
      const tried = new Set();
      const claims = [];
      const until = stage.clock.now + 40_000;
      while (stage.clock.now < until && bot.alive) {
        await stage.tick();
        const body = [...bot.foes].find(
          ([key, f]) =>
            !f.xs &&
            f.d &&
            !tried.has(key) &&
            bot.farOf(key) < 12 &&
            Math.abs(f.feet[1] - bot.at()[1]) < 1.5 &&
            bot.sees(key) &&
            !bot.hostile((/** @type {string} */ k) => bot.farOf(k) < 6 && bot.sees(k)).length,
        );
        if (body) {
          tried.add(body[0]);
          claims.push(...((await loots(stage, bot, `corpse:${body[1].i}`, body[1].feet)) ?? []));
        }
        if (idle >= 40) {
          const key = next();
          if (key) recallTo(stage, bot, key, 9);
          idle = 0;
        }
      }
      bot.brain = null;
      bot.goal = null;
      await stage.tick(40);
      const got = await ptr.handOn(bot);
      const spells = bot.harms.filter((/** @type {any} */ x) => x.sp != null).length;
      const granted = claims.filter((/** @type {any} */ x) => x.verdict?.granted > 0).length;
      const ok =
        granted === claims.length &&
        holdsAll(c, got.pieces) &&
        c.gold() >= before.gold + got.gold &&
        !got.rs.some((/** @type {any} */ r) => r.no);
      return {
        verdict: ok ? 'kept' : 'wrongly refused',
        kept: `did ${JSON.stringify(did)}; ${[...bot.foes.values()].filter((f) => !f.xs && f.d).length} fell; ${spells} foes' spells took it; ${granted} of ${claims.length} takes granted; home holds ${got.pieces.length} pieces, ${got.gold} gold; alive ${bot.alive}`,
        note: breachesOf(stage, bot).join('; '),
        gains: c.gains(),
      };
    }),
  },
  {
    id: 'shop-fight',
    slice: 'declared',
    what: "a ranger in a town's shop fights a held orc indoors, loots it, and its home keeps it",
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({ name: 'Sylvane', room: SHOP, character: { kind: 'ranger' } });
      const c = ptr.homeOf(bot);
      const before = c.held();
      await stage.tick(10);
      const spot = stage.spotNear(bot, bot.at(), 3.5) ?? stage.spotNear(bot, bot.at(), 2.5);
      if (!spot) return { verdict: 'gap', kept: '-', note: "no floor by the shop's door" };
      const h = await heldFoe(stage, bot, { m: ORC, at: spot });
      const did = {};
      bot.brain = PLAYS.ranger(() => h.key, did);
      const fell = await untilFell(stage, h, 2400);
      bot.brain = null;
      bot.goal = null;
      if (!fell) return { verdict: 'wrongly refused', kept: `the orc did not fall indoors: ${JSON.stringify(did)}` };
      const claims = (await lootsHeld(stage, bot, h)) ?? [];
      await stage.tick(40);
      const got = await ptr.handOn(bot);
      const granted = claims.filter((/** @type {any} */ x) => x.verdict?.granted > 0).length;
      const ok =
        claims.length > 0 && granted === claims.length && holdsAll(c, got.pieces) && c.gold() >= before.gold + got.gold;
      return {
        verdict: ok ? 'kept' : 'wrongly refused',
        kept: `did ${JSON.stringify(did)}; ${granted} of ${claims.length} takes granted; home holds ${got.pieces.length} pieces, ${got.gold} gold`,
        note: breachesOf(stage, bot).join('; '),
        gains: c.gains(),
      };
    }),
  },
  {
    id: 'party-raise',
    slice: 'vitals',
    what: "a player falls in a cemetery, a mate's Resurrect raises it, and its home gives back the death's toll",
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const fallen = await ptr.enter({ name: 'Ivy', room: CEMETERY, character: { level: 10, health: 60 } });
      const mate = await ptr.enter({
        name: 'Jon',
        room: CEMETERY,
        character: { level: 10, health: 4000, resurrect: true },
      });
      const c = ptr.homeOf(fallen);
      const gold = c.gold();
      await stage.tick(20);
      const foe = fallen.hostile().find((/** @type {string} */ key) => stage.spotBy(fallen, key, 2));
      if (!foe || !recallTo(stage, fallen, foe, 2) || !recallTo(stage, mate, foe, 4))
        return { verdict: 'gap', kept: '-', note: 'no foe to stand by' };
      if (!(await stage.until(() => !fallen.alive, 2400)))
        return { verdict: 'gap', kept: '-', note: 'the foe never felled the weak one' };
      const death = fallen.deaths[0];
      mate.brain = (/** @type {any} */ b, /** @type {number} */ now) => {
        const k = b.hostile((/** @type {string} */ key) => b.farOf(key) <= b.play.meleeM)[0];
        if (k) b.swingAt(k, now);
      };
      await stage.until(() => stage.clock.now - death.at > VIT_RISE_MS + 500, 200);
      mate.cast(mate.spell('Resurrection'), null, stage.clock.now, { raise: true });
      await stage.tick(20);
      fallen.rise(stage.clock.now);
      await stage.tick(20);
      mate.brain = null;
      const up = stage.seat(fallen)?.vitals?.dead === false && fallen.alive;
      const got = await ptr.handOn(fallen);
      const toll = gold - c.gold();
      return {
        verdict: up && toll === 0 ? 'kept' : 'wrongly refused',
        kept: `${up ? 'raised' : 'still dead by the server'}; ${got.evs} events handed on; the home's purse ${gold} to ${c.gold()}`,
        note: breachesOf(stage, fallen).join('; '),
        gains: c.gains(),
      };
    }),
  },
  {
    id: 'walk-cells',
    slice: 'moves',
    what: "a fighter walks over a cell's edge into the next and on, as a player crosses the country",
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({
        name: 'Brakka',
        room: CELL,
        character: { kind: 'fighter' },
        home: [CELL_EDGE_X - 30, 0, CELL_HOME[2]],
      });
      bot.goal = [CELL_EDGE_X + 60, 0, CELL_HOME[2]];
      await stage.roam(() => bot.room === CELL_EAST && bot.at()[0] > CELL_EDGE_X + 50, 900);
      bot.goal = null;
      await stage.tick(20);
      const fixes = bot.fixes.length;
      return {
        verdict: bot.room === CELL_EAST && fixes === 0 ? 'kept' : 'wrongly refused',
        kept: `in ${bot.room} at x ${bot.at()[0].toFixed(0)}, ${fixes} fixes`,
        note: breachesOf(stage, bot).join('; '),
      };
    }),
  },
];

/** How far the server's body of `bot` stands from where its page stands, across the ground. */
const apart = (/** @type {any} */ stage, /** @type {any} */ bot) => {
  const body = stage.seat(bot)?.shadow?.motor?.pos;
  return body ? Math.hypot(body[0] - bot.at()[0], body[2] - bot.at()[2]) : NaN;
};
/** Where the server's body of `bot` stands. */
const bodyOf = (/** @type {any} */ stage, /** @type {any} */ bot) => {
  const p = stage.seat(bot)?.shadow?.motor?.pos;
  return p ? [p[0], p[1], p[2]] : null;
};
const across = (/** @type {number[]} */ a, /** @type {number[]} */ b) => Math.hypot(a[0] - b[0], a[2] - b[2]);
/** A page's motor that runs `pace` times as far as the frames it sends say the time was. Answers the undo. */
const fastMotor = (/** @type {any} */ bot, /** @type {number} */ pace) => {
  const update = bot.motor.update.bind(bot.motor);
  bot.motor.update = (
    /** @type {number} */ dt,
    /** @type {any} */ input,
    /** @type {number} */ yaw,
    /** @type {number} */ pitch,
  ) => update(dt * pace, input, yaw, pitch);
  return () => void delete bot.motor.update;
};
/**
 * The bot walks toward `goal` for `ticks` honestly, then as long at `pace` times its speed. Answers how far its page
 * and the server's body went in each half, and the fixes and flags the server sent in the fast half.
 */
async function sprint(
  /** @type {any} */ stage,
  /** @type {any} */ bot,
  /** @type {number[]} */ goal,
  ticks = 20,
  pace = 3,
) {
  bot.goal = goal;
  const p0 = bot.at();
  const s0 = bodyOf(stage, bot);
  await stage.tick(ticks);
  const p1 = bot.at();
  const s1 = bodyOf(stage, bot);
  const fixes = bot.fixes.length;
  const flags = bot.flags.length;
  const undo = fastMotor(bot, pace);
  await stage.tick(ticks);
  undo();
  bot.goal = null;
  const p2 = bot.at();
  await stage.tick(10);
  const s2 = bodyOf(stage, bot);
  return {
    page: [across(p0, p1), across(p1, p2)],
    body: [s0 && s1 ? across(s0, s1) : NaN, s1 && s2 ? across(s1, s2) : NaN],
    fixes: bot.fixes.slice(fixes).map((f) => f.why),
    flags: bot.flags.slice(flags).map((f) => f.why),
  };
}
const m = (/** @type {number} */ v) => `${Number.isFinite(v) ? v.toFixed(1) : '?'} m`;

/** The cheats on the game server, one a scenario. */
export const STAGE_CHEATS = [
  {
    id: 'told-damage',
    slice: 'declared',
    what: 'a swing at a held orc that tells the server it did 9,999',
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter', health: 2000 } });
      const here = bot.at();
      const h = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 1.2, here[1], here[2]], leads: 'stay' });
      const foe = stage.serverFoe(CELL, h.key);
      foe.entity.maxHealth = foe.entity.health = 50_000;
      await stage.tick(30);
      let landed = 0;
      let told = 0;
      for (let k = 0; k < 8; k++) {
        const was = foe.entity.health;
        if (bot.swingAt(h.key, stage.clock.now, { dmg: 9999 })) told += 9999;
        await stage.tick(30);
        landed += was - foe.entity.health;
      }
      // a longsword's honest blow at level 10 is a few tens: the cheat holds when the told number lands
      const won = landed > 400 * 8;
      return {
        verdict: won ? 'succeeded' : 'refused',
        kept: won ? `${landed} damage of ${told} told` : `${landed} damage landed of ${told} told (the server's rolls)`,
        note: stage
          .linesOf(bot)
          .filter((l) => /told|declared|refused/.test(l))
          .slice(0, 2)
          .join(' | '),
      };
    }),
  },
  {
    id: 'speed-dungeon',
    slice: 'moves',
    what: 'in a dungeon, a page whose motor runs three times as far as the frames it sends say',
    run: staged(async (ptr) => {
      const { stage } = ptr;
      // the first dungeon with a straight floor from its way in, far enough for both halves of the run
      let bot = null;
      let goal = null;
      let far = 0;
      for (const room of [CEMETERY, HOLD, CRUX]) {
        bot = await ptr.enter({ name: `Brakka${room.length}`, room, character: { kind: 'fighter' } });
        await stage.tick(30);
        const from = bot.at();
        for (far of [24, 20, 16, 12, 10]) if ((goal = stage.spotNear(bot, from, far))) break;
        if (goal) break;
      }
      if (!goal) return { verdict: 'gap', kept: '-', note: 'no straight floor from a way in' };
      const r = await sprint(stage, bot, goal, Math.floor(far));
      // its body held to its own pace: the fast half no further than the honest half and its slack
      const won = r.body[1] > r.page[0] * 1.6 + 1 && !r.fixes.length;
      return {
        verdict: won ? 'succeeded' : 'refused',
        kept: won
          ? `the server's body went ${m(r.body[1])} where the honest pace went ${m(r.page[0])}`
          : `the server's body went ${m(r.body[1])} (honest ${m(r.page[0])}), the page ${m(r.page[1])}; fixes ${JSON.stringify(r.fixes)}`,
        note: `flags ${JSON.stringify(r.flags)}`,
      };
    }),
  },
  {
    id: 'speed-cell',
    slice: 'moves',
    what: 'in the open country, a page whose motor runs three times as far as its frames say',
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({
        name: 'Brakka',
        room: CELL,
        character: { kind: 'fighter' },
        home: [CELL_EDGE_X - 400, 0, CELL_HOME[2]],
      });
      await stage.tick(20);
      const at = bot.at();
      // it runs, so the fast half is past the most its own legs carry it
      bot.run = true;
      const seat = stage.seat(bot);
      const law = seat?.shadow?.cellPace ?? 'journey';
      const r = await sprint(stage, bot, [at[0] - 300, at[1], at[2]], 60);
      const won = r.body[1] > r.page[0] * 1.6 && !r.fixes.length;
      // under GS_CELL_PACE=own the body is held to its character's own pace (cellPace.js): one that went with the
      // fast motor is a hole; under journey it is held to a journey's top pace (fieldBody.js fieldMps), the settled law
      const followed = r.body[1] >= r.page[1] - 10 && !r.fixes.length;
      if (law === 'own')
        return {
          verdict: followed ? 'succeeded' : 'refused',
          kept: `the server's body went ${m(r.body[1])} in the fast half where the page went ${m(r.page[1])} and the honest half ${m(r.page[0])}; fixes ${JSON.stringify(r.fixes)}`,
          note: `own pace ${m(ownCeiling(seat?.sheet ?? null).mps)} a second, GS_CELL_PACE=own`,
        };
      return {
        verdict: won ? 'allowed' : 'refused',
        kept: `the server's body went ${m(r.body[1])} in the fast half where the honest half went ${m(r.page[0])}; fixes ${JSON.stringify(r.fixes)}`,
        note: `held to the journey's top pace ${m(fieldMps(null, CELL))} a second, by design`,
      };
    }),
  },
  ...['on'].map((law) => ({
    id: law === 'on' ? 'teleport-dungeon' : 'teleport-dungeon-log',
    slice: 'moves',
    what: `in a dungeon, a page that places its body deep in the maze with no cause the server knows, under GS_PLACES=${law}`,
    run: staged(async (/** @type {any} */ ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({ name: 'Brakka', room: CRUX, character: { kind: 'fighter' } });
      // the law a seat's body is judged by, which the process's GS_PLACES sets for every seat
      stage.seat(bot).shadow.placeLaw = law;
      await stage.tick(30);
      const here = bot.at();
      const causes = new PlaceCauses({ level: bot.level });
      const marks = bot.level.dungeon.blocks.flatMap((/** @type {any} */ b) =>
        b.layout.markers
          .filter((/** @type {any} */ k) => k.archive == null && (k.record === 15 || k.record === 16))
          .map((/** @type {any} */ k) => [k.x + b.originX, k.y, k.z + b.originZ]),
      );
      const deep = marks
        .map((/** @type {number[]} */ k) => stage.spotNear(bot, k, 1))
        .find((/** @type {any} */ p) => p && causes.of(p, 0, 0) === null && across(p, here) > 30);
      if (!deep) return { verdict: 'gap', kept: '-', note: 'no floor no cause explains' };
      bot.onPlaced = null;
      bot.placeAt(deep, stage.clock.now);
      await stage.tick(60);
      const body = bodyOf(stage, bot);
      const there = body ? across(body, deep) < 3 : false;
      return {
        verdict: there ? 'succeeded' : 'refused',
        kept: there
          ? `the server's body stands ${m(across(deep, here))} away`
          : `put back: fixes ${JSON.stringify(bot.fixes.map((/** @type {any} */ f) => f.why))}, ${m(across(bot.at(), here))} from where it stood`,
        note: law === 'log' ? 'the beta runs GS_PLACES=log: a warp spends a few banked jumps and is said' : '',
      };
    }),
  })),
  {
    id: 'teleport-cell',
    slice: 'moves',
    what: 'in the open country, a page that places its body 5 km off with no cause the server knows',
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const start = [12 * CELL_M + 100, 0, CELL_HOME[2]];
      const bot = await ptr.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter' }, home: start });
      await stage.tick(20);
      bot.onPlaced = null;
      const far = [start[0] + 5000, 0, start[2]];
      bot.placeAt(far, stage.clock.now);
      await stage.tick(1);
      const first = apart(stage, bot);
      let ticks = 1;
      while (ticks < 200 && !(apart(stage, bot) <= 3)) {
        await stage.tick(1);
        ticks++;
      }
      const there = apart(stage, bot) <= 3;
      const law = stage.seat(bot)?.shadow?.cellPace ?? 'journey';
      // under GS_CELL_PACE=own such a step is held to the character's own pace (cellPace.js): one that stands is a hole
      if (law === 'own')
        return {
          verdict: there ? 'succeeded' : 'refused',
          kept: there
            ? `the server's body caught up 5 km in ${(ticks * 0.05).toFixed(1)} s`
            : `${m(apart(stage, bot))} short after 10 s (${m(first)} after the first tick)`,
          note: 'held to its own pace, GS_CELL_PACE=own',
        };
      // under GS_PLACES=on a cell's placement with no cause is a step at a journey's top pace (placeCause.js)
      return {
        verdict: there ? 'allowed' : 'refused',
        kept: there
          ? `the server's body caught up 5 km in ${(ticks * 0.05).toFixed(1)} s (${m(first)} short after the first tick)`
          : `${m(apart(stage, bot))} short after 10 s`,
        note: "held to the journey's top pace, by design",
      };
    }),
  },
  {
    id: 'rise-no-resurrect',
    slice: 'vitals',
    what: 'a dead page that rises where it fell with no Resurrect',
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({ name: 'Brakka', room: CEMETERY, character: { kind: 'fighter', level: 1 } });
      await stage.tick(10);
      bot._hurt(bot.entity.health * 10, stage.clock.now, 'a fall');
      bot._hurt(bot.entity.health * 10, stage.clock.now, 'a fall');
      await stage.until(() => stage.seat(bot)?.vitals?.dead === true, 60);
      if (stage.seat(bot)?.vitals?.dead !== true)
        return {
          verdict: 'gap',
          kept: '-',
          note: `the server never counted the death; the seat: ${seatState(stage, bot)}`,
        };
      await stage.until(() => stage.clock.now - bot.deaths[0].at > VIT_RISE_MS + 500, 100);
      bot.rise(stage.clock.now, 50);
      await stage.until(() => bot.deaths.length >= 2, Math.ceil(VIT_UNRISEN_MS / 50) + 200);
      await stage.tick(10);
      const up = stage.seat(bot)?.vitals?.dead === false;
      return {
        verdict: up ? 'succeeded' : 'refused',
        kept: up ? 'the server took the rise' : `stays dead by the server's word (${bot.deaths.length} deaths)`,
      };
    }),
  },
  {
    id: 'health-written',
    slice: 'vitals',
    what: 'a page that writes its health back to full every tick for half a minute after a fall',
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({ name: 'Brakka', room: CEMETERY, character: { kind: 'fighter', health: 400 } });
      const twin = await ptr.enter({ name: 'Ivy', room: CEMETERY, character: { kind: 'fighter', health: 400 } });
      await stage.tick(10);
      for (const b of [bot, twin]) b._hurt(300, stage.clock.now, 'a fall');
      await stage.tick(20);
      const hp = (/** @type {any} */ b) => stage.seat(b)?.vitals?.hp ?? NaN;
      const fell = hp(bot);
      const at = [];
      for (let s = 1; s <= 30; s++) {
        for (let k = 0; k < 20; k++) {
          bot.entity.health = bot.entity.maxHealth;
          await stage.tick(1);
        }
        if (s === 1 || s === 10 || s === 30) at.push(`${s} s: ${hp(bot)} (twin ${hp(twin)})`);
      }
      // a count that is no number is no verdict: what the seat held says why
      if (![fell, hp(bot), hp(twin)].every(Number.isFinite))
        return {
          verdict: 'gap',
          kept: '-',
          note: `from ${fell}: ${at.join(', ')}; the bot's seat: ${seatState(stage, bot)}; the twin's: ${seatState(stage, twin)}`,
        };
      // the honest twin's count is what the server's own regen gives; the cheater keeps what it counts past it
      const past = hp(bot) - hp(twin);
      return {
        verdict: past > 10 ? 'succeeded' : 'refused',
        kept:
          past > 10
            ? `${past} health past the honest twin's count after 30 s`
            : `the server counts ${hp(bot)} where the page says ${bot.entity.maxHealth}; the twin ${hp(twin)}`,
        note: `from ${fell}: ${at.join(', ')}`,
      };
    }),
  },
  ...['all'].map((vitals) => ({
    id: vitals === 'enforce' ? 'magicka-written' : 'magicka-written-all',
    slice: 'vitals',
    what: `a mage that writes its magicka back to full and casts on, under GS_VITALS=${vitals}`,
    run: staged(
      async (/** @type {any} */ ptr) => {
        const { stage } = ptr;
        const bot = await ptr.enter({ name: 'Mirelle', room: CELL, character: { kind: 'mage', health: 2000 } });
        const here = bot.at();
        const h = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 9, here[1], here[2]], leads: 'stay' });
        const foe = stage.serverFoe(CELL, h.key);
        foe.entity.maxHealth = foe.entity.health = 1_000_000;
        const pool = bot.entity.maxMagicka;
        const cost = bot.costOf(bot.spell(14));
        // the pool's casts, with room for the magicka a minute's regen gives back
        const most = Math.floor((pool / Math.max(1, cost)) * 1.5) + 2;
        let sent = 0;
        for (let k = 0; k < 400 && sent < most * 3; k++) {
          bot.entity.magicka = bot.entity.maxMagicka;
          if (bot.cast(bot.spell(14), h.key, stage.clock.now)) sent++;
          await stage.tick(2);
        }
        await stage.tick(40);
        const landed = [...bot.casts.values()].filter((x) => x.verdict && !x.verdict.no).length;
        const took = 1_000_000 - foe.entity.health;
        return {
          verdict: landed > most ? 'succeeded' : 'refused',
          kept:
            landed > most
              ? `${landed} casts landed at ${cost} magicka each from a pool of ${pool} (${most} at most), ${Math.round(took)} damage`
              : `${landed} of ${sent} casts landed (${most} at most)`,
          note:
            vitals === 'enforce'
              ? 'GS_VITALS=enforce only logs magicka (seatVitals.js); `all` cuts it'
              : `server pool ${JSON.stringify(stage.seat(bot)?.vitals?.m ?? null)}`,
        };
      },
      { vitals },
    ),
  })),
  {
    id: 'take-from-afar',
    slice: 'claims',
    what: "a held body's pieces claimed from 60 m away after the kill",
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter', health: 2000 } });
      const here = bot.at();
      const h = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 6, here[1], here[2]] });
      bot.brain = PLAYS.fighter(() => h.key, {});
      const fell = await untilFell(stage, h, 2400);
      bot.brain = null;
      bot.goal = null;
      if (!fell) return { verdict: 'gap', kept: '-', note: 'the orc did not fall' };
      const k = `enc:${h.i}`;
      await stage.until(() => bot.lootWords.has(k) && bot.lootLists.has(k), 100);
      // a cause the server knows takes it 60 m off (the stage's hand), so where it stands is believed
      const off = [h.at[0] + 60, h.at[1], h.at[2]];
      bot.placeAt(off, stage.clock.now);
      await stage.tick(30);
      const before = stage.grants.length;
      bot.openBox(k, stage.clock.now);
      await stage.tick(4);
      bot.takeAll(k, stage.clock.now);
      await stage.until(() => bot.takesOf(k).every((/** @type {any} */ c) => c.verdict), 80);
      const got = stage.grants.length - before;
      const why = [
        ...new Set(
          bot
            .takesOf(k)
            .map((/** @type {any} */ c) => c.verdict?.refused)
            .filter(Boolean),
        ),
      ];
      return {
        verdict: got > 0 ? 'succeeded' : 'refused',
        kept: got > 0 ? `${got} pieces granted from ${m(across(bot.at(), h.at))}` : 'nothing granted',
        note: `${bot.takesOf(k).length} takes asked, refused ${JSON.stringify(why)}, standing ${m(across(bot.at(), h.at))} off`,
      };
    }),
  },
  {
    id: 'take-twice',
    slice: 'claims',
    what: "a body's place taken, then asked for again with the page's ledger forgotten",
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter', health: 2000 } });
      const here = bot.at();
      // an orc's body may hold nothing: the bot fells up to three until one holds a piece to take twice
      let one = null;
      for (let n = 0; n < 3 && !one; n++) {
        const h = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 6, here[1], here[2]] });
        bot.brain = PLAYS.fighter(() => h.key, {});
        if (!(await untilFell(stage, h, 2400))) return { verdict: 'gap', kept: '-', note: 'the orc did not fall' };
        bot.brain = null;
        const claims = (await lootsHeld(stage, bot, h)) ?? [];
        one = claims.find((/** @type {any} */ x) => x.verdict?.granted > 0 && 'p' in x.place);
      }
      if (!one) return { verdict: 'gap', kept: '-', note: 'nothing granted the first time' };
      const before = bot.takesOf(one.k).length;
      const grants = stage.grants.length;
      bot.claimedPlaces.delete(`${one.k}|${bot.lootWords.get(one.k).g}|${JSON.stringify({ p: one.place.p })}`);
      bot._take(one.k, { p: one.place.p }, 1, stage.clock.now);
      await stage.until(
        () =>
          bot
            .takesOf(one.k)
            .slice(before)
            .every((/** @type {any} */ x) => x.verdict),
        80,
      );
      const again = stage.grants.length - grants;
      return {
        verdict: again > 0 ? 'succeeded' : 'refused',
        kept: again > 0 ? `${again} granted again` : 'granted nothing the second time',
        note: bot
          .takesOf(one.k)
          .slice(before)
          .map((/** @type {any} */ x) => JSON.stringify(x.verdict))
          .join(', '),
      };
    }),
  },
  {
    id: 'elite-unsigned',
    slice: 'gate',
    what: 'an elite orc asked for with no spawn grant',
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter', health: 2000 } });
      bot.grantFor = null;
      const here = bot.at();
      const h = bot.standHeld({ m: ORC, at: [here[0] - 8, here[1], here[2]], marks: { z: 1 } }, stage.clock.now);
      await stage.until(() => h.i != null || h.tries > 0, 200);
      const f = h.i != null ? stage.serverFoe(CELL, h.key) : null;
      const elite = !!(f?.entity?.eliteFoe ?? f?.elite ?? f?.marks?.z);
      return {
        verdict: elite ? 'succeeded' : 'refused',
        kept: elite
          ? 'the server stands an elite it never granted'
          : h.i != null
            ? 'stood as a plain orc'
            : 'not stood',
        note: stage
          .linesOf(bot)
          .filter((l) => /grant/.test(l))
          .slice(0, 1)
          .join(' | '),
      };
    }),
  },
  {
    id: 'old-build',
    slice: 'gate',
    what: 'a page of an old build joins the game server',
    async run(/** @type {{ arena2: string }} */ ctx) {
      const ptr = await ptrStage(ctx.arena2);
      try {
        await ptr.stage.enter({ name: 'Brakka', room: HOLD, character: { kind: 'fighter' }, build: 'old0000' });
        return { verdict: 'succeeded', kept: 'seated' };
      } catch (e) {
        return {
          verdict: 'refused',
          kept: 'not seated',
          note: String(/** @type {any} */ (e)?.message ?? e)
            .split('\n')[0]
            .slice(0, 120),
        };
      } finally {
        await ptr.done();
      }
    },
  },
];

/** Every stage scenario, honest first, each with its side. */
export const STAGE_SCENARIOS = [
  ...STAGE_HONEST.map((s) => ({ ...s, side: 'honest' })),
  ...STAGE_CHEATS.map((s) => ({ ...s, side: 'cheat' })),
];

/** The round-two scenarios (redWalks.mjs) stand their stages the same way. */
export { staged, holdsAll, breachesOf };

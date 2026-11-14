// The stage a play test's bots stand on (tools/lib/playBot.mjs): a real game server in this process
// (game-server/src/gameServer.js), every room on this thread, reached over real sockets on the loopback. The stage
// owns the clock: a tick moves it 50 ms, lets each bot act, waits until the server has read what they sent, steps
// the rooms once and waits until the bots have heard the answers. So a run takes no real time to speak of and goes
// the same way each time. Each bot's character is a save the server restores as it restores a realm record. After
// every tick the stage checks what must hold for an honest player and notes each breach; it stops at none.
import { WebSocket } from 'ws';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { loadGameFiles, createLevelSource, dungeonLevel } from '../../game-server/src/levels.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { recordStats } from '../../game-server/src/character.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { importGsPassKey, sealGsPass } from '../../src/net/gsPass.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { motorStats } from '../../src/scenes/shared.js';
import { SIM_TICK_MS } from '../../src/sim/index.js';
import { isCellRoom, cellRoomOfWire, PIXEL_UNITS, WORLD_CELL } from '../../src/net/wire.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { equipItem, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { MAGIC_SKILLS } from '../../src/systems/skills.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { resurrectionSpell } from '../../src/systems/resurrect.js';
import { armsTop } from '../../src/net/siege/siegeRef.js';
import { STAT_DEFAULT, buildCustomCareer, difficultyPoints } from '../../src/systems/customClass.js';
import { advDisAdjustment, parseCareerData } from '../../src/systems/specialAdvantages.js';
import { STAT_KEYS_ORDER } from '../../src/systems/chargen.js';
import { lawfulBirth, FIGHTER_SKILLS } from './lawfulBirth.mjs';
import { PlayBot, seededRolls } from './playBot.mjs';

const { subtle } = globalThis.crypto;
const ROOT = new URL('../../', import.meta.url);
/** The map's units in a metre: a page tells the server a cell's point in metres. */
export const UNITS_PER_M = 40;
/** A cell's side in metres. */
export const CELL_M = (WORLD_CELL * PIXEL_UNITS) / UNITS_PER_M;
/** The starting dungeon, and a small cemetery: the two dungeons the server's own tests stand. */
export const HOLD = 'dungeon:m187853213';
export const CEMETERY = 'dungeon:m131233';
/** A cell of open country and a place well inside it, in the world's metres. */
export const CELL = 'world:12,27';
export const CELL_HOME = Object.freeze([13 * CELL_M - 300, 0, ((499 - 440 + 0.5) * PIXEL_UNITS) / UNITS_PER_M]);

/** The wall time a stage's rooms read where they would read the machine's: a fixed day, moved by the stage's clock. */
const WALL_MS = 1_760_000_000_000;

/** The recipe of the potion named `name` (systems/potionRecipes.js). */
export const recipeOf = (name) => potionRecipeKey(POTION_RECIPES.find((r) => r.name === name).ingredients);

/** The server's log lines an honest seat's play may leave: its leave line, and the room's own housekeeping. */
const PLAIN_LINES = [/^left: /, /^rooms \d+ ticks /, /^rest: .* asked for an encounter: a \d+ stands/];

/**
 * A character's save, as a page writes one: a fighter of `level` with `health`, every skill at `skill` and the six
 * schools at `magic`, the spells of SPELLS.STD named by `spells` and a Resurrection in its book, a blade in its
 * hand, and what `kit` names in its pack: `bow` and `arrows`, `potions` by recipe name, `ring` a stock spell's
 * index a worn ring casts while held.
 */
export async function characterSave(arena2, { name, level = 10, health = 300, skill = 70, magic = 100, spells = [], resurrect = false, kit = {} }) {
  const { spellsByIndex } = await magicFiles({ arena2 });
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  // a restore holds magicka to the most the character's Intelligence gives, so a full pool is saved as far too much
  Object.assign(e, structuredClone(lawfulBirth({ skills: FIGHTER_SKILLS, name: 'Fighter' })), { name, level, maxHealth: health, health, magicka: 1_000_000 });
  // a class with three times its Intelligence in spell points, so one fight's casts fit its pool
  const picks = [{ primary: 'increasedMagery', secondary: 'intInSpellPoints3' }];
  const attributes = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, STAT_DEFAULT]));
  e.career = parseCareerData(buildCustomCareer({ name: 'Fighter', hp: 25, skills: [...FIGHTER_SKILLS], stats: attributes, points: difficultyPoints(25, advDisAdjustment(picks[0].primary, picks[0].secondary)) }), picks);
  e.stats.intelligence = 100;
  e.skills = e.skills.map((_, id) => (MAGIC_SKILLS.includes(id) ? magic : skill));
  e.spells = [...spells.map((i) => spellsByIndex.get(i)), ...(resurrect ? [resurrectionSpell()] : [])];
  const blade = createWeapon(WEAPONS.Longsword, 2, () => 0.5);
  e.items = [blade];
  if (kit.bow) e.items.push(createWeapon(WEAPONS.Long_Bow, 2, () => 0.5));
  if (kit.arrows) e.items.push(Object.assign(createWeapon(WEAPONS.Arrow, 0, () => 0.5), { stackCount: kit.arrows }));
  for (const [potion, n] of Object.entries(kit.potions ?? {})) e.items.push({ group: 'UselessItems1', templateIndex: TEMPLATES.Glass_Bottle, stackCount: n, potionRecipeKey: recipeOf(potion) });
  equipItem(e, blade, EQUIP_SLOTS.RightHand);
  if (kit.ring != null) {
    const ring = Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), { enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: kit.ring }] });
    e.items.push(ring);
    equipItem(e, ring);
  }
  return JSON.stringify(snapshotPlayer(e, { classicMinutes: e.classicMinutes }));
}

/** Flat ground at height 0, `reach` metres round the origin: a cell's ground, where the server has none. */
function flatGround(reach = 20_000) {
  const r = reach;
  return colliderOfPlace({ v: 1, room: 'dungeon:m1', buckets: [{ key: 'ground', tris: [-r, 0, -r, r, 0, -r, r, 0, r, -r, 0, -r, r, 0, r, -r, 0, r] }] });
}

/** A bot's socket: real, to the stage's server, with the lag each way that the bot was given, on the stage's clock. */
class Link {
  constructor(url, clock, { up = 0, down = 0 } = {}) {
    Object.assign(this, { clock, up, down });
    // the server's own pings go unanswered, so it measures no lag for the seat: a measure off the wall clock would
    // make two runs differ, and a seat with none is judged as one with no lag
    this.ws = new WebSocket(url, { autoPong: false });
    this.inbox = [];
    this.outbox = [];
    this.closed = null;
    this.leaving = false;
    this.pings = 0;
    this.waits = new Map();
    this.opened = new Promise((resolve, reject) => {
      this.ws.once('open', resolve);
      this.ws.once('error', reject);
    });
    this.ws.on('message', (data) => this.inbox.push({ at: clock.now, f: JSON.parse(String(data)) }));
    this.ws.on('pong', (data) => {
      const tag = String(data);
      this.waits.get(tag)?.();
      this.waits.delete(tag);
    });
    this.ws.on('close', (code, reason) => {
      this.closed = { code, reason: String(reason), at: clock.now, mine: this.leaving };
      for (const done of this.waits.values()) done();
      this.waits.clear();
    });
    this.ws.on('error', () => {});
  }

  get live() {
    return this.ws.readyState === WebSocket.OPEN;
  }

  /** A frame the bot says: it leaves once its lag has passed. Answers whether the socket stands. */
  send(frame) {
    if (!this.live) return false;
    this.outbox.push({ at: this.clock.now + this.up, text: JSON.stringify(frame) });
    return true;
  }

  flush(now) {
    while (this.outbox.length && this.outbox[0].at <= now) {
      const { text } = this.outbox.shift();
      if (this.live) this.ws.send(text);
    }
  }

  /** The frames whose lag has passed, handed to the bot in the order they came. */
  deliver(now, bot) {
    while (this.inbox.length && this.inbox[0].at + this.down <= now) bot.heard(this.inbox.shift().f, now);
  }

  /** Resolves once the server has read every frame sent so far and every answer it gave has arrived. */
  sync() {
    if (!this.live) return Promise.resolve();
    return new Promise((resolve) => {
      const tag = String(++this.pings);
      this.waits.set(tag, resolve);
      this.ws.ping(tag);
    });
  }

  close() {
    this.leaving = true;
    try {
      this.ws.close(1000, 'leaving');
    } catch {
      // already closed
    }
  }
}

/**
 * Opens a stage. `heldSwings` and `foeSpells` are the server's settings; movement is corrected and health enforced,
 * as on the beta. `seed` seeds every roll of the process while the stage stands, so a run goes the same way twice.
 * @param {{ arena2: string, heldSwings?: string, foeSpells?: string, seed?: number, files?: any }} opts
 */
export async function openStage({ arena2, heldSwings = 'server', foeSpells = 'server', seed = 7, files = loadGameFiles(arena2), passKey = null }) {
  // with the relay's key the server names a seat only by the relay's pass, as the realm's does: the stage seals
  // one for each bot it enters as named, and a bot entered with `named: false` shows none and is named nobody
  const sealer = passKey ? await importGsPassKey(passKey) : null;
  let mints = 0;
  const random = Math.random;
  Math.random = seededRolls(seed);
  const clock = { now: 100_000 };
  /** Every line the server logged, with the clock, and what its rooms granted and told its seats' homes. */
  const lines = [];
  const grants = [];
  const events = [];
  const log = (line) => lines.push({ at: clock.now, line: String(line) });
  const keys = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const publicKey = await importPublicKeyB64(Buffer.from(new Uint8Array(await subtle.exportKey('raw', keys.publicKey))).toString('base64url'), { subtle });
  /** Each character's save by its realm id, and the record the server restored from it, once. */
  const saves = new Map();
  const records = new Map();
  const recordOf = (ci) => {
    if (!records.has(ci)) records.set(ci, recordStats(saves.get(ci), { arena2 }));
    return records.get(ci);
  };
  const seatOf = async (_tok, ci) => (ci && saves.has(ci) ? { record: await recordOf(ci), hidden: null } : null);
  const placeOf = createLevelSource(arena2, ROOT, { reach: 'all', loaded: files });
  const gs = await createGameServer({ port: 0, host: '127.0.0.1', publicKey, clock: () => clock.now, placeOf, seatOf, log, workers: 0, setup: { reach: 'all' }, reportMs: Infinity, enforce: true, foes: true, vitals: 'enforce', foeSpells, heldSwings, passKey, onGrant: (g) => grants.push(g), onEvent: (ev) => events.push(ev) });
  // the stage steps the rooms itself, on its own clock: the server's own timer finds nothing to step
  gs.rooms.step = () => {};
  const step = (now) => RoomTable.prototype.step.call(gs.rooms, now);
  const url = `ws://127.0.0.1:${gs.port}/play`;
  const bots = [];
  const violations = [];
  const flag = (kind, bot, detail) => violations.push({ at: clock.now, kind, bot: bot?.name ?? null, detail });
  const immediate = () => new Promise((resolve) => setImmediate(resolve));
  const sync = async () => {
    await Promise.all(bots.map((b) => b.link.sync()));
    await immediate();
  };
  let n = 0;

  const stage = {
    gs, clock, lines, grants, events, bots, violations, files, arena2, url,
    room: (key) => gs.rooms.get(key),
    foes: (key) => gs.rooms.get(key)?.foes ?? null,
    /** The server's seat for a bot, and the server's own copy of a foe the bot names. */
    seat: (bot) => gs.rooms.get(bot.room)?.players.get(bot.account) ?? null,
    serverFoe(room, key) {
      const foes = gs.rooms.get(room)?.foes;
      const i = Number(String(key).slice(1));
      return (key[0] === 'x' ? foes?.rest.get(i) : foes?.foes[i]) ?? null;
    },

    /**
     * A bot joins `room` as the character `character` describes (characterSave). In a dungeon it stands at the
     * dungeon's way in, on its own copy of the walls; in a cell at `home`, on flat ground. `lag` is its socket's
     * lag each way in milliseconds.
     */
    async enter({ name, room, character = {}, home = CELL_HOME, lag = {}, named = true }) {
      const k = ++n;
      const account = `acct-play-${k}`;
      const ci = `r${String(k).padStart(20, '0')}`;
      const save = await characterSave(arena2, { name, ...character });
      saves.set(ci, save);
      // the bot's page restores the same save, into a sheet of its own
      const mine = (await recordStats(save, { arena2 })).sheet;
      const cell = isCellRoom(room);
      const level = cell ? null : dungeonLevel(files, room);
      const ground = cell ? { collider: flatGround() } : { collider: level.collider, waterSurfaceYAt: level.waterSurfaceYAt, actions: level.actions };
      const live = motorStats(mine);
      const bot = new PlayBot({ name, account, rid: `play${String(k).padStart(4, '0')}`, entity: mine, ground, stats: { speed: live.speed, running: live.running, swimming: live.swimming }, home: cell ? [...home] : [0, 0, 0], cell, rand: seededRolls(seed * 31 + k), pageCopy: (key) => {
        const f = stage.serverFoe(bot.room, key);
        return f ? { height: f.ai.height, scale: f.entity.damageScale ?? 1 } : null;
      } });
      bot.ci = ci;
      bot.named = named;
      bot.level = level;
      bot.lag = { up: lag.up ?? 0, down: lag.down ?? 0 };
      if (cell && cellRoomOfWire(home[0] * UNITS_PER_M, home[2] * UNITS_PER_M) !== room) throw new Error(`${home} is not in ${room}`);
      const start = level?.dungeon?.startMarker;
      if (start) bot.motor.spawn(start.x, start.y, start.z);
      else bot.motor.spawn(0, 0, 0);
      bot.who = { s: account, n: name, k: 'linked', rc: 1, ci, cl: character.level ?? 10, wa: [armsTop(WEAPONS.Longsword, 2), character.kit?.bow ? 1 : 0] };
      bots.push(bot);
      await stage.knock(bot, room);
      return bot;
    },

    /** The bot's socket opens, its hello goes and its welcome comes: its first join, or a join again after a drop. */
    async knock(bot, room = bot.room) {
      // under the pass reader a token opens one seat, and two minted in one second are one token: each lasts a
      // second less than the last, so a bot that joins again shows a new one
      const tok = await mintToken(bot.who, keys.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000), ...(sealer ? { ttlS: 300 - (mints++ % 200) } : {}) });
      bot.pass = sealer && bot.named ? await sealGsPass(sealer, { s: bot.account, ci: bot.ci, room, id: bot.rid, e: Math.floor(Date.now() / 1000) + 3600 }) : null;
      const link = new Link(url, clock, bot.lag);
      bot.link = link;
      bot.open = false;
      bot.send = (frame) => link.send(frame);
      await link.opened;
      link.ws.send(JSON.stringify(bot.hello(room, tok)));
      // the welcome waits on the room's build and the record's read: neither is the clock's
      for (let tries = 0; tries < 2000 && !bot.open && !link.closed; tries++) {
        await link.sync();
        await new Promise((resolve) => setTimeout(resolve, 2));
        link.deliver(clock.now + bot.lag.down, bot);
      }
      if (!bot.open) throw new Error(`${bot.name} was not welcomed into ${room}: ${JSON.stringify(link.closed)}\n${lines.map((l) => l.line).join('\n')}`);
      const foes = gs.rooms.get(room)?.foes;
      await foes?.ready;
      // the room's wall clock (the realm's minute, the loot's stamps) runs on the stage's, so two runs roll alike
      if (foes) foes.wallMs = foes.loot.clock = () => WALL_MS + clock.now;
    },

    /** The bot's socket drops, as a network's does, and the server sees its seat leave. */
    async drop(bot) {
      bot.link.close();
      bot.open = false;
      for (let tries = 0; tries < 500 && !bot.link.closed; tries++) await new Promise((resolve) => setTimeout(resolve, 2));
      await immediate();
    },

    /** One tick of the stage's clock, or `count` of them. */
    async tick(count = 1) {
      for (let k = 0; k < count; k++) {
        clock.now += SIM_TICK_MS;
        const now = clock.now;
        for (const b of bots) b.link.deliver(now, b);
        for (const b of bots) b.act(now, SIM_TICK_MS);
        for (const b of bots) b.link.flush(now);
        await sync();
        step(now);
        await sync();
        for (const b of bots) b.link.deliver(now, b);
        check(now);
      }
    },

    /** Ticks until `ok()` holds, `most` ticks at the most. Answers whether it held. */
    async until(ok, most = 600) {
      for (let k = 0; k < most && !ok(); k++) await stage.tick();
      return !!ok();
    },

    /**
     * A place to stand `metres` from a foe the bot's stream named, on a floor of the bot's own walls level with
     * the foe's feet, the foe in plain sight. Null where the walls leave none.
     */
    spotBy(bot, key, metres) {
      const feet = bot.foes.get(key)?.feet;
      const collider = bot.ground.collider;
      if (!feet) return null;
      for (let k = 0; k < 16; k++) {
        const a = (k / 16) * Math.PI * 2;
        const p = floorLanding(collider, [feet[0] + Math.sin(a) * metres, feet[1] + 0.4, feet[2] + Math.cos(a) * metres]);
        if (!p || Math.abs(p[1] - feet[1]) > 0.6) continue;
        const from = [p[0], p[1] + 1, p[2]];
        const to = [feet[0] - from[0], feet[1] + 1 - from[1], feet[2] - from[2]];
        const len = Math.hypot(to[0], to[1], to[2]);
        if (collider.raycast(from, [to[0] / len, to[1] / len, to[2] / len], len) >= len) return [p[0], p[1], p[2]];
      }
      return null;
    },

    /** The server's lines that name a bot and are not plain housekeeping. */
    linesOf(bot) {
      return lines.filter((l) => l.line.includes(bot.name) && !PLAIN_LINES.some((re) => re.test(l.line))).map((l) => l.line);
    },

    /** A breach the scenario itself found. */
    flag,

    /** The breaches as lines, for a test's message. */
    report() {
      return violations.map((v) => `[${((v.at - 100_000) / 1000).toFixed(2)} s] ${v.kind}${v.bot ? ` (${v.bot})` : ''}: ${v.detail}`).join('\n');
    },

    async close() {
      for (const b of bots) b.link.close();
      await gs.close();
      Math.random = random;
    },
  };

  /** What each bot's arrays held at the last check, so each breach is noted once. */
  const seen = new WeakMap();
  const lineAt = { n: 0 };
  /** After each tick: what must hold for an honest player, each breach noted once. */
  function check(now) {
    for (; lineAt.n < lines.length; lineAt.n++) {
      const { line } = lines[lineAt.n];
      if (/threw|did not stand|could not land|could not keep|kept nothing/.test(line)) flag('server fault', null, line);
    }
    for (const b of bots) {
      const s = seen.get(b) ?? seen.set(b, { fixes: 0, flags: 0, cuts: 0, unread: 0, closed: false, off: 0, held: 0 }).get(b);
      if (b.link.closed && !b.link.closed.mine && !s.closed) {
        s.closed = true;
        flag('closed', b, `the server closed its socket: ${b.link.closed.code} ${b.link.closed.reason}`);
      }
      for (; s.fixes < b.fixes.length; s.fixes++) {
        const f = b.fixes[s.fixes];
        flag('fix', b, `put back (${f.why}) to ${f.p.map((v) => v.toFixed(2)).join(',')}${f.held ? ' while it was held paralysed' : ''}`);
      }
      for (; s.flags < b.flags.length; s.flags++) flag('flag', b, `${b.flags[s.flags].why} ${b.flags[s.flags].metres} m`);
      for (; s.cuts < b.cuts.length; s.cuts++) {
        const c = b.cuts[s.cuts];
        if (c.dead && c.alive) flag('called dead', b, `the server called it dead while its own health stood at ${c.health}`);
        else if (!c.dead) flag('cut', b, `the server cut ${c.c} health it could not account for, the bot at ${c.health}`);
      }
      for (; s.unread < b.unread.length; s.unread++) flag('unread', b, `a frame the page's reader refuses: ${JSON.stringify(b.unread[s.unread].f)}`);
      const seat = stage.seat(b);
      const L = seat?.vitals;
      // the two counts agree once the server has taken the bot's last report and the bot has applied its last word
      if (L && b.alive && !L.dead && b.reported && L.n === b.vit.n && L.word === b.vit.w && !b.link.outbox.length && !b.link.inbox.length) {
        const mine = Math.floor(b.entity.health);
        if (Math.abs(L.hp - mine) > 1e-6) {
          if (s.off !== `${L.hp}/${mine}`) flag('count', b, `the server counts ${L.hp} health at word ${L.word}, the bot holds ${mine}`);
          s.off = `${L.hp}/${mine}`;
        }
      }
      // the hold agrees: what the server holds paralysed and what its page was told, past the socket's lag
      const magic = seat ? stage.foes(b.room)?.spells?.magic : null;
      if (magic) {
        s.held = magic.paralysed(seat) === b.paralysed ? 0 : s.held + SIM_TICK_MS;
        if (s.held === b.lag.down + b.lag.up + 4 * SIM_TICK_MS) flag('hold', b, `the server ${magic.paralysed(seat) ? 'holds' : 'does not hold'} it paralysed and its page was told ${b.paralysed ? 'it is held' : 'it is free'}`);
      }
    }
  }

  return stage;
}

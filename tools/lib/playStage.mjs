// The stage a play test's bots stand on (tools/lib/playBot.mjs): a real game server in this process
// (game-server/src/gameServer.js), every room on this thread, reached over real sockets on the loopback. The stage
// owns the clock: a tick moves it 50 ms, lets each bot act, waits until the server has read what they sent, steps
// the rooms once and waits until the bots have heard the answers. So a run takes no real time to speak of and goes
// the same way each time. Each bot's character is a save the server restores as it restores a realm record. After
// every tick the stage checks what must hold for an honest player and notes each breach; it stops at none.
import { WebSocket } from 'ws';
import { generateKeyPairSync, sign as edSign } from 'node:crypto';
import { grantBytes, GRANT_TTL_MS } from '../../src/net/grantLaw.js';
import { standMark } from '../../src/net/standGrant.js';
import { readGsStand } from '../../src/net/gsWire.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { loadGameFiles, createLevelSource, dungeonLevel } from '../../game-server/src/levels.js';
import { pastTheBayRoom } from '../../game-server/src/madeDungeons.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { REST_ARM } from '../../game-server/src/restEncounters.js';
import { encounterTable } from '../../src/characters/encounterTableDoor.js';
import { dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { lootPileMarkers } from '../../src/scenes/roomBaseRoll.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { recordStats, wearSky } from '../../game-server/src/character.js';
import { firmamentLayer } from '../../src/systems/firmamentPowers.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { mintToken, importPublicKeyB64, MAX_TTL_S } from '../../src/net/identityToken.js';
import { importGsPassKey, sealGsPass, GS_PASS_TTL_S } from '../../src/net/gsPass.js';
import { gsPassRoom } from '../../server/src/gsDungeons.js';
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
import { ARTIFACTS } from '../../src/systems/artifactEffects.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { resurrectionSpell } from '../../src/systems/resurrect.js';
import { armsTop } from '../../src/net/siege/siegeRef.js';
import { STAT_DEFAULT, buildCustomCareer, difficultyPoints } from '../../src/systems/customClass.js';
import { advDisAdjustment, parseCareerData } from '../../src/systems/specialAdvantages.js';
import { STAT_KEYS_ORDER } from '../../src/systems/chargen.js';
import { setRenownLayer } from '../../src/systems/renownLayer.js';
import { lawfulBirth, FIGHTER_SKILLS } from './lawfulBirth.mjs';
import { PlayBot, seededRolls } from './playBot.mjs';
import { kindEntity, kindSaveOf } from './playKinds.mjs';
import { NAVAL_VENDOR } from '../../src/net/realm/realmGoldLaw.js';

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

/** The cell east of CELL, and the line between the two: a body that walks over it leaves one room for the other. */
export const CELL_EAST = 'world:13,27';
export const CELL_EDGE_X = 13 * CELL_M;
/** A shop of the Bay's first city, a building the server's own tests stand. */
export const SHOP = 'interior:m56939654.65792';
/**
 * Two dungeons by what the server stands in them for a character of the tenth level. A ruin of casters: hell
 * hounds and scamps that cast bolts, dremora churls that cast a blast, daedroths that silence by touch. A tower
 * of archers, with scamps among them.
 */
export const CASTERS_RUIN = 'dungeon:m19271936.s';
export const ARCHERS_TOWER = 'dungeon:m79064561.s';

/** The server's log lines an honest seat's play may leave: its leave line, and the room's own housekeeping. */
// the balance log names every fighter's kills, deaths and visits (game-server/src/balanceLog.js): housekeeping too
const PLAIN_LINES = [/^left: /, /^rooms \d+ ticks /, /^rest: .* asked for an encounter: a \d+ stands/, /^balance: \{/];

/**
 * A character's save, as a page writes one: a fighter of `level` with `health`, every skill at `skill` and the six
 * schools at `magic`, the spells of SPELLS.STD named by `spells` and a Resurrection in its book, a blade in its
 * hand, and what `kit` names in its pack: `bow` and `arrows`, `potions` by recipe name, `ring` a stock spell's
 * index a worn ring casts while held, `pack` pieces of its own, carried and not worn. `ids` gives each piece an id,
 * as its home names a piece.
 * `wand` is a stock spell's index a wand in the pack casts when used, and `namira` a worn Ring of Namira.
 * `crew` names the species of the hands on a boat's roster of the record's, none of them ashore yet.
 * `worn` are pieces the character wears besides its kind's kit: a weapon among them is the one in its hand.
 */
export async function characterSave(
  arena2,
  {
    name,
    kind = null,
    level = 10,
    health = kind ? null : 300,
    skill = 70,
    magic = kind ? null : 100,
    spells = [],
    resurrect = false,
    kit = {},
  },
) {
  const { spellsByIndex } = await magicFiles({ arena2 });
  // one of the tour's three kinds (playKinds.mjs): its own class, skills, stats and kit
  if (kind) {
    const made = kindEntity({ spellsByIndex }, kind, { name, level, health, spells, resurrect, magic, kit });
    if (kit.ring != null) {
      const ring = Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), {
        enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: kit.ring }],
      });
      made.items.push(ring);
      equipItem(made, ring);
    }
    if (kit.wand != null) made.items.push(wandOf(kit.wand));
    if (kit.namira) equipItem(made, made.items[made.items.push(namiraRing()) - 1]);
    for (const it of kit.worn ?? []) equipItem(made, made.items[made.items.push(structuredClone(it)) - 1]);
    return kindSaveOf(made, crewData(kit.crew));
  }
  const blank = { ...playerEntity };
  delete blank.equip;
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(blank));
  // a restore holds magicka to the most the character's Intelligence gives, so a full pool is saved as far too much
  Object.assign(e, structuredClone(lawfulBirth({ skills: FIGHTER_SKILLS, name: 'Fighter' })), {
    name,
    level,
    maxHealth: health,
    health,
    magicka: 1_000_000,
  });
  // a class with three times its Intelligence in spell points, so one fight's casts fit its pool
  const picks = [{ primary: 'increasedMagery', secondary: 'intInSpellPoints3' }];
  const attributes = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, STAT_DEFAULT]));
  e.career = parseCareerData(
    buildCustomCareer({
      name: 'Fighter',
      hp: 25,
      skills: [...FIGHTER_SKILLS],
      stats: attributes,
      points: difficultyPoints(25, advDisAdjustment(picks[0].primary, picks[0].secondary)),
    }),
    picks,
  );
  e.stats.intelligence = 100;
  e.skills = e.skills.map((_, id) => (MAGIC_SKILLS.includes(id) ? magic : skill));
  e.spells = [...spells.map((i) => spellsByIndex.get(i)), ...(resurrect ? [resurrectionSpell()] : [])];
  const blade = createWeapon(WEAPONS.Longsword, 2, () => 0.5);
  e.items = [blade];
  if (kit.bow) e.items.push(createWeapon(WEAPONS.Long_Bow, 2, () => 0.5));
  if (kit.arrows)
    e.items.push(
      Object.assign(
        createWeapon(WEAPONS.Arrow, 0, () => 0.5),
        { stackCount: kit.arrows },
      ),
    );
  for (const [potion, n] of Object.entries(kit.potions ?? {}))
    e.items.push({
      group: 'UselessItems1',
      templateIndex: TEMPLATES.Glass_Bottle,
      stackCount: n,
      potionRecipeKey: recipeOf(potion),
    });
  for (const piece of kit.pack ?? []) e.items.push(structuredClone(piece));
  equipItem(e, blade, EQUIP_SLOTS.RightHand);
  if (kit.ring != null) {
    const ring = Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), {
      enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: kit.ring }],
    });
    e.items.push(ring);
    equipItem(e, ring);
  }
  if (kit.wand != null) e.items.push(wandOf(kit.wand));
  if (kit.namira) equipItem(e, e.items[e.items.push(namiraRing()) - 1]);
  if (kit.ids) e.items.forEach((it, k) => (it.uid ??= pieceId(name, k)));
  const modData = crewData(kit.crew);
  return JSON.stringify(snapshotPlayer(e, { classicMinutes: e.classicMinutes, ...(modData ? { modData } : {}) }));
}

/** A piece's id as a home gives one, the same each run: the character's name and the piece's place in its pack. */
export const pieceId = (name, k) => {
  let h = 0x811c9dc5;
  for (const c of `${name}:${k}`) h = Math.imul(h ^ c.charCodeAt(0), 0x01000193) >>> 0;
  return `${h.toString(16).padStart(8, '0')}${(k + 1).toString(16).padStart(8, '0')}`;
};
/**
 * The relay's half of a spawn grant, as a stage stands it: a receipt key, and a grant of one member signed for each
 * marked foe a bot stands, made out to the bot in its room. The relay rolls an elite's and a champion's mark; here the
 * scenario named them, so the grant carries the marks the bot asks with. A raid's leader and a mini boss stand on a
 * loose stand's grant, as their page's do.
 */
function grantSigner() {
  const { publicKey, privateKey } = generateKeyPairSync('ed25519');
  let g = 0;
  return {
    pub: /** @type {string} */ (publicKey.export({ format: 'jwk' }).x),
    grant(bot, room, marks) {
      g++;
      const gr = {
        g,
        o: bot.rid,
        q: room,
        a: bot.account,
        k: marks.sb || marks.rl ? 'loose' : 'band',
        p: [0, 0],
        m: 0,
        l: 0,
        r: 0,
        n: 1,
        s: g,
        e: marks.z === 1 ? 1 : 0,
        c: [marks.z === 1 ? -1 : (marks.cp ?? -1)],
        h: -1,
        x: Date.now() + GRANT_TTL_MS,
      };
      return { gr: { ...gr, sg: edSign(null, Buffer.from(grantBytes(gr)), privateKey).toString('base64url') }, gi: 0 };
    },
  };
}

/** A record's sea data with one boat whose roster holds hands of `species`, and nobody ashore; null for none. */
const crewData = (species) =>
  species?.length
    ? {
        [NAVAL_VENDOR]: {
          boats: {
            7: {
              mates: {
                hands: species.map((mobile, k) => ({
                  name: `Hand ${k + 1}`,
                  role: 'Deckhand',
                  mobile,
                  gender: 'male',
                })),
              },
            },
          },
          party: { party: [], resting: [] },
        },
      }
    : null;

/** The Ring of Namira, which reflects a foe's blow at its wearer back at the foe by its team. */
export const namiraRing = () =>
  Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring of Namira', flags: 0 }), {
    enchantments: [{ type: ENCHANTMENT_TYPES.SpecialArtifactEffect, param: ARTIFACTS.RingOfNamira }],
  });
/** A wand in the pack that casts the stock spell of index `spell` when used: an item's cast, free of magicka. */
export const wandOf = (spell) =>
  Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Wand', flags: 0 }), {
    enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenUsed, param: spell }],
  });

/** Flat ground at height 0, `reach` metres round the origin: a cell's ground, where the server has none. */
function flatGround(reach = 20_000) {
  const r = reach;
  return colliderOfPlace({
    v: 1,
    room: 'dungeon:m1',
    buckets: [{ key: 'ground', tris: [-r, 0, -r, r, 0, -r, r, 0, r, -r, 0, -r, r, 0, r, -r, 0, r] }],
  });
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
    // each ping is answered by a pong that names no ping, so the line is live (seatLag.js PONG_DEAD_MS) and measures nothing
    this.ws.on('ping', () => this.live && this.ws.pong('stage'));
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
 * Opens a stage. `heldSwings`, `foeSpells` and `declared` are the server's settings; movement is corrected and health
 * enforced, as on the beta. `seed` seeds every roll of the process while the stage stands, so a run goes the same way
 * twice. With `passKey` (GS_PASS_KEY's hex) the server holds the relay's key, and each bot's hello shows the pass its
 * relay would seal, unless the bot's `passes` is false. `rise` and `grantMode` are GS_RISE and GS_GRANTS, read from
 * the process as the server reads them when a scenario names neither; under `grantMode` the stage holds the relay's key
 * and signs each marked foe a bot stands, as its relay would. GS_PLACES the server reads from the process itself.
 * With `memory` (a folder) the server keeps its rooms there (roomMemory.js), and `startAt` is where the stage's clock
 * begins, so a stage opened after another on the same folder goes on from its time. `vitals` is GS_VITALS, `bank`
 * GS_VIT_BANK. With `build` (GS_BUILD) the server seats only a page of that build (`bot.build`).
 * @param {{ arena2: string, heldSwings?: string, foeSpells?: string, declared?: string, seed?: number, files?: any, passKey?: string|null, memory?: string|null, startAt?: number, rise?: string, build?: string|null, grantMode?: string, vitals?: string, bank?: string }} opts
 */
export async function openStage({
  arena2,
  heldSwings = 'server',
  foeSpells = 'server',
  declared = 'log',
  seed = 7,
  files = loadGameFiles(arena2),
  passKey = null,
  memory = null,
  startAt = 100_000,
  rise = process.env.GS_RISE || 'log',
  grantMode = process.env.GS_GRANTS || 'off',
  vitals = 'enforce',
  bank = 'on',
  build = null,
}) {
  const signer = grantMode === 'off' ? null : grantSigner();
  // with the relay's key the server names a seat only by the relay's pass, as the realm's does: the stage seals
  // one for each bot it enters as named, and a bot entered with `named: false` shows none and is named nobody
  const sealer = passKey ? await importGsPassKey(passKey) : null;
  let mints = 0;
  const random = Math.random;
  Math.random = seededRolls(seed);
  const clock = { now: startAt };
  /** Every line the server logged, with the clock, and what its rooms granted and told its seats' homes. */
  const lines = [];
  const grants = [];
  const events = [];
  const log = (line) => lines.push({ at: clock.now, line: String(line) });
  const keys = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const publicKey = await importPublicKeyB64(
    Buffer.from(new Uint8Array(await subtle.exportKey('raw', keys.publicKey))).toString('base64url'),
    { subtle },
  );
  /** Each character's save by its realm id, and the record the server restored from it, once. */
  const saves = new Map();
  const records = new Map();
  const recordOf = (ci) => {
    if (!records.has(ci)) records.set(ci, recordStats(saves.get(ci), { arena2 }));
    return records.get(ci);
  };
  const firms = new Map();
  const seatOf = async (_tok, ci) =>
    ci && saves.has(ci) ? { record: wearSky(await recordOf(ci), firms.get(ci) ?? null), hidden: null } : null;
  // a seat its home asks to read its record again (seatReread.js) reads the save the stage holds for it now
  seatOf.reread = async (/** @type {string} */ ci) =>
    ci && saves.has(ci) ? wearSky(await recordOf(ci), firms.get(ci) ?? null) : null;
  const placeOf = createLevelSource(arena2, ROOT, { reach: 'all', loaded: files });
  const gs = await createGameServer({
    port: 0,
    host: '127.0.0.1',
    publicKey,
    clock: () => clock.now,
    placeOf,
    seatOf,
    log,
    workers: 0,
    setup: { reach: 'all', declared, ...(memory ? { memory } : {}) },
    wall: () => WALL_MS + clock.now,
    reportMs: Infinity,
    enforce: true,
    foes: true,
    vitals,
    bank,
    foeSpells,
    heldSwings,
    rise,
    spawnGrants: signer ? { mode: grantMode, key: signer.pub } : null,
    passKey,
    onGrant: (g) => grants.push(g),
    onEvent: (ev) => events.push(ev),
    build,
  });
  // the stage steps the rooms itself, on its own clock: the server's own timer finds nothing to step
  gs.rooms.step = () => {};
  // what a dropped room keeps lasts by the wall clock, which on a stage is the stage's own
  gs.rooms.kept.clock = () => WALL_MS + clock.now;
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
    gs,
    clock,
    lines,
    grants,
    events,
    bots,
    violations,
    files,
    arena2,
    url,
    room: (key) => gs.rooms.get(key),
    foes: (key) => gs.rooms.get(key)?.foes ?? null,
    /** A character's save as the stage holds it, and the save its record is read from after: its home's, say. */
    saveOf: (ci) => saves.get(ci) ?? null,
    setSave(ci, text) {
      saves.set(ci, text);
      records.delete(ci);
    },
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
     * lag each way in milliseconds. `build` is the build its page says it is of, the page's own unless named.
     */
    async enter({
      name,
      room,
      character = {},
      home = CELL_HOME,
      lag = {},
      named = true,
      passes = true,
      glyphs = null,
      build = null,
    }) {
      const k = ++n;
      const account = `acct-play-${k}`;
      const ci = `r${String(k).padStart(20, '0')}`;
      const save = await characterSave(arena2, { name, ...character });
      saves.set(ci, save);
      // the bot's page restores the same save, into a sheet of its own
      const mine = (await recordStats(save, { arena2 })).sheet;
      // `firm`: the character's sky, packed as the account service keeps it; its page plays under it, and the read
      // the server gets carries it
      if (character.firm) firms.set(ci, character.firm);
      if (character.firm) wearSky({ sheet: mine }, character.firm);
      // online, a page lays its Renown's layer over the save's maximums: the health and magicka it shows and reports
      if (character.renown) setRenownLayer(mine, character.renown);
      if (character.renown) firmamentLayer(mine);
      const cell = isCellRoom(room);
      const { level, ground, turn, start } = await pageOf(room);
      const live = motorStats(mine);
      const bot = new PlayBot({
        name,
        account,
        rid: `play${String(k).padStart(4, '0')}`,
        entity: mine,
        ground,
        stats: { speed: live.speed, running: live.running, swimming: live.swimming },
        home: cell ? [...home] : [0, 0, 0],
        cell,
        turn,
        rand: seededRolls(seed * 31 + k),
        pageCopy: (key) => {
          const f = stage.serverFoe(bot.room, key);
          return f ? { height: f.ai.height, scale: f.entity.damageScale ?? 1 } : null;
        },
      });
      bot.ci = ci;
      bot.kind = character.kind ?? null;
      bot.named = named;
      bot.level = level;
      bot.lag = { up: lag.up ?? 0, down: lag.down ?? 0 };
      // false: its hello shows no pass, as a hello that beat its relay's welcome, or a page the relay never let in
      bot.passes = passes;
      if (cell && cellRoomOfWire(home[0] * UNITS_PER_M, home[2] * UNITS_PER_M) !== room)
        throw new Error(`${home} is not in ${room}`);
      bot.motor.spawn(start[0], start[1], start[2]);
      // `renown`: the character's Renown as its token signs it, which opens its own bonus on a body
      bot.who = {
        s: account,
        n: name,
        k: 'linked',
        rc: 1,
        ci,
        cl: character.level ?? 10,
        wa: [armsTop(WEAPONS.Longsword, 2), character.kit?.bow || character.kind === 'ranger' ? 1 : 0],
        ad: 'gs',
        ...(character.renown ? { lv: character.renown } : {}),
      };
      // the test's hand on a long placement stands for a cause the server knows (a Recall's anchor, a rise), so the
      // seat is told it; a scenario that plays a page's own placement takes the hand away (placeCause.js grant)
      bot.onPlaced = (p) => stage.seat(bot)?.shadow?.causes?.grant(p, clock.now);
      // `glyphs`: the roles its token signs, as a staff member's (an Admin's `dev`, the Shadow Fang's)
      if (glyphs) bot.who.g = [...glyphs];
      if (build) bot.build = build;
      // under GS_GRANTS each marked foe it stands shows the grant its relay signed
      bot.grantFor = signer
        ? (marks) =>
            standMark(readGsStand({ n: 1, m: 0, p: [0, 0, 0], ...marks })) ? signer.grant(bot, bot.room, marks) : {}
        : null;
      bots.push(bot);
      await stage.knock(bot, room);
      return bot;
    },

    /**
     * A bot of stage `from` joins this stage's server in its room, its page as it stood: the game server stopped and
     * started again under a page that stayed open, as a deploy does it.
     */
    async adopt(bot, from) {
      saves.set(bot.ci, from.saveOf(bot.ci));
      bot.pageCopy = (key) => {
        const f = stage.serverFoe(bot.room, key);
        return f ? { height: f.ai.height, scale: f.entity.damageScale ?? 1 } : null;
      };
      bot.onPlaced = (p) => stage.seat(bot)?.shadow?.causes?.grant(p, clock.now);
      bots.push(bot);
      await stage.knock(bot, bot.room);
      return bot;
    },

    /** The bot's socket opens, its hello goes and its welcome comes: its first join, or a join again after a drop. */
    async knock(bot, room = bot.room) {
      // under the pass reader a token opens one seat, and two minted in one second are one token: each lasts a
      // second less than the last, so a bot that joins again shows a new one
      const tok = await mintToken(bot.who, keys.privateKey, {
        subtle,
        nowS: Math.floor(Date.now() / 1000),
        ...(sealer ? { ttlS: MAX_TTL_S - (mints++ % 200) } : {}),
      });
      bot.pass = sealer && bot.named && bot.passes !== false ? await stage.passFor(bot, room) : null;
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
      if (!bot.open)
        throw new Error(
          `${bot.name} was not welcomed into ${room}: ${JSON.stringify(link.closed)}\n${lines.map((l) => l.line).join('\n')}`,
        );
      const foes = gs.rooms.get(room)?.foes;
      await foes?.ready;
      // the room's wall clock (the realm's minute, the loot's stamps) runs on the stage's, so two runs roll alike
      if (foes) foes.wallMs = foes.loot.clock = () => WALL_MS + clock.now;
    },

    /**
     * The bot leaves its room for `room`, as a page does at a door or a cell's edge: its socket closes and a new one
     * says hello there. Between two cells its body stands where it stood, in the world's metres. Into a dungeon or
     * a building it stands at the way in; out into a cell it stands at `home`.
     */
    async move(bot, room, { home = CELL_HOME } = {}) {
      const wasCell = bot.cell;
      await stage.drop(bot);
      const cell = isCellRoom(room);
      if (!(wasCell && cell)) {
        const { level, ground, turn, start } = await pageOf(room);
        Object.assign(bot, { cell, level, ground, turn, home: cell ? [...home] : [0, 0, 0] });
        bot.motor = new PlayerMotor(ground.collider, bot.stats);
        bot.motor.spawn(start[0], start[1], start[2]);
        bot.goal = null;
      }
      bot.moves = (bot.moves ?? 0) + 1;
      await stage.knock(bot, room);
    },

    /** The room a body in a cell stands in, by where it stands: another than the bot's own once it is over the edge. */
    cellOf: (bot) => cellRoomOfWire(bot.at()[0] * UNITS_PER_M, bot.at()[2] * UNITS_PER_M),

    /** Ticks until `ok()` holds, each bot of a cell that walked over its edge joining the next cell's room. */
    async roam(ok, most = 600) {
      for (let k = 0; k < most && !ok(); k++) {
        await stage.tick();
        for (const b of bots) if (b.cell && b.open && stage.cellOf(b) !== b.room) await stage.move(b, stage.cellOf(b));
      }
      return !!ok();
    },

    /** The bot's rest is broken: it asks its room for the encounter, of a species its dungeon's own table gives. */
    rest(bot) {
      const place = bot.level?.location;
      const table = place ? (encounterTable(place.mapTableData?.dungeonType, dungeonPlace(place)) ?? []) : [];
      return table.length ? bot.restAsk(table[0], REST_ARM, clock.now) : false;
    },

    /** The bot's socket drops, as a network's does, and the server sees its seat leave. */
    async drop(bot) {
      bot.link.close();
      bot.open = false;
      for (let tries = 0; tries < 500 && !bot.link.closed; tries++)
        await new Promise((resolve) => setTimeout(resolve, 2));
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
      return feet ? stage.spotNear(bot, feet, metres) : null;
    },

    /** The same for any point of the bot's room: a body's, a pile's. In a cell, the ground `metres` west of it. */
    spotNear(bot, feet, metres) {
      const collider = bot.ground.collider;
      if (bot.cell) return [feet[0] - metres, feet[1], feet[2]];
      for (let k = 0; k < 16; k++) {
        const a = (k / 16) * Math.PI * 2;
        const p = floorLanding(collider, [
          feet[0] + Math.sin(a) * metres,
          feet[1] + 0.4,
          feet[2] + Math.cos(a) * metres,
        ]);
        if (!p || Math.abs(p[1] - feet[1]) > 0.6) continue;
        // a landing with nothing under it is the air over a pit: no body is placed there
        if (!(collider.raycast([p[0], p[1] + 0.3, p[2]], [0, -1, 0], 0.9) < 0.9)) continue;
        const from = [p[0], p[1] + 1, p[2]];
        const to = [feet[0] - from[0], feet[1] + 1 - from[1], feet[2] - from[2]];
        const len = Math.hypot(to[0], to[1], to[2]);
        if (collider.raycast(from, [to[0] / len, to[1] / len, to[2] / len], len) >= len) return [p[0], p[1], p[2]];
      }
      return null;
    },

    /** Where pile `i` of the bot's dungeon stands on the bot's own page: on the floor under a random pile's marker. */
    pileFeet(bot, i) {
      const pile = bot.level?.dungeon ? lootPileMarkers(bot.level.dungeon.blocks)[i] : null;
      if (!pile) return null;
      return pile.isFixed
        ? pile.pos
        : (floorLanding(bot.ground.collider, [pile.pos[0], pile.pos[1] + 0.2, pile.pos[2]]) ?? pile.pos);
    },

    /**
     * What the server counted against a bot, as its leave lines say it: blows, shots, casts, asks and claims
     * refused, flags, cuts, rises past the count. The seat a bot still holds is read as its leave line would say it.
     */
    leftWith(bot) {
      const said = lines.filter((l) => l.line.startsWith(`left: ${bot.name} `)).map((l) => l.line);
      const seat = stage.seat(bot);
      const foes = seat ? stage.foes(bot.room) : null;
      if (seat?.shadow?.level)
        said.push(
          `left: ${bot.name} from ${bot.room}: ${seat.shadow.summary()}${foes ? `, ${foes.summary(seat)}` : ''}`,
        );
      const out = [];
      for (const line of said) {
        const room = / from (\S+):/.exec(line)?.[1] ?? '?';
        for (const part of line.slice(line.indexOf(': ', 6) + 2).split(', ')) {
          if (
            !/refused|past|cuts|flags|fixes|would|otherwise/.test(part) ||
            /^0 /.test(part) ||
            /^magicka 0 past the count$/.test(part) ||
            /^0 casts past it$/.test(part)
          )
            continue;
          out.push(`${part} (in ${room})`);
        }
      }
      return out;
    },

    /** The server's lines that name a bot and are not plain housekeeping. */
    linesOf(bot) {
      return lines
        .filter((l) => l.line.includes(bot.name) && !PLAIN_LINES.some((re) => re.test(l.line)))
        .map((l) => l.line);
    },

    /** A breach the scenario itself found. */
    flag,

    /** The pass the relay seals for the bot's id in `room`, under the stage's key. */
    // the relay seals a pass for its served rooms alone (gsPassRoom): a bot elsewhere shows none, as a player would
    passFor: async (bot, room = bot.room) =>
      !gsPassRoom(room)
        ? null
        : sealGsPass(/** @type {CryptoKey} */ (sealer), {
            s: bot.account,
            ci: bot.ci,
            room,
            id: bot.rid,
            e: Math.floor(Date.now() / 1000) + GS_PASS_TTL_S,
          }),

    /**
     * The scenario's end: what each bot is owed and never heard, and each line of the server's log that names a
     * bot and says it was refused, put out of the fight, past its record, ahead of its body, or that something
     * threw. `allow` lists the lines a scenario expects. Each is noted as a breach, once.
     */
    audit({ allow = [] } = {}) {
      if (audited) return violations;
      audited = true;
      for (const b of bots) {
        for (const owed of b.unanswered(clock.now)) flag('unanswered', b, owed);
        for (const counted of stage.leftWith(b))
          if (!allow.some((re) => re.test(counted))) flag('leave line', b, counted);
        for (const line of new Set(stage.linesOf(b))) {
          if (
            !/refused|out of the fight|past|ahead|threw|no body|did not|could not/.test(line) ||
            allow.some((re) => re.test(line))
          )
            continue;
          flag('log', b, line);
        }
      }
      return violations;
    },

    /** The breaches as lines, for a test's message. */
    report() {
      return violations
        .map((v) => `[${((v.at - 100_000) / 1000).toFixed(2)} s] ${v.kind}${v.bot ? ` (${v.bot})` : ''}: ${v.detail}`)
        .join('\n');
    },

    async close() {
      for (const b of bots) b.link.close();
      await gs.close();
      Math.random = random;
    },
  };

  let audited = false;
  /** What a bot heard and said of its health in the `ms` before `at`, for a breach's line. */
  function lately(b, at, ms) {
    const rows = [];
    for (const h of b.heardLog)
      if (h.at > at - ms && h.at <= at && ['harm', 'vit', 'fx', 'gain'].includes(h.f.t))
        rows.push([h.at, `< ${JSON.stringify(h.f)}`]);
    for (const x of b.sentLog)
      if (x.at > at - ms && x.at <= at && x.f.t === 'vit') rows.push([x.at, `> ${JSON.stringify(x.f)}`]);
    return rows
      .sort((x, y) => x[0] - y[0])
      .map(([t, text]) => `${((t - 100_000) / 1000).toFixed(2)} ${text}`)
      .join(' ');
  }
  /** A bot's page of `room`: its own copy of the walls, how a building stands turned, and where a body comes in. */
  async function pageOf(room) {
    if (isCellRoom(room)) return { level: null, ground: { collider: flatGround() }, turn: null, start: [0, 0, 0] };
    if (room.startsWith('interior:')) {
      const level = await interiorLevel(files, room, ROOT, undefined, { foes: true });
      if (!level) throw new Error(`no building for ${room}`);
      // a building past the Bay is walled on its page alone: the bot stands on a plain floor, as in a cell
      if (!level.interior) return { level, ground: { collider: flatGround() }, turn: null, start: [0, 0, 0] };
      return {
        level,
        ground: { collider: level.collider, waterSurfaceYAt: null, actions: level.actions },
        turn: level.interior.turn,
        start: Array.from(level.enter[0]),
      };
    }
    // a dungeon the port made past the Bay is dressed off the continent, as the server's own build waits for it
    if (pastTheBayRoom(room)) await tamrielReady(files);
    const level = dungeonLevel(files, room, undefined, { reach: 'all' });
    if (!level) throw new Error(`no dungeon for ${room}`);
    const at = level.dungeon.startMarker;
    return {
      level,
      ground: { collider: level.collider, waterSurfaceYAt: level.waterSurfaceYAt, actions: level.actions },
      turn: null,
      start: [at.x, at.y, at.z],
    };
  }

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
      const s =
        seen.get(b) ?? seen.set(b, { fixes: 0, flags: 0, cuts: 0, unread: 0, closed: false, off: 0, held: 0 }).get(b);
      if (b.link.closed && !b.link.closed.mine && !s.closed) {
        s.closed = true;
        flag('closed', b, `the server closed its socket: ${b.link.closed.code} ${b.link.closed.reason}`);
      }
      for (; s.fixes < b.fixes.length; s.fixes++) {
        const f = b.fixes[s.fixes];
        flag(
          'fix',
          b,
          `put back (${f.why}) to ${f.p.map((v) => v.toFixed(2)).join(',')}${f.held ? ' while it was held paralysed' : ''}`,
        );
      }
      for (; s.flags < b.flags.length; s.flags++)
        flag('flag', b, `${b.flags[s.flags].why} ${b.flags[s.flags].metres} m`);
      for (; s.cuts < b.cuts.length; s.cuts++) {
        const c = b.cuts[s.cuts];
        if (c.dead && c.alive)
          flag('called dead', b, `the server called it dead while its own health stood at ${c.health}`);
        else if (!c.dead)
          flag(
            'cut',
            b,
            `the server cut ${c.c} health it could not account for, the bot at ${c.health}; before it: ${lately(b, c.at, 4000)}`,
          );
      }
      for (; s.unread < b.unread.length; s.unread++)
        flag('unread', b, `a frame the page's reader refuses: ${JSON.stringify(b.unread[s.unread].f)}`);
      const seat = stage.seat(b);
      const L = seat?.vitals;
      // the two counts agree once the server has taken the bot's last report and the bot has applied its last word
      if (
        L &&
        b.alive &&
        !L.dead &&
        b.reported &&
        L.n === b.vit.n &&
        L.word === b.vit.w &&
        !b.link.outbox.length &&
        !b.link.inbox.length
      ) {
        const mine = Math.floor(b.entity.health);
        if (Math.abs(L.hp - mine) > 1e-6) {
          if (s.off !== `${L.hp}/${mine}`)
            flag('count', b, `the server counts ${L.hp} health at word ${L.word}, the bot holds ${mine}`);
          s.off = `${L.hp}/${mine}`;
        }
      }
      // the hold agrees: what the server holds paralysed and what its page was told, past the socket's lag
      const magic = seat ? stage.foes(b.room)?.spells?.magic : null;
      if (magic) {
        s.held = magic.paralysed(seat) === b.paralysed ? 0 : s.held + SIM_TICK_MS;
        if (s.held === b.lag.down + b.lag.up + 4 * SIM_TICK_MS)
          flag(
            'hold',
            b,
            `the server ${magic.paralysed(seat) ? 'holds' : 'does not hold'} it paralysed and its page was told ${b.paralysed ? 'it is held' : 'it is free'}`,
          );
      }
    }
  }

  return stage;
}

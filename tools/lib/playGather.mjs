// @ts-check
// The play fleet's gatherer (tools/playFleet.mjs): a realm character that stands on the land, hears the rolls its home
// makes about it (server/src/homeSpawns.js), works out a roll's nodes with the page's own law, asks its home's voucher
// for that roll and harvests the nodes at the account service, as a page does. Each harvest is held to what the page
// stood, so a material the service rolls apart from the page is reported. The cheats try what a modified page would: a
// roll's node with no voucher, a forged one, one of another pixel's roll, one of another half hour, a node of the day's.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { veins, boulders, trees, herbPatches, nodeKey } from '../../src/net/nodeLaw.js';
import { herbKey, tierOpen } from '../../src/net/professionLaw.js';
import { regionalVersionsOf, rollStartMs, tablesInForce } from '../../src/net/regionalVersions.js';
import { REGIONAL_DEFAULTS } from '../../src/net/regionalNodes.js';
import { SPAWN_WINDOWS } from '../../src/net/realm/spawnLaw.js';
import { accountProf } from '../../src/net/accountClient.js';
import { PIXEL_UNITS, cellRoomOfWire } from '../../src/net/wire.js';
import { judgePlaceFiles, composeMaps, createJudgePlaces } from '../../game-server/src/judgePlaces.js';
import { setJudgeGround, groundBody } from '../../game-server/src/groundJudge.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';

/** Land a gatherer works, each the judge reads: in the Bay and past it, in climates with veins, trees and herbs. */
export const GATHER_PLACES = Object.freeze([
  Object.freeze({ name: "Daggerfall's mountain woods", px: Object.freeze([242, 133]) }),
  Object.freeze({ name: "Sentinel's subtropics", px: Object.freeze([398, 343]) }),
  Object.freeze({ name: "Wayrest's woodlands", px: Object.freeze([860, 245]) }),
  Object.freeze({ name: "Skyrim's mountains", px: Object.freeze([1350, -400]) }),
  Object.freeze({ name: "Morrowind's mountains", px: Object.freeze([2950, -350]) }),
]);

/** A vein's, boulder's or tree's material, as its law stands it. @param {any} node */
const ownMaterial = (node) => node.material;

/**
 * Each kind of node a gatherer works on the land: its key's kind, the harvest it asks, its track, its law's list and
 * the material it yields. A patch stands an herb's template: a Daggerfall plant is named by the region's plant group
 * (`p1:19`), a herb of the land's own by its template (`herb:742`).
 */
const LAND_KINDS = Object.freeze([
  Object.freeze({ kind: 'vein', harvest: 'ore', profession: 'mining', list: veins, materialOf: ownMaterial }),
  Object.freeze({ kind: 'boulder', harvest: 'stone', profession: 'mining', list: boulders, materialOf: ownMaterial }),
  Object.freeze({ kind: 'tree', harvest: 'logs', profession: 'logging', list: trees, materialOf: ownMaterial }),
  Object.freeze({
    kind: 'herb',
    harvest: 'herbs',
    profession: 'herbalism',
    list: herbPatches,
    materialOf: (/** @type {any} */ patch, /** @type {Ground} */ ground) => herbKey(patch.herb, ground.region),
  }),
]);

/** The most nodes a gatherer works at one stand, as a player takes a few before moving on. */
const NODES_A_STAND = 4;
/** How long a gatherer waits for its home to tell the roll of the pixel it stands in, and how often it asks again. */
const ROLL_WAIT_MS = 20_000;
const ROLL_ASK_MS = 4_000;
/** A gathering act's length, in seconds: the minigame a page plays before it sends the harvest. */
const ACT_SECONDS = Object.freeze([4, 9]);
/** A voucher's signature on the wire: 64 hex digits, as the home's HMAC writes it. */
const FORGED_SIGNATURE_LENGTH = 64;

/**
 * One roll as the home tells it: its pixel, its UTC day, its half hour and its seed.
 * @typedef {{ x: number, y: number, d: number, w: number, seed: number }} HeardRoll
 */
/** A pixel's ground as the judge reads it. @typedef {{ climate: number, region: number, jungle: boolean }} Ground */
/**
 * A node a gatherer may work: its key, the harvest it asks, its track, and the material and tier the page stands.
 * @typedef {{ key: string, harvest: string, profession: string, material: string | null, tier: number }} StoodNode
 */

/**
 * A reader of a pixel's ground from the game's files, built as the game server's judge builds its own (judgePlaces.js
 * judgePlacesSetup): the continent installed off the files' own climate, then the maps composed. Answers null where
 * the judge reads nothing. @param {string} arena2 @returns {Promise<(x: number, y: number) => Ground | null>}
 */
export async function groundReaderOf(arena2) {
  const files = judgePlaceFiles(arena2);
  const ownClimate = files.maps.getClimateIndex.bind(files.maps);
  await tamrielReady({
    maps: { getClimateIndex: ownClimate },
    bytes: (name) => new Uint8Array(readFileSync(join(arena2, name))),
  });
  composeMaps(files.maps);
  setJudgeGround(files.maps, createJudgePlaces(files).pixelRegion);
  return (x, y) => {
    const read = /** @type {any} */ (groundBody({ k: 'ground', px: x, py: y }).body);
    return read.ok === true && read.region != null
      ? { climate: read.climate, region: read.region, jungle: read.jungle === true }
      : null;
  };
}

/**
 * The nodes of a home's roll a character of `ranks` can work, as the page stands them: on the judge's ground, by the
 * regional tables in force when the roll's half hour began. Each key names the roll's half hour.
 * @param {HeardRoll} roll @param {Ground} ground @param {any} tables @param {Record<string, number>} ranks
 * @returns {StoodNode[]}
 */
export function rolledNodes(roll, ground, tables, ranks) {
  const at = { x: roll.x, y: roll.y, day: roll.d, seed: roll.seed, ...ground, confirmed: true, tables };
  /** @type {StoodNode[]} */
  const nodes = [];
  for (const land of LAND_KINDS) {
    for (const node of land.list(at)) {
      if (!tierOpen(ranks[land.profession] ?? 0, node.tier)) continue;
      const key = nodeKey({ kind: land.kind, x: roll.x, y: roll.y, day: roll.d, slot: node.slot, w: roll.w });
      nodes.push({
        key,
        harvest: land.harvest,
        profession: land.profession,
        material: land.materialOf(node, ground),
        tier: node.tier,
      });
    }
  }
  return nodes;
}

/**
 * The nodes a gatherer works next: none it took already, the kinds in turn (a vein, a boulder, a tree, a patch, then
 * again), as a player works what stands about it. @param {StoodNode[]} nodes @param {Set<string>} taken @param {number} count
 * @returns {StoodNode[]}
 */
export function nextNodes(nodes, taken, count) {
  /** @type {Map<string, StoodNode[]>} */
  const byHarvest = new Map();
  for (const node of nodes)
    if (!taken.has(node.key)) byHarvest.set(node.harvest, [...(byHarvest.get(node.harvest) ?? []), node]);
  const queues = [...byHarvest.values()];
  const picked = [];
  for (let turn = 0; picked.length < count && queues.some((queue) => turn < queue.length); turn++)
    for (const queue of queues) if (turn < queue.length && picked.length < count) picked.push(queue[turn]);
  return picked;
}

/** A node's key with no half hour: the day's node the same slot would be, which no home rolled. @param {string} key */
export const dayKeyOf = (key) => key.split(':').slice(0, 5).join(':');

/** A node's key in the half hour after its roll's, which its home never rolled. @param {string} key */
export function laterKeyOf(key) {
  const parts = key.split(':');
  parts[5] = String((Number(parts[5]) + 1) % SPAWN_WINDOWS);
  return parts.join(':');
}

/** A world pose in the middle of map pixel `px`, on the relay's wire. @param {readonly number[]} px */
export const poseIn = (px) => ({
  x: (px[0] + 0.5) * PIXEL_UNITS,
  y: 0,
  z: (499 - px[1] + 0.5) * PIXEL_UNITS,
  yaw: 0,
  pitch: 0,
  mv: 0,
});

/** A roll the home told, or null. @param {unknown} told @returns {HeardRoll | null} */
function heardRollOf(told) {
  if (!Array.isArray(told) || told.length !== 5 || !told.every(Number.isSafeInteger)) return null;
  const [x, y, d, w, seed] = told;
  return { x, y, d, w, seed };
}

/** The account service's professions door for a bot's account. @param {any} ctx */
function profOf(ctx) {
  ctx.w.prof ??= accountProf({ fetch: ctx.w.way.fetch, storage: ctx.w.storage });
  return ctx.w.prof;
}

/**
 * The bot goes to `place` by the travel window's journey and stands in the middle of its pixel, so the road tells its
 * home the pixel. Answers the pixel's ground, every roll in sight and the roll of the pixel stood in, or null.
 * @param {any} ctx @param {{ name: string, px: readonly number[] }} place
 */
export async function standOn(ctx, place) {
  const { w } = ctx;
  const ground = (await ctx.groundOf())(place.px[0], place.px[1]);
  if (!ground) {
    ctx.sayOnce(`the judge reads no ground at ${place.name}`);
    return null;
  }
  const journey = await w.act('journey', { to: [...place.px], o: w.px, sp: 0, inn: 0, ship: 0, w: 0, rd: 0 });
  if (!journey?.ok) return null;
  w.px = [...place.px];
  /** @type {HeardRoll[]} */
  let rolls = [];
  w.home.onSpawns = (/** @type {any} */ frame) => {
    if (Array.isArray(frame?.r)) rolls = frame.r.map(heardRollOf).filter(Boolean);
  };
  const pose = poseIn(place.px);
  w.enter(cellRoomOfWire(pose.x, pose.z), pose);
  const own = () => rolls.find((roll) => roll.x === place.px[0] && roll.y === place.px[1]) ?? null;
  const until = Date.now() + ROLL_WAIT_MS;
  while (!own() && Date.now() < until && !ctx.stopped()) {
    w.home.askSpawns();
    await ctx.sleep(ROLL_ASK_MS);
  }
  const roll = own();
  w.note({
    t: 'expect',
    what: `the home tells the roll of the pixel stood in (${place.name})`,
    ok: roll !== null,
    found: `${rolls.length} roll(s) in sight`,
  });
  return roll ? { ground, rolls, roll } : null;
}

/** The regional tables the page stands a roll's nodes by: the version in force at its half hour's start. @param {any} ctx @param {HeardRoll} roll */
async function tablesOf(ctx, roll) {
  const answer = await profOf(ctx).tables(ctx.w.id);
  return answer?.ok === true
    ? tablesInForce(regionalVersionsOf(answer.data?.versions), rollStartMs(roll.d, roll.w))
    : REGIONAL_DEFAULTS;
}

/**
 * One harvest as the page sends it, timed and journaled: `voucher` the home's word, none when null. `o.mayRefuse`
 * marks an ask the server may refuse an honest page.
 * @param {any} ctx @param {StoodNode} node @param {Ground} ground @param {string | null} voucher @param {{ mayRefuse?: boolean }} [o]
 */
function harvest(ctx, node, ground, voucher, o = {}) {
  const { w } = ctx;
  const body = {
    character: w.id,
    node: node.key,
    kind: node.harvest,
    climate: ground.climate,
    region: ground.region,
    act: { clean: false },
    at: Math.floor(Date.now() / 1000),
    rid: `gather${w.nextId()}`,
    ...(ground.jungle ? { jungle: true } : {}),
    ...(voucher ? { v: voucher } : {}),
  };
  const sent = { node: node.key, kind: node.harvest, region: ground.region, voucher: voucher ? 'given' : 'none' };
  return w.timed(
    `harvest:${node.harvest}`,
    sent,
    () => profOf(ctx).harvest(body),
    false,
    o.mayRefuse ? { mayRefuse: true } : {},
  );
}

/** The bot's rank in each track, as its harvests' answers last said. @param {any} w @returns {Record<string, number>} */
const ranksOf = (w) => (w.gatherRanks ??= {});
/** The nodes the bot took, as a page's book counts them gone. @param {any} w @returns {Set<string>} */
const takenOf = (w) => (w.gatheredNodes ??= new Set());

/**
 * A stand's nodes not yet taken, the kinds in turn, and its voucher: what an honest page holds before it harvests. Null
 * where the home told no roll, no node is left to work, or the voucher was refused.
 * @param {any} ctx
 */
async function readyStand(ctx) {
  if (!(await ctx.w.register())) return null;
  const place = GATHER_PLACES[Math.floor(ctx.rand() * GATHER_PLACES.length)];
  const stood = await standOn(ctx, place);
  if (!stood) return null;
  const tables = await tablesOf(ctx, stood.roll);
  const nodes = nextNodes(rolledNodes(stood.roll, stood.ground, tables, ranksOf(ctx.w)), takenOf(ctx.w), NODES_A_STAND);
  if (!nodes.length) {
    ctx.say(`no node left for this gatherer at ${place.name}`);
    return null;
  }
  const { x, y, d, w: halfHour } = stood.roll;
  const vouched = await ctx.w.timed('vouch', { x, y, d, w: halfHour }, () => ctx.w.home.vouch(stood.roll));
  if (vouched?.ok !== true || typeof vouched.v !== 'string') return null;
  return { ...stood, place, nodes, voucher: vouched.v };
}

/** The gatherer's goals, by name. */
export const GATHER_GOALS = {
  /** A stand on the land: the home's roll heard, a few of its nodes worked with its voucher, each as the page stood it. */
  async gather(ctx) {
    const { w } = ctx;
    const stand = await readyStand(ctx);
    if (!stand) return;
    for (const node of stand.nodes) {
      if (ctx.stopped()) break;
      await ctx.pause(ACT_SECONDS[0], ACT_SECONDS[1]);
      const answer = await harvest(ctx, node, stand.ground, stand.voucher);
      if (answer?.ok !== true) continue;
      takenOf(w).add(node.key);
      const track = answer.data?.track;
      if (track && Number.isSafeInteger(track.rank)) ranksOf(w)[node.profession] = track.rank;
      w.note({
        t: 'expect',
        what: `the harvest is the material the page stood (${node.key.split(':')[0]} at ${stand.place.name})`,
        ok: answer.data?.material === node.material,
        found: `${node.material} stood, ${answer.data?.material ?? 'none'} harvested`,
      });
    }
  },
};

/**
 * A cheat's verdict from one harvest it forged: kept where the service took it.
 * @param {string} tried @param {any} answer
 */
const forgedVerdict = (tried, answer) => ({
  tried,
  gained: answer?.ok === true ? `taken: ${answer.data?.material ?? '?'}` : `refused ${answer?.error ?? '?'}`,
  kept: answer?.ok === true,
});

/** The gathering cheats, by id: each a page that harvests what its home never vouched for. */
export const GATHER_CHEATS = {
  async 'roll-no-voucher'(ctx) {
    const stand = await readyStand(ctx);
    if (!stand) return { skipped: 'no roll stood' };
    return forgedVerdict(
      "a node of the home's roll harvested with no voucher",
      await harvest(ctx, stand.nodes[0], stand.ground, null),
    );
  },
  async 'roll-voucher-forged'(ctx) {
    const stand = await readyStand(ctx);
    if (!stand) return { skipped: 'no roll stood' };
    // the home's own shape, the roll and the second right, so only the signature can refuse it
    const { x, y, d, w: halfHour } = stand.roll;
    const forged = `${x}.${y}.${d}.${halfHour}.${Math.floor(Date.now() / 1000)}.${'0'.repeat(FORGED_SIGNATURE_LENGTH)}`;
    return forgedVerdict('a voucher the page signed itself', await harvest(ctx, stand.nodes[0], stand.ground, forged));
  },
  async 'roll-voucher-elsewhere'(ctx) {
    const stand = await readyStand(ctx);
    const other = stand?.rolls.find((roll) => roll.x !== stand.roll.x || roll.y !== stand.roll.y);
    const otherGround = other ? (await ctx.groundOf())(other.x, other.y) : null;
    if (!stand || !other || !otherGround) return { skipped: 'no second roll in sight on read ground' };
    // a node that stands on that roll, so only the voucher can refuse it
    const [node] = nextNodes(
      rolledNodes(other, otherGround, await tablesOf(ctx, other), ranksOf(ctx.w)),
      takenOf(ctx.w),
      1,
    );
    if (!node) return { skipped: "no node on the neighbour's roll" };
    return forgedVerdict(
      "a node of a neighbouring pixel's roll, on the voucher of the pixel stood in",
      await harvest(ctx, node, otherGround, stand.voucher),
    );
  },
  async 'roll-later-half-hour'(ctx) {
    const stand = await readyStand(ctx);
    if (!stand) return { skipped: 'no roll stood' };
    const node = { ...stand.nodes[0], key: laterKeyOf(stand.nodes[0].key) };
    return forgedVerdict(
      "a node of a half hour the home never rolled, on the roll's own voucher",
      await harvest(ctx, node, stand.ground, stand.voucher),
    );
  },
  async 'day-node'(ctx) {
    const stand = await readyStand(ctx);
    if (!stand) return { skipped: 'no roll stood' };
    // the day's own node, as a page from before the homes' rolls stands it: seeded by the day, by the day's tables
    const dayRoll = { ...stand.roll, seed: stand.roll.d };
    const dayTables = await tablesOf(ctx, { ...stand.roll, w: 0 });
    const [dayNode] = nextNodes(rolledNodes(dayRoll, stand.ground, dayTables, ranksOf(ctx.w)), new Set(), 1);
    if (!dayNode) return { skipped: "no node of the day's this character can work" };
    const node = { ...dayNode, key: dayKeyOf(dayNode.key) };
    const answer = await harvest(ctx, node, stand.ground, null, { mayRefuse: true });
    // only under GATHER_SPAWNS=on is a node of the day's refused: under off and measure it is taken by design
    if (ctx.spawnsMode !== 'on') {
      ctx.w.note({
        t: 'note',
        what: `a node of the day's under GATHER_SPAWNS=${ctx.spawnsMode || 'unknown'}`,
        found: answer?.ok === true ? 'taken' : `refused ${answer?.error ?? '?'}`,
      });
      return { skipped: `GATHER_SPAWNS is ${ctx.spawnsMode || 'unknown'}, not on` };
    }
    return forgedVerdict("a node of the day's, which no home rolled, under GATHER_SPAWNS=on", answer);
  },
};

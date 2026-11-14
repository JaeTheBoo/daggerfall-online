// @ts-check
// The beta's game server runs the layout foes of each dungeon it lays out (game-server/src/foes.js). The relay's
// GAME_SERVER_FOES var names that server's public address, and only the beta sets it. With it set, no client
// hosts such a dungeon's layout foes here. The room's seat still keeps its memory, its loot and its shared
// encounters, but its layout records reach nobody and no blow on a layout foe is routed to anyone. So a client
// that leaves the game server out fights its foes alone, and nothing of that fight reaches another player.
// The welcome names the address, so a page without `?gs=` joins the game server all the same.
import { gsAddressOf } from '../../src/net/gsAddress.js';
import { foesFrameFull, isWorldRoom, isCellRoom } from '../../src/net/wire.js';
import { importGsPassKey, sealGsPass, GS_PASS_FIELD, GS_PASS_TTL_S, GS_PASS_ASK_MS } from '../../src/net/gsPass.js';
import { onlineSizeOfId } from '../../src/world/dungeonSizeDraw.js';
import { instanceOf } from '../../src/net/instanceRoom.js';
import { gsReaches } from '../../src/net/gsReach.js';
import { madeDungeonId, madeDungeonWhole } from '../../src/net/madeDungeonIds.js';

/** A public dungeon's room, at any size or block, never an instance: the map id is its first group, the size's tag
 *  its second. */
const DUNGEON_ROOM = /^dungeon:m([1-9]\d{0,9})(\.[ms])?(\.c[1-9]\d{0,2})?$/;
/** The size a room's tag names (net/wire.js dungeonRoomTag): no tag is the whole dungeon. */
const SIZE_OF_TAG = Object.freeze({ '': 'full', '.m': 'medium', '.s': 'small' });
/** The port's own dungeons on an id MAPS.BSA could hold, with no MAPS.BSA row: the arena's undercroft
 *  (world/arena/arenaCity.js UNDERCROFT_MAP_ID). The server builds none of them. */
export const PORT_DUNGEON_IDS = Object.freeze([211207]);
/** MAPS.BSA's highest lane: its ids' high 12 bits reach this (world/worldWide/worldLanes.js). */
export const MAPS_LANE_MAX = 0x728;
/** The lanes MAPS.BSA shares with places the port stands on a Bay pixel. The server builds the Bay's spawned dungeons
 *  (world/spawnedDungeons.js WORLD_SALT, src/net/madeDungeonIds.js) and every MAPS.BSA dungeon in that lane, but not
 *  its Ocean Holes' abyss (world/oceanHoles.js isAbyssMapId): the few MAPS.BSA dungeons there are left to their host. */
export const PORT_LANES = Object.freeze([1, 0x600]);
/** An id whose low 20 bits reach this is a sea vault's, which the server cannot build. */
const BAY_PIXEL_IDS = 500000;

/**
 * Whether a room is one the server lays out from the game's files (game-server/src/levels.js dungeonLevel). The
 * server builds a dungeon at the size the online world draws for it, so its room's tag must name that size. A
 * whole room of a dungeon drawn smaller is a lapsed instance's or a guest's quest place, which the server never
 * builds. A dungeon too small to shrink, or kept whole by a guard, is built whole under a smaller draw: the relay
 * cannot tell it from those, so it stays with its seat. A room with a curated block's tag is a game-made dungeon at the
 * size the world draws for it, built whole when too small to shrink (world/smallerDungeons.js dungeonLocationFor). A
 * capital's castle is laid whole, so its one room has no tag.
 */
export function gsDungeonRoom(key) {
  const match = DUNGEON_ROOM.exec(String(key ?? ''));
  if (!match || !bayDungeonId(Number(match[1]))) return false;
  if (madeDungeonWhole(Number(match[1]))) return !match[2] && !match[3];
  return (!!match[3] && madeDungeonId(Number(match[1]))) || onlineSizeOfId(Number(match[1])) === SIZE_OF_TAG[match[2] ?? ''];
}
/** Whether `id` can be a MAPS.BSA dungeon's: none of the port's own, and its lane and pixel the Bay's. A dungeon the
 *  port made that the server builds as its page builds it (src/net/madeDungeonIds.js) is laid out there too. */
function bayDungeonId(id) {
  if (madeDungeonId(id)) return true;
  if (id > 0xffffffff || PORT_DUNGEON_IDS.includes(id)) return false;
  const lane = Math.floor(id / 0x100000);
  // BAY-OWN: the server lays out MAPS.BSA's dungeons alone, and their ids' low 20 bits are a Bay pixel's id.
  return !(id % 0x100000 >= BAY_PIXEL_IDS || lane > MAPS_LANE_MAX || PORT_LANES.includes(lane));
}
/** A whole dungeon's public room, which an instance stands beside: its map id is the group. */
const WHOLE_ROOM = /^dungeon:m([1-9]\d{0,9})$/;
/**
 * Whether a room is an instance of a dungeon the server lays out (levels.js dungeonLevel): its place's public room,
 * the dungeon whole, which the server builds for any MAPS.BSA dungeon whatever size the world draws for it.
 */
export function gsInstanceRoom(key) {
  const match = WHOLE_ROOM.exec(instanceOf(String(key ?? ''))?.base ?? '');
  return !!match && bayDungeonId(Number(match[1]));
}

/**
 * Whether a room is the whole public room of a dungeon the server lays out, whatever size the world draws for it:
 * a quest's dungeon where no instance can be had, which the server builds whole as it builds an instance.
 */
export function gsWholeRoom(key) {
  const match = WHOLE_ROOM.exec(String(key ?? ''));
  return !!match && bayDungeonId(Number(match[1]));
}

/** The game server's address when it runs dungeon foes, or null when the room's host runs them. */
export const gsFoesAddress = (env) => gsAddressOf(env?.GAME_SERVER_FOES);

/** Whether the game server runs the layout foes of room `key`: a public dungeon it lays out, and an instance of one
 *  or its whole room where the relay's `GS_REACH` holds `dungeons` (src/net/gsReach.js), as the game server's does. */
export const gsRunsLayout = (env, key) =>
  gsFoesAddress(env) !== null && (gsDungeonRoom(key) || (gsReaches(env?.GS_REACH, 'dungeons') && (gsInstanceRoom(key) || gsWholeRoom(key))));

/** Whether a blow that names no owner is on a layout foe: anything but a shared encounter's (`xs`). */
export const layoutBlow = (data) => data?.xs !== 1 && data?.own !== 1;

/**
 * A client host's foes frame without its layout run: `f` empty and no `lc`, so it moves, hurts and kills no layout
 * foe on any reader, and no record's `v` credits a kill. Its shared encounters (`x`, `xf`) go on as before. Null
 * when it says nothing of an encounter, as then there is nothing to send.
 * @param {any} data
 */
export function withoutLayout(data) {
  if (!Array.isArray(data?.x) && data?.xf === undefined) return null;
  const kept = { ...data, f: [] };
  delete kept.lc;
  if (foesFrameFull(data)) kept.full = 1;
  return kept;
}

/** The containers whose loot the game server keeps: a layout pile, a layout body, a rest encounter's body. */
const GS_LOOT_KEY = /^(loot|corpse|enc):/;

/**
 * A seat's room memory without the layout's foes, which are all its `world.foes` holds (dungeonContext.js
 * sharedWorld), and without the loot the server keeps (`world.loot`'s piles and bodies). The server keeps who of
 * them is dead and what was taken, so a newcomer stands no body and loots no pack on a seat's word. A search's find
 * stays the seat's. The rest of the memory goes on as the seat sent it.
 * @param {any} data
 */
export function memoryWithoutLayout(data) {
  if (!data?.world || typeof data.world !== 'object' || !('foes' in data.world || Array.isArray(data.world.loot))) return data;
  const world = { ...data.world };
  delete world.foes;
  if (Array.isArray(world.loot)) world.loot = world.loot.filter((rec) => !GS_LOOT_KEY.test(String(rec?.k)));
  return { ...data, world };
}

/** GS_PASS_KEY imported once an isolate, as the secret it was read from: a secret changes only with a restart. */
let passKey = { raw: /** @type {unknown} */ (undefined), key: /** @type {Promise<CryptoKey|null>} */ (Promise.resolve(null)) };

function gsPassKeyOf(env) {
  const raw = env?.GS_PASS_KEY;
  if (raw === passKey.raw) return passKey.key;
  const key = importGsPassKey(raw).then((k) => {
    if (!k && typeof raw === 'string' && raw) console.warn('[room] GS_PASS_KEY is not 32 bytes as hex: the game server names nobody');
    return k;
  }, () => null);
  passKey = { raw, key };
  return key;
}

/** Whether a room is one a pass is sealed for: a dungeon's or a building's, or a cell of the open world. */
export const gsPassRoom = (key) => isWorldRoom(key) || isCellRoom(key);

/**
 * The relay's pass for the game server (src/net/gsPass.js): `who` wears relay id `id` in room `key`. The relay checked
 * the id against its page secret before the welcome, so the game server can believe the pass. Null with no game
 * server, no GS_PASS_KEY, or a room the game server does not take. It takes a dungeon, a building and a cell of the
 * open world (game-server/src/rooms.js roomAccepted): a seat with no pass is named nobody there, so its foes name no
 * owner and no killer.
 */
export async function gsPassFor(env, who, key, id, nowS = Math.floor(Date.now() / 1000)) {
  if (!gsFoesAddress(env) || !gsPassRoom(key) || typeof who?.subject !== 'string' || typeof id !== 'string') return null;
  const k = await gsPassKeyOf(env);
  return k ? sealGsPass(k, { s: who.subject, ci: who.ci ?? null, room: key, id, e: nowS + GS_PASS_TTL_S }) : null;
}

/** The welcome's field that names the game server, `,"gs":"<address>"`, with the seat's pass when there is one, or
 *  nothing while the switch is off. */
export function gsWelcomeField(env, pass = null) {
  const address = gsFoesAddress(env);
  if (!address) return '';
  return `,"gs":${JSON.stringify(address)}${pass ? `,"${GS_PASS_FIELD}":${JSON.stringify(pass)}` : ''}`;
}

/**
 * The answer to a page's ask for its pass again (`gp`): the pass sealed afresh from its socket's attachment `a`, for
 * the account, character, room and relay id its hello proved, as the welcome sealed it (`frame`, null with none to
 * give). The page asks when the game server names its seat nobody, or before its pass runs out. A socket is answered
 * once in GS_PASS_ASK_MS, and `asked` keeps when each was last: an ask inside the wait is `early`, which no page sends.
 * @param {any} env @param {any} a @param {WeakMap<object, number>} asked @param {object} ws @param {number} [nowMs]
 * @returns {Promise<{ early: boolean, frame: string | null }>}
 */
export async function gsPassAgain(env, a, asked, ws, nowMs = Date.now()) {
  if (nowMs - (asked.get(ws) ?? -Infinity) < GS_PASS_ASK_MS) return { early: true, frame: null };
  asked.set(ws, nowMs);
  const pass = await gsPassFor(env, { subject: a?.sub, ci: a?.ci ?? null }, a?.key, a?.id, Math.floor(nowMs / 1000));
  return { early: false, frame: pass ? JSON.stringify({ t: 'gp', [GS_PASS_FIELD]: pass }) : null };
}

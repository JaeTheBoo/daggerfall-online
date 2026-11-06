// @ts-check
// The beta's game server runs the layout foes of each dungeon it lays out (game-server/src/foes.js). The relay's
// GAME_SERVER_FOES var names that server's public address, and only the beta sets it. With it set, no client
// hosts such a dungeon's layout foes here. The room's seat still keeps its memory, its loot and its shared
// encounters, but its layout records reach nobody and no blow on a layout foe is routed to anyone. So a client
// that leaves the game server out fights its foes alone, and nothing of that fight reaches another player.
// The welcome names the address, so a page without `?gs=` joins the game server all the same.
import { gsAddressOf } from '../../src/net/gsAddress.js';
import { foesFrameFull } from '../../src/net/wire.js';

/** A public dungeon's room, at any size or block, never an instance: the map id is its first group. */
const DUNGEON_ROOM = /^dungeon:m([1-9]\d{0,9})(?:\.[ms])?(?:\.c[1-9]\d{0,2})?$/;
/** MAPS.BSA's highest lane: its ids' high 12 bits reach this (world/worldWide/worldLanes.js). */
export const MAPS_LANE_MAX = 0x728;
/** The lanes MAPS.BSA shares with places the port stands on a Bay pixel, which the server cannot build: the Bay's
 *  spawned dungeons (world/spawnedDungeons.js WORLD_SALT) and its Ocean Holes' abyss (world/oceanHoles.js
 *  isAbyssMapId). The few MAPS.BSA dungeons in them are left to their room's host. */
export const PORT_LANES = Object.freeze([1, 0x600]);
/** An id whose low 20 bits reach this is a sea vault's, which the server cannot build. */
const BAY_PIXEL_IDS = 500000;

/** Whether a room is one the server lays out from the game's files (game-server/src/levels.js dungeonLevel). */
export function gsDungeonRoom(key) {
  const match = DUNGEON_ROOM.exec(String(key ?? ''));
  if (!match) return false;
  const id = Number(match[1]);
  if (id > 0xffffffff) return false;
  const lane = Math.floor(id / 0x100000);
  // BAY-OWN: the server lays out MAPS.BSA's dungeons alone, and their ids' low 20 bits are a Bay pixel's id.
  return id % 0x100000 < BAY_PIXEL_IDS && lane <= MAPS_LANE_MAX && !PORT_LANES.includes(lane);
}

/** The game server's address when it runs dungeon foes, or null when the room's host runs them. */
export const gsFoesAddress = (env) => gsAddressOf(env?.GAME_SERVER_FOES);

/** Whether the game server runs the layout foes of room `key`. */
export const gsRunsLayout = (env, key) => gsDungeonRoom(key) && gsFoesAddress(env) !== null;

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

/** The welcome's field that names the game server, `,"gs":"<address>"`, or nothing while the switch is off. */
export function gsWelcomeField(env) {
  const address = gsFoesAddress(env);
  return address ? `,"gs":${JSON.stringify(address)}` : '';
}

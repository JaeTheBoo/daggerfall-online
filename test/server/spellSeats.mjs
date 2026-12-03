// Seats as the game server seats them, for the tests of spells between players and of what a page's guards keep off
// a foe's spell: a room table over the server's own levels (a dungeon, a building, a cell), each seat welcomed
// through seatPlayer on a record restored from a save, and each frame a page says read by the server's own reader.
// Not a .test.js: a helper.
import { existsSync } from 'node:fs';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatPlayer, seatFrame, seatLeave } from '../../game-server/src/seats.js';
import { loadGameFiles, createLevelSource } from '../../game-server/src/levels.js';
import { recordStats } from '../../game-server/src/character.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { armsTop } from '../../src/net/siege/siegeRef.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { legendaryById, applyRarity } from '../../src/systems/loot/lootRarity.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem } from '../../src/systems/equip.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { characterSave, CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';

export const ARENA2 = process.env.ARENA2_PATH;
export const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
export const files = skip ? null : loadGameFiles(ARENA2);
const ROOT = new URL('../../', import.meta.url);
/** A jeweller's in Daggerfall, a cell of open country, and a small cemetery. */
export const SHOP = 'interior:m56939654.65792';
export const CEMETERY = 'dungeon:m131233';
export { CELL };

/** A legendary piece of `id`, identified, as a page's pack holds one. */
function legendary(id) {
  const rec = legendaryById(id);
  const t = rec.templates[0];
  const base = rec.group === 'Weapons' ? createWeapon(t, 3, () => 0.5) : mintCondition({ group: rec.group, templateIndex: t, name: 'X', flags: 0 });
  let seed = 1;
  const rolls = () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);
  return Object.assign(applyRarity(base, 'legendary', rolls, [rec]), { isIdentified: true });
}

/**
 * A room of the server's, by its key, with the settings the beta runs: movement corrected, health enforced, a foe's
 * spell landed by the server. `enter` seats a character; `step` moves the room's clock and steps it. `realm` makes
 * its table keep each realm character's carries between seats, as the server's does. `beside` is a room already
 * open, whose table, clock and log this one shares: a character may then leave one and sit in the other.
 */
export async function openRoom(roomKey, { foeSpells = 'server', realm = false, beside = null } = {}) {
  const lines = beside?.lines ?? [];
  const log = (line) => lines.push(String(line));
  const clock = beside?.clock ?? { now: 100_000 };
  const rooms = beside?.rooms ?? new RoomTable({ placeOf: createLevelSource(ARENA2, ROOT, { reach: 'all', loaded: files }), log, ...(realm ? { onEvent: () => {} } : {}) });
  const seats = [];
  let n = 0;

  /** Where a seat may stand, `k` metres along from the room's first place: a cell's ground, or a floor of the walls. */
  const spot = (k = 0) => {
    const level = rooms.get(roomKey)?.level;
    if (level?.field) return [CELL_HOME[0] + k, 0, CELL_HOME[2]];
    const start = level?.dungeon?.startMarker;
    if (start) return floorLanding(level.collider, [start.x + k, start.y + 0.4, start.z]) ?? [start.x, start.y, start.z];
    const box = level.collider.bounds();
    for (let dx = 0; dx <= 6; dx += 0.25) {
      for (const s of [1, -1]) {
        const at = floorLanding(level.collider, [(box.min[0] + box.max[0]) / 2 + s * dx + k, box.max[1], (box.min[2] + box.max[2]) / 2]);
        if (at) return [at[0], at[1], at[2]];
      }
    }
    throw new Error(`no floor in ${roomKey}`);
  };

  return {
    rooms, clock, lines, seats, spot,
    get room() {
      return rooms.get(roomKey);
    },
    get foes() {
      return rooms.get(roomKey)?.foes ?? null;
    },

    /**
     * A character of `character` (playStage.mjs characterSave) seated under the relay id `rid`, or under none. Its
     * save may be changed first by `edit`, and it wears the legendary pieces `gear` names. Answers the server's
     * seat, the page's own copy of the sheet, every frame the seat was sent, and `say`, which hands the server a
     * frame as a socket does. `as` is the same character's seat in a room it left: its save, its token's names and
     * its page's sheet come with it.
     */
    async enter(name, { rid = `mate${String(n + 1).padStart(4, '0')}`, character = {}, edit = null, gear = [], as = null } = {}) {
      const k = ++n;
      let save = as?.save ?? (await characterSave(ARENA2, { name, ...character }));
      if (edit && !as) {
        const snap = JSON.parse(save);
        edit(snap);
        save = JSON.stringify(snap);
      }
      if (gear.length && !as) {
        // worn on the character its save restores, and saved again as a page saves it
        const worn = (await recordStats(save, { arena2: ARENA2 })).sheet;
        for (const id of gear) {
          const piece = legendary(id);
          worn.items.push(piece);
          equipItem(worn, piece);
        }
        save = JSON.stringify(snapshotPlayer(worn, { classicMinutes: worn.classicMinutes }));
      }
      const record = await recordStats(save, { arena2: ARENA2 });
      // the page restores the same save into a sheet of its own: its player's, and no record a server rolls from
      const page = as?.page ?? (await recordStats(save, { arena2: ARENA2 })).sheet;
      Object.assign(page, { peer: false, isPlayer: true, servedPlayer: false });
      const heard = [];
      const closed = [];
      const conn = { send: (f) => heard.push(JSON.parse(JSON.stringify(f))), close: (code, why) => closed.push([code, why]), open: () => true };
      const who = as?.who ?? { s: `acct-spell-${k}`, n: name, k: 'linked', rc: 1, ci: `r${String(k).padStart(20, '0')}`, cl: character.level ?? 10, wa: [armsTop(WEAPONS.Longsword, 2), 0] };
      const seat = seatPlayer({ rooms, conn, roomKey, who, hello: { tok: 't', vt: 1, ...(rid ? { id: rid } : {}) }, seatOf: async () => ({ record, hidden: null }), log, clock: () => clock.now, enforce: true, foes: true, vitals: 'enforce', foeSpells, heldSwings: 'server' });
      await seat.welcomed;
      await rooms.get(roomKey).foes.ready;
      const mine = { name, rid, seat, page, heard, closed, who, save, say: (frame) => seatFrame(rooms, seat, JSON.stringify(frame)) };
      /** The page says where its body stands, as a placed body does, and the room steps it. */
      mine.stand = (p) => {
        mine.at = [...p];
        mine.say({ t: 'in', f: [], p, w: null, free: false, anchor: true, a: 0 });
      };
      seats.push(mine);
      return mine;
    },

    step(ms = 50) {
      clock.now += ms;
      rooms.get(roomKey).step(clock.now);
    },

    /** The character's socket closes: its seat leaves the room, as a page that walks out of it does. */
    leave(mine) {
      if (!mine.seat.left) seatLeave(rooms, mine.seat, clock.now, () => {});
    },

    close() {
      for (const s of seats) if (!s.seat.left) seatLeave(rooms, s.seat, clock.now, () => {});
    },
  };
}

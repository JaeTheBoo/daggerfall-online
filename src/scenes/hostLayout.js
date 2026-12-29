// @ts-check
// Two layouts of one dungeon room. The room's foes are known by their place in the layout, which every client builds
// alike, and its full foes frame says how many it has. A client whose packs differ in size follows the room
// (dungeonPacks.js). One on another build, or with a mod or setting that stands foes differently, has another layout:
// its foes past the room's count go, and each foe of the room past its own run stands as a puppet of the room, struck
// by the room's number (`_surI`). Those are the room's host's, so they go with its seat.
import { CELL_FRAME_RECORDS_MAX, validFoeRecord } from '../net/wire.js';
import { createPackFollower } from './dungeonPacks.js';

/** A place past this is no layout's. */
const LAYOUT_INDEX_MAX = 4096;

/**
 * @typedef {object} LayoutHost
 * @property {any[]} foes the dungeon's foes, the layout's first
 * @property {number} layoutRun how many of them are the layout's
 * @property {boolean} authority whether this client runs the room
 * @property {import('./dungeonPacks.js').DungeonPacks} packs its packs
 * @property {(record: any, fallbackFlat: boolean, options?: any) => Promise<any>} buildFoeAt
 * @property {(foe: any, record: any) => void} applyFoeRecord
 * @property {(type: number) => boolean} canStandFoe
 * @property {(foe: any) => void} freeCorpse
 * @property {(foe: any) => void} dropCandidate
 * @property {(batch: any) => void} destroyBatch
 * @property {() => boolean} dead whether the dungeon is gone
 * @property {() => void} sayMismatch tells the player the layouts differ
 */

/** @param {LayoutHost} host */
export function createHostLayout(host) {
  /** The room's number -> its puppet here. @type {Map<number, any>} */
  const surplus = new Map();
  /** The room's number -> the newest record while its puppet builds. @type {Map<number, any>} */
  const surplusPending = new Map();
  /** My layout's foes from this place on are hidden: the room has none of them. */
  let hiddenFrom = Infinity;
  let mismatchSaid = false;
  const packs = createPackFollower(host.packs, host, (foe) => dropSurplus(null, foe));

  /** Said to the player once a dungeon: the room still plays as its host has it. */
  function sayMismatch() {
    if (mismatchSaid) return;
    mismatchSaid = true;
    host.sayMismatch();
  }

  /** Takes a foe's sprite and body away, and it stands dead to everything that still holds it. @param {any} foe */
  function takeAway(foe) {
    if (foe.batch) {
      host.destroyBatch(foe.batch);
      foe.batch = null;
    }
    host.freeCorpse(foe);
    foe.dead = true;
    foe._gone = true;
    host.dropCandidate(foe);
  }

  /** The room's layout has `count` foes: my packs follow it, and where they cannot my foes past it go.
   *  @param {number} count */
  function followHostLayout(count) {
    if (packs.follow(count)) return;
    if (count >= host.layoutRun || count >= hiddenFrom) return;
    for (const foe of host.foes.slice(count, Math.min(hiddenFrom, host.layoutRun))) {
      if (!foe || foe.dead) continue;
      takeAway(foe);
      foe._absentHere = true;
    }
    hiddenFrom = count;
    sayMismatch();
    console.warn(
      `[online] this dungeon's host builds ${count} foes, this client ${host.layoutRun} - the ${host.layoutRun - count} past the host's are not the room's and are hidden (a different game build or foe setting?)`,
    );
  }

  /** Takes a puppet of the room out of the dungeon. @param {number | null} index @param {any} foe */
  function dropSurplus(index, foe) {
    if (index != null) surplus.delete(index);
    if (!foe) return;
    takeAway(foe);
    const at = host.foes.indexOf(foe);
    if (at >= host.layoutRun) host.foes.splice(at, 1);
  }

  /** A room's foe stands here as its puppet once it is built, at the newest record.
   *  @param {number} index @param {any} first the record it was asked by */
  async function standSurplus(index, first) {
    const at = { x: first.f[0], y: first.f[1], z: first.f[2] };
    const record = { mobileType: first.t, gender: first.x === 1 ? 'female' : 'male', ...at, spawnDistanceType: 0 };
    const foe = await host.buildFoeAt(record, false, { puppet: true, feetGiven: true });
    const newest = surplusPending.get(index) ?? first;
    surplusPending.delete(index);
    if (!foe) return;
    if (host.dead() || host.authority || surplus.has(index)) {
      dropSurplus(null, foe);
      return;
    }
    foe._surI = index;
    surplus.set(index, foe);
    host.applyFoeRecord(foe, newest);
  }

  /** One record of a foe past my own layout. @param {number} index @param {any} raw */
  function surplusRecord(index, raw) {
    // a companion of mine that is still to come takes the room's word from the next frame that lists it
    if (packs.comes(index)) return;
    const record = validFoeRecord(raw);
    if (!record || index < 0 || index > LAYOUT_INDEX_MAX) return;
    const foe = surplus.get(index);
    if (foe) {
      if (record.t == null || record.t === foe.mobileType) {
        host.applyFoeRecord(foe, record);
        return;
      }
      dropSurplus(index, foe);
    }
    if (surplusPending.has(index)) {
      surplusPending.set(index, record);
      return;
    }
    if (record.d === 1 || record.t == null || !Array.isArray(record.f) || !host.canStandFoe(record.t)) return;
    // no more puppets than a frame has records, whatever a forged stream lists
    if (surplus.size + surplusPending.size >= CELL_FRAME_RECORDS_MAX) return;
    surplusPending.set(index, record);
    sayMismatch();
    standSurplus(index, record).catch((e) => {
      surplusPending.delete(index);
      console.error('[online] a host foe past this layout could not stand here:', e);
    });
  }

  /** Every puppet of the room's layout goes: its host left the seat, or the seat is mine. */
  function clearSurplus() {
    for (const [index, foe] of [...surplus]) dropSurplus(index, foe);
    surplusPending.clear();
  }

  /** A save's dungeon stands the companions it was saved with; one that names no count is from before packs grew.
   *  @param {unknown} count */
  function followSave(count) {
    packs.follow(typeof count === 'number' ? count : packs.ownRun());
  }

  return { followHostLayout, followSave, surplusRecord, dropSurplus, clearSurplus, surplus, surplusPending };
}

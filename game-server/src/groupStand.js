// The group a dungeon's room stands for (src/systems/party/groupStand.js). A room that is a player's own copy of a
// dungeon counts the members of one party standing in it, on the relay's word of who shares a party (seatKin.js). The
// largest count of the day is the room's, and each of them carries it (seatEvents.js), so the dungeon is as hard when
// one comes back alone. A room all players share stands for nobody's group: whoever fights a foe weighs it.
import { instanceOf, instancePlaceOf, CASTLE_MAP_IDS } from '../../src/net/instanceRoom.js';
import { keepGroupSize, keptGroupSize, standForGroup } from '../../src/systems/party/groupStand.js';
import { partySizeOf } from '../../src/systems/party/partyScale.js';
import { isStaffBoss } from '../../src/systems/eliteFoes.js';
import { noteGroupRaised } from './balanceLog.js';

/** The crowns' castles, each a guild's own: its members come and go, and one's party makes it no harder for the rest. */
const CASTLES = new Set(CASTLE_MAP_IDS.map((mapId) => `dungeon:m${mapId}`));

/** The dungeon a room's sizes are kept by, whatever its layout, or null for a room that stands for nobody's group. */
function placeOfRoom(/** @type {any} */ level) {
  if (!level.dungeon?.blocks?.length) return null;
  const place = instancePlaceOf(instanceOf(level.roomKey)?.base);
  return place === null || CASTLES.has(place) ? null : place;
}

/** Whether a foe stands for the group: not one whose record names its level, an ally, or a staff event's mini boss. */
const takesGroup = (/** @type {any} */ entity, /** @type {any} */ record) =>
  record?.level == null && !record?.ally && !record?.allied && entity.team !== 'PlayerAlly' && !isStaffBoss(entity);

/** How many others of `players`, the room's seats by account, share the seat's party. */
const partymatesOf = (/** @type {any} */ seat, /** @type {Map<string, any>} */ players) =>
  [...(seat.events?.kin ?? [])].filter((account) => account !== seat.account && players.has(account)).length;

/** The group a room's foes stand for. */
export class RoomGroup {
  /** @param {any} room the room's foes (foes.js RoomFoes) */
  constructor(room) {
    this.room = room;
    this.place = placeOfRoom(room.level);
    this.size = 1;
  }

  /** A seat comes in: the room stands for no smaller a group than the seat's character met here today. @param {any} seat */
  join(seat) {
    if (this.place) this.raise(keptGroupSize(seat?.events?.carry?.groups, this.place, this.room.rosterDay));
  }

  /** The room's seats read again, once a second: a member who came in raises it, and each carries what it stands at. */
  read(/** @type {Map<string, any>} */ players) {
    if (!this.place) return;
    const grouped = [...players.values()].filter((seat) => partymatesOf(seat, players) > 0);
    this.raise(1 + Math.max(0, ...grouped.map((seat) => partymatesOf(seat, players))));
    if (this.size === 1) return;
    this.wearAll();
    for (const { events } of grouped) {
      if (events.carry && keptGroupSize(events.carry.groups, this.place, this.room.rosterDay) !== this.size)
        events.carry.groups = keepGroupSize(events.carry.groups, this.place, this.room.rosterDay, this.size);
    }
  }

  /** The room stands for a group of `size` from now, where it stood for a smaller one. @param {number} size */
  raise(size) {
    if (partySizeOf(size) <= this.size) return;
    this.size = partySizeOf(size);
    this.wearAll();
    // the next frame is a full one, so each page hears the size (words, below)
    this.room.owed = true;
    noteGroupRaised(this.room, this.size);
  }

  /** A foe as it is built, of `record`, stands for the room's group. @param {any} entity @param {any} record */
  wear(entity, record) {
    return this.size > 1 && takesGroup(entity, record) && standForGroup(entity, this.size);
  }

  /** Every foe that stands, the layout's and those asked for; one built while the group grew is raised here. */
  wearAll() {
    for (const foe of [...this.room.foes, ...this.room.rest.byId.values()]) {
      if (this.wear(foe.entity, foe.src ?? foe.rec)) foe.maxSent = false;
    }
  }

  /** What a full foes frame says of the room: the level its foes stand at (`lv`), and its group past one (`gz`). */
  words() {
    if (!this.room.level.dungeon?.blocks?.length) return {};
    return { lv: this.room.playerLevel, ...(this.size > 1 ? { gz: this.size } : {}) };
  }
}

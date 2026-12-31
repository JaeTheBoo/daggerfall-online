// The rooms one game server process holds. A room is made on its first join and dropped
// EMPTY_KEEP_MS after its last player leaves, so a quick rejoin finds it as it was. A dungeon's
// drop keeps its dead and its loot (roomKeep.js), and its next build takes them back.
import { isWorldRoom, isCellRoom } from '../../src/net/wire.js';
import { gsReaches } from '../../src/net/gsReach.js';
import { KeptRooms, keepRoom } from './roomKeep.js';
import { SIM_TICK_MS } from '../../src/sim/index.js';
import { tickTactics } from '../../src/ai/tacticsClock.js';
import { tickBossClock } from '../../src/systems/bossTraits.js';
import { foeFrameDt } from '../../src/characters/enemy/enemyMotor.js';
import { sendUses, seatLeft, USES_SEND_MS } from './seatEvents.js';
import { mentorSeats } from './seatKin.js';
import { relocked } from './seatPicks.js';
import { tellError } from './measure.js';

export const EMPTY_KEEP_MS = 60_000;
/** The close code an older seat gets when its account joins the room again. */
export const CLOSE_REPLACED = 4100;
/** The least time between two log lines for one room whose step throws: it throws each tick, and the log is shared. */
export const ROOM_FAULT_LOG_MS = 10_000;
/**
 * A room whose step throws this many ticks in a row, a second's worth, is let go: its seats are closed with
 * CLOSE_ROOM_FAILED, the standard "service restart", which their pages retry, and the next join builds it anew.
 */
export const ROOM_THROWS_MAX = 20;
export const CLOSE_ROOM_FAILED = 1012;

/** Dungeons and interiors, and the open world's cells where the server's reach holds all (src/net/gsReach.js). */
export const roomAccepted = (key, reach = 'bay') => isWorldRoom(key) || (isCellRoom(key) && gsReaches(reach, 'all'));

/**
 * One seat a realm character on the whole server, whatever room or worker holds it: the main thread keeps each
 * character's socket and its seat's leave, and a hello for a character that holds a seat makes that seat leave at once
 * and closes its socket. A client that never answers the close would otherwise keep its seat playing until ws gives
 * up on it, and two seats would count the one character's uses twice.
 */
export class CharacterSeats {
  constructor() {
    /** @type {Map<string, { ws: { close: (code: number, why: string) => void }, leave: () => void, reread: ((nonce: string) => void) | null, pupilLost: (() => void) | null, word?: ((word: any) => void) | null }>} */
    this.held = new Map();
  }

  /**
   * Socket `ws` takes character `ci`'s seat, which `leave` gives up, `reread` reads its record again and `pupilLost`
   * tells its home's pupil state lost, and `word` hands the server's word to (seatWords.js); the seat that held it
   * leaves, and its socket is closed.
   */
  take(ci, ws, leave, reread = null, pupilLost = null, word = null) {
    const older = this.held.get(ci);
    this.held.set(ci, { ws, leave, reread, pupilLost, word });
    if (!older || older.ws === ws) return;
    older.leave();
    older.ws.close(CLOSE_REPLACED, 'seated elsewhere');
  }

  /** Character `ci`'s home asks its seat of nonce `nonce` to read its record again (seatReread.js). */
  reread(ci, nonce) {
    this.held.get(ci)?.reread?.(nonce);
  }

  /** Character `ci`'s home holds no pupil state, so its seat has the relay tell it again (seatKin.js pupilLost). */
  pupilLost(ci) {
    this.held.get(ci)?.pupilLost?.();
  }

  /** The server's word for character `ci`'s live seat (seatWords.js). Answers whether a seat holds it to hear it. */
  word(ci, word) {
    const held = this.held.get(ci)?.word;
    if (!held) return false;
    held(word);
    return true;
  }

  /** Socket `ws` closed: its character's seat is free, unless a newer socket holds it. */
  drop(ci, ws) {
    if (this.held.get(ci)?.ws === ws) this.held.delete(ci);
  }
}

export class Room {
  /** @param {string} key @param {any} level the room's walls and water (levels.js), a promise of them, or null when the server has none for it */
  constructor(key, level = null) {
    this.key = key;
    this.tick = 0;
    this.level = null;
    /** Settles once the level is built; a build that fails leaves the room without one. */
    this.ready = Promise.resolve(level).then(
      (built) => {
        this.level = built ?? null;
        // Only the room's own relock lets a lock count again (seatPicks.js).
        if (this.level?.actions) this.level.actions.onRelock = (o) => relocked(this, o.key);
      },
      () => {},
    );
    /** @type {Map<string, { account: string, name: string, send: (m: object) => void, close: (code: number, why: string) => void, shadow?: { step: (nowMs: number) => void, queue?: any[] }, feel?: import('./seatFeel.js').SeatFeel | null, events?: any }>} */
    this.players = new Map();
    this.emptySince = null;
    /** The room's foes, when the server runs them (foes.js); null when the clients do. */
    this.foes = null;
    /** What the room kept at its last drop, for its foes to take back (roomKeep.js). */
    this.kept = null;
    /** When the seats' mentor levels were last read (seatKin.js mentorSeats), and the relay it asks of their parties. */
    this.mentoredMs = -Infinity;
    this.kin = null;
    /** The relay's word of the level a party's packs grow by (packLead.js), or null. @type {import('./packLead.js').LeadAsker | null} */
    this.askLead = null;
    /** Each character's picks in the room's life (seatPicks.js), by its account and realm character. */
    this.picks = new Map();
    /** Its table's memory on disk (roomMemory.js), told which containers changed each tick. @type {any} */
    this.memory = null;
  }

  /** Each player's movement first, then the foes, then the doors and platforms: the client's frame runs in that order.
   *  The skill uses each seat made go to its home last (seatEvents.js). */
  step(nowMs) {
    this.tick++;
    for (const player of this.players.values()) {
      player.feel?.queued(player.shadow?.queue, nowMs);
      player.shadow?.step(nowMs);
    }
    if (this.foes) this.stepFoes(nowMs);
    this.level?.actions?.update(SIM_TICK_MS / 1000);
    if (nowMs - this.mentoredMs >= USES_SEND_MS) {
      this.mentoredMs = nowMs;
      mentorSeats(this.players, this.kin, nowMs);
      this.foes?.group?.read(this.players);
    }
    for (const player of this.players.values()) if (player.events) sendUses(player, nowMs);
  }

  /** A foes frame to every welcomed seat, each as the room's foes give it to that seat (foes.js seatFrame): in a
   *  room with no walls a seat hears the held foes about it, and nothing when there are none. */
  _tellFoes(data) {
    const mine = typeof this.foes.seatFrame === 'function' ? (seat) => this.foes.seatFrame(data, seat) : () => data;
    for (const player of this.players.values()) {
      const frame = player.shadow ? mine(player) : null;
      if (frame) player.send({ t: 'foes', data: frame });
    }
  }

  /** A seat's frame was read: the foes its blow changed are told to every welcomed seat now (foes.js struck). */
  answer() {
    const data = this.foes?.struck?.();
    if (!data) return;
    this._tellFoes(data);
  }

  /** The foes step, and what changed of them and of the loot goes to every seat that has been welcomed. */
  stepFoes(nowMs) {
    this.foes.step(nowMs, this.players);
    // the containers whose word changed, for the room's memory to write, before the flush clears them (roomMemory.js)
    this.memory?.saw(this.foes);
    this.foes.loot?.flush(this.players);
    const data = this.foes.due(nowMs);
    if (!data) return;
    this._tellFoes(data);
  }
}

export class RoomTable {
  /**
   * @param {{ placeOf?: (key: string) => any, log?: (line: string) => void, onGrant?: ((grant: object) => void) | null, onEvent?: ((ev: object) => void) | null, onKeep?: ((key: string, kept: any) => void) | null, emptyKeepMs?: number, kept?: KeptRooms, kin?: ((asks: any[]) => Promise<any>) | null, askLead?: import('./packLead.js').LeadAsker | null }} [opts]
   * where a new room's level comes from, the log, what each take the rooms' loot grants is handed to (grantFeed.js),
   * what each event a seat's character makes is handed to (seatEvents.js, for homeFeed.js), what each dropped room's
   * keep is handed to (a worker's main thread), how long an empty room stands, the keeps this table holds, and the
   * relay's askers of the seats' parties (seatKin.js) and of the level a party's packs grow by (packLead.js).
   */
  constructor({ placeOf = () => null, log = console.log, onGrant = null, onEvent = null, onKeep = null, emptyKeepMs = EMPTY_KEEP_MS, kept = new KeptRooms(), kin = null, askLead = null, memory = /** @type {import('./roomMemory.js').RoomMemory | null} */ (null), meter = /** @type {{ timed: (room: Room, nowMs: number) => void } | null} */ (null) } = {}) {
    /** @type {Map<string, Room>} */
    this.rooms = new Map();
    this.placeOf = placeOf;
    this.log = log;
    this.lastMs = null;
    /** Per room whose step threw: when it last said so, and the throws since. */
    this.faults = new Map();
    /** Called once a granted take, never awaited; nothing when no feed records them. */
    this.onGrant = onGrant ?? (() => {});
    /** Called once an event, never awaited; null when no feed takes them, and then no seat counts any. */
    this.onEvent = onEvent;
    this.onKeep = onKeep;
    this.emptyKeepMs = emptyKeepMs;
    this.kept = kept;
    this.kin = kin;
    this.askLead = askLead;
    /** Each realm character's carries on this table (seatEvents.js openSeatEvents), so a seat that joins again goes on. */
    this.carries = new Map();
    /** What the table's rooms keep on disk (roomMemory.js), or null where nothing is kept past the process. */
    this.memory = memory;
    /** What times each room's step for the staff's measure (roomMeter.js), or null: then no step reads a clock. */
    this.meter = meter;
  }

  /** A keep from elsewhere (the main thread's, for a room this worker builds): held unless the room stands. */
  offer(key, kept) {
    // a keep older than the one held (the room's memory read it from disk when the worker started again) is not taken
    if (kept && this.kept.rooms.get(key)?.w > kept.w) return;
    if (!this.rooms.has(key)) this.kept.put(key, kept);
  }

  get size() {
    return this.rooms.size;
  }

  get(key) {
    return this.rooms.get(key) ?? null;
  }

  /** Seats a player, closing any older seat of the same account in the room. */
  join(key, player) {
    let room = this.rooms.get(key);
    if (!room) {
      room = new Room(key, this.placeOf(key));
      room.kept = this.kept.get(key);
      room.kin = this.kin;
      room.askLead = this.askLead;
      room.memory = this.memory;
      this.rooms.set(key, room);
    }
    room.players.get(player.account)?.close(CLOSE_REPLACED, 'joined again elsewhere');
    room.players.set(player.account, player);
    room.emptySince = null;
    return room;
  }

  leave(key, player, nowMs) {
    const room = this.rooms.get(key);
    if (!room || room.players.get(player.account) !== player) return;
    room.players.delete(player.account);
    if (room.players.size === 0) room.emptySince = nowMs;
  }

  step(nowMs) {
    // The foes' brain reads one clock for the whole thread, and this table is the thread's: it ticks the clock once a
    // tick, by the tick's own step capped as a foe's step is. Without it a foe's brain never leaves its first swing.
    tickTactics(this.lastMs == null ? SIM_TICK_MS / 1000 : foeFrameDt(Math.max(0, nowMs - this.lastMs) / 1000));
    // So does the boss traits' clock, which a ward's regrowth and a wrath run on.
    tickBossClock(nowMs);
    this.lastMs = nowMs;
    for (const [key, room] of this.rooms) {
      // A drop reads the room's foes to keep them, so a throw there is the room's own, as one in its step is.
      try {
        if (room.emptySince !== null && nowMs - room.emptySince >= this.emptyKeepMs) this.drop(key, room);
        else if (this.meter) this.meter.timed(room, nowMs);
        else room.step(nowMs);
        // a step that went through ends a run of throws
        const fault = this.faults.get(key);
        if (fault) fault.run = 0;
      } catch (e) {
        this._fault(key, e, nowMs);
      }
    }
    // what changed in the rooms goes to their memory on disk, once a while (roomMemory.js)
    this.memory?.tick(nowMs, this);
  }

  /** A room's step threw: the thread's other rooms step on, and the log hears of it once a while. */
  _fault(key, e, nowMs) {
    const fault = this.faults.get(key) ?? { at: -Infinity, n: 0 };
    // A room its drop let go keeps no count, so the table holds faults only for the rooms it holds.
    if (this.rooms.has(key)) this.faults.set(key, fault);
    fault.n++;
    fault.run = (fault.run ?? 0) + 1;
    tellError('room-step', e, key);
    const room = this.rooms.get(key);
    if (room && fault.run >= ROOM_THROWS_MAX) return this._fail(key, room, e, nowMs);
    if (nowMs - fault.at < ROOM_FAULT_LOG_MS) return;
    const where = String(e?.stack ?? e).split('\n').slice(0, 3).join(' | ');
    this.log(`room: ${key} threw in its step (${fault.n} since it last said): ${where}`);
    fault.at = nowMs;
    fault.n = 0;
  }

  /**
   * A room whose step threw ROOM_THROWS_MAX ticks running. Each seat's last uses and its leave go to its home now, as
   * its leave would send them, and its socket is closed. The room is dropped, keeping what a drop keeps, so its dead
   * stay dead and its loot taken; the next join builds it anew from its level.
   */
  _fail(key, room, e, nowMs) {
    const where = String(e?.stack ?? e).split('\n').slice(0, 3).join(' | ');
    this.log(`room: ${key} threw in its step ${ROOM_THROWS_MAX} ticks running: its ${room.players.size} seats closed, the room let go: ${where}`);
    for (const seat of room.players.values()) {
      try {
        sendUses(seat, nowMs, true);
        seatLeft(seat);
      } catch {
        // what the seat owed its home is lost with the room, never the other seats' closes
      }
      seat.left = true;
      seat.close(CLOSE_ROOM_FAILED, 'room failed');
    }
    room.players.clear();
    this.drop(key, room);
  }

  /**
   * A room let go: a dungeon's dead and loot are kept, here and with whoever `onKeep` hands them to. A keep that throws
   * keeps nothing, so the room's next build stands fresh; the keep it was built from goes too, here and there, since its
   * pieces taken since would come back.
   */
  drop(key, room) {
    this.rooms.delete(key);
    this.faults.delete(key);
    let kept = null;
    try {
      kept = keepRoom(room.foes);
    } catch (e) {
      this.kept.put(key, null);
      this.onKeep?.(key, null);
      this.memory?.dropped(key, null);
      this.log(`room: ${key} kept nothing, its drop threw: ${String(e?.stack ?? e).split('\n').slice(0, 3).join(' | ')}`);
      return;
    }
    if (!kept) return;
    this.kept.put(key, kept);
    this.onKeep?.(key, kept);
    this.memory?.dropped(key, kept);
  }
}

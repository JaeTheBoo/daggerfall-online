// The rooms one game server process holds. A room is made on its first join and dropped
// EMPTY_KEEP_MS after its last player leaves, so a quick rejoin finds it as it was.
import { isWorldRoom } from '../../src/net/wire.js';
import { SIM_TICK_MS } from '../../src/sim/index.js';
import { tickTactics } from '../../src/ai/tacticsClock.js';
import { foeFrameDt } from '../../src/characters/enemy/enemyMotor.js';

export const EMPTY_KEEP_MS = 60_000;
/** The close code an older seat gets when its account joins the room again. */
export const CLOSE_REPLACED = 4100;
/** The least time between two log lines for one room whose step throws: it throws each tick, and the log is shared. */
export const ROOM_FAULT_LOG_MS = 10_000;

/** Dungeons and interiors only, for now; the open world's cells come later. */
export const roomAccepted = (key) => isWorldRoom(key);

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
      },
      () => {},
    );
    /** @type {Map<string, { account: string, name: string, send: (m: object) => void, close: (code: number, why: string) => void, shadow?: { step: (nowMs: number) => void } }>} */
    this.players = new Map();
    this.emptySince = null;
    /** The room's foes, when the server runs them (foes.js); null when the clients do. */
    this.foes = null;
  }

  /** Each player's movement first, then the foes, then the doors and platforms: the client's frame runs in that order. */
  step(nowMs) {
    this.tick++;
    for (const player of this.players.values()) player.shadow?.step(nowMs);
    if (this.foes) this.stepFoes(nowMs);
    this.level?.actions?.update(SIM_TICK_MS / 1000);
  }

  /** The foes step, and what changed goes to every seat that has been welcomed. */
  stepFoes(nowMs) {
    this.foes.step(nowMs, this.players);
    const data = this.foes.due(nowMs);
    if (!data) return;
    for (const player of this.players.values()) if (player.shadow) player.send({ t: 'foes', data });
  }
}

export class RoomTable {
  /** @param {{ placeOf?: (key: string) => any, log?: (line: string) => void }} [opts] a new room's level, and the log */
  constructor({ placeOf = () => null, log = console.log } = {}) {
    /** @type {Map<string, Room>} */
    this.rooms = new Map();
    this.placeOf = placeOf;
    this.log = log;
    this.lastMs = null;
    /** Per room whose step threw: when it last said so, and the throws since. */
    this.faults = new Map();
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
    this.lastMs = nowMs;
    for (const [key, room] of this.rooms) {
      if (room.emptySince !== null && nowMs - room.emptySince >= EMPTY_KEEP_MS) {
        this.rooms.delete(key);
        this.faults.delete(key);
        continue;
      }
      try {
        room.step(nowMs);
      } catch (e) {
        this._fault(key, e, nowMs);
      }
    }
  }

  /** A room's step threw: the thread's other rooms step on, and the log hears of it once a while. */
  _fault(key, e, nowMs) {
    const fault = this.faults.get(key) ?? { at: -Infinity, n: 0 };
    this.faults.set(key, fault);
    fault.n++;
    if (nowMs - fault.at < ROOM_FAULT_LOG_MS) return;
    const where = String(e?.stack ?? e).split('\n').slice(0, 3).join(' | ');
    this.log(`room: ${key} threw in its step (${fault.n} since it last said): ${where}`);
    fault.at = nowMs;
    fault.n = 0;
  }
}

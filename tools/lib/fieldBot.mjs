// A fleet bot's body in a cell of the open world on the game server. Under the server's widest reach a page seats
// its player in the cell it stands in, so a fleet that leaves its town and country bots off the game server leaves out
// most of what the server does. The body is the client's own PlayerMotor on flat ground, its every update sent by the
// client's own shadow host (src/scenes/gsShadowHost.js) in the cell's frame, the world's metres. A cell has no walls
// on the server, which takes such a body where its page says, so flat ground stands in for the terrain.
import { PlayerMotor } from '../../src/player/motor.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { cellRoomOfWire, PIXEL_UNITS, WORLD_CELL } from '../../src/net/wire.js';
import { Walker } from './fleetBot.mjs';

/** The map's units in a metre: a page tells the server a cell's point in metres (gsShadowHost.js worldMetres). */
export const UNITS_PER_M = 40;
/** How far a bot's ground reaches round where it started, in metres: past any walk a run asks of it. */
export const FIELD_GROUND_M = 20_000;
/** How a field bot walks: the leash round its home, and how far past a cell's edge a runner goes before it turns. */
export const FIELD = Object.freeze({ leashM: 60, pastEdgeM: 25 });

/** Flat ground `FIELD_GROUND_M` round the origin, at height 0. */
export function flatGround(reach = FIELD_GROUND_M) {
  const r = reach;
  return colliderOfPlace({
    v: 1,
    room: 'dungeon:m1',
    buckets: [{ key: 'ground', tris: [-r, 0, -r, r, 0, -r, r, 0, r, -r, 0, -r, r, 0, r, -r, 0, r] }],
  });
}

/** A map pixel's middle in the world's metres, x east and z north, as the relay's poses count them. */
export const metresOfPixel = (px, py) => [
  ((px + 0.5) * PIXEL_UNITS) / UNITS_PER_M,
  0,
  ((499 - py + 0.5) * PIXEL_UNITS) / UNITS_PER_M,
];

/** The map pixel a point told in the map's units stands in, as the relay counts pixels (wire.js cellRoomOfWire). */
export const pixelOfWire = (w) => ({ px: Math.floor(w[0] / PIXEL_UNITS), py: 499 - Math.floor(w[2] / PIXEL_UNITS) });

/** The nearest edge between two cells to a point in the world's metres: the axis it cuts and where, in metres. */
export function nearestEdge(at) {
  const cellM = (WORLD_CELL * PIXEL_UNITS) / UNITS_PER_M;
  const edges = [0, 2].map((axis) => ({ axis, at: Math.round(at[axis] / cellM) * cellM }));
  return edges.sort((a, b) => Math.abs(at[a.axis] - a.at) - Math.abs(at[b.axis] - b.at))[0];
}

/**
 * A walker of the open world. It wanders inside a leash round its home, turning back at the leash's end. A runner
 * (`edge` set) walks instead across the nearest edge between two cells and back again, so its seat leaves one room
 * of the server and joins the next each time, as a player fighting at a town's edge does.
 */
export class FieldWalker extends Walker {
  constructor({ home, edge = null, leashM = FIELD.leashM, ...rest }) {
    super({ level: { waterSurfaceYAt: null }, ...rest });
    this.home = home;
    this.edge = edge;
    this.leashM = leashM;
    /** Which side of its edge a runner heads for: 1 or -1 along the edge's axis. */
    this.side = 1;
    /** Where a fight wants the body, or null: a brain's word, which the wander yields to. */
    this.goal = null;
  }

  /** Where the body stands in the world's metres. */
  get at() {
    const p = this.motor.pos;
    return [this.home[0] + p[0], p[1], this.home[2] + p[2]];
  }

  _steer(dt) {
    super._steer(dt);
    if (!this.mover) return;
    const at = this.at;
    const head = (to) => {
      this.yaw = Math.atan2(to[0] - at[0], to[2] - at[2]);
    };
    if (this.goal) return head(this.goal);
    if (this.edge) {
      const k = this.edge.axis;
      const past = (at[k] - this.edge.at) * this.side;
      if (past > FIELD.pastEdgeM) this.side = -this.side;
      const to = [at[0], 0, at[2]];
      to[k] = this.edge.at + this.side * (FIELD.pastEdgeM + 5);
      return head(to);
    }
    if (Math.hypot(at[0] - this.home[0], at[2] - this.home[2]) > this.leashM) head(this.home);
  }
}

/**
 * A bot's body in the cell it stands in. `home` is where it starts, in the world's metres. `session()` is the bot's
 * presence on the relay, whose room the shadow host follows: `roomNow()` answers the cell the body stands in, for
 * the fleet to join as the body crosses an edge. `entity` is the bot's character, whose health the seat reports.
 */
export function startFieldBody({
  home,
  edge = null,
  stats,
  mover,
  url,
  session,
  WebSocketImpl,
  entity = null,
  rand = Math.random,
  now,
}) {
  const motor = new PlayerMotor(flatGround(), stats);
  const walker = new FieldWalker({ home, edge, motor, mover, rand });
  const toWorld = (p) => [(home[0] + p[0]) * UNITS_PER_M, p[1], (home[2] + p[2]) * UNITS_PER_M];
  const clock = now ? { now } : {};
  const host = createGsShadowHost(
    motor,
    session,
    { mode: 'exterior' },
    { url, WebSocketImpl, log: () => {}, ...(entity ? { entity } : {}), ...clock },
    toWorld,
  );
  motor.spawn(0, 0, 0);
  const wire = () => toWorld(motor.pos);
  return {
    motor,
    walker,
    host,
    field: true,
    /** Where the body stands in the map's units, as a relay pose tells it. */
    wire,
    /** The cell the body stands in. */
    roomNow: () => {
      const w = wire();
      return cellRoomOfWire(w[0], w[2]);
    },
  };
}

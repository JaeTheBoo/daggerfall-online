// A spell's missile on the room's flight core (missiles.js), the one the shots fly on. A seat's leaves the eye its
// cast judged, down its aim, and strikes the room's foes. A foe's leaves its middle at the middle of the body the
// server believes for the seat it hunts, aimed once as it leaves, and strikes the seats; an area at range strikes the
// foes as well. Both fly at the client's missile speed, radius and life, and meet a wall from their middle, as the
// client's spell missile does. A single target lands on the body it meets. An area at range bursts on its first
// contact, where it then is, or where it struck a wall. Each landing goes back to spells.js through its `land`.
// A cast of Stone's Throw flies a volley: each stone rises beside its caster first and is thrown from there, on the
// client's own law, and each lands the whole spell on what it meets.
import { MISSILE_SPEED } from '../../src/systems/spellcast.js';
import { stoneVolley, stoneVolleyOf } from '../../src/systems/spell/stoneThrow.js';
import { CAPSULE_HEIGHT } from '../../src/player/motor.js';
import { VS_FOES, VS_SEATS } from './missiles.js';

/** A burst on a wall goes off this far back along its flight, so the clear lines it lands by start on its side of the face. */
export const WALL_BACK_M = 0.01;

/**
 * A missile's landings. A single target hands `land` the body it met, by its kind (`{ foe }` or `{ seat }`). An area
 * at range hands it the point it burst at (`{ point }`). Every contact spends the missile.
 */
function landings(spell, land) {
  if (spell.rangeType === 4) {
    return {
      onHit: (flight) => {
        land({ point: flight.pos });
        return true;
      },
      onWall: (flight, at) => {
        const u = flight.unit;
        land({ point: [at[0] - u[0] * WALL_BACK_M, at[1] - u[1] * WALL_BACK_M, at[2] - u[2] * WALL_BACK_M] });
      },
    };
  }
  return {
    onHit: (_flight, kind, body) => {
      land({ [kind]: body });
      return true;
    },
  };
}

/** The door RoomSpells flies its missiles through (spells.js `flight`), on a room's `flights`. */
export function spellFlight(flights) {
  return {
    /** Whether a missile of `owner`'s would be refused now (missiles.js refuses), so its cast is refused first. */
    refuses: (owner) => flights.refuses(owner),
    /** A seat's missile: `shot` as its cast was judged (the spell, its level, the eye and the unit aim), or a
     *  Stone's Throw's volley of them, thrown at the first of the room's `bodies` under the aim. Answers the first
     *  flight, or null when the room's flights are full of others'. */
    spell({ seat, shot, land, bodies = [] }) {
      const volley = stoneVolleyOf(shot.spell, shot.level ?? 1);
      const paths = volley ? stoneVolley(shot.from, shot.dir, flights.collider, volley, bodies) : [{ from: shot.from, dir: shot.dir, hold: 0 }];
      const flown = paths.map((path) => flights.launch({ owner: seat, ...path, speed: MISSILE_SPEED, vs: VS_FOES, swept: false, data: shot, ...landings(shot.spell, land) }));
      return flown.find(Boolean) ?? null;
    },
    /** A foe's missile from `from` at the seat it hunts, meeting a foe only where it stands now. Null when the seat
     *  stands no body, or the room's flights are full of others'. */
    foeSpell({ foe, seat, spell, from, land }) {
      const m = seat.shadow?.anchored ? seat.shadow.motor : null;
      if (!m) return null;
      const d = [m.pos[0] - from[0], m.pos[1] + (m.height ?? CAPSULE_HEIGHT) / 2 - from[1], m.pos[2] - from[2]];
      const len = Math.hypot(d[0], d[1], d[2]) || 1;
      const vs = spell.rangeType === 4 ? VS_SEATS | VS_FOES : VS_SEATS;
      const dir = [d[0] / len, d[1] / len, d[2] / len];
      return flights.launch({ owner: foe, from, dir, speed: MISSILE_SPEED, vs, swept: false, rewind: false, skip: foe, data: { foe, seat, spell }, ...landings(spell, land) });
    },
  };
}

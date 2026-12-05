// The Ring of Namira on a held foe's blow (foes.js blow). The blow's roll reflects it at its tail, by the page's own
// rule (artifactEffects.js onPlayerStruckByEnemy): by the foe's team, through the foe's door where its pool gave it
// one, else onto its health bare, with no death. The page's copy of a held foe takes none of the page's own
// reflection, so the server's is the one that lands, and the door given here lands it as the seat's own blow, as
// the page's reflection is: its death, its fighters and its kill.
import { registerFoeDoor } from '../../src/systems/artifactEffects.js';

/** What the balance log names a reflection's blow by (balanceLog.js sourceOf). */
const REFLECTED = Object.freeze({ reflect: true });

/**
 * Held foe `f`'s blow at `seat` is about to be rolled: a reflection off the seat's ring lands on `f` through the
 * room's one landing, as the seat's blow. A foe the server does not hold for a page keeps its bare reflection.
 * @param {any} room the room's foes @param {any} f @param {any} seat @param {number} nowMs
 */
export function armHeldReflect(room, f, seat, nowMs) {
  if (!f?.led || !f.entity) return;
  registerFoeDoor(f.entity, (n) => void (f.dead || room._land(f, seat, n, nowMs, { kind: 'spell', weapon: null }, REFLECTED)));
}

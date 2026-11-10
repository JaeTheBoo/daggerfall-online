// @ts-check
// ANOTHER PLAYER IN WHAT THEY WEAR. With the forge's art on, a peer drawn on Eye Of The Beholder's tables (a walker,
// peerRiders.js) or as a class sprite (remotePlayers.js) wears the forge's dressed look of the kit their look carries:
// their own body, race and pieces, on the class body their right hand picks (systems/studioArt/forgePeople.js). Each
// look is composed whole before it is drawn; until then, and where no look is whole, the peer is drawn as before.
import { peerStubEntity } from '../remotePlayers.js';
import { createDressing, dressingKey, personKey } from '../../systems/studioArt/forgePeople.js';
import { holdDressed } from '../../systems/studioArt/forgeDressed.js';

/** @type {WeakMap<object, any>} each look's person, read once: a look on the wire is a new object, never written */
const PEOPLE = new WeakMap();

/** A look's person - its body, race, face and kit as an equip table's slots - with its kit's key, or null for no look. */
export function peerPerson(/** @type {any} */ look) {
  if (!look || typeof look !== 'object') return null;
  let person = PEOPLE.get(look);
  if (!person) {
    const entity = peerStubEntity(look);
    person = { gender: entity.gender, race: entity.race, face: entity.faceIndex, slots: entity.equip.slots };
    person.kit = personKey(person);
    PEOPLE.set(look, person);
  }
  return person;
}

/**
 * Each peer's dressing, by id. `shownFor(peer)` steps it once a frame and answers its look composed (with `made`, what
 * `compose(got)` answered), else null; `keep(alive)` lets go of the peers no longer drawn this way; `destroy()` of
 * all. `lane` names the holder, so a layer letting a look go never frees one another layer still draws.
 * @param {{ compose: (got: any) => any, lane: string, hold?: typeof holdDressed, archiveOf?: (person: any) => any }} o
 */
export function createPeerDressings({ compose, lane, hold = holdDressed, archiveOf = undefined }) {
  /** @type {Map<any, ReturnType<typeof createDressing>>} */
  const peers = new Map();
  const drop = (/** @type {any} */ id) => {
    peers.get(id)?.drop();
    peers.delete(id);
  };
  return {
    shownFor(/** @type {any} */ peer) {
      let dressing = peers.get(peer.id);
      if (!dressing) {
        const holder = `${lane}:${peer.id}`;
        dressing = createDressing({ compose, hold: (archives) => hold(holder, archives), archiveOf });
        peers.set(peer.id, dressing);
      }
      const person = peerPerson(peer.look);
      dressing.step(person, dressingKey(person, person?.kit ?? ''));
      return dressing.shown();
    },
    keep(/** @type {(id: any) => boolean} */ alive) {
      for (const id of peers.keys()) if (!alive(id)) drop(id);   // a Map walk may delete the key it stands on: no copy a frame
    },
    destroy() {
      for (const id of [...peers.keys()]) drop(id);
    },
  };
}

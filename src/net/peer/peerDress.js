// @ts-check
// ANOTHER PLAYER IN WHAT THEY WEAR. With the forge's art on, a peer drawn on Eye Of The Beholder's tables (a walker,
// peerRiders.js) or as a class sprite (remotePlayers.js) wears the forge's dressed look of the kit their look carries:
// their own body, race and pieces, on the class body their right hand picks (systems/studioArt/forgePeople.js). Each
// look is composed whole before it is drawn; until then, and where no look is whole, the peer is drawn as before.
import { peerStubEntity } from '../remotePlayers.js';
import { createDressing, dressingKey, personKey } from '../../systems/studioArt/forgePeople.js';
import { holdDressed } from '../../systems/studioArt/forgeDressed.js';
import { layeredGenderOf } from '../../player/eyeOfTheBeholder/layeredArmor.js';

/** @type {WeakMap<object, Map<string, any>>} each look's people, read once each way it is held: a look on the wire is a
 *  new object, never written */
const PEOPLE = new WeakMap();

/**
 * A look's person - its body (the Layered Gearing Skin's choice, `lg`, else its own), race, face and kit as an equip
 * table's slots, and `how` it holds them (`lead` the hand in use, `paired`, `mounted` on a horse in `coat`, `seated` on
 * a bench wagon's bench, a `torch` lit) - with its kit's key, or null for no look.
 * @param {any} look
 * @param {{ lead?: string, paired?: boolean, mounted?: boolean, coat?: number, seated?: boolean, torch?: boolean }} [how]
 */
export function peerPerson(look, how = {}) {
  if (!look || typeof look !== 'object') return null;
  let ways = PEOPLE.get(look);
  if (!ways) PEOPLE.set(look, (ways = new Map()));
  const way = `${how.lead ?? 'R'}${how.paired ? 2 : 1}${how.mounted ? `m${how.coat ?? 0}` : ''}${how.seated ? 's' : ''}${how.torch ? 't' : ''}`;
  let person = ways.get(way);
  if (!person) {
    const entity = peerStubEntity(look);
    person = { gender: layeredGenderOf(look.lg) ?? entity.gender, race: entity.race, face: entity.faceIndex, slots: entity.equip.slots,
      lead: how.lead ?? 'R', paired: !!how.paired, ...(how.mounted ? { mounted: true, coat: how.coat ?? 0 } : {}),
      ...(how.seated ? { seated: true } : {}), ...(how.torch ? { torch: true } : {}) };
    person.kit = personKey(person);
    ways.set(way, person);
  }
  return person;
}

/**
 * Each peer's dressing, by id. `shownFor(peer, how)` steps it once a frame (`how` as peerPerson takes it) and answers its look composed (with `made`, what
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
    shownFor(/** @type {any} */ peer, /** @type {any} */ how = undefined) {
      let dressing = peers.get(peer.id);
      if (!dressing) {
        const holder = `${lane}:${peer.id}`;
        dressing = createDressing({ compose, hold: (archives) => hold(holder, archives), archiveOf, keep: 2 });   // a pair turns between two looks
        peers.set(peer.id, dressing);
      }
      const person = peerPerson(peer.look, how);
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

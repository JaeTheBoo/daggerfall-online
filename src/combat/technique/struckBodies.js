// @ts-check
// The bodies a piercing shaft has struck, so that it strikes each once (combat/arrowFlight.js techniquePierces).

/**
 * What stays the same about `body` from one step of a flight to the next. A foe's record is kept for its life. A body
 * the relay runs (a boss, a crystal, one of a boss's host) is a new record each time the dungeon asks for it, but its
 * stand-in is made once and is its alone (world/gate/gateBoss.js bossStandIn marks it `relayHealth`).
 * @param {any} body
 */
const identityOf = (body) => (body?.entity?.relayHealth ? body.entity : body);

/** The struck bodies, asked as an array of them is (`includes`, `length`): no reader needs to know what tells two apart. */
export class StruckBodies {
  /** @type {Set<any>} */
  #identities = new Set();

  /** How many bodies the shaft has struck. */
  get length() {
    return this.#identities.size;
  }

  /** Notes that the shaft struck `body`. @param {any} body */
  add(body) {
    this.#identities.add(identityOf(body));
  }

  /** Whether the shaft has struck `body` before. @param {any} body */
  includes(body) {
    return this.#identities.has(identityOf(body));
  }
}

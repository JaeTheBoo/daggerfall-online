// @ts-check
// Told each time an enemy attacks this player: a blow, a shaft or a spell, whether it harmed them or not. The hosts
// tell it as the attack resolves, before its roll, so a miss, a block and a resisted spell count as a hit does. Harm
// that is no attack (a lingering poison, a trap, a fall, drowning) is never told here.

/** What asked to hear of each attack, by name. @type {Map<string, () => void>} */
const attackListeners = new Map();

/**
 * Hears every enemy attack on this player from now on. A name registered again replaces its listener.
 * @param {string} name who listens
 * @param {(() => void) | null} listener what to call, or null to stop listening
 */
export function registerEnemyAttackListener(name, listener) {
  if (listener) attackListeners.set(name, listener);
  else attackListeners.delete(name);
}

/** An enemy attacks this player now. A host calls it once for each blow, shaft or spell. */
export function tellEnemyAttack() {
  for (const listener of attackListeners.values()) listener();
}

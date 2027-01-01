// @ts-check
// The enemy attacks on the player a test hears told (src/combat/enemyAttackNotice.js).
import { registerEnemyAttackListener } from '../src/combat/enemyAttackNotice.js';

const LISTENER = 'test';

/**
 * Counts each enemy attack on the player from now until the test `t` ends.
 * @param {{ after: (done: () => void) => void }} t
 * @returns {{ count: number }}
 */
export function hearEnemyAttacks(t) {
  const heard = { count: 0 };
  registerEnemyAttackListener(LISTENER, () => heard.count++);
  t.after(() => registerEnemyAttackListener(LISTENER, null));
  return heard;
}

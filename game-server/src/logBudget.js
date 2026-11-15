// A room worker's log (roomWorker.js). The main thread writes every line, and a write to a pipe holds it, so an
// overloaded worker's flood of flags would stall every worker's sockets: past its budget a line is only counted. A
// line that says a room, a frame or the thread's own work threw goes past the budget. Each such line is said once a
// while where it is made, so it never floods, and a flood of flags never hides it.

/**
 * The start of each line that says something threw. Each begins as only its own code begins a line: a name or a room
 * key a player chose comes later in it, so no player's word makes a line pass.
 */
export const FAULT_LINE = /^(?:room: \S+ (?:threw in its step|kept nothing, its drop threw)|frame: \d+ threw, |tick: the \w+ threw: |loot: \S+ threw in |flights: a flight's step threw|(?:hello|join|frame|leave|lag|reread|pupil|word|entry|promise): .* threw \(\d+ since it last said\): )/;

/**
 * A log that hands `say` at most `perS` lines a second of `clock`, and every fault line besides. `dropped()` answers
 * how many lines it counted and did not say since it was last asked.
 * @param {(line: string) => void} say @param {() => number} clock @param {number} perS
 */
export function budgetedLog(say, clock, perS) {
  let budget = perS;
  let at = clock();
  let dropped = 0;
  return {
    log(/** @type {string} */ line) {
      if (FAULT_LINE.test(line)) return say(line);
      const now = clock();
      if (now - at >= 1000) {
        budget = perS;
        at = now;
      }
      if (budget-- > 0) say(line);
      else dropped++;
      return undefined;
    },
    dropped() {
      const n = dropped;
      dropped = 0;
      return n;
    },
  };
}

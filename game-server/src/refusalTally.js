// @ts-check
// A seat's refusals counted by reason for its leave line: its own blows', its companions' and its shots'. A count
// alone cannot tell a foe out of reach from a swing too quick, and the leave line is where a report is read.

/**
 * Why a seat's own blow on a foe was refused, as its leave line and the log say it. A held foe's spell, a charge and
 * a revenant's word are refused with no finer why kept, so those name the word's kind. None reads as the server's own
 * fault, which the play stage flags apart.
 */
export const BLOW_REFUSALS = Object.freeze({
  othersAlly: "another player's ally",
  notMelee: 'no melee blow',
  blowRate: 'more blows a second than it may land',
  paralysed: 'swinging while paralysed',
  noBody: 'no body placed yet',
  outOfReach: 'out of reach',
  swingPace: 'quicker than its swing',
  forbiddenFists: 'fists its class forbids',
  unbackedNumber: 'a told number the server does not back',
  foeSpell: "a held foe's spell",
  charge: "a mount's charge",
  revenantFate: "a revenant's fate",
  revenantName: "a revenant's name",
});

/**
 * Counts one refusal for `reason` on `tally`, in its whole count and in that reason's. The tally is the seat's own
 * running count, so it changes in place.
 * @param {{ refused: number, why: Map<string, number> }} tally a seat's counts
 * @param {string} reason the refusal's reason, as the leave line says it
 * @returns {number} that reason's count so far, so a caller can log the first of each
 */
export function countRefusal(tally, reason) {
  tally.refused++;
  const reasonCount = (tally.why.get(reason) ?? 0) + 1;
  tally.why.set(reason, reasonCount);
  return reasonCount;
}

/**
 * The reasons as a leave line says them after its refused count: ` (3 for out of reach, 1 for no body)` in the
 * order first met, or '' with none.
 * @param {Map<string, number>} why each reason's count
 * @returns {string}
 */
export function refusalReasons(why) {
  if (!why.size) return '';
  return ` (${[...why].map(([reason, count]) => `${count} for ${reason}`).join(', ')})`;
}

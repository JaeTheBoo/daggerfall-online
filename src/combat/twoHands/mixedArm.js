// THE MORROWIND ARM'S PAIR: which weapon a pair's blow is. The law (which hand strikes, the turns): combat/twoHands/
// handsLaw.js. Wired by combat/fpArm.js (HOST-SPLIT: the arm wires it and grows only by the wiring). The arm plays ONE
// weapon group - the right hand's record's (Rule 9's long group), whose clips every blow of a pair plays, the left
// hand's in the mirror (Two-Hands, "the compositions") - but a blow is paced by the weapon that strikes.

/** AUDIT MIXED-PAIR L3-8: the weapon that strikes - a pair's LEFT blow is its left weapon's (its record's pace), any
 *  other the right's (the arm draws one weapon in the right hand, MW-HAND). */
export const blowWeaponOf = ({ hand = null, weapon = null, offWeapon = null } = {}) =>
  hand === 'L' && offWeapon ? offWeapon : weapon;

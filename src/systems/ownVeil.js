// @ts-check
// MY OWN BODY AND HANDS WHILE I AM CONCEALED. DFU hides a concealed foe and leaves the player's own body alone; here my
// screen shows me see-through, so I can tell where I stand and that the effect still holds. It is the look alone: what
// foes sense and what strangers see is decided elsewhere. My party sees me in the same look (combatVisuals.js peerDraw).
import { seeThroughLook } from './concealDraw.js';
import { ghostSelfVeil } from './toybox/toyboxGhost.js';

/** @typedef {{ invisible: boolean, blending: boolean, shade: boolean }} Concealment */
/** @type {() => Concealment | null} */
let readConcealment = () => null;

/** Says where my concealment is read from: the weapon rig of the mode I am in (combat/weapon/weaponRig.js), every frame.
 *  @param {(() => Concealment | null) | null} read */
export function bindOwnConcealment(read) {
  readConcealment = typeof read === 'function' ? read : () => null;
}

/** The look my own body is drawn in now (a draw's `conceal`): my concealment's, else the toybox ghost's, else null. */
export const ownVeil = () => seeThroughLook(readConcealment()) ?? ghostSelfVeil();

/** How solid my first-person hands and what they hold are drawn: 1 while nothing conceals me. */
export const ownHandsAlpha = () => ownVeil()?.alpha ?? 1;

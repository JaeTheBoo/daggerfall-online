// @ts-check
// The tutorial page for a gem that has come into the pack: an Unknown Gem's, or a special gem's. Every door a gem comes
// through tells it here: a harvest, a take from a body or a pile, and the jeweler's bench.
import { specialGemOf } from '../../net/specialGemLaw.js';
import { unknownGemTypeOf } from '../../net/unknownGemLaw.js';
import { noteFirstUse } from '../tutorials.js';

/** Pops the page of the first Unknown Gem or special gem. @param {any} item what came into the pack */
export function noteGemLesson(item) {
  if (unknownGemTypeOf(item) !== null) noteFirstUse('unknown-gems');
  else if (specialGemOf(item)) noteFirstUse('special-gems');
}

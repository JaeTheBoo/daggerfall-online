// @ts-check
// Every kind of combat number as a fight would raise it, for the settings' preview: made by the game's own makers, so
// the preview says what the game says.
import { t } from '../../systems/textManager.js';
import { HIT_TAGS, dodgingWordText, healNumberFor, numberFor } from '../hitNumbers.js';
import { NUMBER_KINDS } from './numberKinds.js';

/** @typedef {import('./numberField.js').CombatNumber} CombatNumber */

const word = (/** @type {string} */ kind, /** @type {string} */ text) => ({ kind, text, tag: null });

/** What each kind says in the preview. @type {Record<string, () => CombatNumber | null>} */
const SAMPLES = {
  hit: () => numberFor({ hit: true, damage: 48 }),
  crit: () => numberFor({ hit: true, damage: 127, critical: true }),
  backstab: () => numberFor({ hit: true, damage: 203, backstab: true }),
  bonus: () => ({ kind: 'bonus', text: '24', tag: null }),
  word: () => word('word', HIT_TAGS.stagger),
  miss: () => numberFor({ hit: false }),
  ineffective: () => numberFor({ ineffective: true }),
  absorbed: () => numberFor({ hit: true, damage: 0 }),
  warded: () => numberFor({ hit: true, target: { warded: true } }),
  heal: () => healNumberFor(100, 131),
  dodge: () => word('dodge', dodgingWordText('dodge')),
  graze: () => word('graze', dodgingWordText('graze')),
  perfect: () => word('perfect', HIT_TAGS.perfect),
  armour: () => word('armour', t('combat.armourStopped', 'Armor stopped {points}', { points: 17 })),
};

/** One kind as a fight would raise it. @param {string} kindId an id of NUMBER_KINDS @returns {CombatNumber} */
export const sampleNumber = (kindId) =>
  SAMPLES[kindId]() ?? { kind: kindId, text: NUMBER_KINDS[kindId].name(), tag: null };

/** A fight against a crowd, in moments: the kinds that rise together at each. Together they show every kind. */
export const SAMPLE_FIGHT = Object.freeze([
  Object.freeze(['hit', 'hit', 'crit', 'bonus', 'miss', 'hit', 'armour', 'graze']),
  Object.freeze(['backstab', 'word', 'hit', 'absorbed', 'heal', 'dodge']),
  Object.freeze(['crit', 'hit', 'bonus', 'ineffective', 'warded', 'hit', 'perfect']),
]);

// @ts-check
// A song's buff: what a listener carries away from a whole song heard. Each song has its own, sideways of combat - a
// non-combat skill raised, the cold or the heat felt less, less fatigue, a softer fall, more carried - never a blow,
// a guard or an attribute, so it neither touches the power ceiling's products nor stacks with a dish's Fortify
// Attribute. More players and better playing make it last longer, never stronger. One song's buff at a time: a new
// song's replaces it, and the same song's is renewed, never shortened. It rides the active effects as a dish does
// (effects.js assignModBundle): saved, on the HUD and the party card, and cut short in a duel (combat/pvpBuffs.js).
import { assignModBundle } from '../effects.js';
import { registerEntityFold, computeEntityMods } from '../entityMods.js';
import { SKILLS } from '../skills.js';
import { songOf } from './songScores.js';

export const SONG_BUFF_KIND = 'songBuff';
/** The buff's icon on the HUD (ui/spell/spellIcons.js). */
export const SONG_BUFF_ICON = 12;

/** Each song's buff: skills raised by id, and the comfort channels (systems/entityMods.js) it adds to. */
export const SONG_BUFFS = Object.freeze({
  'simple-air': Object.freeze({ fatigueLess: 10 }),
  'wayrest-rose': Object.freeze({ skills: Object.freeze({ [SKILLS.Etiquette]: 10, [SKILLS.Mercantile]: 10 }) }),
  'sentinel-sands': Object.freeze({ heatDegrees: 8, skills: Object.freeze({ [SKILLS.Running]: 10 }) }),
  'throat-night': Object.freeze({ coldDegrees: 8, skills: Object.freeze({ [SKILLS.Climbing]: 10 }) }),
  'ash-wind': Object.freeze({ fallLess: 20, skills: Object.freeze({ [SKILLS.Jumping]: 10 }) }),
  'ruby-road': Object.freeze({ weightMult: 0.1, skills: Object.freeze({ [SKILLS.Streetwise]: 10 }) }),
  'under-hist': Object.freeze({ dry: 20, skills: Object.freeze({ [SKILLS.Swimming]: 15 }) }),
  'two-moons': Object.freeze({ skills: Object.freeze({ [SKILLS.Stealth]: 10, [SKILLS.Lockpicking]: 10 }) }),
  'green-pact': Object.freeze({ skills: Object.freeze({ [SKILLS.Running]: 10, [SKILLS.Stealth]: 5 }) }),
  'tower-light': Object.freeze({ skills: Object.freeze({ [SKILLS.Medical]: 10, [SKILLS.Etiquette]: 5 }) }),
  'lantern-waltz': Object.freeze({ fatigueLess: 15, warmth: 3 }),
  'long-road': Object.freeze({ fatigueLess: 10, weightMult: 0.1 }),
});
/** The comfort channels a buff may name: each an entityMods channel summed as it stands. */
export const SONG_BUFF_CHANNELS = Object.freeze(['fatigueLess', 'fallLess', 'coldDegrees', 'heatDegrees', 'dry', 'warmth', 'weightMult']);

/** How long a buff lasts with 1 to 4 parts played, game minutes (a magic round each): 10 to 30 real minutes. */
export const SONG_BUFF_MINUTES = Object.freeze([120, 180, 240, 360]);
/** The share of a song a listener must hear for its buff. */
export const SONG_HEARD_SHARE = 0.75;

/** A buff's rounds: the parts' length, scaled by the playing's quality from half (all missed) to whole. */
export function songBuffRounds(/** @type {number} */ parts, /** @type {number} */ quality) {
  const played = Math.max(1, Math.min(SONG_BUFF_MINUTES.length, Math.floor(parts) || 1));
  const well = Math.max(0, Math.min(1, Number.isFinite(quality) ? quality : 0));
  return Math.round(SONG_BUFF_MINUTES[played - 1] * (0.5 + 0.5 * well));
}

const live = (/** @type {any} */ a) => a?.kind === SONG_BUFF_KIND && !a.ended && a.roundsRemaining > 0;
/** The song buff an entity carries, or null. */
export const songBuffOf = (/** @type {any} */ entity) => (entity?.activeEffects ?? []).find(live) ?? null;

/**
 * The buff of song `key` laid on `entity` for `parts` parts at `quality`: the standing song buff taken off first (one
 * at a time), unless it is this song's with as many rounds left (never shortened). Answers the entry, or null.
 */
export function grantSongBuff(/** @type {any} */ entity, /** @type {string} */ key, /** @type {number} */ parts, /** @type {number} */ quality) {
  const song = songOf(key);
  if (!entity || !song || !SONG_BUFFS[/** @type {keyof typeof SONG_BUFFS} */ (key)]) return null;
  const rounds = songBuffRounds(parts, quality);
  const standing = (entity.activeEffects ?? []).filter((a) => a?.kind === SONG_BUFF_KIND);
  if (standing.some((a) => live(a) && a.song === key && a.roundsRemaining >= rounds)) return null;
  if (standing.length) entity.activeEffects = entity.activeEffects.filter((a) => a?.kind !== SONG_BUFF_KIND);
  const e = assignModBundle(entity, { name: song.title, kind: SONG_BUFF_KIND, rounds });
  Object.assign(e, { song: key, bundleIcon: SONG_BUFF_ICON });
  computeEntityMods(entity);
  return e;
}

/** The fold: the live song buff's skills and channels onto the entity's modifier channels. */
export function songBuffFold(/** @type {any} */ entity) {
  const a = songBuffOf(entity);
  const buff = a ? SONG_BUFFS[/** @type {keyof typeof SONG_BUFFS} */ (a.song)] : null;
  if (!buff) return null;
  /** @type {Record<string, any>} */
  const out = { skills: { ...(/** @type {any} */ (buff).skills ?? {}) } };
  for (const channel of SONG_BUFF_CHANNELS) if (/** @type {any} */ (buff)[channel]) out[channel] = /** @type {any} */ (buff)[channel];
  return out;
}
registerEntityFold(SONG_BUFF_KIND, songBuffFold);

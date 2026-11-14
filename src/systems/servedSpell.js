// What the game server landed on this player of a foe's spell (game-server/src/seatMagic.js), shown here. Nothing is
// rolled: what it took goes through the player's own sinks, and what lingers stands in the player's effects as
// markers (`served`). A marker holds as its kind does, runs no round on this page and ends only by the server's word.
// It is never saved, and never told to the character's home. The health it took goes through the player's damage door
// as a hurt the server counted (withServedHurt), so what the door's guards kept off it is claimed, as for a blow.
import { GS_LINGER, GS_SPELL_WORD } from '../net/gsWire.js';
import { withServedHurt } from '../characters/playerEntity.js';
import { newBundleId, SPELL_ABSORBED_TEXT, BUFF_START_TEXT } from './effects.js';
import { localizedText } from './textManager.js';

const KIND_OF = new Map(Object.entries(GS_LINGER).map(([kind, code]) => [code, kind]));

/** Whether `a` is a marker of what the server holds on this player. */
export const isServedEffect = (/** @type {any} */ a) => a?.served === true;

/**
 * The server's list of what lingers (`[[code, rounds]]`) laid on `target`: each kind it names stands as one marker
 * with the server's rounds, and a marker it no longer names goes. A new marker is stamped as `spell`'s bundle, for
 * the HUD's icon row. Answers whether the kinds held changed.
 * @param {any} target @param {unknown} list @param {any} [spell]
 */
export function setServedLingering(target, list, spell = null) {
  if (!target) return false;
  const all = Array.isArray(target.activeEffects) ? target.activeEffects : [];
  const was = new Map(all.filter(isServedEffect).map((/** @type {any} */ a) => [a.kind, a]));
  const now = [];
  for (const [code, rounds] of Array.isArray(list) ? list : []) {
    const kind = KIND_OF.get(code);
    if (!kind || now.some((a) => a.kind === kind)) continue;
    const a = was.get(kind) ?? {
      kind, served: true, bundleId: newBundleId(), bundleName: spell?.name ?? '', bundleSpellIndex: Number.isInteger(spell?.index) ? spell.index : null,
      bundleType: 'Spell', bundleIcon: spell?.icon ?? 0, bundleSelfCast: false,
    };
    a.roundsRemaining = rounds;
    now.push(a);
  }
  const changed = now.length !== was.size || now.some((a) => !was.has(a.kind));
  if (was.size || now.length) target.activeEffects = [...all.filter((/** @type {any} */ a) => !isServedEffect(a)), ...now];
  return changed;
}

/** Whether `target` wears the server's marker of `kind`. */
const marked = (/** @type {any} */ target, /** @type {string} */ kind) => (target?.activeEffects ?? []).some((/** @type {any} */ a) => isServedEffect(a) && a.kind === kind);

/** Every marker taken off `target`: its room is left, or its server went quiet. */
export const clearServedLingering = (/** @type {any} */ target) => setServedLingering(target, []);

/**
 * A foe's spell as the server landed it (`landed`: `dmg`, `o`, `m`, `f`, `fx`), taken by `target` through `sinks`.
 * Answers what a rolled landing answers, so its caller says the same lines and plays the same hit.
 * @param {{ dmg?: number, o?: number, m?: number, f?: number, fx?: unknown }} landed
 * @param {any} spell @param {any} target @param {any} sinks
 */
export function landServed(landed, spell, target, sinks) {
  const said = (/** @type {number} */ bit) => ((landed.o ?? 0) & bit) !== 0;
  if (landed.dmg > 0) withServedHurt(() => sinks?.hurt?.(landed.dmg, { element: spell?.element ?? null }));
  if (landed.m > 0) sinks?.drainMagicka?.(landed.m);
  if (landed.f > 0) sinks?.drainFatigue?.(landed.f);
  const silent = marked(target, 'silenced');
  setServedLingering(target, landed.fx, spell);
  // a silence that begins says so, as a rolled landing does; one already held says nothing again
  if (!silent && marked(target, 'silenced')) sinks?.say?.(BUFF_START_TEXT.silenced);
  const W = GS_SPELL_WORD;
  // an absorbed spell says its line, as a rolled landing does; its magicka comes in the server's `gain`
  if (said(W.absorbed)) sinks?.say?.(localizedText('spellAbsorbed', SPELL_ABSORBED_TEXT));
  return {
    damage: landed.dmg ?? 0, healed: 0, saved: said(W.saved), resisted: said(W.resisted), absorbed: said(W.absorbed), reflected: said(W.reflected),
    chanceFailed: said(W.failed), paralyzed: said(W.held), served: true,
  };
}

/**
 * A round the server ran on what lingers (`round`: `l`, `dmg`, `m`, `f`): what it took goes through `sinks`, and the
 * list stands as the server says it now. Answers whether the kinds held changed.
 * @param {{ l: unknown, dmg?: number, m?: number, f?: number }} round @param {any} target @param {any} sinks
 */
export function roundServed(round, target, sinks) {
  if (round.dmg > 0) withServedHurt(() => sinks?.hurt?.(round.dmg, { round: true }));
  if (round.m > 0) sinks?.drainMagicka?.(round.m);
  if (round.f > 0) sinks?.drainFatigue?.(round.f);
  return setServedLingering(target, round.l);
}

// @ts-check
// Contagion: as an enemy dies, the player's spells that go on hurting it go to the nearest enemy, with the magic rounds
// they had left. The wounds that hits and gems leave jump on their own (loot/foeWounds.js). It answers any death, whoever
// struck last, on the end that runs the enemy.
import { SPELL_ELEMENT_NAMES } from '../loot/damagePowers.js';
import { elementShare } from '../loot/foeReach.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { afflictFoe, foesNear, showGem } from './gemStage.js';
import { workingEffects } from './workingGems.js';

/** Whether a kept spell of the player's still hurts who carries it. @param {any} kept @param {any} player */
const stillHurts = (kept, player) =>
  kept?.kind === 'continuousDamage' && kept.caster === player && !kept.ended && kept.roundsRemaining > 0;

/** Whether an enemy can take a spell's element. @param {any} entity @param {any} kept */
const canTake = (entity, kept) => {
  const element = SPELL_ELEMENT_NAMES[kept.element ?? -1];
  return !element || elementShare(entity, element) > 0;
};

/**
 * An enemy this end runs died: the player's lasting damage spells on it go on.
 * @param {any} player @param {any} entity the dead enemy's @param {number[] | null | undefined} feet where it fell
 */
export function passSpellsOn(player, entity, feet) {
  if (!feet || !workingEffects(player).has('contagion')) return;
  const spells = (entity.activeEffects ?? []).filter((/** @type {any} */ kept) => stillHurts(kept, player));
  if (!spells.length) return;
  const near = foesNear(feet, GEM_EFFECTS.contagion.range, entity);
  for (const kept of spells) {
    const next = near.find((foe) => canTake(foe.entity, kept));
    if (!next) continue;
    next.entity.activeEffects = [...(next.entity.activeEffects ?? []), { ...kept }];
    afflictFoe(next);
    showGem('contagion', { at: feet, foe: next });
  }
}

// @ts-check
// What the affixes that guard their wearer (supportAffixes.js) do in the player's own world: the shares they take off a
// hit, the ward that stands before health, and the part of an enemy's hit that comes back. The page keeps the memory of
// it for its one player. A game server counts its own from the seat's record (game-server/src/seatGuards.js), and none
// of this memory is a record's.
import { servedHurtLanding } from '../../characters/playerEntity.js';
import { foeAlerted } from '../encounters.js';
import { entitySupport } from '../entityMods.js';
import { foeHarmLanding } from '../harmMark.js';
import { memoryHeldFor } from '../ownPowers.js';
import { playerDoor } from '../playerDoor.js';
import { healMine } from '../playerHeal.js';
import { guardRoom } from '../powerCeiling.js';
import { pendingPlayerBlow } from '../sigil/sigilSetPowers.js';
import { t } from '../textManager.js';
import { HOLD_FAST_M, RecoveryDues, WARD_BACK_S, bigHitLess, holdFastLess, wardPoints } from './supportRules.js';

/** What the page remembers for its player: the ward's points left, when a hurt last came, and what Recovery owes. */
const freshMemory = () => ({ ward: 0, hurtAt: -Infinity, recovery: new RecoveryDues() });
let memory = freshMemory();
let now = () => performance.now() / 1000;

/** Whether the hurt in hand is an enemy's spell, or a round of what one left. A player's spell is not one. */
const foeSpellLanding = () =>
  !pendingPlayerBlow() && !foeHarmLanding()?.foe?.isPlayer && (servedHurtLanding() || !!foeHarmLanding());
/** Whether the hurt in hand is an enemy's: a blow, a shot or a spell. */
const foeHurtLanding = () => {
  const blow = pendingPlayerBlow();
  return blow ? !blow.attacker?.isPlayer : foeSpellLanding();
};

/** How many enemies that fight the player stand near enough for Hold Fast. */
function foesNear() {
  const door = playerDoor();
  const feet = door?.feet?.();
  if (!door || !feet) return 0;
  return door.foes().filter((foe) => {
    const at = foeAlerted(foe) ? foe.ai.feet : null;
    return !!at && Math.hypot(at[0] - feet[0], at[1] - feet[1], at[2] - feet[2]) <= HOLD_FAST_M;
  }).length;
}

/**
 * What Bracing, Spellguard and Hold Fast leave of a hurt of `damage` on the player. Each asks the guards' room
 * (powerCeiling.js), so they stand under the loot's one top with its other guards.
 * @param {any} entity @param {number} damage @returns {number}
 */
export function supportTaken(entity, damage) {
  let left = damage;
  const cut = (/** @type {number} */ less) => {
    if (less > 0) left *= 1 - guardRoom(less, 'loot') / 100;
  };
  const bracing = entitySupport(entity, 'bracing');
  if (bracing > 0) cut(bigHitLess(left, entity.maxHealth, bracing));
  if (foeSpellLanding()) cut(entitySupport(entity, 'spellguard'));
  const holdFast = entitySupport(entity, 'holdFast');
  if (holdFast > 0 && foeHurtLanding()) cut(holdFastLess(holdFast, foesNear()));
  return left;
}

/** The points the player's ward holds now: whole again once no hurt has come for a time. @param {any} entity */
function wardHeld(entity) {
  const most = wardPoints(entitySupport(entity, 'ward'), entity.maxHealth);
  if (now() - memory.hurtAt >= WARD_BACK_S) memory.ward = most;
  return Math.min(memory.ward, most);
}

/**
 * What the player's ward leaves of a hurt of `damage`, after every share. Each hurt starts the ward's wait again.
 * @param {any} entity @param {number} damage @returns {number}
 */
export function wardTaken(entity, damage) {
  const held = wardHeld(entity);
  const kept = Math.min(held, damage);
  memory.ward = held - kept;
  memory.hurtAt = now();
  return damage - kept;
}

/**
 * An enemy's hit took `took` of the player's health: Recovery gives its share back over time. A killing hit that a death
 * save turned aside gives nothing back.
 * @param {any} entity @param {number} took @param {boolean} saved @param {boolean} foeBlow whether it was an enemy's blow
 */
export function recoverHurt(entity, took, saved, foeBlow) {
  const share = entitySupport(entity, 'recovery');
  if (!(share > 0) || saved || !(took > 0) || !(foeBlow || foeSpellLanding())) return;
  memory.recovery.add((took * share) / 100, now());
}

/** Gives the player what Recovery owes by now. The debt ends with the player's life. @param {any} entity */
export function payRecovery(entity) {
  if (!memory.recovery.hits.length || !memoryHeldFor(entity)) return;
  if (!(entity.health > 0)) return void memory.recovery.drop();
  healMine(entity, memory.recovery.take(now()));
}

/** The HUD's chip for the player's ward: its points while it stands, else the seconds until it is whole. @param {any} entity */
export function supportChips(entity) {
  if (!memoryHeldFor(entity) || !(entitySupport(entity, 'ward') > 0)) return [];
  const points = wardHeld(entity);
  const seconds = Math.max(1, Math.ceil(memory.hurtAt + WARD_BACK_S - now()));
  return [
    {
      key: 'ward',
      set: 'legendary',
      name: t('loot.name.ward', 'Ward'),
      text: points > 0 ? String(points) : `${seconds}s`,
      state: points > 0 ? 'active' : 'recovering',
    },
  ];
}

/** Tests only: a fresh memory, on a clock of the test's own in seconds. @param {(() => number) | null} [clock] */
export function _resetSupportGuardsForTests(clock = null) {
  memory = freshMemory();
  now = clock ?? (() => performance.now() / 1000);
}

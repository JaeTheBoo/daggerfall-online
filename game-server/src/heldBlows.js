// A held foe's blow at another held foe (ledFoes.js). An ally, a town's defender, a summon and a companion fight
// foes, never a player, and a hostile foe fights them back. The page that leads the swinger says when its blow comes
// due and at which held foe (`swing` with `at`). The server rolls it on its own two sheets, lands it, and answers that
// page what it did (`maul`); the health and the death go to every page in the foes' records. So no page says how
// hard one foe hit another, or that it fell.
import { take } from './bucket.js';
import { ledReaches, LED_SWING_S } from './ledFoes.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { bumpAtkCount } from '../../src/characters/enemy/enemyTargets.js';
import { chooseEnemyWeapon, dropWeaponIfTargetImmune } from '../../src/combat/formulas.js';
import { entityIsParalyzed } from '../../src/systems/effects.js';
import { blowScaled } from '../../src/ai/foeBlows.js';

/** The team a foe stands on when its sheet names none: the players' enemy. */
const NO_TEAM = 'PlayerEnemy';
/** The side a held foe fights on, as its page's own target rule reads it (enemyTargets.js). */
export const heldSide = (f) => f?.entity?.team ?? NO_TEAM;
/** Whether a held foe fights for the players: its page asked for it as an ally. */
export const heldAlly = (f) => heldSide(f) === 'PlayerAlly';

/**
 * The build record of an ally its page asked for (gsWire.js readGsStand `al`): it fights on its asker's side, at
 * the level its maker named where the ask carries one, and wears nothing a foe of the street wears.
 * @param {any} record @param {{ level?: number }} ask
 */
export function allyRecord(record, ask) {
  delete record.street;
  record.ally = true;
  if (ask.level != null) record.allyLevel = ask.level;
  return record;
}

/**
 * A seat's word that led foe `swing.i`'s blow at held foe `swing.at` came due (gsWire.js readGsSwing). Only the page
 * that leads the swinger says so, and only at a living held foe of another side. A foe the server holds paralysed
 * swings at nobody, and no foe swings at one target quicker than LED_SWING_S. Reach is between the feet the two were
 * last reported on. The roll is the room's one roll of a foe's blow (foes.js blowRoll), on the struck foe's sheet.
 * An ally's blow is its asker's: the kill, the fighters and the body's loot. Any other foe's is nobody's.
 * Answers the `maul` frame the seat was sent, or null for a swing refused.
 * @param {any} room the room's foes @param {any} seat @param {{ i: number, at: number }} swing @param {number} nowMs
 */
export function heldSwingAt(room, seat, swing, nowMs) {
  const f = room.rest.get(swing.i);
  const t = room.rest.get(swing.at);
  if (!f?.led || f.dead || f.asker !== (seat.account ?? seat)) return null;
  if (!t?.led || t.dead || t === f || heldSide(t) === heldSide(f)) return null;
  if (f.entity.activeEffects?.length > 0 && entityIsParalyzed(f.entity)) return null;
  let bank = (f.ledBanks ??= new WeakMap()).get(t);
  if (!bank) f.ledBanks.set(t, (bank = { n: 1, at: nowMs }));
  if (!take(bank, nowMs, 1 / LED_SWING_S, 1)) return null;
  // the clock's mark: this foe swung, so its page is not keeping it from fighting
  f.ledSwungMs = nowMs;
  f.a = bumpAtkCount(f.a, false);
  const maul = { t: 'maul', i: f.i, at: t.i, d: 0 };
  if (!ledReaches(f, t.ai.feet)) maul.far = 1;
  else {
    const by = heldAlly(f) ? seat : null;
    // a target no blade of this metal bites is struck bare-handed, as its page's own blow at a foe has it
    const weapon = chooseEnemyWeapon(dropWeaponIfTargetImmune(f.entity.weapon, t.entity), ENEMY_BASICS[f.t]);
    let dose = null;
    const rolled = room.blowRoll(f, t.entity, weapon, { onInflictPoison: (_attacker, _target, poison) => (dose = poison) });
    maul.d = room._land(t, by, blowScaled(f.ai, Math.max(0, rolled)), nowMs, { kind: 'melee', weapon });
    if (dose != null) room._dose(t, by, dose);
  }
  seat.send?.(maul);
  return maul;
}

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
import { hasBowAttack } from '../../src/scenes/hostCombat.js';

/** How far a held foe's shaft is believed to fly to another held foe, in metres: a bow foe's band, and the flight. */
export const HELD_SHAFT_M = 70;

/** A foe of the server's own was struck by held ally `a`: it turns on the ally (allyHunt.js allyHunted). */
const allyStruck = (t, a, nowMs) => {
  t.allyBy = a;
  t.allyByMs = nowMs;
};

/** The team a foe stands on when its sheet names none: the players' enemy. */
const NO_TEAM = 'PlayerEnemy';
/** The side a held foe fights on, as its page's own target rule reads it (enemyTargets.js). */
export const heldSide = (f) => f?.entity?.team ?? NO_TEAM;
/** Whether a held foe fights for the players: its page asked for it as an ally. */
export const heldAlly = (f) => heldSide(f) === 'PlayerAlly';

/**
 * How many of an account's asked foes a frame must still carry fight on one side: its allies, or its foes. Each
 * side has the asker's most of its own, so a town's defenders take no raider's place among the foes the room holds.
 * @param {any} rest the room's encounters (restEncounters.js) @param {unknown} who @param {boolean} ally
 */
export function heldOnSide(rest, who, ally) {
  let n = rest.building.get(who) ?? 0;
  for (const f of rest.byId.values()) if (f.asker === who && !(f.dead && f.told) && heldAlly(f) === ally) n++;
  return n;
}

/** Whether a held foe's shaft reaches another: the two no further apart than a shaft flies. */
const shaftReaches = (f, t) => Math.hypot(t.ai.feet[0] - f.ai.feet[0], t.ai.feet[1] - f.ai.feet[1], t.ai.feet[2] - f.ai.feet[2]) <= HELD_SHAFT_M;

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

/** The server's own foe a swing names (`fo`, `xs` a rest's encounter), or the held foe it names (`at`). */
const struckOf = (room, swing) => (swing.fo == null ? room.rest.get(swing.at) : swing.xs ? room.rest.get(swing.fo) : room.foes[swing.fo]);
/** Whether a led foe may swing at `t`: a held foe of another side for a blade, or one the server's own brain runs,
 *  which only an ally strikes. A shaft strays into whatever held foe it meets. */
const strikes = (f, t, on, shaft) => (on ? !t.led && heldAlly(f) && !heldAlly(t) : t.led && (shaft || heldSide(t) !== heldSide(f)));

/**
 * A seat's word that led foe `swing.i`'s blow at held foe `swing.at` came due (gsWire.js readGsSwing), or at one of
 * the server's own foes (`fo`). Only the page that leads the swinger says so, at a living foe it may strike. A foe
 * held paralysed swings at nobody, and none swings at one target quicker than LED_SWING_S. Reach is between the two
 * foes' feet, and the roll is the room's one roll of a foe's blow (foes.js blowRoll). With `shaft` it is a bow foe's
 * shaft that met the foe. An ally's blow on a foe is its asker's: the kill, the fighters and the body's loot, and a
 * foe of the server's own then hunts the ally (allyHunt.js). Any other is nobody's. Answers the `maul` frame the
 * seat was sent, or null for a swing refused.
 */
export function heldSwingAt(room, seat, swing, nowMs) {
  const f = room.rest.get(swing.i);
  const on = swing.fo != null;
  const t = struckOf(room, swing);
  if (!f?.led || f.dead || f.asker !== (seat.account ?? seat)) return null;
  const shaft = swing.shaft === true;
  if (!t || t.dead || t === f || !strikes(f, t, on, shaft)) return null;
  if (f.entity.activeEffects?.length > 0 && entityIsParalyzed(f.entity)) return null;
  if (shaft && !hasBowAttack(ENEMY_BASICS[f.t])) return null;
  let bank = (f.ledBanks ??= new WeakMap()).get(t);
  if (!bank) f.ledBanks.set(t, (bank = { n: 1, at: nowMs }));
  if (!take(bank, nowMs, 1 / LED_SWING_S, 1)) return null;
  // the clock's mark: this foe swung, so its page is not keeping it from fighting
  f.ledSwungMs = nowMs;
  f.a = bumpAtkCount(f.a, false);
  const maul = on ? { t: 'maul', i: f.i, fo: t.i, ...(t.enc ? { xs: 1 } : {}), d: 0 } : { t: 'maul', i: f.i, at: t.i, d: 0 };
  if (!(shaft ? shaftReaches(f, t) : ledReaches(f, t.ai.feet))) maul.far = 1;
  else {
    const by = heldAlly(f) && !heldAlly(t) ? seat : null;
    // a target no blade of this metal bites is struck bare-handed, as its page's own blow at a foe has it; a shaft
    // is rolled on the bow, as the room's own shaft at a seat is
    const weapon = shaft ? f.entity.weapon : chooseEnemyWeapon(dropWeaponIfTargetImmune(f.entity.weapon, t.entity), ENEMY_BASICS[f.t]);
    let dose = null;
    const rolled = room.blowRoll(f, t.entity, weapon, { onInflictPoison: (_attacker, _target, poison) => (dose = poison) });
    maul.d = room._land(t, by, Math.max(0, rolled), nowMs, { kind: shaft ? 'arrow' : 'melee', weapon });
    if (dose != null) room._dose(t, by, dose);
    if (on) allyStruck(t, f, nowMs);
  }
  seat.send?.(maul);
  return maul;
}

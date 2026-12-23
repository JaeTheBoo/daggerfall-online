// A seat's powers that answer a blow the server rolled, from the seat's own record and the page's own power code
// (src/systems/loot/lootPowers.js, sigil/sigilSetPowers.js): the loot's follow-ups and Ruhn's Cleave on a blow the
// seat landed (Many Endings, Open Hand, Chain Lightning, Earthshaker, Dragonfire, Hammerfall), and the thorns and
// Spite it wears on a foe's blow that took its health. The page lands none on a blow the server rolled. The room is
// the powers' door while they run: its live foes, its walls, and a hurt that lands as the seat's blow, its number
// told to the seat. A set wakes at the seat's own Renown.
import { playerDoor, setPlayerDoor, takeOwed } from '../../src/systems/playerDoor.js';
import { bossStrike } from '../../src/systems/bossTraits.js';
import { lootFollowUps, lootThorns } from '../../src/systems/loot/lootPowers.js';
import { asSetSeat, setCleave, setSpite } from '../../src/systems/sigil/sigilSetPowers.js';
import { foeDamageScaled } from '../../src/combat/formulas.js';
import { beforeArmourTimes } from '../../src/combat/hitBeforeArmour.js';
import { isHandWraps } from '../../src/characters/handWrapsIds.js';
import { heldAlly } from './heldBlows.js';

/** A power's own blow, for a foe's boss traits: no weapon's, as a spell's rider lands (spells.js `_acts`). */
export const POWER_BLOW = Object.freeze({ kind: 'spell' });
/** The longest power name a `fu` frame carries. */
export const FOLLOW_UP_WORD_MAX = 40;

/** The room as a power's door for `seat`: the live foes it may reach, never another seat's ally, and its walls. */
function doorOf(room, seat, nowMs) {
  const own = seat.account ?? seat;
  return {
    foes: () => room.spells._live().filter((f) => !heldAlly(f) || f.asker === own),
    feet: () => seat.shadow?.motor?.pos ?? null,
    player: () => seat.sheet,
    clear: (a, b) => room._clear(a, b),
    hurtFoe: (f, n, word) => {
      if (!f || f.dead || !(n >= 1)) return;
      const d = room._land(f, seat, Math.round(n), nowMs, POWER_BLOW, { power: word || 'a power' });
      // the number its page shows, tagged with the power's name, as its own follow-up shows it
      if (word && d > 0) seat.send?.({ t: 'fu', i: f.i, ...(f.enc ? { xs: 1 } : {}), d: Math.round(d * 100) / 100, w: String(word).slice(0, FOLLOW_UP_WORD_MAX) });
    },
  };
}

/** Runs `fn` with the room as the powers' door for `seat`, and the door before it back after. */
function throughRoom(room, seat, nowMs, fn) {
  const was = playerDoor();
  setPlayerDoor(doorOf(room, seat, nowMs));
  try {
    fn();
  } finally {
    setPlayerDoor(was);
  }
}

/**
 * The seat's blow, rolled at `dmg` on foe entity `target` with `weapon`, landed: the loot's follow-ups and the
 * Cleave ride it, as the page's strike listener hears its own blow (formulas.js), before the blow comes off the
 * foe. A fist's wraps are no weapon to them, and carry their own powers.
 */
export function seatFollowUps(room, seat, target, dmg, weapon, nowMs) {
  if (!(dmg > 0) || !seat.sheet || !target) return;
  const wraps = isHandWraps(weapon) ? weapon : null;
  throughRoom(room, seat, nowMs, () => {
    lootFollowUps(seat.sheet, target, dmg, wraps ? null : weapon, { wraps, blow: true });
    asSetSeat(seat.renown, () => setCleave(seat.sheet, target, dmg, wraps ? null : weapon));
  });
}

/** The door a relay body's blow runs its powers through: no foe record stands near a body the relay runs. */
const RELAY_DOOR = Object.freeze({ foes: () => [], feet: () => null, clear: () => false, hurtFoe() {} });

/**
 * A record's blow rolled at `dmg` on a relay body's stand-in `e` (bossBlows.js) with `weapon`: what its follow-ups add.
 * The page owes a body no foe record holds the struck one's own follow-up (Many Endings, Open Hand, Dragonfire's burn,
 * a path's second blow) and sends it in the blow's one claim (playerDoor.js oweFoe), resisted as the blow `kind` is;
 * the reach on others finds none. So here, from the record.
 */
export function bodyFollowUps(sheet, e, dmg, weapon, kind) {
  if (!(dmg > 0) || !sheet || !e) {
    takeOwed(e);   // a path's owing on a miss rides nothing
    return 0;
  }
  const wraps = isHandWraps(weapon) ? weapon : null;
  const was = playerDoor();
  setPlayerDoor({ ...RELAY_DOOR, player: () => sheet });
  try {
    lootFollowUps(sheet, e, dmg, wraps ? null : weapon, { wraps, blow: true });
  } finally {
    setPlayerDoor(was);
  }
  const owed = takeOwed(e);
  return owed > 0 ? bossStrike(e, owed, { kind, weapon: wraps ? null : weapon }).damage : 0;
}

/**
 * Foe `f`'s blow or shaft at the seat, as the server rolled and counted it (`harm`, its count's word `w`): the thorns
 * the seat wears return their share of the hit as it was before armour (`resolution`, what the formula said of the
 * blow), then Spite's share goes back. A blow the count did not take, of a staff member's /god or a seat out of the
 * fight, took no health, and is paid nothing.
 */
export function seatThorns(room, seat, f, harm, nowMs, resolution = null) {
  if (!(harm?.dmg > 0) || !harm.w || !seat.sheet || !f || f.dead) return;
  throughRoom(room, seat, nowMs, () => {
    // what the blow took, at the foe's own scale, as the seat's count took it
    const took = foeDamageScaled(f.entity, harm.dmg);
    lootThorns(seat.sheet, f.entity, took * beforeArmourTimes(resolution));
    asSetSeat(seat.renown, () => setSpite(seat.sheet, f.entity, took));
  });
}

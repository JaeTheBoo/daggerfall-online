// A seat's powers that answer a blow the server rolled, from the seat's own record and the page's own power code
// (src/systems/loot/lootPowers.js, sigil/sigilSetPowers.js): the loot's follow-ups and Ruhn's Cleave on a blow the
// seat landed (Many Endings, Open Hand, Chain Lightning, Earthshaker, Dragonfire, Hammerfall, a Wearying drain), and the thorns and
// Spite it wears on a foe's blow that took its health. The page lands none on a blow the server rolled. Such a blow,
// a kill and a cast also leave what the seat's next blows are weighed by (Riposte, Rampage, the Discipline), kept in
// the seat's own memory (seatRolls.js). The room is the powers' door while they run: its live foes, its walls, and a
// hurt that lands as the seat's blow, its number told to the seat.
import { playerDoor, setPlayerDoor, takeOwed } from '../../src/systems/playerDoor.js';
import { bossStrike } from '../../src/systems/bossTraits.js';
import { lootFollowUps, lootShotReturned, lootThorns } from '../../src/systems/loot/lootPowers.js';
import { setCast, setCleave, setHurtKept, setKillKept, setSpite } from '../../src/systems/sigil/sigilSetPowers.js';
import { foeDamageScaled } from '../../src/combat/formulas.js';
import { beforeArmourTimes } from '../../src/combat/hitBeforeArmour.js';
import { isHandWraps } from '../../src/characters/handWrapsIds.js';
import { drainFoeFatigue } from '../../src/characters/enemy/foeFatigue.js';
import { asCrowdOf } from '../../src/systems/loot/foesFighting.js';
import { heldAlly } from './heldBlows.js';
import { ledFatigueDrain } from './ledFoes.js';
import { foesNear } from './seatGuards.js';
import { asSeat } from './seatRolls.js';
import { askTier } from './tierFoes.js';
import { noteCast } from '../../src/systems/specialGems/attackNotes.js';
import { passSpellsOn } from '../../src/systems/specialGems/contagion.js';
import { killGems } from '../../src/systems/specialGems/killGems.js';
import { gemMeansOf } from './gemMeans.js';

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
    wounds: { book: room.wounds?.of(seat), at: nowMs },
    drainFatigue: (f, n) => (f.led ? ledFatigueDrain(f, n) : drainFoeFatigue(f, n)), // a led foe's brain is its page's
    gems: gemMeansOf(room, seat, nowMs),
    hurtFoe: (f, n, word) => {
      if (!f || f.dead || !(n >= 1)) return;
      const d = room._land(f, seat, Math.round(n), nowMs, POWER_BLOW, { power: word || 'a power' });
      // the number its page shows, tagged with the power's name, as its own follow-up shows it
      if (word && d > 0) seat.send?.({ t: 'fu', i: f.i, ...(f.enc ? { xs: 1 } : {}), d: Math.round(d * 100) / 100, w: String(word).slice(0, FOLLOW_UP_WORD_MAX) });
    },
  };
}

/**
 * Runs `fn` with the room as the powers' door for `seat`, and the door before it back after. `door` narrows the room's.
 * @param {any} room @param {any} seat @param {number} nowMs @param {() => void} fn @param {object} [door]
 */
export function throughRoom(room, seat, nowMs, fn, door = {}) {
  const was = playerDoor();
  setPlayerDoor({ ...doorOf(room, seat, nowMs), ...door });
  try {
    fn();
  } finally {
    setPlayerDoor(was);
  }
}

/** Runs `fn` as the seat, with the room as the scene its powers act in. @param {any} room @param {any} seat
 *  @param {number} nowMs @param {() => void} fn */
export const asSeatInRoom = (room, seat, nowMs, fn) => throughRoom(room, seat, nowMs, () => asSeat(seat.sheet, fn));

/**
 * The seat's blow, rolled at `dmg` on foe entity `target` with `weapon`, landed: the loot's follow-ups and the
 * Cleave ride it, as the page's strike listener hears its own blow (formulas.js), before the blow comes off the
 * foe. A fist's wraps are no weapon to them, and carry their own powers. `came` says how the blow came, as the page's
 * listener hears it: whether from `behind`, and its `landing` (formulas.js registerPlayerStrikeListener).
 */
export function seatFollowUps(room, seat, target, dmg, weapon, nowMs, came = {}) {
  if (!(dmg > 0) || !seat.sheet || !target) return;
  const wraps = isHandWraps(weapon) ? weapon : null;
  throughRoom(room, seat, nowMs, () => {
    lootFollowUps(seat.sheet, target, dmg, wraps ? null : weapon, { wraps, blow: true, ...came });
    setCleave(seat.sheet, target, dmg, wraps ? null : weapon);
  });
}

/** The door a relay body's blow runs its powers through: no foe record stands near a body the relay runs. */
const RELAY_DOOR = Object.freeze({ foes: () => [], feet: () => null, clear: () => false, hurtFoe() {} });

/**
 * A record's blow rolled at `dmg` on a relay body's stand-in `e` (bossBlows.js) with `weapon`: what its follow-ups add.
 * The page owes a body no foe record holds the struck one's own follow-up (Many Endings, Open Hand, Dragonfire's burn,
 * a path's second blow) and sends it in the blow's one claim (playerDoor.js oweFoe), resisted as the blow `kind` is;
 * the reach on others finds none. So here, from the record. `came` is seatFollowUps' own.
 */
export function bodyFollowUps(sheet, e, dmg, weapon, kind, came = {}) {
  if (!(dmg > 0) || !sheet || !e) {
    takeOwed(e);   // a path's owing on a miss rides nothing
    return 0;
  }
  const wraps = isHandWraps(weapon) ? weapon : null;
  const was = playerDoor();
  setPlayerDoor({ ...RELAY_DOOR, player: () => sheet });
  try {
    lootFollowUps(sheet, e, dmg, wraps ? null : weapon, { wraps, blow: true, ...came });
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
    setSpite(seat.sheet, f.entity, took);
  });
  seatHurt(room, seat, harm.w, nowMs);
}

/**
 * The count took a foe's blow at the seat, its word `w` (seatVitals.js harm): Riposte's window, Blood for Blood's stack
 * and the Wrath are the seat's from it. The Wrath's Nova reaches the room's own foes. A foe its page leads took the
 * page's own Nova already, which the server lands as the page tells it (ledFoes.js ledDeclared).
 */
function seatHurt(room, seat, w, nowMs) {
  const blow = seat.vitals?.blows.find((/** @type {any} */ kept) => kept.w === w);
  if (!blow) return;
  const foes = () => doorOf(room, seat, nowMs).foes().filter((f) => !f.led);
  throughRoom(room, seat, nowMs, () => asSeat(seat.sheet, () => setHurtKept(seat.sheet, blow.hp, blow.hp - blow.d)), { foes });
}

/**
 * The seat killed `foe` (killPay.js): the Rampage rises, No Escape marks the next foe, and the shot that a tolling
 * weapon felled it with is a round of the seat's again, as its page lays it back in the pack.
 */
export function seatKill(room, seat, foe, nowMs) {
  if (!seat?.sheet || !foe?.entity) return;
  throughRoom(room, seat, nowMs, () =>
    asSeat(seat.sheet, () => {
      setKillKept(seat.sheet, foe.entity);
      killGems(seat.sheet, foe.entity, foe.ai.feet, room.rolls);
      if (lootShotReturned(seat.sheet, foe.entity)) room.shots?.gained(seat, 1);
    }),
  );
}

/**
 * `foe` fell, whoever's blow it was: each seat's lasting spells on it go on to the next foe, where the seat wears
 * Contagion.
 */
export function spellsPassOn(room, foe, nowMs) {
  const casters = new Set((foe.entity.activeEffects ?? []).map((/** @type {any} */ kept) => kept?.caster));
  for (const { seat } of room.bodies ?? [])
    if (seat.sheet && casters.has(seat.sheet))
      throughRoom(room, seat, nowMs, () => asSeat(seat.sheet, () => passSpellsOn(seat.sheet, foe.entity, foe.ai.feet)));
}

/** A spell left the hands of `sheet`, its cast `cost` magicka: the Discipline arms its next weapon blow with the element,
 *  and the special gems note it. */
export const castTold = (sheet, spell, cost) =>
  asSeat(sheet, () => {
    setCast(sheet, spell, cost);
    noteCast(sheet, spell);
  });

/** Whether live foe `f` fights the seat: it hunts it, or a page leads it, whose brain is not here to ask. */
const fights = (f, seat) => f.led || f.target === seat;

/**
 * Runs `fn`, a roll of the seat's, with the room's own count of the foes that fight it near by, which Outnumbered reads.
 * Answers what `fn` answers.
 * @template T @param {any} room @param {any} seat @param {() => T} fn @returns {T}
 */
export const inCrowd = (room, seat, fn) =>
  asCrowdOf((metres) => foesNear((room.spells?._live() ?? []).filter((f) => fights(f, seat)), seat.shadow?.motor?.pos, metres), fn);

/**
 * Whether the seat's body stands in the open sea, as the word a roll takes (seatRolls.js asSeat): the tiered ground
 * under it, which its page reads for the Eltheric Tidemail.
 */
export const seatAtSea = (room, seat) => () => askTier(room.level, seat.shadow?.anchored ? seat.shadow.motor.pos : null, {})?.ground === 'sea';

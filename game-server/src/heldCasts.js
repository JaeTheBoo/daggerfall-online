// A held foe's spell (`fcast`), as the page that leads the foe tells it (scenes/gsFoeCasts.js). A held foe's casts
// are its page's to make, since only a page sees the ground it stands on. Where its spell's area meets other held
// foes, or its spell turns back off its player's Spell Reflection, the server lands the spell itself, from the spells
// its own copy of the caster was built with, on its own sheets: so no page says what one foe's spell did to another,
// or to itself. Its rounds are then the room's to run (spells.js step), as every other effect a held foe holds.
import { take } from './bucket.js';
import { CAST_FLOOR_S, CAST_BANK } from './spells.js';
import { heldAlly } from './heldBlows.js';
import { heldDrink } from './heldAbsorb.js';
import { applySpell, entityIsParalyzed } from '../../src/systems/effects.js';
import { GEM_EFFECTS } from '../../src/systems/specialGems/effectNumbers.js';
import { sentBack, wearsReflect } from '../../src/systems/specialGems/reflectGem.js';
import { asSeat } from './seatRolls.js';
import { silenceBlocksCast } from '../../src/systems/mysticism.js';
import { hasMagickaToCast } from '../../src/characters/enemy/enemyCasting.js';
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { EXPLOSION_RADIUS } from '../../src/systems/spellcast.js';
import { CAPSULE_HEIGHT } from '../../src/player/motor.js';

/** How far past an area's sphere a struck foe may be reported, in metres: its body, and the reports' lag. */
export const FOE_CAST_SLACK_M = 2;
/** How far from the seat's body a foe whose spell turned back off it may stand: the longest a foe's spell flies. */
export const FOE_TURNED_M = 70;
/** How far past its sphere a struck foe may be from the seat an area at range was loosed at, in metres: where it
 *  met the seat's body, its lag, and the struck foe's body. */
export const FOE_BURST_SLACK_M = 4;

/** How many of one foe's spells the gem of Reflect may turn in a row, on its page's word: past them it is held to its
 *  own chance, of the quickest casts there are. */
const GEM_TURNS_BANK = 3;

/** A spell's range that is its caster alone. */
const CASTER_ONLY = 0;
/** A foe's middle, where its own cast leaves from and an area about it goes off (enemyCasting.js castEnemySpell). */
const middleOf = (f) => [f.ai.feet[0], f.ai.feet[1] + (f.ai.centreOffset ?? (f.ai.height ?? CAPSULE_HEIGHT) / 2), f.ai.feet[2]];
const apart = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

/**
 * A seat's word of its own held foe's spell (gsWire.js readGsFoeCast). Only the page that leads the caster says it,
 * of a spell the server's copy of the caster holds, while that copy can cast: not silenced, not paralysed, with
 * magicka, no quicker than a seat may cast. An area (`on`) lands on each held foe its sphere meets with nothing
 * between: one about the caster goes off at its middle, one at range where it met the seat it hunts, as a foe's
 * missile hunts its page's player. A spell turned back (`rf`) lands on the caster, while the server sees a Spell
 * Reflection, or for 2 the gem of Reflect, on the seat it was cast at. A spell on itself (`me`) is one cast on its
 * caster alone, which lands on it. One its seat drank (`ab`) credits the seat's magicka what it gave back, at its most. An ally's spell on a foe is
 * its asker's blow; any other is nobody's. Answers how many it landed on, or null for a word refused.
 * @param {any} room the room's foes @param {any} seat @param {{ i: number, sp: number, on: number[], rf?: 1|2, me?: true, ab?: true }} cast @param {number} nowMs
 */
export function heldCastAt(room, seat, cast, nowMs) {
  const f = room.rest.get(cast.i);
  if (!f?.led || f.dead || f.asker !== (seat.account ?? seat)) return null;
  const spell = f.entity.spells?.find((s) => s?.index === cast.sp) ?? null;
  if (!spell || !castable(f)) return null;
  const turned = cast.rf != null;
  const whole = cast.rf === 2;
  const self = cast.me === true;
  const area = spell.rangeType === 3 || spell.rangeType === 4;
  const body = seat.shadow?.anchored ? seat.shadow.motor : null;
  // one its seat's Spell Absorption drank (`ab`): the seat stood within the spell's flight of its caster
  if (cast.ab === true && (turned || !body || apart(body.pos, f.ai.feet) > FOE_TURNED_M)) return null;
  if (cast.ab === true && !cast.on.length) return drankOnly(room, seat, f, spell, nowMs);
  if (turned ? !turnsBack(room, seat, f, whole, nowMs) : self ? spell.rangeType !== CASTER_ONLY : !area || !cast.on.length || (spell.rangeType === 4 && !body)) return null;
  let bank = f.castBank;
  if (!bank) bank = f.castBank = { n: CAST_BANK, at: nowMs };
  if (!take(bank, nowMs, 1 / CAST_FLOOR_S, CAST_BANK)) return null;
  if (whole && !gemMayTurn(f, nowMs)) return null;
  // the cast is spent as its page spent it: priced off the seat it was cast near, as the room's own foe's cast is
  f.entity.magicka = Math.max(0, (f.entity.magicka ?? 0) - calculateCastCost(spell, seat.sheet ?? f.entity, { portMods: false, online: true }).sp);
  if (cast.ab === true) room.vitals?.gain(seat, { m: heldDrink(room, seat, spell, nowMs) }, nowMs);
  const spells = room.spells;
  const caster = { entity: f.entity, sinks: spells._sinks(f, null, f.entity, spell.element ?? null) };
  if (turned || self) {
    const back = turned ? sentBack(spell, f.entity, whole) : undefined;
    if (back !== null) applySpell(spell, f.entity.level, f.entity, caster.sinks, room.rolls, caster, back);
    spells._hold(f, null);
    return 1;
  }
  const from = spell.rangeType === 4 ? [body.pos[0], body.pos[1] + CAPSULE_HEIGHT / 2, body.pos[2]] : middleOf(f);
  const reach = EXPLOSION_RADIUS + (spell.rangeType === 4 ? FOE_BURST_SLACK_M : FOE_CAST_SLACK_M);
  let n = 0;
  for (const i of cast.on) {
    const t = room.rest.get(i);
    if (!t?.led || t.dead || t === f || apart(middleOf(t), from) > reach || !room.sees(from, middleOf(t))) continue;
    const by = heldAlly(f) && !heldAlly(t) ? seat : null;
    applySpell(spell, f.entity.level, t.entity, spells._sinks(t, by, f.entity, spell.element ?? null, { source: by ? { companion: f.t, called: true } : null }), room.rolls, caster);
    spells._hold(t, by);
    n++;
  }
  spells._hold(f, null);
  return n;
}

/** Whether the server's copy of a foe can cast now, as its page's gates have it: magicka, no silence, no paralysis. */
const castable = (f) => hasMagickaToCast(f.entity) && !silenceBlocksCast(f.entity) && !entityIsParalyzed(f.entity);

/**
 * A held foe's spell its seat drank, which met no held foe: spent off its bank and its copy's magicka as any other
 * cast, and the most it gave back credited to the seat's magicka (heldAbsorb.js). A spell the seat's record could not
 * have drunk is refused. Answers 0, the held foes it landed on, or null.
 */
function drankOnly(room, seat, f, spell, nowMs) {
  const n = heldDrink(room, seat, spell, nowMs);
  const bank = (f.castBank ??= { n: CAST_BANK, at: nowMs });
  if (!(n > 0) || !take(bank, nowMs, 1 / CAST_FLOOR_S, CAST_BANK)) return null;
  f.entity.magicka = Math.max(0, (f.entity.magicka ?? 0) - calculateCastCost(spell, seat.sheet ?? f.entity, { portMods: false, online: true }).sp);
  room.vitals?.gain(seat, { m: n }, nowMs);
  return 0;
}

/** Whether the gem of Reflect may have turned one more spell of held foe `f`. */
function gemMayTurn(f, nowMs) {
  const bank = (f.gemTurns ??= { n: GEM_TURNS_BANK, at: nowMs });
  return take(bank, nowMs, GEM_EFFECTS.reflect.chance / 100 / CAST_FLOOR_S, GEM_TURNS_BANK);
}

/** Whether a held foe's spell may have turned back off the seat: the server sees a Spell Reflection on it, or for a
 *  `whole` one the gem of Reflect, and the caster stands within a spell's flight of its body. */
function turnsBack(room, seat, f, whole, nowMs) {
  const body = seat.shadow?.anchored ? seat.shadow.motor : null;
  if (!body || apart(body.pos, f.ai.feet) > FOE_TURNED_M) return false;
  if (whole) return !!seat.sheet && asSeat(seat.sheet, () => wearsReflect(seat.sheet));
  const spells = room.spells;
  return spells._wardChance(seat, spells._seat(seat, nowMs), nowMs) > 0;
}

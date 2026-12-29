// Led foes: a foe stood in a room the server has no walls for (a cell of open country, a town's streets). The server
// builds it and holds its sheet, its health, every blow on it, every blow it lands and its body's loot. Its page moves
// it and says when its blow comes due, since only a page has the ground it walks on. So a page cannot say what a foe
// is worth, how hard it was hit or how hard it hits, but it can still keep its own foe away from itself.
import { take } from './bucket.js';
import { LED_STAND_M, ledStandOff } from '../../src/net/ledStandLaw.js';
import { bumpAtkCount } from '../../src/characters/enemy/enemyTargets.js';
import { HIT_HZ_MAX } from '../../src/net/wire.js';
import { entityIsParalyzed } from '../../src/systems/effects.js';
import { resetMeleeTimer } from '../../src/characters/enemy/enemyAttack.js';
import { revenantDown } from './ledRevenant.js';
import { unveil } from './seatConceal.js';
import { noteLedHeight, toldUnderRefuse } from './ledTold.js';
import { tell } from './measure.js';
import { clockCause, clockFinding, countUnasked } from './ledClockWhy.js';
import { BLOW_REFUSALS } from './refusalTally.js';
import { drainLeavesEmpty } from '../../src/characters/enemy/foeFatigue.js';

/** How far from its asker's body a led foe may be stood, in metres: a camp at the edge of sight. */
export { LED_STAND_M, ledStandOff };
/** The fastest a led foe's body is believed to move, in metres a second, and the slack a report's lag is given. */
export const LED_PACE_MPS = 40;
export const LED_SLACK_M = 3;
/** How near a led foe's feet must be to a seat's for its blow to reach, level and upward, in metres. */
export const LED_REACH_M = 4;
export const LED_UP_M = 3;
/** The least time between one led foe's blows at one seat, in seconds. */
export const LED_SWING_S = 0.5;
/** GS_HELD_SWINGS: `page`, a led foe swings when its page says, as it was; `log` counts the blows the clock would swing; `server` swings them. */
export const HELD_SWING_MODES = Object.freeze(['page', 'log', 'server']);
/** A led foe is in a fight with a seat this long after the seat's last blow on it, or its page's last swing at the seat. */
export const LED_FIGHT_MS = 12_000;
/** How near the clock counts a led foe in reach of a seat: a foe's own melee reach, and room for the reports' lag. */
export const LED_CLOCK_REACH_M = 2.5;
/** A seat's melee blow on a led foe says the two are in reach this long, wherever its page reports the foe. */
export const LED_MELEE_MS = 3000;
/** How long past a foe's slowest melee timer the clock waits for its page's word: the swing's wind-up, and the lag. */
export const LED_CLOCK_GRACE_MS = 2500;
/** The most led foes one report names. */
export const LED_REPORT_MAX = 16;
/**
 * GS_DECLARED: what a page's own number on a led foe meets. `log`: it stands, and the log names each with its kind.
 * `refuse`: it stands only where the server backs it with what it holds itself, whatever reason it names (ledTold.js).
 */
export const DECLARED_MODES = Object.freeze(['log', 'refuse']);
let declared = 'log';
/** This thread's GS_DECLARED, set as its rooms are made: by the game server's start or by a room worker's. */
export function setDeclared(/** @type {string | null | undefined} */ mode) {
  declared = mode === 'refuse' ? 'refuse' : 'log';
  return declared;
}
/** This thread's GS_DECLARED, for the other doors whose strict half it sets (allyBlows.js). */
export const declaredMode = () => declared;

/**
 * GS_STAND_FAR: what a led foe asked for past LED_STAND_M of its asker's body meets. `refuse`, the default: it is not
 * stood, and stays its page's own. `log`: it is stood, so its fight and its spoils are the server's, and the log says
 * how far off its spot was.
 */
export const STAND_FAR_LAWS = Object.freeze(['refuse', 'log']);
/** The law named by `v`, `refuse` where it names none. @param {unknown} v */
export function standFarFromEnv(v) {
  if (v == null || v === '') return 'refuse';
  if (!STAND_FAR_LAWS.includes(/** @type {string} */ (v))) throw new Error(`GS_STAND_FAR must be one of ${STAND_FAR_LAWS.join(', ')}`);
  return /** @type {'refuse' | 'log'} */ (v);
}
/** The law this process judges by. */
export const STAND_FAR = standFarFromEnv(globalThis.process?.env?.GS_STAND_FAR);

/** Why a led foe is not stood where it is asked, or null: it stands near the body that asks for it, or the law lets one past that stand. */
export function ledStandRefusal(body, ask, law = STAND_FAR) {
  return ledStandOff(body, ask).far && law !== 'log' ? 'too far from the asker' : null;
}

/**
 * A seat's report of where the led foes it asked for stand (gsWire.js readGsLed). Only its own are moved, and none
 * faster than a foe goes: a report past that moves the body as far as the pace allows. A dead one's row says where
 * its page laid its body (ledBodyLaid). Answers how many it moved.
 * @param {any} room the room's foes @param {any} seat @param {{ i: number, p: number[], y: number|null }[]} list @param {number} nowMs
 */
export function ledMoved(room, seat, list, nowMs) {
  const who = seat.account ?? seat;
  let moved = 0;
  for (const r of list) {
    const f = room.rest.get(r.i);
    if (!f?.led || f.asker !== who) continue;
    if (f.dead) {
      if (ledBodyLaid(room, seat, f, r.p)) moved++;
      continue;
    }
    const feet = f.ai.feet;
    const d = [r.p[0] - feet[0], r.p[1] - feet[1], r.p[2] - feet[2]];
    const far = Math.hypot(d[0], d[1], d[2]);
    const most = (LED_PACE_MPS * Math.max(0, nowMs - (f.ledAt ?? nowMs))) / 1000 + LED_SLACK_M;
    const k = far > most ? most / far : 1;
    if (k < 1) f.ledFar = (f.ledFar ?? 0) + 1;
    feet[0] += d[0] * k;
    feet[1] += d[1] * k;
    feet[2] += d[2] * k;
    if (r.y != null) f.ai.yaw = r.y;
    f.ai.moving = far > 0.05;
    f.ledAt = nowMs;
    noteLedHeight(f, nowMs);
    moved++;
  }
  return moved;
}

/**
 * How long a led foe's page may still have moved it after the server felled it, in milliseconds: the word of its
 * death on its way to the page, and the page's frame that lays the body.
 */
export const LED_DEATH_HEARD_MS = 500;

/**
 * A dead led foe's body laid where its page laid the corpse. The server felled the foe where it last heard it stood,
 * which a running foe or a flyer has left by the time its page hears of the death, so the page's corpse lies metres
 * from the server's and a take the page allows is refused as too far. The body moves to the page's place, but no
 * farther from where the server felled it than the foe's pace allows, from its last report until its page heard.
 * Answers whether the room holds a body for it.
 * @param {any} room the room's foes @param {any} seat the foe's asker @param {any} foe a dead led foe
 * @param {number[]} place where the page laid the corpse, in the room's frame
 */
export function ledBodyLaid(room, seat, foe, place) {
  const felled = (foe.felledFeet ??= [...foe.ai.feet]);
  const lastReportMs = foe.ledAt ?? foe.killedMs;
  const movingMs = Math.max(0, foe.killedMs - lastReportMs) + LED_DEATH_HEARD_MS;
  const most = (LED_PACE_MPS * movingMs) / 1000 + LED_SLACK_M;
  const offset = place.map((value, axis) => value - felled[axis]);
  const far = Math.hypot(offset[0], offset[1], offset[2]);
  const share = far > most ? most / far : 1;
  if (share < 1) room.log?.(`led: ${seat.name ?? '?'} in ${room.key} laid the body of ${foe.i} ${far.toFixed(1)} m from where it fell, past ${most.toFixed(1)} m`);
  for (const axis of [0, 1, 2]) foe.ai.feet[axis] = felled[axis] + offset[axis] * share;
  return room.loot.laid(foe);
}

/**
 * A blow on a led foe that is no melee blow: a number its page resolved and told (gsLedHost.js told), with why where
 * it is no shaft or spell of the seat's own (`wy`). Each is logged with its kind. One that names a reason is taken as
 * told, to the wire's bound and the seat's blow rate, and counted on the seat for its leave line. One that names none
 * is the seat's own shaft or spell, which the server rolls itself (`shot` `on`, `cast` `on`). Under GS_DECLARED=refuse
 * each stands only where the server backs it (ledTold.js toldUnderRefuse). Answers the damage that landed, or null.
 * @param {any} room the room's foes @param {any} f @param {any} seat @param {any} s the seat's tally @param {{ kind: string, dmg: number, wy?: string }} hit @param {number} nowMs
 */
export function ledDeclared(room, f, seat, s, hit, nowMs) {
  if (!take(s.bank, nowMs, HIT_HZ_MAX, HIT_HZ_MAX)) return room._refuse(seat, s, BLOW_REFUSALS.blowRate, nowMs);
  // whose allowance the kill spends, should stated numbers fell it (unprovedKills.js)
  f.statedBy = seat;
  if (declared === 'refuse') return toldUnderRefuse(room, f, seat, s, hit, nowMs);
  const own = hit.wy == null;
  const refused = own && declared === 'refuse';
  room.log?.(`declared: ${seat.name ?? '?'} in ${room.key} told ${hit.dmg} on led foe ${f.i} as ${own ? `its own ${hit.kind}` : `${hit.kind} (${hit.wy})`}: ${refused ? 'refused' : 'stands'}`);
  if (refused) tell('cheat', 'blow-number', seat, { told: hit.dmg });
  if (refused) return room._refuse(seat, s, BLOW_REFUSALS.unbackedNumber, nowMs);
  s.declared = (s.declared ?? 0) + hit.dmg;
  s.landed++;
  // the page's own blow ended the seat's normal concealments on its page: they end here too, and no one else's ends them
  if (hit.dmg > 0 && (own || hit.wy === 'other')) unveil(room, seat, nowMs);
  return room._land(f, seat, Math.max(0, hit.dmg), nowMs, { kind: hit.kind, weapon: null }, { told: hit.wy ?? 'own' });
}

/**
 * A fatigue drain on a led foe. The server holds its fatigue but its page holds its brain, so each drain that leaves it
 * with none is counted (`emptyDrains`, its record's `xd`), and the page staggers it at each new count
 * (foeFatigue.js staggerAtEmptyDrains).
 * @param {any} f a led foe @param {number} amount raw fatigue points
 */
export function ledFatigueDrain(f, amount) {
  if (drainLeavesEmpty(f, amount)) f.emptyDrains = (f.emptyDrains ?? 0) + 1;
}

/** Whether a led foe's blow reaches a body at `feet`: the bodies the server believes, a foe's reach apart. */
export function ledReaches(f, feet) {
  const at = f.ai.feet;
  return Math.hypot(feet[0] - at[0], feet[2] - at[2]) <= LED_REACH_M && Math.abs(feet[1] - at[1]) <= LED_UP_M;
}

/**
 * A seat's word that a led foe's blow at it came due (gsWire.js readGsSwing): the page that draws the foe sees its
 * swing, and the server rolls it on its own sheets (foes.js blow). No quicker than LED_SWING_S a foe and seat.
 * A foe that stood calm and swings has turned, as its page leads it: it is hostile from then on. A foe the server
 * holds paralysed swings at nobody.
 * Answers the `harm` frame the seat was sent, or null for a swing refused.
 * @param {any} room the room's foes @param {any} seat @param {{ i: number }} swing @param {number} nowMs
 */
export function ledSwing(room, seat, swing, nowMs) {
  const f = room.rest.get(swing.i);
  if (!f?.led || f.dead) return null;
  if (f.entity.activeEffects?.length > 0 && entityIsParalyzed(f.entity)) return null;
  // a revenant that is down swings at nobody until its page says it rose
  if (revenantDown(f)) return null;
  let bank = (f.ledBanks ??= new WeakMap()).get(seat);
  if (!bank) f.ledBanks.set(seat, (bank = { n: 1, at: nowMs }));
  if (!take(bank, nowMs, 1 / LED_SWING_S, 1)) return null;
  // the clock's marks: this foe swung, at this seat, by its page's word
  f.ledSwungMs = nowMs;
  f.ledAsked = { seat, ms: nowMs };
  room.ledStruck?.set(seat, nowMs);
  f.ai.isHostile = true;
  f.target = seat;
  f.a = bumpAtkCount(f.a, false);
  return room.blow(f, seat, nowMs);
}

/** The longest a foe waits between its melee blows at `seat`, by the client's own rule (enemyAttack.js), in ms. */
export function ledSlowestMs(seat) {
  return resetMeleeTimer(seat.level ?? 10, seat.sheet?.reflexes ?? 2, 1 - 1e-9) * 1000;
}

/** The seat a led foe is in a fight with: the last to strike it, else the last its page swung it at, lately. Or null. */
export function ledFights(f, nowMs) {
  if (f.by && nowMs - f.byMs <= LED_FIGHT_MS) return f.by;
  return f.ledAsked && nowMs - f.ledAsked.ms <= LED_FIGHT_MS ? f.ledAsked.seat : null;
}

/**
 * The clock of a led foe's blows, stepped each tick under GS_HELD_SWINGS. A page still asks for each swing, so the
 * blow lands with the swing it draws. The clock swings only a foe whose page plainly keeps it from fighting: one in
 * a fight with a seat and in reach of it, that has swung at nobody for its slowest timer and a grace, while no other
 * foe swung at that seat either. A foe that waits its turn, casts, is calm or is held paralysed is left alone.
 * Each blow it finds is counted by what last held the fight, and the first and every tenth a seat is logged with
 * what the server knew of the foe (ledClockWhy.js).
 * Answers the `harm` frame of a blow it swung, true for one it only counted, or null.
 * @param {any} room the room's foes @param {any} f @param {number} nowMs @param {string} mode
 */
export function ledClock(room, f, nowMs, mode) {
  // a revenant that is down is in no fight until its page says it rose
  if (revenantDown(f)) return (f.ledSince = null);
  const seat = mode === 'page' || f.dead || f.caster || f.ai.isHostile === false ? null : ledFights(f, nowMs);
  const m = seat && !seat.left && seat.shadow?.anchored && !room.vitals.out(seat) ? seat.shadow.motor : null;
  const held = f.entity.activeEffects?.length > 0 && entityIsParalyzed(f.entity);
  const at = f.ai.feet;
  const near = !!m && Math.hypot(m.pos[0] - at[0], m.pos[2] - at[2]) <= LED_CLOCK_REACH_M && Math.abs(m.pos[1] - at[1]) <= LED_UP_M;
  const struck = !!m && f.by === seat && nowMs - (f.ledMeleeMs ?? -Infinity) <= LED_MELEE_MS;
  if (!m || held || !(near || struck)) {
    f.ledSince = null;
    return null;
  }
  // the wait runs from when the two came into reach in a fight, with the same seat
  if (f.ledSince?.seat !== seat) f.ledSince = { seat, ms: nowMs };
  const wait = ledSlowestMs(seat) + LED_CLOCK_GRACE_MS;
  if (nowMs - Math.max(f.ledSwungMs ?? -Infinity, f.ledSince.ms) < wait) return null;
  if (nowMs - (room.ledStruck.get(seat) ?? -Infinity) < wait) return null;
  // what held the fight and what the server knew of the foe, read before this blow marks it as having swung
  const found = clockCause(f, seat, nowMs);
  const finding = clockFinding(f, seat, m.pos, { found, nowMs, waitMs: wait });
  f.ledSwungMs = nowMs;
  room.ledStruck.set(seat, nowMs);
  const foundSoFar = countUnasked(room.ledUnasked, seat, found.cause);
  if (foundSoFar === 1 || foundSoFar % 10 === 0) room.log(`foes: ${seat.name ?? '?'} in ${room.key} ${mode === 'server' ? 'took' : 'would have taken'} a held foe's blow its page did not ask for (${foundSoFar} so far): ${finding}`);
  if (mode !== 'server') return true;
  f.target = seat;
  f.a = bumpAtkCount(f.a, false);
  return room.blow(f, seat, nowMs);
}

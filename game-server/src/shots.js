// The shots in a room the server runs foes in, both ways, on the flight core (missiles.js). A seat's shot is judged
// when it comes: a bow the seat holds, a loose point at its believed eye, no quicker than the bow's release, a draw no
// longer than the server's clock saw. The server flies it and rolls what it lands on the seat's sheet, with the
// client's own shaft formula. A foe with a bow looses at its sprite's shaft frame, at the body of the seat it hunts,
// and the server rolls the shaft as the client rolls an enemy arrow. The struck seat alone is told, by a `harm` frame.
// A technique's loose comes once: a Piercing Shot flies through its foes, and a Volley's shafts fall where the client's
// runner lets them, each judged by the client's own technique rule. A seat's clocks are its character's, not its socket's.
import { ARROW_FLIGHT_SPEED, MISSILE_SPEED, MISSILE_LIFESPAN_S } from '../../src/systems/spellcast.js';
import { playerArrowDamage, lodgeShaft, shaftLanding, techniquePierces, STUCK_ARROWS_MAX } from '../../src/combat/arrowFlight.js';
import { TECHNIQUES, techniqueById, techniqueFamily, techniqueMult } from '../../src/combat/technique/techniqueRoster.js';
import { blowMult, scaleBlowDamage } from '../../src/combat/technique/techniqueBlow.js';
import { volleyShafts, volleyShaftAt } from '../../src/combat/technique/volleyFall.js';
import { techniqueLineOf } from '../../src/systems/loot/lootRarity.js';
import { SIGNATURE_TECHNIQUES, signatureFor } from '../../src/systems/martialPaths.js';
import { holdsPair } from './seatHands.js';
import { bowFastDamage, bowFastHeard, bowKindOf } from '../../src/combat/bowBloom.js';
import { attackSpeedPct, techniqueCooldown } from '../../src/systems/loot/attackSpeed.js';
import { roundsKept } from '../../src/systems/loot/damagePowers.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { enemyArrowOrigin, enemyTransformPoint, arrowAimDirection } from '../../src/characters/enemy/enemyTargets.js';
import { BOW_NUM_FRAMES, CLASSIC_UPDATE_INTERVAL, MAX_BOW_HELD_DRAWN_SECONDS } from '../../src/characters/weaponStates.js';
import { orbArchiveFor } from '../../src/characters/thunderlockIds.js';
import { takeAimedShot, aimedDirection, aimedArrowMeta, aimedBlowInfo } from '../../src/scenes/hostCombat.js';
import { isSummoned, ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { ammoTemplateFor, PELLET_TEMPLATE } from '../../src/characters/thunderlockIds.js';
import { partyFoeHits } from '../../src/systems/party/partyScale.js';
import { fightersWeighed } from '../../src/systems/party/groupStand.js';
import { armsOk, siegeIsBow } from '../../src/net/siege/siegeRef.js';
import { CAPSULE_HEIGHT } from '../../src/player/motor.js';
import { Flights, VS_FOES, VS_SEATS } from './missiles.js';
import { stockSheet } from './character.js';
import { CLAIM_MATERIAL_MOST } from './sheet.js';
import { take } from './bucket.js';
import { unveil } from './seatConceal.js';
import { rollNotedAsSeat, rollAtSeatHeard, rollWords, armourWords, blockWords, dodgingWords } from './seatRolls.js';
import { inCrowd, seatAtSea, seatFollowUps, seatThorns } from './seatPowers.js';
import { gemGuarded, gemsAnswered } from './seatGems.js';
import { strikeCtx, strikeWords } from './itemSpells.js';
import { tallySwing, tallyDodge, tallyBackstab, seatBehind, noteChallenge, decline } from './seatEvents.js';
import { ACT_REACH_M } from './acts.js';
import { wornHands } from './seatWear.js';
import { countRefusal, refusalReasons } from './refusalTally.js';

/** The quickest a bow looses again: its release's frames at the classic tick, with no reload, as the weapon machine allows. */
export const SHOT_FLOOR_S = BOW_NUM_FRAMES.StrikeDown * CLASSIC_UPDATE_INTERVAL;
/** Shots a seat may bank against that floor, for frames a network brings close together. */
export const SHOT_BANK = 2;
/** How far a shot may leave from the eye the server believes: the bow hand's or a barrel's offset, and a body's drift. */
export const SHOT_FROM_SLACK_M = 1.5;
/** How much a seat's clock may run ahead of the server's between two shots: for its draw, and for BOW-FAST's pace. */
export const SHOT_CLOCK_SLACK_MS = 250;
/** How long a character's shot clocks outlive its last shot: the longest cooldown a shot's technique has. */
export const SHOT_MEMORY_MS =
  Math.max(...[...Object.values(TECHNIQUES), ...Object.values(SIGNATURE_TECHNIQUES)].filter((t) => t.mech === 'rain' || t.mech === 'pierce').map((t) => t.cooldown)) * 1000;
/** The most characters' shot clocks a room keeps; past it the longest unheard of goes first. */
export const SHOT_MEMORY_MOST = 256;
/** The rounds a Thrifty Quiver may have kept before the seat has shot any, and how much luckier than its share it may be:
 *  the page rolls each, so a lucky run is allowed and a page that keeps them all is not. */
const KEPT_AHEAD = 10;
const KEPT_SLACK = 1.25;
/** The longest draw the shared bow machine holds before it lets the arrow down. */
const DRAW_MS_MOST = MAX_BOW_HELD_DRAWN_SECONDS * 1000;
/** The resting bow's swing terms: the client reads the bow's live state when the shaft lands, which the server never sees. */
const RESTING_SWING = Object.freeze({ damage: 0, toHit: 0 });
/** How a seat's shaft lands on a foe, for its boss traits. */
const ARROW_BLOW = Object.freeze({ kind: 'arrow' });
/** How far short of a Volley's disc the eye's sight may stop: the client's aim stands a little off the ground it meets. */
const FALL_SIGHT_SLACK_M = 0.5;

/**
 * How long ago, at the most, a Volley was loosed whose shaft `fall.place` has just met a foe, in ms: that shaft's
 * turn to go and a fall from the technique's whole height. The Volley's cooldown runs from then, as its page's does.
 */
export const volleyAgeMs = (rule, fall) => (volleyShaftAt(rule, fall.place, fall.shafts) + rule.height / ARROW_FLIGHT_SPEED) * 1000;

/** Whether the eye at `from` sees the point `to`, short of FALL_SIGHT_SLACK_M. */
function sees(collider, from, to) {
  const way = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
  const distance = Math.hypot(way[0], way[1], way[2]);
  if (distance < 1e-6) return true;
  return collider.raycast(from, [way[0] / distance, way[1] / distance, way[2] / distance], distance) >= distance - FALL_SIGHT_SLACK_M;
}

/** Whether a record's piece is one the shared rolls can read: its lines, where it has any, each a line. */
export const wellFormed = (item) =>
  item != null && typeof item === 'object' && (item.affixes == null || (Array.isArray(item.affixes) && item.affixes.every((line) => line != null && typeof line === 'object')));

/** The rounds a bow or a gun spends. */
const ROUND_TEMPLATES = Object.freeze([ARROW_TEMPLATE, PELLET_TEMPLATE]);

/** Whether a piece is a real round of `template`, or of any bow's or gun's when none is named: never a conjured or a quest one. */
export const isRealRound = (it, template = null) =>
  it?.group === 'Weapons' && (template === null ? ROUND_TEMPLATES.includes(it.templateIndex) : it.templateIndex === template) && !it.questItem && !isSummoned(it);

/**
 * The real rounds a record's pack holds for `bow`: the ammunition it spends (spendAmmoFor), never a conjured or a quest
 * round. A stack that reads no whole count holds none.
 */
export function realRoundsOf(items, bow) {
  const template = ammoTemplateFor(bow) ?? ARROW_TEMPLATE;
  let n = 0;
  for (const it of Array.isArray(items) ? items : []) {
    if (!isRealRound(it, template)) continue;
    const count = it.stackCount ?? 1;
    if (Number.isFinite(count) && count > 0) n += count;
  }
  return n;
}

/**
 * The conjured rounds a record's pack holds for `bow`: an allowance of their own, apart from the real ones, which the
 * page spends first (inventory.js spendAmmoFor). They never lodge. A stack that reads no whole count holds none.
 */
export function conjuredRoundsOf(items, bow) {
  const template = ammoTemplateFor(bow) ?? ARROW_TEMPLATE;
  let n = 0;
  for (const it of Array.isArray(items) ? items : []) {
    if (it?.group !== 'Weapons' || it.templateIndex !== template || it.questItem || !isSummoned(it)) continue;
    const count = it.stackCount ?? 1;
    if (Number.isFinite(count) && count > 0) n += count;
  }
  return n;
}

/** The key a seat's shot clocks are kept by: its account and its record's character, or its account alone. */
const shotKeyOf = (seat) => (seat.account == null ? seat : `${seat.account}\n${seat.ci ?? ''}`);

/**
 * The technique a seat's loose may be, by the client's technique key: the line on the bow (techniqueLineOf), or the
 * signature of the seat's martial path for the bow's family (signatureFor). Only a Volley and a Piercing Shot loose
 * shafts, and a Volley's claim alone carries a fall. Answers `{ id, rule, mult, slot }`, `slot` the cooldown it
 * shares, or null when the claim names none of these.
 * @param {any} seat @param {any} bow @param {import('../../src/net/gsWire.js').GsShotTechnique} claim
 */
export function shotTechnique(seat, bow, claim) {
  const line = techniqueLineOf(bow);
  let rule = line?.param === claim.id ? techniqueById(claim.id) : null;
  const value = rule ? line.value : 0;
  if (!rule && seat.sheet) {
    const family = techniqueFamily(bow);
    const signature = family ? signatureFor(seat.sheet, family) : null;
    if (signature?.id === claim.id) rule = signature;
  }
  if (!rule || (rule.mech !== 'rain' && rule.mech !== 'pierce') || (rule.mech === 'rain') !== (claim.centre != null || claim.volley != null)) return null;
  return { id: claim.id, rule, mult: techniqueMult(rule.base, value), slot: rule.path ? `sig:${rule.path}` : claim.id };
}

/**
 * BOW-HELD: the bow a seat's shot is rolled with, or null when the seat holds none of the kind it names. A seat on its
 * record shoots a bow of that template in the record's pack, the named material where it holds that one. A seat with
 * no record shoots only where its token signs a bow in the judged pack (`wa`'s ranged flag), and the bow stands at Iron
 * at most, as a claimed blade does. A stock sheet's seat is one with no record. A record's piece the rolls could not
 * read (wellFormed) is passed over and counted in `dropped`. Once the server holds what the seat wears (seatWear.js),
 * the bow is looked for in the sheet's hands alone.
 * @param {any} seat @param {[number, number]} named the shot's `[template, material]` @param {{ n: number }|null} [dropped]
 */
export function shotBow(seat, [template, material], dropped = null) {
  if (!siegeIsBow(template)) return null;
  if (seat.sheetFrom === 'record') {
    let best = null;
    for (const it of wornHands(seat) ?? seat.sheet?.items ?? []) {
      if (it?.group !== 'Weapons' || it.templateIndex !== template) continue;
      if (!wellFormed(it)) {
        if (dropped) dropped.n++;
        continue;
      }
      if ((it.material ?? 0) === material) return it;
      if (!best || (it.material ?? 0) < (best.material ?? 0)) best = it;
    }
    return best;
  }
  if (!armsOk(seat.arms) || seat.arms[1] !== 1) return null;
  const weapon = createWeapon(template, Math.min(material, CLAIM_MATERIAL_MOST), () => 0.5);
  weapon.poisonType = -1;
  return weapon;
}

export class RoomShots {
  /** @param {import('./foes.js').RoomFoes} room the room's foes: their walls, rolls, log and landing */
  constructor(room) {
    this.room = room;
    this.flights = new Flights({ collider: room.level.collider, log: (line) => room.log(line) });
    /** Per character (shotKeyOf): what it loosed, landed and had refused, and its clocks, the least lately heard first. */
    this.seats = new Map();
    /** A Volley's shafts still to fall, each with the room time it goes at. */
    this.falling = [];
    /** The layout's foes and the rest's encounters, one list a tick, kept so a tick builds none. */
    this._targets = [];
    /** The characters (shotKeyOf) with a shaft stuck in a wall, so a tick looks only at those. */
    this.stuckKeys = new Set();
    /** Each body's character key, made once a seat. */
    this._bodyKeys = new WeakMap();
    this._onShot = (flight, kind, body) => this._shotHit(flight, kind, body);
    this._onWall = (flight, at) => this._stuck(flight, at);
    this._onShaft = (flight, kind, body) => this._shaftHit(flight, kind, body);
  }

  /** The held foe numbered `i` that a shaft from the body `m` may have met, living or a body the room still holds: within a shaft's whole flight. */
  _met(m, i) {
    const f = this.room.rest?.get(i);
    const at = f?.ai.feet;
    const near = !!at && Math.hypot(at[0] - m.pos[0], at[1] - m.pos[1], at[2] - m.pos[2]) <= ARROW_FLIGHT_SPEED * MISSILE_LIFESPAN_S;
    return f?.led && near ? f : null;
  }

  /**
   * The seat's shot clocks, kept by its character, so a socket that joins again finds its cooldowns, bank and stacks
   * as it left them. A room forgets a character it has not heard of for SHOT_MEMORY_MS, when every clock is spent.
   */
  _seat(seat, nowMs) {
    const key = shotKeyOf(seat);
    let s = this.seats.get(key);
    if (s) this.seats.delete(key);
    else {
      this._forget(nowMs);
      s = { flown: 0, landed: 0, refused: 0, why: new Map(), bank: { n: SHOT_BANK, at: nowMs }, lastMs: -Infinity, earlyMs: 0, drawnMs: -Infinity, stacks: 0, arrows: null, spent: 0, kept: 0, conjured: null, conjuredSpent: 0, mayKeep: null, stuck: [], past: 0, roundsOf: seat.sheet, bow: null, named: '', ready: new Map(), malformed: 0, strikes: false, unheld: 0, pieces: null, heardMs: nowMs };
    }
    // A sheet the character joined again with counts its rounds afresh: its record saved what the last one spent, and
    // holds the pieces granted before it. The check is here, not at a shot, so a foe's or a take's gift before the
    // seat's first shot is kept. Its shafts in the walls stay: the page has not taken them back yet.
    if (s.roundsOf !== seat.sheet) {
      s.roundsOf = seat.sheet;
      s.arrows = s.conjured = null;
      s.spent = s.kept = s.conjuredSpent = 0;
      s.pieces = null;
    }
    s.heardMs = Math.max(s.heardMs, nowMs);
    this.seats.set(key, s);
    return s;
  }

  /** The characters not heard of for SHOT_MEMORY_MS let go, and the least lately heard past SHOT_MEMORY_MOST. */
  _forget(nowMs) {
    for (const [key, s] of this.seats) {
      if (nowMs - s.heardMs <= SHOT_MEMORY_MS && this.seats.size < SHOT_MEMORY_MOST) break;
      this.seats.delete(key);
      this.stuckKeys.delete(key);
    }
  }

  _refuse(seat, s, why) {
    if (countRefusal(s, why) === 1) this.room.log(`shots: ${seat.name ?? '?'} in ${this.room.key} loosed a shot refused for ${why}`);
    return null;
  }

  /**
   * The seat's bow for a shot naming `named`, made once while the seat names the same one. Only the record's own bow of
   * the named material casts its Cast When Strikes spells (`s.strikes`). One the record does not hold casts none, and
   * that is logged once.
   */
  _bow(seat, s, named) {
    // a new worn set may put another bow in the hands
    const key = `${seat.sheetFrom ?? ''}:${seat.wear?.n ?? 0}:${named[0]}:${named[1]}`;
    if (s.named !== key || seat.sheet !== s.sheet) {
      s.sheet = seat.sheet;
      s.named = key;
      const dropped = { n: 0 };
      s.bow = shotBow(seat, named, dropped);
      if (dropped.n && s.malformed++ === 0) this.room.log(`shots: ${seat.name ?? '?'} in ${this.room.key} holds a bow its record cannot roll, passed over`);
      s.strikes = !!s.bow && seat.sheetFrom === 'record' && (s.bow.material ?? 0) === named[1];
      if (s.bow && seat.sheetFrom === 'record' && !s.strikes && s.unheld++ === 0) this.room.log(`shots: ${seat.name ?? '?'} in ${this.room.key} loosed a bow its record does not hold: no strike spell is cast`);
    }
    return s.bow;
  }

  /**
   * A seat's shot (gsWire's readGsShot): judged, then flown. Answers the flight, or null for a shot refused.
   * @param {any} seat @param {import('../../src/net/gsWire.js').GsShot} shot
   */
  loose(seat, shot, nowMs = this.room.nowMs) {
    const s = this._seat(seat, nowMs);
    const m = seat.shadow?.anchored ? seat.shadow.motor : null;
    if (!m) return this._refuse(seat, s, 'no body');
    if (this.room.spells?.magic?.paralysed(seat)) return this._refuse(seat, s, 'shooting while paralysed');
    const bow = this._bow(seat, s, shot.weapon);
    if (!bow) return this._refuse(seat, s, 'no bow');
    const technique = shot.technique ? shotTechnique(seat, bow, shot.technique) : null;
    if (shot.technique && !technique) return this._refuse(seat, s, 'a technique its bow does not carry');
    const fall = technique?.rule.mech === 'rain' ? shot.technique : null;
    // a shaft its page flew, where the server has no ground to fly one over: the held foe it met, in a shaft's flight
    const met = shot.on != null ? this._met(m, shot.on) : null;
    if (shot.on != null && !met) return this._refuse(seat, s, 'a shaft that met no held foe');
    // a later shaft of the Volley the seat has open was judged and paid for with the first: it is only rolled.
    // A Volley is open while its cooldown runs: every shaft of it has landed long before, and a page that starts
    // again numbers its Volleys from one.
    if (fall && met && s.volley?.v === fall.volley && nowMs < s.ready.get(s.volley.slot)) return this._volleyShaft(seat, s, fall.place, met, shot.n);
    if (fall) {
      if (fall.shafts > technique.rule.arrows) return this._refuse(seat, s, 'more shafts than its technique looses');
      if (!met && !this._fallInReach(m, technique.rule, fall.centre)) return this._refuse(seat, s, 'a volley out of its reach');
    } else if (!met) {
      const eye = m.eye;
      const d = [shot.from[0] - eye[0], shot.from[1] - eye[1], shot.from[2] - eye[2]];
      const off = Math.hypot(d[0], d[1], d[2]);
      if (off > SHOT_FROM_SLACK_M) return this._refuse(seat, s, 'a loose point away from its eye');
      if (off > 1e-6 && this.room.level.collider.raycast(eye, [d[0] / off, d[1] / off, d[2] / off], off) < off) return this._refuse(seat, s, 'a loose point past a wall');
    }
    if (technique && nowMs < (s.ready.get(technique.slot) ?? -Infinity)) return this._refuse(seat, s, 'a technique before its cooldown');
    // A room full of others' flights refuses before anything is spent: the bank, a cooldown, the draw's clock or a round.
    if (!met && this.flights.refuses(seat)) return this._refuse(seat, s, 'a room full of shots');
    if (!take(s.bank, nowMs, 1 / SHOT_FLOOR_S, SHOT_BANK)) return this._refuse(seat, s, 'shooting too fast');
    const loosedMs = fall && met ? nowMs - volleyAgeMs(technique.rule, fall) : nowMs;
    if (technique) s.ready.set(technique.slot, loosedMs + techniqueCooldown(seat.sheet, technique.rule) * 1000 - SHOT_CLOCK_SLACK_MS);
    const gun = !!orbArchiveFor(bow);
    // A technique has no draw: the client's bow machine is cut for it (playerWeapon.js techniqueStrike). Any other is
    // held to the server's clock since the weapon last loosed, with the seat's slack. Every loose starts that clock again.
    const drawMs = technique ? 0 : Math.min(shot.drawMs, DRAW_MS_MOST, nowMs - s.drawnMs + SHOT_CLOCK_SLACK_MS);
    s.drawnMs = nowMs;
    // A bow's own shot alone takes BOW-FAST's stacks and its pull, on the server's own clock, as the client stamps them;
    // a gun's and a technique's carry neither and leave the chain as it stood. The clock allows the seat's slack, so a
    // paced shot that the network or the room's tick brings early stays whole.
    const quickerPct = technique || gun ? 0 : attackSpeedPct(seat.sheet);
    let fast = 0;
    let pull = 1;
    if (!technique && !gun) {
      const kind = bowKindOf(bow, quickerPct);
      Object.assign(s, bowFastHeard(s, nowMs, kind, SHOT_CLOCK_SLACK_MS));
      fast = s.stacks;
      pull = kind.pull;
    }
    const off = !!shot.offHand && seat.sheetFrom === 'record' && holdsPair(seat.sheet);
    const data = { seat, weapon: bow, fast, pull, off, summoned: true, drawMs, strikes: s.strikes, n: shot.n };
    const speed = gun ? MISSILE_SPEED : ARROW_FLIGHT_SPEED * (1 + quickerPct / 100);
    if (fall && met) {
      this._volley(seat, s, bow, technique, fall, data, nowMs);
      return this._volleyShaft(seat, s, fall.place, met, shot.n);
    }
    if (fall) return this._rain(seat, s, bow, technique, fall, m.pos, { ...data, speed }, nowMs);
    const round = this._spend(seat, s, bow, shot.summoned);
    const summoned = round !== 'real';
    this._credit(seat, s, bow, round ? 1 : 0, nowMs);
    const pierce = technique ? { technique: { id: technique.id, mult: technique.mult, pierce: technique.rule.through ?? 1 } } : null;
    if (met) {
      s.flown++;
      this._strike({ ...data, summoned, ...pierce }, met);
      return true;
    }
    const flight = this._launchShot({ seat, from: shot.from, dir: shot.dir, data: { ...data, summoned, ...pierce, speed: speed * (technique?.rule.speed ?? 1) } });
    s.flown++;
    return flight;
  }

  /**
   * A shaft its page says met the held foe `foe`, rolled on a living one. A foe that died while the shaft flew is a
   * body: nothing lands on it and its page is told a miss, so an honest shot is answered and is no refusal.
   */
  _strike(data, foe) {
    if (foe.dead) this._verdict(data.seat, foe, 0, data.n);
    else this._shotHit({ data }, 'foe', foe);
  }

  /** A shaft's verdict, to its seat alone: its page plays the hit or the miss from it (scenes/gsBlowHost.js), with the
   *  critical strike and the backstab its roll `noted` (seatRolls.js rollWords) and what its bow's strike spells took
   *  (itemSpells.js strikeWords). */
  _verdict(seat, foe, d, n, noted = null, strikeDamages = []) {
    seat.send?.({ t: 'blow', i: foe.i, ...(foe.enc ? { xs: 1 } : {}), d, ...(n != null ? { sh: n } : {}), ...rollWords(noted, d), ...strikeWords(strikeDamages) });
  }

  /**
   * A seat's shaft in the air, rolled where it meets a foe; null when the room's shots are full of others'. A real
   * arrow's that ends on a wall stays there (`_stuck`), as the page keeps one; a conjured one or a gun's pellet does not.
   */
  _launchShot({ seat, from, dir, data }) {
    const onWall = data.summoned || orbArchiveFor(data.weapon) ? null : this._onWall;
    return this.flights.launch({ owner: seat, from, dir, speed: data.speed, vs: VS_FOES, swept: true, data, onHit: this._onShot, onWall });
  }

  /**
   * A seat's real shaft that ended on a wall at `at`: it stays where it struck, as the page's stuck arrow does
   * (arrowFlight.js STUCK_ARROW_OWNER), the oldest let go past STUCK_ARROWS_MAX. Its seat takes it back in `_pickUp`.
   */
  _stuck(flight, at) {
    const seat = flight.data.seat;
    if (seat.left) return;
    const key = shotKeyOf(seat);
    const s = this._seat(seat, this.room.nowMs);
    s.stuck.push(at);
    if (s.stuck.length > STUCK_ARROWS_MAX) s.stuck.shift();
    this.stuckKeys.add(key);
  }

  /**
   * Each seat's body within ACT_REACH_M of a shaft it left in a wall takes it back: a real round again (`kept`). The page
   * takes one back by a press on its pile; the server reads the body's place alone.
   * @param {{ seat: any, feet: number[] }[]} bodies
   */
  _pickUp(bodies) {
    for (const b of bodies) {
      let key = this._bodyKeys.get(b.seat);
      if (key === undefined) this._bodyKeys.set(b.seat, (key = shotKeyOf(b.seat)));
      if (!this.stuckKeys.has(key)) continue;
      const s = this.seats.get(key);
      let w = 0;
      for (const at of s.stuck) if (Math.hypot(at[0] - b.feet[0], at[1] - b.feet[1], at[2] - b.feet[2]) > ACT_REACH_M) s.stuck[w++] = at;
      const got = s.stuck.length - w;
      s.stuck.length = w;
      if (got) this._seat(b.seat, this.room.nowMs).kept += got;
      if (!w) this.stuckKeys.delete(key);
    }
  }

  /** A Volley's disc where the client's aim could set it: within its range of the believed feet, in the eye's sight. */
  _fallInReach(motor, rule, centre) {
    const flat = Math.hypot(centre[0] - motor.pos[0], centre[2] - motor.pos[2]);
    if (flat > rule.range[1] + SHOT_FROM_SLACK_M || flat < rule.range[0] - SHOT_FROM_SLACK_M) return false;
    return sees(this.room.level.collider, motor.eye, [centre[0], centre[1] + 0.3, centre[2]]);
  }

  /**
   * A Volley's shafts on the fall the client's runner gives them (volleyFall.js), from the server's own walls and the
   * believed feet: the first now, each other at its time after it. Each spends a round, and each round paid counts as
   * the page counts each shaft (techniques.js loose). Answers the first's flight.
   */
  _rain(seat, s, bow, technique, fall, feet, data, nowMs) {
    const { shafts } = volleyShafts(technique.rule, fall.centre, feet, fall.shafts, fall.turn, this.room.level.collider);
    let first = null;
    let paid = 0;
    for (let i = 0; i < shafts.length; i++) {
      const round = this._spend(seat, s, bow, ((fall.conjured >> i) & 1) === 1);
      if (round) paid++;
      const summoned = round !== 'real';
      const shot = { seat, from: shafts[i].from, dir: shafts[i].dir, data: { ...data, summoned, round, technique: { id: technique.id, mult: technique.mult, pierce: 1 } } };
      if (i === 0) {
        first = this._launchShot(shot);
        if (first) s.flown++;
      } else this.falling.push({ dueMs: nowMs + (shafts[i].at - shafts[0].at) * 1000, ...shot });
    }
    this._credit(seat, s, bow, paid, nowMs);
    return first;
  }

  /**
   * A Volley whose shafts its page flies, opened by the first of them that met a held foe: judged once, as `loose`
   * judges any technique. Every shaft's round is spent and counted now, as a falling Volley's are (`_rain`), since
   * the page spent them all at the loose. The seat keeps it open until its next Volley, for the shafts still to come.
   */
  _volley(seat, s, bow, technique, fall, data, nowMs) {
    const rounds = [];
    for (let i = 0; i < fall.shafts; i++) rounds.push(this._spend(seat, s, bow, ((fall.conjured >> i) & 1) === 1));
    this._credit(seat, s, bow, rounds.filter(Boolean).length, nowMs);
    s.volley = { v: fall.volley, slot: technique.slot, rounds, struck: 0, data: { ...data, technique: { id: technique.id, mult: technique.mult, pierce: 1 } } };
  }

  /**
   * The shaft at `place` of the seat's open Volley, which its page says met the held foe `foe`: the server's roll on
   * the seat's bow, weighed by the Volley, once. A place past the Volley's count, or one told before, is refused.
   */
  _volleyShaft(seat, s, place, foe, n) {
    const open = s.volley;
    if (place >= open.rounds.length || (open.struck >> place) & 1) return this._refuse(seat, s, 'a shaft its volley does not hold');
    open.struck |= 1 << place;
    s.flown++;
    const round = open.rounds[place];
    this._strike({ ...open.data, summoned: round !== 'real', round, n }, foe);
    return true;
  }

  /**
   * A loose trains as the page's does, hit or miss: one credit a loose, and a use for each of the `paid` rounds it
   * spent (_spend), only from the record's own bow (`s.strikes`, _bow). A round past the count and another bow earn none.
   */
  _credit(seat, s, bow, paid, nowMs) {
    if (seat.sheetFrom !== 'record') return;
    if (!s.strikes) return decline(seat, 'a bow its record does not hold');
    if (!paid) return decline(seat, 'shots past its rounds');
    tallySwing(seat, bow, nowMs, paid);
  }

  /**
   * The Volley's shafts whose time has come, launched; a seat that left looses none. One a room full of others'
   * flights refuses is counted, and the round it spent is given back.
   */
  _fall(nowMs) {
    let kept = 0;
    for (const shot of this.falling) {
      if (shot.dueMs > nowMs) this.falling[kept++] = shot;
      else if (!shot.seat.left) {
        const s = this._seat(shot.seat, nowMs);
        if (this._launchShot(shot)) s.flown++;
        else {
          if (shot.data.round === 'real' && s.spent > 0) s.spent--;
          if (shot.data.round === 'conjured' && s.conjuredSpent > 0) s.conjuredSpent--;
          this._refuse(shot.seat, s, 'a room full of shots');
        }
      }
    }
    this.falling.length = kept;
  }

  /**
   * Real rounds the room granted a seat off a body or a pile (loot.js _grant). Each may be spent and lodge, as an arrow
   * a foe's shaft gave the seat may: the record holds neither until it saves.
   */
  gained(seat, n) {
    if (n > 0) this._seat(seat, this.room.nowMs).kept += n;
  }

  /**
   * A piece the room granted a seat that casts a spell when used (loot.js _grant), as granted: its id, its enchantments
   * and its condition. The record holds none of it until it saves, so it is kept as the granted rounds are, by
   * character, until the seat's sheet changes or the room forgets the character.
   */
  tookPiece(seat, piece) {
    const s = this._seat(seat, this.room.nowMs);
    (s.pieces ??= new Map()).set(piece.uid, piece);
  }

  /** The piece with id `uid` the room granted the seat (`tookPiece`), or null. */
  grantedPiece(seat, uid) {
    return this._seat(seat, this.room.nowMs).pieces?.get(uid) ?? null;
  }

  /**
   * A shaft's round. A real one comes from the real rounds the seat's record began with, the arrows foes' shafts gave
   * it since, the rounds the room granted it and its shafts taken back from the walls: only such a shaft may lodge. A
   * conjured one, as the client says, comes from the record's own conjured rounds (conjuredRoundsOf), and past them may be
   * one a Thrifty Quiver kept (`s.mayKeep`, KEPT_AHEAD). Answers `'real'`, `'conjured'`, `'kept'`, or null for none: a
   * seat with no record spends none. The server never sees an arrow conjured since
   * the save, so a shot past either count is told once and flown as conjured. Rounds a place's stock gave up are in the
   * record at once (server/src/homeRounds.js), and counted once the seat reads it again.
   */
  _spend(seat, s, bow, conjured) {
    if (seat.sheetFrom !== 'record') return null;
    const share = roundsKept(bow);
    if (share > 0) s.mayKeep = (s.mayKeep ?? KEPT_AHEAD) + share * KEPT_SLACK;
    if (conjured) s.conjured ??= conjuredRoundsOf(seat.sheet?.items, bow);
    else s.arrows ??= realRoundsOf(seat.sheet?.items, bow);
    if (conjured ? s.conjuredSpent < s.conjured : s.spent < s.arrows + s.kept) {
      if (conjured) s.conjuredSpent++;
      else s.spent++;
      return conjured ? 'conjured' : 'real';
    }
    if (conjured && share > 0 && s.mayKeep >= 1) {
      s.mayKeep--;
      return 'kept';
    }
    if (s.past++ === 0) this.room.log(`shots: ${seat.name ?? '?'} in ${this.room.key} shot past the ${conjured ? s.conjured : s.arrows} ${conjured ? 'conjured ' : ''}rounds its record holds`);
    return null;
  }

  /**
   * A seat's shot on a foe: the client's roll on the seat's sheet, with its martial path (seatRolls.js), weighed by its
   * technique, landed as a blow, its arrow lodged as the client lodges one. A hit casts the bow's Cast When Strikes
   * spells, as DFU's shaft strikes with its bow, where the record holds that bow (`_bow`). A Piercing Shot flies on
   * until it has struck its number (techniquePierces). A seat that left lands nothing.
   */
  _shotHit(flight, kind, foe) {
    if (kind !== 'foe') return true;
    const { seat, weapon, fast, pull, off, summoned, drawMs, technique, strikes, n } = flight.data;
    if (seat.left) return true;
    const room = this.room;
    seat.sheet ??= stockSheet();
    const behind = seatBehind(seat, foe);
    const shaft = { weapon, fast, pull, summoned };
    /** @type {number[]} */
    const strikeDamages = [];
    const roll = () =>
      playerArrowDamage(shaft, foe, {
        playerEntity: seat.sheet,
        swing: RESTING_SWING,
        off,
        back: behind,
        weaponAnimTime: drawMs,
        rolls: room.rolls,
        enchantCtx: strikes ? strikeCtx(room.spells, seat, foe, strikeDamages) : null,
      });
    const noted = inCrowd(room, seat, () => rollNotedAsSeat(seat.sheet, foe.entity, roll, seatAtSea(room, seat)));
    const rolled = noted.dmg;
    seatFollowUps(room, seat, foe.entity, rolled, weapon, room.nowMs, { behind, landing: shaftLanding(flight.data, foe) });
    const dmg = Math.max(0, bowFastDamage(shaft, technique ? scaleBlowDamage(rolled, blowMult(technique, foe)) : rolled));
    // the bow's strike spell or a power's follow-up may have taken the foe's last health inside the roll
    const felledByRoll = foe.dead;
    const health = foe.entity.health;
    this._seat(seat, room.nowMs).landed++;
    tallyBackstab(seat, behind, foe, room.nowMs);
    noteChallenge(seat, foe, room.nowMs, room);
    // a shaft that lands ends the seat's normal concealments, as its page's own shaft ends them
    if (dmg > 0) unveil(room, seat, room.nowMs);
    room._land(foe, seat, dmg, room.nowMs, ARROW_BLOW, { weapon });
    const verdictDamage = felledByRoll ? room.blowOnFelledFoe(seat, foe, dmg, room.nowMs, ARROW_BLOW, { weapon }) : Math.max(0, health - foe.entity.health);
    this._verdict(seat, foe, verdictDamage, n, noted, strikeDamages);
    lodgeShaft(shaft, foe, room.rolls);
    return !techniquePierces(flight.data, foe);
  }

  /**
   * A foe's shaft at the seat it hunts, loosed at its sprite's shaft frame: from the client's enemy arrow origin, along
   * the client's aim at the body the server believes, a crouched one aimed lower.
   * @param {any} f a foe record @param {{ seat: any }} body the seat it hunts
   */
  foeLoose(f, body, nowMs = this.room.nowMs) {
    const m = body.seat.shadow?.anchored ? body.seat.shadow.motor : null;
    if (!m || f.dead) return null;
    const from = enemyArrowOrigin(f.ai);
    const aim = [m.pos[0], m.pos[1] + (m.height ?? CAPSULE_HEIGHT) / 2, m.pos[2]];
    const raw = arrowAimDirection(enemyTransformPoint(f.ai), aim, { targetIsPlayer: true, playerCrouching: !!m.crouching });
    if (!from || !raw) return null;
    const shot = takeAimedShot(f.ai);
    const dir = aimedDirection(raw, shot);
    const meta = aimedArrowMeta(shot) ?? {};
    return this.flights.launch({
      owner: f,
      from,
      dir,
      speed: ARROW_FLIGHT_SPEED * (meta.speedScale ?? 1),
      vs: VS_SEATS | VS_FOES,
      swept: false,
      skip: f,
      rewind: false,
      data: { foe: f, seat: body.seat, weapon: f.entity.weapon, aimed: !!meta.aimed, at: nowMs },
      onHit: this._onShaft,
    });
  }

  /**
   * A foe's shaft met a body. It stops on the first one, but only the seat it was loosed at is rolled against, as the
   * client's enemy arrow arm judges: the roll on that seat's sheet, weighed by the players fighting the foe. That arm
   * sets off no monster-hit rider, so none is asked here. The foe's own scale is held out, for the struck client to apply.
   * A shaft that hurt comes off the seat's count, and its frame carries the count's word (`w`).
   */
  _shaftHit(flight, kind, body) {
    const { foe, seat, weapon, aimed } = flight.data;
    if (kind !== 'seat' || body !== seat || seat.left) return true;
    const room = this.room;
    tallyDodge(seat, room.nowMs);
    noteChallenge(seat, foe, room.nowMs, room);
    const harm = { t: 'harm', i: foe.i, dmg: 0, k: 'arrow', ra: 1 };
    if (foe.enc) harm.xs = 1;
    seat.sheet ??= stockSheet();
    const { dmg: rolled, resolution } = rollAtSeatHeard(foe.entity, seat, () =>
      calculateAttackDamage(foe.entity, seat.sheet, {
        weapon,
        blowInfo: aimedBlowInfo({ aimed }),
        rolls: room.rolls,
        onInflictPoison: (_attacker, _target, poison) => (harm.pt = poison),
        onStruckPart: (part) => part >= 0 && (harm.bp = part),
      }),
    );
    harm.dmg = partyFoeHits(Math.max(0, rolled), fightersWeighed(foe, room.nowMs), seat);
    Object.assign(harm, dodgingWords(resolution, harm.dmg), armourWords(resolution, harm.dmg), blockWords(seat, resolution));
    this._seat(seat, room.nowMs).kept++;
    const missed = !(harm.dmg > 0);
    harm.dmg = gemGuarded(room, seat, foe, harm.dmg, 'arrow', room.nowMs);
    room.vitals?.harm(seat, foe, harm.dmg, room.nowMs, harm);
    gemsAnswered(room, seat, foe, harm, resolution, 'arrow', missed, room.nowMs);
    seatThorns(room, seat, foe, harm, room.nowMs, resolution);
    seat.send?.(harm);
    return true;
  }

  /**
   * One tick of every shot in the air, against the room's foes and its rest's encounters and the seats' `bodies`. A
   * seat that left has its shafts taken out of the air first.
   */
  step(dt, bodies) {
    if (this.falling.length) this._fall(this.room.nowMs);
    if (this.stuckKeys.size) this._pickUp(bodies);
    if (!this.flights.size) return;
    const live = this.flights.live;
    for (let k = 0; k < live.length; k++) {
      if (live[k].owner?.left !== true) continue;
      this.flights.forget(live[k].owner);
      k = -1;
    }
    const { foes, rest, level } = this.room;
    let all = foes;
    if (rest.size) {
      all = this._targets;
      all.length = 0;
      for (const f of foes) all.push(f);
      for (const f of rest.values()) all.push(f);
    }
    this.flights.step(dt, all, bodies, level.collider);
  }

  /** A seat's shots, for its leave line; empty when it loosed none. */
  summary(seat) {
    const s = this.seats.get(shotKeyOf(seat));
    if (!s || !(s.flown || s.refused)) return '';
    const malformed = s.malformed ? `, a bow its record cannot roll passed over` : '';
    return `, ${s.flown} shots flown, ${s.landed} landed, ${s.refused} refused${refusalReasons(s.why)}${s.past ? `, ${s.past} past its record's rounds` : ''}${malformed}`;
  }
}

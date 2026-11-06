// The shots in a room the server runs foes in, both ways, on the flight core (missiles.js). A seat's shot is judged
// when it comes: a bow the seat holds, a loose point at its believed eye, no quicker than the bow's release, a draw no
// longer than the server's clock saw. The server flies it and rolls what it lands on the seat's sheet, with the
// client's own shaft formula. A foe with a bow looses at its sprite's shaft frame, at the body of the seat it hunts,
// and the server rolls the shaft as the client rolls an enemy arrow. The struck seat alone is told, by a `harm` frame.
// A technique's loose comes once: a Piercing Shot flies through its foes, and a Volley's shafts fall where the client's
// runner lets them, each judged by the client's own technique rule.
import { ARROW_FLIGHT_SPEED, MISSILE_SPEED } from '../../src/systems/spellcast.js';
import { playerArrowDamage, lodgeShaft, techniquePierces } from '../../src/combat/arrowFlight.js';
import { techniqueById, techniqueFamily, techniqueMult } from '../../src/combat/technique/techniqueRoster.js';
import { blowMult, scaleBlowDamage } from '../../src/combat/technique/techniqueBlow.js';
import { volleyShafts } from '../../src/combat/technique/volleyFall.js';
import { techniqueLineOf } from '../../src/systems/loot/lootRarity.js';
import { signatureFor } from '../../src/systems/martialPaths.js';
import { bowFastDamage, bowFastStacks, bowKindOf } from '../../src/combat/bowBloom.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { isBackFacing } from '../../src/characters/enemy/enemyMotor.js';
import { enemyArrowOrigin, enemyTransformPoint, arrowAimDirection } from '../../src/characters/enemy/enemyTargets.js';
import { BOW_NUM_FRAMES, CLASSIC_UPDATE_INTERVAL, MAX_BOW_HELD_DRAWN_SECONDS } from '../../src/characters/weaponStates.js';
import { orbArchiveFor } from '../../src/characters/thunderlockIds.js';
import { takeAimedShot, aimedDirection, aimedArrowMeta, aimedBlowInfo } from '../../src/scenes/hostCombat.js';
import { ammoCountFor } from '../../src/systems/inventory.js';
import { foeFighters, partyFoeHits } from '../../src/systems/party/partyScale.js';
import { armsOk, siegeIsBow } from '../../src/net/siege/siegeRef.js';
import { CAPSULE_HEIGHT } from '../../src/player/motor.js';
import { Flights, VS_FOES, VS_SEATS } from './missiles.js';
import { stockSheet } from './character.js';
import { CLAIM_MATERIAL_MOST } from './sheet.js';
import { take } from './bucket.js';

/** The quickest a bow looses again: its release's frames at the classic tick, with no reload, as the weapon machine allows. */
export const SHOT_FLOOR_S = BOW_NUM_FRAMES.StrikeDown * CLASSIC_UPDATE_INTERVAL;
/** Shots a seat may bank against that floor, for frames a network brings close together. */
export const SHOT_BANK = 2;
/** How far a shot may leave from the eye the server believes: the bow hand's or a barrel's offset, and a body's drift. */
export const SHOT_FROM_SLACK_M = 1.5;
/** How much a seat's clock may run ahead of the server's between two shots, for its draw and its BOW-FAST stacks. */
export const SHOT_CLOCK_SLACK_MS = 250;
/** The longest draw the shared bow machine holds before it lets the arrow down. */
const DRAW_MS_MOST = MAX_BOW_HELD_DRAWN_SECONDS * 1000;
/** The resting bow's swing terms: the client reads the bow's live state when the shaft lands, which the server never sees. */
const RESTING_SWING = Object.freeze({ damage: 0, toHit: 0 });
/** How far short of a Volley's disc the eye's sight may stop: the client's aim stands a little off the ground it meets. */
const FALL_SIGHT_SLACK_M = 0.5;

/** Whether the eye at `from` sees the point `to`, short of FALL_SIGHT_SLACK_M. */
function sees(collider, from, to) {
  const way = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
  const distance = Math.hypot(way[0], way[1], way[2]);
  if (distance < 1e-6) return true;
  return collider.raycast(from, [way[0] / distance, way[1] / distance, way[2] / distance], distance) >= distance - FALL_SIGHT_SLACK_M;
}

/**
 * The record's sheet as the online client's own: the server marks it another machine's, so no fold meant for the
 * local player runs, and a martial path's signature is read of this view. Master Skills is in force online.
 */
const ownView = (sheet) => Object.create(sheet, { peer: { value: false }, _online: { value: true } });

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
    const signature = family ? signatureFor(ownView(seat.sheet), family) : null;
    if (signature?.id === claim.id) rule = signature;
  }
  if (!rule || (rule.mech !== 'rain' && rule.mech !== 'pierce') || (rule.mech === 'rain') !== (claim.centre != null)) return null;
  return { id: claim.id, rule, mult: techniqueMult(rule.base, value), slot: rule.path ? `sig:${rule.path}` : claim.id };
}

/**
 * BOW-HELD: the bow a seat's shot is rolled with, or null when the seat holds none of the kind it names. A seat on its
 * record shoots a bow of that template in the record's pack, the named material where it holds that one. A seat with
 * no record shoots only where its token signs a bow in the judged pack (`wa`'s ranged flag), and the bow stands at Iron
 * at most, as a claimed blade does. A stock sheet's seat is one with no record.
 * @param {any} seat @param {[number, number]} named the shot's `[template, material]`
 */
export function shotBow(seat, [template, material]) {
  if (!siegeIsBow(template)) return null;
  if (seat.sheetFrom === 'record') {
    let best = null;
    for (const it of seat.sheet?.items ?? []) {
      if (it?.group !== 'Weapons' || it.templateIndex !== template) continue;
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
    this.flights = new Flights({ collider: room.level.collider });
    /** Per seat: what it loosed, landed and had refused, and its clocks. */
    this.seats = new WeakMap();
    /** A Volley's shafts still to fall, each with the room time it goes at. */
    this.falling = [];
    /** The layout's foes and the rest's encounters, one list a tick, kept so a tick builds none. */
    this._targets = [];
    this._onShot = (flight, kind, body) => this._shotHit(flight, kind, body);
    this._onShaft = (flight, kind, body) => this._shaftHit(flight, kind, body);
  }

  _seat(seat, nowMs) {
    let s = this.seats.get(seat);
    if (!s) {
      s = { flown: 0, landed: 0, refused: 0, why: new Map(), bank: { n: SHOT_BANK, at: nowMs }, lastMs: -Infinity, stacks: 0, arrows: null, spent: 0, kept: 0, past: 0, bow: null, named: '', ready: new Map() };
      this.seats.set(seat, s);
    }
    return s;
  }

  _refuse(seat, s, why) {
    s.refused++;
    const n = (s.why.get(why) ?? 0) + 1;
    s.why.set(why, n);
    if (n === 1) this.room.log(`shots: ${seat.name ?? '?'} in ${this.room.key} loosed a shot refused for ${why}`);
    return null;
  }

  /** The seat's bow for a shot naming `named`, made once while the seat names the same one. */
  _bow(seat, s, named) {
    const key = `${seat.sheetFrom ?? ''}:${named[0]}:${named[1]}`;
    if (s.named !== key || seat.sheet !== s.sheet) {
      s.named = key;
      s.sheet = seat.sheet;
      s.bow = shotBow(seat, named);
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
    const bow = this._bow(seat, s, shot.weapon);
    if (!bow) return this._refuse(seat, s, 'no bow');
    const technique = shot.technique ? shotTechnique(seat, bow, shot.technique) : null;
    if (shot.technique && !technique) return this._refuse(seat, s, 'a technique its bow does not carry');
    const fall = technique?.rule.mech === 'rain' ? shot.technique : null;
    if (fall) {
      if (fall.shafts > technique.rule.arrows) return this._refuse(seat, s, 'more shafts than its technique looses');
      if (!this._fallInReach(m, technique.rule, fall.centre)) return this._refuse(seat, s, 'a volley out of its reach');
    } else {
      const eye = m.eye;
      const d = [shot.from[0] - eye[0], shot.from[1] - eye[1], shot.from[2] - eye[2]];
      const off = Math.hypot(d[0], d[1], d[2]);
      if (off > SHOT_FROM_SLACK_M) return this._refuse(seat, s, 'a loose point away from its eye');
      if (off > 1e-6 && this.room.level.collider.raycast(eye, [d[0] / off, d[1] / off, d[2] / off], off) < off) return this._refuse(seat, s, 'a loose point past a wall');
    }
    if (technique && nowMs < (s.ready.get(technique.slot) ?? -Infinity)) return this._refuse(seat, s, 'a technique before its cooldown');
    if (!take(s.bank, nowMs, 1 / SHOT_FLOOR_S, SHOT_BANK)) return this._refuse(seat, s, 'shooting too fast');
    if (technique) s.ready.set(technique.slot, nowMs + technique.rule.cooldown * 1000 - SHOT_CLOCK_SLACK_MS);
    const since = nowMs - s.lastMs + SHOT_CLOCK_SLACK_MS;
    const gun = !!orbArchiveFor(bow);
    const kind = bowKindOf(bow);
    s.stacks = gun ? 0 : bowFastStacks(s.stacks, since / 1000, kind);
    s.lastMs = nowMs;
    const data = { seat, weapon: bow, fast: s.stacks, pull: gun ? 1 : kind.pull, summoned: shot.summoned, drawMs: Math.min(shot.drawMs, DRAW_MS_MOST, since) };
    const speed = gun ? MISSILE_SPEED : ARROW_FLIGHT_SPEED;
    if (fall) return this._rain(seat, s, bow, technique, fall, m.pos, { ...data, speed }, nowMs);
    s.flown++;
    this._spend(seat, s, bow);
    const pierce = technique ? { technique: { id: technique.id, mult: technique.mult, pierce: technique.rule.through ?? 1 } } : null;
    return this._launchShot({ seat, from: shot.from, dir: shot.dir, data: { ...data, ...pierce, speed: speed * (technique?.rule.speed ?? 1) } });
  }

  /** A seat's shaft in the air, rolled where it meets a foe. */
  _launchShot({ seat, from, dir, data }) {
    return this.flights.launch({ owner: seat, from, dir, speed: data.speed, vs: VS_FOES, swept: true, data, onHit: this._onShot });
  }

  /** A Volley's disc where the client's aim could set it: within its range of the believed feet, in the eye's sight. */
  _fallInReach(motor, rule, centre) {
    const flat = Math.hypot(centre[0] - motor.pos[0], centre[2] - motor.pos[2]);
    if (flat > rule.range[1] + SHOT_FROM_SLACK_M || flat < rule.range[0] - SHOT_FROM_SLACK_M) return false;
    const collider = this.room.level.collider;
    const eye = motor.eye;
    return sees(collider, eye, [centre[0], centre[1] + 0.3, centre[2]]) || sees(collider, eye, [centre[0], eye[1], centre[2]]);
  }

  /**
   * A Volley's shafts on the fall the client's runner gives them (volleyFall.js), from the server's own walls and the
   * believed feet: the first now, each other at its time after it. Each spends a round. Answers the first's flight.
   */
  _rain(seat, s, bow, technique, fall, feet, data, nowMs) {
    const { shafts } = volleyShafts(technique.rule, fall.centre, feet, fall.shafts, fall.turn, this.room.level.collider);
    let first = null;
    for (let i = 0; i < shafts.length; i++) {
      s.flown++;
      this._spend(seat, s, bow);
      const summoned = ((fall.conjured >> i) & 1) === 1;
      const shot = { seat, from: shafts[i].from, dir: shafts[i].dir, data: { ...data, summoned, technique: { id: technique.id, mult: technique.mult, pierce: 1 } } };
      if (i === 0) first = this._launchShot(shot);
      else this.falling.push({ dueMs: nowMs + (shafts[i].at - shafts[0].at) * 1000, ...shot });
    }
    return first;
  }

  /** The Volley's shafts whose time has come, launched; a seat that left looses none. */
  _fall(nowMs) {
    let kept = 0;
    for (const shot of this.falling) {
      if (shot.dueMs > nowMs) this.falling[kept++] = shot;
      else if (!shot.seat.left) this._launchShot(shot);
    }
    this.falling.length = kept;
  }

  /**
   * One round spent from the count the seat's record began with, and the arrows foes' shafts gave it since. The server
   * never sees an arrow picked up, so a shot past the count is told once and flown.
   */
  _spend(seat, s, bow) {
    if (seat.sheetFrom !== 'record') return;
    s.arrows ??= ammoCountFor(seat.sheet?.items, bow);
    s.spent++;
    if (s.spent <= s.arrows + s.kept) return;
    if (s.past++ === 0) this.room.log(`shots: ${seat.name ?? '?'} in ${this.room.key} shot past the ${s.arrows} rounds its record holds`);
  }

  /**
   * A seat's shot on a foe: the client's roll on the seat's sheet, weighed by its technique, landed as a blow, its arrow
   * lodged as the client lodges one. A Piercing Shot flies on until it has struck its number (techniquePierces).
   */
  _shotHit(flight, kind, foe) {
    if (kind !== 'foe') return true;
    const { seat, weapon, fast, pull, summoned, drawMs, technique } = flight.data;
    const room = this.room;
    seat.sheet ??= stockSheet();
    const feet = seat.shadow?.motor?.pos ?? null;
    const shaft = { weapon, fast, pull, summoned };
    const rolled = playerArrowDamage(shaft, foe, {
      playerEntity: seat.sheet,
      swing: RESTING_SWING,
      back: feet ? isBackFacing(foe.ai.yaw, foe.ai.feet, feet) : false,
      weaponAnimTime: drawMs,
      rolls: room.rolls,
    });
    const dmg = Math.max(0, bowFastDamage(shaft, technique ? scaleBlowDamage(rolled, blowMult(technique, foe)) : rolled));
    this._seat(seat, room.nowMs).landed++;
    room._land(foe, seat, dmg, room.nowMs);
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
      data: { foe: f, seat: body.seat, weapon: f.entity.weapon, aimed: !!meta.aimed, at: nowMs },
      onHit: this._onShaft,
    });
  }

  /**
   * A foe's shaft met a body. It stops on the first one, but only the seat it was loosed at is rolled against, as the
   * client's enemy arrow arm judges: the roll on that seat's sheet, weighed by the players fighting the foe. That arm
   * sets off no monster-hit rider, so none is asked here.
   */
  _shaftHit(flight, kind, body) {
    const { foe, seat, weapon, aimed } = flight.data;
    if (kind !== 'seat' || body !== seat || seat.left) return true;
    const room = this.room;
    const harm = { t: 'harm', i: foe.i, dmg: 0, k: 'arrow', ra: 1 };
    if (foe.enc) harm.xs = 1;
    seat.sheet ??= stockSheet();
    const rolled = calculateAttackDamage(foe.entity, seat.sheet, {
      weapon,
      blowInfo: aimedBlowInfo({ aimed }),
      rolls: room.rolls,
      onInflictPoison: (_attacker, _target, poison) => (harm.pt = poison),
      onStruckPart: (part) => part >= 0 && (harm.bp = part),
    });
    harm.dmg = partyFoeHits(Math.max(0, rolled), foeFighters(foe, room.nowMs), seat);
    this._seat(seat, room.nowMs).kept++;
    seat.send?.(harm);
    return true;
  }

  /** One tick of every shot in the air, against the room's foes and its rest's encounters and the seats' `bodies`. */
  step(dt, bodies) {
    if (this.falling.length) this._fall(this.room.nowMs);
    if (!this.flights.size) return;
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
    const s = this.seats.get(seat);
    if (!s || !(s.flown || s.refused)) return '';
    const why = [...s.why].map(([k, n]) => `${n} for ${k}`).join(', ');
    return `, ${s.flown} shots flown, ${s.landed} landed, ${s.refused} refused${why ? ` (${why})` : ''}${s.past ? `, ${s.past} past its record's rounds` : ''}`;
  }
}

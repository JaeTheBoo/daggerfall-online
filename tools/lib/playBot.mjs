// A scripted player for play tests of the game server. It speaks the server's own wire as an honest page does, with
// none of the page's scene: its body is the client's PlayerMotor, sent in batches as the shadow host sends them
// (src/scenes/gsShadowHost.js); its health, magicka and fatigue are reported as the vitals host reports them
// (gsVitalsHost.js); its swings, shots and casts go up unrolled and it shows only what comes back (gsBlowHost.js,
// gsMagicHost.js); and it stands, leads and fights held foes as the led host does (gsLedHost.js). It keeps every
// frame it heard and sent. A scenario gives it orders each tick through `brain`; what an honest page would not do
// (a swing while paralysed, a cast it cannot pay) it skips, and counts the skip.
import { PlayerMotor, EYE_HEIGHT, CAPSULE_HEIGHT } from '../../src/player/motor.js';
import {
  encodeFrame,
  spellKey,
  carriedPart,
  usedPart,
  readFix,
  readGsHarm,
  readGsFx,
  readGsVitDown,
  readGsBlow,
  readGsSpell,
  readGsGain,
  readGsLoot,
  readGsClaim,
  readGsCast,
  readGsShot,
  GS_VIT_REPORT_MS,
  GS_RISE_SAY_MS,
  GS_LINGER,
  GS_LED_MAX,
  GS_CAST_N_MAX,
  GS_SHOT_ID_MAX,
  GS_CAST_ON_MAX,
  ACT_RECORDS_MAX,
} from '../../src/net/gsWire.js';
import { pieceCount } from '../../src/systems/roomLoot.js';
import { TECHNIQUES } from '../../src/combat/technique/techniqueRoster.js';
import { allyCastable } from '../../src/systems/allyCast.js';
import { DECLARE, DECLARES_PER_REPORT } from '../../src/net/wild/pvpVitals.js';
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { castingLevel } from '../../src/systems/mentorMode.js';
import { foeDamageScaled } from '../../src/combat/formulas.js';
import { maxFatigue } from '../../src/systems/statMods.js';
import { FATIGUE_LOSS, FATIGUE_DRAIN_SCALE } from '../../src/systems/statMods.js';
import { healthRecoveryRate, fatigueRecoveryRate, spellPointRecoveryRate } from '../../src/systems/rest/rest.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { SWING_FATIGUE_COST } from '../../src/scenes/hostCombat.js';
import { WEAPON_REACH } from '../../src/combat/playerWeapon.js';
import {
  MISSILE_SPEED,
  ARROW_FLIGHT_SPEED,
  TOUCH_RANGE,
  EXPLOSION_RADIUS,
  rollMagnitude,
  pickTouchTarget,
} from '../../src/systems/spellcast.js';
import { isHealHealth, isHealSpellPoints } from '../../src/systems/effects.js';
import { potionBundle } from '../../src/systems/potions.js';
import { RESURRECT_HEALTH_PCT } from '../../src/systems/resurrect.js';
import { unmodelled, jumpBase, SEND_MS, LED_BODY_MS } from '../../src/scenes/gsShadowHost.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { wornOf, wornKey, wornPieces, layWorn, unnamedSlots } from '../../src/systems/wearLaw.js';
import { readGsWorn, readGsKit, GS_WEAR_N_MAX } from '../../src/net/gsWear.js';
import { WEAR_WAIT_MS } from '../../game-server/src/seatWear.js';
import { gsSheetOf } from '../../src/net/gsSheet.js';
import { BUILD_TAG } from '../../src/buildTag.js';

/** How the bot plays: its paces in milliseconds and its reaches in metres. Each is inside what an honest page does. */
export const PLAY = Object.freeze({
  /** One swing, one shot and one cast follow another no sooner than this. */
  swingMs: 1000,
  shotMs: 1200,
  castMs: 1000,
  /** A cast's hands: the spell leaves them this long after its magicka was spent. */
  releaseMs: 300,
  /** A bow's draw as the shot says it. */
  drawMs: 600,
  /** After the body is placed (a spawn, a Recall) no hand acts for this long: none is that quick. */
  settleMs: 500,
  /** How near the bot stops by a goal, and how near a foe it swings from: inside its blade's reach. */
  stopM: 0.3,
  meleeM: WEAPON_REACH - 0.6,
  /** How near a foe a touch is cast from, and an area about the caster. */
  touchM: TOUCH_RANGE - 0.8,
  areaM: EXPLOSION_RADIUS - 1,
  /** How often it says where its held foes stand, how fast one walks and how near it comes: the page's own. */
  ledReportMs: 200,
  heldSpeed: 3.2,
  heldNearM: 1.4,
  /** A held foe's blow comes due this often while the bot asks for its swings, and reaches this far. */
  heldSwingMs: 1600,
  heldReachM: 2.25,
  /** A placement longer than this is one the server judges by its cause (game-server/src/placeCause.js). */
  placeLongM: 2,
  /** A refused ask is asked again after this, twice as long each time, to the most. */
  askAgainMs: 2000,
  askAgainMostMs: 30_000,
});

const SILENCED = GS_LINGER.silenced;
const PARALYSED = GS_LINGER.paralyze;
const STILL = Object.freeze({
  forward: 0,
  strafe: 0,
  run: false,
  autoRun: false,
  back: false,
  sneak: false,
  jump: false,
  up: false,
  down: false,
  crouch: false,
});
const cm = (v) => Math.round(v * 100) / 100;
const mm = (v) => Math.round(v * 1000) / 1000;
const tenThousandth = (v) => Math.round(v * 1e4) / 1e4;
const whole = (v) => (Number.isFinite(v) ? Math.max(0, Math.floor(v)) : 0);
const unit = (v) => {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
};
const flat = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);

/** A foe's name in the bot's table: a layout foe by its index, a room's encounter (a held foe is one) by its number. */
export const foeKey = (i, xs) => `${xs ? 'x' : 'l'}${i}`;

/** The same rolls every run. */
export function seededRolls(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

export class PlayBot {
  /**
   * @param {{ name: string, account: string, rid: string, entity: any, ground: { collider: any, waterSurfaceYAt?: ((x: number, z: number) => number|null)|null, actions?: any },
   *   stats: { speed: number, running: number, swimming: number }, home?: number[], cell?: boolean, rand?: () => number,
   *   pageCopy?: (key: string) => { height?: number, scale?: number }|null, play?: typeof PLAY }} deps
   *   `entity` is the bot's character as its page restored it. `ground` is the page's own walls. In a cell `home` is
   *   where the motor's origin stands in the world's metres. `pageCopy` answers what a page knows of a foe from
   *   its own copy of it: its height and the scale of its blows.
   */
  constructor({
    name,
    account,
    rid,
    entity,
    ground,
    stats,
    home = [0, 0, 0],
    cell = false,
    turn = null,
    rand = seededRolls(),
    pageCopy = () => null,
    play = PLAY,
  }) {
    Object.assign(this, { name, account, rid, entity, ground, stats, home, cell, turn, rand, pageCopy, play });
    this.motor = new PlayerMotor(ground.collider, stats);
    this.send = () => false;
    this.room = null;
    this.open = false;
    this.closed = null;
    /** The build its page says it is of in its hello, as a built page says its own (net/pageBuild.js). */
    this.build = BUILD_TAG;
    /** What the welcome said: the server runs foes here, counts this health, corrects movement. */
    this.served = false;
    this.counted = false;
    this.enforce = false;
    this.heldStats = null;
    /** Every frame heard and sent, with the bot's clock. */
    this.heardLog = [];
    this.sentLog = [];
    /** Frames the page's own reader would refuse: a defect of the wire. */
    this.unread = [];
    this.brain = null;
    this._body();
    this._vitals();
    this._fight();
    this._held();
    this._wears();
  }

  // ─── the body ─────────────────────────────────────────────────────────────────────────────────────────────────

  _body() {
    this.frames = [];
    this.jumps = [];
    this.free = false;
    this.anchor = true;
    this.fixN = 0;
    this.fix = null;
    this.fixes = [];
    this.flags = [];
    this.lastBatch = -Infinity;
    this.bodyAt = null;
    this.yaw = 0;
    this.goal = null;
    this.run = false;
    this.batches = 0;
  }

  /** Whether the page flies its own shafts and missiles here: a cell and a building, where it names the foe met. */
  get pageFlies() {
    return this.cell || this.turn != null;
  }

  /** Where the body stands in the room's frame: the dungeon's own, or the world's metres in a cell. */
  at() {
    const p = this.motor.pos;
    return [this.home[0] + p[0], p[1], this.home[2] + p[2]];
  }

  eye() {
    const p = this.at();
    return [p[0], p[1] + EYE_HEIGHT, p[2]];
  }

  /**
   * The body is placed, as a spawn, a teleport or a recall places it: the next batch says so. Between walls a long
   * placement stands where the server knows its cause: `onPlaced` (the stage's) hears each, to give the server one.
   */
  placeAt(p, now = this.lastBatch) {
    const here = this.at();
    const long = !this.cell && Math.hypot(p[0] - here[0], p[1] - here[1], p[2] - here[2]) > this.play.placeLongM;
    if (long) this.onPlaced?.(p, now);
    this.motor.spawn(p[0] - this.home[0], p[1], p[2] - this.home[2]);
    this.anchor = true;
    this.placedAt = now;
    return true;
  }

  /** Whether the body was placed so lately that no hand has had time to act: a swing, a draw and a cast take longer. */
  _justPlaced(now) {
    return now - (this.placedAt ?? -Infinity) < this.play.settleMs;
  }

  /** Whether the body's own input is held: dead, or paralysed by the server's word. */
  get stuck() {
    return !this.alive || this.paralysed;
  }

  /**
   * The page's fatigue band, when a scenario sets `band` (systems/worldTick.js, DFU PlayerEntity.cs): at each game
   * minute the loss of what the body does then, none standing on the ground, and a jump's at each jump, at the
   * multiplier 1. Its minute falls `bandS` seconds into the bot's motion, as a page's falls where its clock puts it.
   */
  _band(dt) {
    const m = this.motor;
    const charge = (/** @type {number} */ loss) => {
      this.entity.fatigue = Math.max(0, this.entity.fatigue - Math.trunc(loss * FATIGUE_DRAIN_SCALE));
    };
    if (m.jumped) charge(FATIGUE_LOSS.Jumping);
    this.bandS = (this.bandS ?? 0) + dt;
    for (; this.bandS >= 1 / CLASSIC_MINUTES_PER_SECOND; this.bandS -= 1 / CLASSIC_MINUTES_PER_SECOND) {
      if (m.climb?.isClimbing) charge(FATIGUE_LOSS.Climbing);
      else if (m.isRunning && !m.standing) charge(FATIGUE_LOSS.Running);
      else if (!m.standing || m.swimming) charge(FATIGUE_LOSS.Default);
    }
  }

  /** Three motor updates for a tick of `ms`, each recorded as the shadow host records one, then the batch. */
  _move(now, ms) {
    for (let k = 0; k < 3; k++) {
      if (this.fix) this._obey();
      const dt = ms / 3000;
      const input = { ...STILL };
      const here = this.at();
      if (this.goal && !this.stuck) {
        const far = flat(here, this.goal);
        this.yaw = far > 1e-3 ? Math.atan2(this.goal[0] - here[0], this.goal[2] - here[2]) : this.yaw;
        if (far > this.play.stopM) {
          input.forward = 1;
          input.run = this.run;
        }
      }
      this._water();
      this.motor.update(dt, input, this.yaw, 0);
      if (this.band && this.alive) this._band(dt);
      if (this.motor.jumped) this.jumps.push(this.frames.length);
      this.frames.push(encodeFrame(dt, input, this.yaw, 0));
      if (unmodelled(this.motor, this.heldStats)) this.free = true;
    }
    // with no socket nothing is kept to send: the next batch a seat hears is a placement
    if (!this.open) {
      this.frames = [];
      this.jumps = [];
      this.anchor = true;
      return;
    }
    if (now - this.lastBatch < SEND_MS) return;
    const m = this.motor;
    const w = this.cell || m.waterSurfaceY == null ? null : m.waterSurfaceY;
    const a = this.free || this.anchor ? { a: m._acc ?? 0 } : {};
    const o = this.anchor && this.turn ? { o: this.turn } : {};
    // a bot that sheathes its weapon says so, as a page does for a language check (gsWire.js `h`)
    const h = this.sheathed === true ? { h: 1 } : {};
    this._say(
      {
        t: 'in',
        f: this.frames,
        j: this.jumps,
        p: this.at(),
        w,
        free: this.free,
        anchor: this.anchor,
        ...a,
        ...o,
        ...h,
        ...(this.fixN ? { n: this.fixN } : {}),
      },
      now,
    );
    this.frames = [];
    this.jumps = [];
    this.free = false;
    this.anchor = false;
    this.lastBatch = now;
    this.bodyAt ??= now;
    this.batches++;
  }

  /** The swim test the dungeon host runs before each motor update. */
  _water() {
    const m = this.motor;
    const surfaceAt = this.ground.waterSurfaceYAt;
    if (!surfaceAt) return;
    const surf = surfaceAt(m.pos[0], m.pos[2]);
    m.waterSurfaceY = surf;
    m.isPlayerSwimming = m.swimming = surf != null && m.pos[1] + m.height / 2 + (50 * 0.025 - 0.95) < surf;
  }

  /** The server put the body back: it stands where the fix says, and what it had not sent is let go. */
  _obey() {
    const { n, p } = this.fix;
    this.fix = null;
    if (this.cell) return;
    this.motor.spawn(p[0], p[1], p[2]);
    this.fixN = n;
    this.frames = [];
    this.jumps = [];
    this.free = false;
    this.anchor = false;
  }

  // ─── health, magicka and fatigue ──────────────────────────────────────────────────────────────────────────────

  _vitals() {
    this.vit = {
      n: 0,
      w: 0,
      sentAt: -Infinity,
      last: '',
      fell: false,
      roseAt: -Infinity,
      drunk: [],
      poured: [],
      sent: 0,
    };
    this.alive = this.entity.health > 0;
    this.diedAt = null;
    this.deaths = [];
    this.cuts = [];
    /** What a foe's spell left on the bot, as the server last said it: its code and its rounds. */
    this.linger = new Map();
    this.lingerLog = [];
    /** Each time the server's word began or ended a hold on the bot. */
    this.holds = [];
    this.harms = [];
    this.gains = [];
    this.dropped = 0;
  }

  get paralysed() {
    return this.linger.has(PARALYSED);
  }

  get silenced() {
    return this.linger.has(SILENCED);
  }

  /** Damage through the page's door as a bot has it: one blow from full leaves 1, and nothing else stands in it. */
  _hurt(n, now, why) {
    const e = this.entity;
    if (!(n > 0) || !(e.health > 0)) return 0;
    const spared = e.health >= e.maxHealth && n >= e.health;
    const took = spared ? e.health - 1 : Math.min(e.health, n);
    e.health -= took;
    if (!(e.health > 0)) this._die(now, why);
    return took;
  }

  _die(now, why) {
    this.entity.health = 0;
    if (!this.alive) return;
    this.alive = false;
    this.diedAt = now;
    this.deaths.push({ at: now, why, where: this.at() });
  }

  _drain(pool, n) {
    if (n > 0) this.entity[pool] = Math.max(0, (this.entity[pool] ?? 0) - n);
  }

  _setLinger(list, now) {
    const was = this.paralysed;
    this.linger = new Map(list.map(([code, rounds]) => [code, rounds]));
    this.lingerLog.push({ at: now, l: list.map((r) => r.slice()) });
    if (was !== this.paralysed) this.holds.push({ at: now, held: this.paralysed });
  }

  /** A fallen bot stands again where it fell, at the share of its health a Resurrect gives, and says so at once and a while. */
  rise(now, pct = RESURRECT_HEALTH_PCT) {
    if (this.alive) return false;
    this.entity.health = Math.max(1, Math.floor((this.entity.maxHealth * pct) / 100));
    this.alive = true;
    // the server counts it dead until its next report says the rise: no hand acts before that report has gone,
    // and the report goes at once, as the page's does
    this.riseOwed = true;
    this._report(now);
    return true;
  }

  /**
   * The page's collapse from exhaustion, its rest arm (world.js onExhaustedExterior): said at once with `x`, as the
   * vitals host says it, then the hour's rest raises the vitals as the page's own does (rest.js exhaustionOutcome).
   */
  collapse(now, { day = false, inside = true } = {}) {
    if (!this.alive) return this._skip('collapse');
    this.outOwed = true;
    this._report(now);
    const e = this.entity;
    e.health = Math.min(e.maxHealth, e.health + healthRecoveryRate(e, { day, inside }));
    e.fatigue = Math.min(maxFatigue(e), e.fatigue + fatigueRecoveryRate(maxFatigue(e)));
    e.magicka = Math.min(e.maxMagicka ?? Infinity, (e.magicka ?? 0) + spellPointRecoveryRate(e));
    return true;
  }

  /** A bottle drunk: its kind and its recipe go with the next report, and it leaves the pack. */
  drink(recipe, kind = 'other') {
    const bottle = this.entity.items?.find((it) => it?.potionRecipeKey === recipe && (it.stackCount ?? 1) > 0);
    if (!this.alive || !bottle || this.vit.drunk.length >= DECLARES_PER_REPORT) return this._skip('drink');
    bottle.stackCount = (bottle.stackCount ?? 1) - 1;
    if (bottle.stackCount <= 0) this.entity.items.splice(this.entity.items.indexOf(bottle), 1);
    // what the bottle heals lands on the page; its wards are the server's to hold, by the report's word
    const bundle = potionBundle(recipe);
    if (bundle) this._selfLand(bundle);
    this.vit.drunk.push(
      kind === 'health' ? DECLARE.hpPotion : kind === 'magicka' ? DECLARE.mpPotion : DECLARE.otherPotion,
    );
    this.vit.poured.push(recipe);
    return true;
  }

  /** The report the vitals host sends: when a vital, the word or the cast seen moved, a bottle was drunk, at its pace. */
  _report(now) {
    if (!this.open || !this.counted) return false;
    const v = this.vit;
    const say = this._vitNow();
    if (!(say.h > 0)) v.fell = true;
    else if (v.fell) [v.fell, v.roseAt, v.last] = [false, now, ''];
    const rising = now - v.roseAt < GS_RISE_SAY_MS;
    const key = this._vitKey(say);
    if (key === v.last && !this.outOwed && !v.drunk.length && !v.poured.length) return false;
    // a rise no report has said yet does not wait for the pace (gsVitalsHost.js pump), though the last report went
    // in the same millisecond
    if (!this.riseOwed && !this.outOwed && !(v.roseAt > v.sentAt) && now - v.sentAt < GS_VIT_REPORT_MS) return false;
    v.n++;
    const told = v.drunk.splice(0);
    const bottles = v.poured.splice(0);
    this._say(
      {
        t: 'vit',
        n: v.n,
        w: v.w,
        ...say,
        cv: this.castSeen,
        ...(told.length ? { u: told } : {}),
        ...(bottles.length ? { p: bottles } : {}),
        ...(rising ? { rz: 1 } : {}),
        ...(this.outOwed ? { x: 1 } : {}),
      },
      now,
    );
    if (rising) this.riseOwed = false;
    this.outOwed = false;
    v.last = rising ? '' : key;
    v.sentAt = now;
    v.sent++;
    return true;
  }

  /** The bot's vitals as a report says them: whole numbers. */
  _vitNow() {
    const e = this.entity;
    return {
      h: whole(e.health),
      hm: whole(e.maxHealth),
      m: whole(e.magicka),
      mm: whole(e.maxMagicka),
      f: whole(e.fatigue),
      fm: whole(maxFatigue(e)),
    };
  }

  _vitKey(say) {
    return `${this.vit.w},${say.h},${say.hm},${say.m},${say.mm},${say.f},${say.fm},${this.castSeen}`;
  }

  /** Whether the last report says the bot as it stands now: nothing waits to be said. */
  get reported() {
    return this.vit.last === this._vitKey(this._vitNow()) && !this.vit.drunk.length && !this.vit.poured.length;
  }

  // ─── what the server says ─────────────────────────────────────────────────────────────────────────────────────

  heard(frame, now) {
    this.heardLog.push({ at: now, f: frame });
    const t = frame?.t;
    if (t === 'welcome') this._welcome(frame, now);
    else if (t === 'foes') this._foes(frame.data, now);
    else if (t === 'harm') this._harm(frame, now);
    else if (t === 'fx') this._round(frame, now);
    else if (t === 'vit') this._vitDown(frame, now);
    else if (t === 'blow') this._blow(frame, now);
    else if (t === 'spell') this._verdict(frame, now);
    else if (t === 'gain') this._gain(frame, now);
    else if (t === 'stood') this._stood(frame, now);
    else if (t === 'loot') this._loot(frame, now);
    else if (t === 'worn') this._worn(frame, now);
    else if (t === 'kit') this._kit(frame, now);
    else if (t === 'flag') this.flags.push({ at: now, why: frame.why, metres: frame.metres });
    else if (t === 'fix' && this.enforce) {
      const fix = readFix(frame);
      if (!fix) return void this.unread.push({ at: now, f: frame });
      this.fix = fix;
      this.fixes.push({ at: now, why: fix.why, p: fix.p, held: this.paralysed });
    }
    this._report(now);
  }

  _welcome(frame, now) {
    this.open = true;
    this.served = frame.foes === true;
    this.counted = this.served && frame.vt === 1;
    this.enforce = frame.enforce === true;
    this.heldStats = frame.stats ?? null;
    this.room = frame.room;
    this.anchor = true;
    this.fixN = 0;
    this.fix = null;
    this.bodyAt = null;
    Object.assign(this.vit, { n: 0, w: 0, sentAt: -Infinity, last: '', fell: false, roseAt: -Infinity });
    this.vit.drunk.length = this.vit.poured.length = 0;
    this.linger = new Map();
    this.costs.clear();
    this.castSeen = 0;
    this._newRoom(now);
    // the doors and platforms of the page's own copy go up at the welcome, as the shadow host sends them
    const records = this.ground.actions?.collectSaveData?.() ?? [];
    for (let i = 0; i < records.length; i += ACT_RECORDS_MAX)
      this._say({ t: 'act', a: records.slice(i, i + ACT_RECORDS_MAX) }, now);
    // a new server holds what the page wears from its welcome: the worn set goes up afresh (scenes/gsWearHost.js)
    this.wornSent = null;
    this.wearOwed = null;
    this.kits = new Map();
    this.wear(now);
  }

  /**
   * A welcome is a new room on the server. Its stream starts afresh, what was in the air when the last socket
   * closed gets no answer, and every held foe is the page's own again until it is asked for by its number: one
   * that stands as a foe, one that lies dead as the body its character carried (`cy`).
   */
  _newRoom(now) {
    this.foes = new Map();
    this.lootWords = new Map();
    this.lootLists = new Map();
    this.lootBonus = new Map();
    // the server trusts where a body stands a second after its first word: no hand acts and nothing is taken before
    this.placedAt = now;
    for (const list of [this.swings, this.shots, this.casts])
      for (const x of list.values()) if (!x.verdict) x.lost ??= now;
    for (const c of this.claims) if (!c.verdict) c.lost ??= now;
    this.heldById = new Map();
    for (const h of this.held.values()) {
      if (h.gone) continue;
      Object.assign(h, {
        i: null,
        key: null,
        askedAt: null,
        askAt: now,
        tries: 0,
        fx: [],
        swingAsked: null,
        pieces: null,
        lost: null,
      });
      (h.rooms ??= []).push({ at: now, room: this.room, dead: h.dead });
    }
  }

  /** A blow the server rolled at the bot. Its word is applied whether it landed or was dropped, as on the page. */
  _harm(frame, now) {
    const harm = readGsHarm(frame);
    if (!harm) return void this.unread.push({ at: now, f: frame });
    const key = foeKey(harm.i, harm.xs);
    const foe = this.foes.get(key) ?? null;
    const mine = harm.xs ? (this.heldById.get(harm.i) ?? null) : null;
    const before = this.entity.health;
    let took = 0;
    let how = 'landed';
    // the page lands nothing from a foe it does not stand or holds dead, nor on a player who lies dead
    if (!this.alive || (!foe && !mine) || (mine ? mine.dead : foe.d)) how = 'dropped';
    else if (harm.sp != null && harm.sv) {
      took = this._hurt(harm.dmg, now, `a spell of ${key}`);
      this._drain('magicka', harm.sv.m);
      this._drain('fatigue', harm.sv.f);
      this._setLinger(harm.sv.fx, now);
      how = 'spell';
    } else if (harm.sp != null) how = 'a spell left to the page';
    else if (harm.bk != null) how = 'its own spell turned back';
    else if (harm.far) how = 'far';
    else
      took = this._hurt(
        foeDamageScaled({ damageScale: this.pageCopy(key)?.scale ?? 1 }, harm.dmg),
        now,
        `a blow of ${key}`,
      );
    if (how === 'dropped') this.dropped++;
    if (Number.isSafeInteger(harm.w) && harm.w > this.vit.w) this.vit.w = harm.w;
    const asked = mine?.swingAsked != null && now - mine.swingAsked <= 1500;
    if (mine) mine.swingAsked = null;
    this.harms.push({
      at: now,
      key,
      how,
      dmg: harm.dmg,
      took,
      before,
      after: this.entity.health,
      w: harm.w ?? null,
      sv: harm.sv ?? null,
      sp: harm.sp ?? null,
      far: harm.far,
      arrow: !!harm.arrow,
      held: !!mine,
      asked: !!asked,
    });
  }

  /** A round the server ran on what a foe's spell left: what it took, and what lingers now. */
  _round(frame, now) {
    const round = readGsFx(frame);
    if (!round) return void this.unread.push({ at: now, f: frame });
    if (this.alive) {
      this._hurt(round.dmg, now, 'a round');
      this._drain('magicka', round.m);
      this._drain('fatigue', round.f);
    }
    this._setLinger(round.l, now);
    if (Number.isSafeInteger(round.w) && round.w > this.vit.w) this.vit.w = round.w;
  }

  /** The server cut the health it could not account for, or called the bot dead. */
  _vitDown(frame, now) {
    const down = this.counted ? readGsVitDown(frame) : null;
    if (!down) return void this.unread.push({ at: now, f: frame });
    this.vit.w = Math.max(this.vit.w, down.w);
    if (down.d) {
      this.cuts.push({ at: now, dead: true, alive: this.alive, health: this.entity.health });
      return this._die(now, 'the server called it');
    }
    this.cuts.push({ at: now, c: down.c, health: this.entity.health, alive: this.alive });
    if (this.entity.health > 0) this.entity.health = Math.max(1, this.entity.health - down.c);
    // a cut of magicka or fatigue (GS_VITALS=all), as the vitals host applies it
    if (down.cm || down.cf) Object.assign(this.cuts.at(-1), { cm: down.cm, cf: down.cf });
    if (this.entity.health > 0 && down.cm > 0) this.entity.magicka = Math.max(0, this.entity.magicka - down.cm);
    if (this.entity.health > 0 && down.cf > 0) this.entity.fatigue = Math.max(0, this.entity.fatigue - down.cf);
  }

  _gain(frame, now) {
    const gain = readGsGain(frame);
    if (!gain) return void this.unread.push({ at: now, f: frame });
    this.gains.push({ at: now, ...gain });
    if (!this.alive) return;
    const e = this.entity;
    e.health = Math.min(e.maxHealth, e.health + gain.h);
    e.fatigue = Math.min(maxFatigue(e), e.fatigue + gain.f);
    e.magicka = Math.min(e.maxMagicka, e.magicka + gain.m);
  }

  // ─── fights ───────────────────────────────────────────────────────────────────────────────────────────────────

  _fight() {
    /** Every foe the stream named, by its key: `{ i, xs, t, feet, h, k, d, pc, fx, ld, an, ao, c, s }`. */
    this.foes = new Map();
    this.layout = 0;
    this.swingQ = 0;
    this.shotN = 0;
    this.castN = 0;
    this.castSeen = 0;
    this.lastSwing = this.lastShot = this.lastCast = -Infinity;
    /** What waits for its verdict: swings by `q`, shots by `n`, casts by `n`. */
    this.swings = new Map();
    this.shots = new Map();
    this.casts = new Map();
    this.costs = new Map();
    this.verdicts = [];
    this.later = [];
    this.skips = {};
    this.claims = [];
    this.lootWords = new Map();
    /** Each container's own list and the bot's bonus on it, as the server told them: `{ k, g, pieces, h }`. */
    this.lootLists = new Map();
    this.lootBonus = new Map();
    this.lootSaid = [];
    this.claimedPlaces = new Set();
    this.grantIds = [];
    this.rests = [];
    this.gifts = [];
    this.volleyAt_ = -Infinity;
  }

  _skip(why) {
    this.skips[why] = (this.skips[why] ?? 0) + 1;
    return false;
  }

  /** The stream's records laid on the table: a layout foe by its index, an encounter by the room's number. */
  _foes(data, now) {
    if (!data || typeof data !== 'object') return;
    if (Number.isInteger(data.lc)) this.layout = data.lc;
    const lay = (r, xs) => {
      if (!Number.isInteger(r?.i)) return;
      const key = foeKey(r.i, xs);
      const was = this.foes.get(key) ?? {};
      const rec = {
        ...was,
        i: r.i,
        xs,
        t: r.t,
        feet: r.f,
        h: r.h,
        d: r.d === 1,
        pc: r.pc === 1,
        fx: Array.isArray(r.fx) ? r.fx : [],
        c: r.c,
        s: r.s,
        g: r.g,
        at: now,
      };
      if (Number.isFinite(r.k)) rec.k = r.k;
      if (r.ld === 1) Object.assign(rec, { ld: true, an: r.an, ao: r.ao });
      if (r.d === 1 && !was.d) rec.diedAt = now;
      this.foes.set(key, rec);
      if (xs) this._heldRecord(rec, now);
    };
    for (const r of Array.isArray(data.f) ? data.f : []) lay(r, false);
    for (const r of Array.isArray(data.x) ? data.x : []) lay(r, true);
  }

  /** What a page's own copy of a foe says of it, with a player's size where it says nothing. */
  _copy(key) {
    const c = this.pageCopy(key) ?? {};
    return { height: c.height ?? CAPSULE_HEIGHT, scale: c.scale ?? 1 };
  }

  /**
   * A foe the server holds that a page leads: the bot's own, or its puppet of another page's, which stands where
   * the stream says. Null for a foe the server runs itself.
   */
  _ledFoe(key) {
    const own = this._heldByKey(key);
    if (own) return own;
    if (key?.[0] !== 'x' || !this.foes.get(key)?.ld) return null;
    const rec = () => this.foes.get(key);
    return {
      puppet: true,
      get i() {
        return rec()?.i ?? null;
      },
      get dead() {
        return rec()?.d !== false;
      },
      get at() {
        return rec()?.feet ?? null;
      },
    };
  }

  /** Where a foe's feet are on the bot's page: its own held foe where it leads it, any other where the stream says. */
  feetOf(key) {
    return this._heldByKey(key)?.at ?? this.foes.get(key)?.feet ?? null;
  }

  /** The middle of a foe's body, where a swing, a touch and a shaft are aimed. */
  middleOf(key) {
    const feet = this.feetOf(key);
    return feet ? [feet[0], feet[1] + this._copy(key).height / 2, feet[2]] : null;
  }

  /** How far the foe stands from the bot across the ground, or Infinity for one it does not know. */
  farOf(key) {
    const feet = this.feetOf(key);
    return feet ? flat(this.at(), feet) : Infinity;
  }

  /** How far the middle of the foe's body is from the bot's eye, as a page measures a swing and a touch. */
  reachOf(key) {
    const mid = this.middleOf(key);
    const eye = this.eye();
    return mid ? Math.hypot(mid[0] - eye[0], mid[1] - eye[1], mid[2] - eye[2]) : Infinity;
  }

  aimAt(key) {
    const mid = this.middleOf(key);
    const eye = this.eye();
    return mid ? unit([mid[0] - eye[0], mid[1] - eye[1], mid[2] - eye[2]]) : null;
  }

  /** Whether no wall of the bot's own stands between its chest and the foe's. A cell has none. */
  sees(key) {
    const feet = this.feetOf(key);
    return !!feet && this.seesAt(feet);
  }

  /** The same for a body's height at `feet`, whatever stands there: a foe, a body, a pile's foot. */
  seesAt(feet) {
    if (this.cell) return true;
    const p = this.motor.pos;
    const from = [p[0], p[1] + 1, p[2]];
    const to = [feet[0] - from[0], feet[1] + 1 - from[1], feet[2] - from[2]];
    const len = Math.hypot(to[0], to[1], to[2]);
    return len < 1e-6 || this.ground.collider.raycast(from, [to[0] / len, to[1] / len, to[2] / len], len) >= len;
  }

  /** The foes the stream says stand hostile, the nearest first, those `pick` takes. */
  hostile(pick = () => true) {
    const out = [];
    for (const [key, f] of this.foes) if (!f.d && !f.pc && !f.ld && pick(key, f)) out.push(key);
    return out.sort((a, b) => this.farOf(a) - this.farOf(b));
  }

  /** The bot faces a foe, as a player looks at what it fights. */
  face(key) {
    const feet = this.feetOf(key);
    const here = this.at();
    if (feet && flat(here, feet) > 1e-3) this.yaw = Math.atan2(feet[0] - here[0], feet[2] - here[2]);
  }

  /** A swing that reached a foe goes up unrolled, with its number: the verdict names it. `terms` are the swing's own
   *  (net/gsSwingTerms.js): its way, its hand, its technique and that one's press. */
  swingAt(key, now, terms = {}) {
    const f = this.foes.get(key) ?? this._heldByKey(key);
    if (!f || f.d || f.dead || f.i == null) return this._skip('swing: no such foe');
    if (!this.alive || this.riseOwed) return this._skip('swing: dead');
    if (this.paralysed) return this._skip('swing: paralysed');
    if (this._justPlaced(now)) return this._skip('swing: just placed');
    if (now - this.lastSwing < this.play.swingMs) return this._skip('swing: pace');
    if (this.farOf(key) > this.play.meleeM || this.reachOf(key) > WEAPON_REACH - 0.3)
      return this._skip('swing: out of reach');
    // a page's swing lands on a foe its eye sees: none goes at one behind a wall
    if (!this.sees(key)) return this._skip('swing: no sight');
    this.lastSwing = now;
    this.face(key);
    this.entity.fatigue = Math.max(0, this.entity.fatigue - SWING_FATIGUE_COST);
    const q = (this.swingQ = (this.swingQ % 0xffff) + 1);
    this.swings.set(q, { key, at: now, verdict: null });
    return this._say(
      { t: 'hit', i: f.i, ...(key[0] === 'x' ? { xs: 1 } : {}), kind: 'melee', dmg: 0, q, ...terms },
      now,
    );
  }

  /** The bow the bot holds and the arrows left in its pack. */
  get bow() {
    return (
      this.entity.items?.find(
        (it) => it?.group === 'Weapons' && (it.templateIndex === 129 || it.templateIndex === 130),
      ) ?? null
    );
  }

  get quiver() {
    return (
      this.entity.items?.find(
        (it) => it?.group === 'Weapons' && it.templateIndex === 131 && (it.stackCount ?? 1) > 0,
      ) ?? null
    );
  }

  /**
   * A shot at a foe. At one of the server's own the frame says where the shaft left and its aim, and the server
   * flies it. At a held foe the page flies its own shaft, and says which foe it met once it meets it (`on`).
   */
  shootAt(key, now) {
    const f = this.foes.get(key) ?? this._heldByKey(key);
    const bow = this.bow;
    const round = this.quiver;
    if (!f || f.d || f.dead || f.i == null) return this._skip('shot: no such foe');
    if (!this.alive || this.riseOwed) return this._skip('shot: dead');
    if (this.paralysed) return this._skip('shot: paralysed');
    if (!bow || !round) return this._skip('shot: no bow or no arrow');
    if (this._justPlaced(now)) return this._skip('shot: just placed');
    if (now - this.lastShot < this.play.shotMs) return this._skip('shot: pace');
    const dir = this.aimAt(key);
    if (!dir) return this._skip('shot: no aim');
    this.lastShot = now;
    this.face(key);
    round.stackCount = (round.stackCount ?? 1) - 1;
    const n = (this.shotN = (this.shotN % GS_SHOT_ID_MAX) + 1);
    const eye = this.eye();
    const from = [eye[0] + dir[0] * 0.3, eye[1] + dir[1] * 0.3 - 0.1, eye[2] + dir[2] * 0.3];
    const frame = {
      t: 'shot',
      n,
      o: from.map(mm),
      d: dir.map(tenThousandth),
      dr: this.play.drawMs,
      w: [bow.templateIndex, bow.material ?? 0],
    };
    const held = this.pageFlies ? this._ledFoe(key) : null;
    this.shots.set(n, { key, at: now, on: !!held, verdict: null, sent: !held });
    if (!held) return this._say(frame, now);
    // the page's own shaft flies to the foe; where it meets it, the server is told which, from where the shaft is
    const mid = this.middleOf(key);
    const flight = (Math.hypot(mid[0] - eye[0], mid[1] - eye[1], mid[2] - eye[2]) / ARROW_FLIGHT_SPEED) * 1000;
    this.later.push({
      at: now + flight,
      run: (then) => {
        const shot = this.shots.get(n);
        if (held.dead || held.i == null) return void (shot.missed = true);
        shot.sent = true;
        shot.sentAt = then;
        this._say({ ...frame, o: this.middleOf(key).map(mm), on: held.i }, then);
      },
    });
    return true;
  }

  /** A spell of the bot's book by its stock index or its name. */
  spell(which) {
    return this.entity.spells?.find((sp) => sp && (sp.index === which || sp.name === which)) ?? null;
  }

  costOf(spell) {
    return calculateCastCost(spell, this.entity, { online: true }).sp;
  }

  /**
   * A cast. Its magicka is spent as the cast begins, and the spell leaves the hands a little later: then the frame
   * goes, naming the spell by its place in the book and its key. `at` is the foe it is cast at, if any.
   * `opts.whiff` casts a touch at nobody, as a player who misjudged the reach does; `opts.raise` is a Resurrect
   * at a fallen mate's body.
   */
  cast(spell, at, now, opts = {}) {
    const k = this.entity.spells?.indexOf(spell) ?? -1;
    if (!spell || k < 0) return this._skip('cast: not in the book');
    if (!this.alive || this.riseOwed) return this._skip('cast: dead');
    if (this._justPlaced(now)) return this._skip('cast: just placed');
    if (now - this.lastCast < this.play.castMs) return this._skip('cast: pace');
    const cost = this.costOf(spell);
    if (cost > 0 && this.silenced) return this._skip('cast: silenced');
    if (cost > this.entity.magicka) return this._skip('cast: no magicka');
    const range = spell.rangeType;
    const f = at ? (this.foes.get(at) ?? this._heldByKey(at)) : null;
    const held = at && this.pageFlies ? this._ledFoe(at) : null;
    if (at && (!f || f.d || f.dead || f.i == null)) return this._skip('cast: no such foe');
    if (at && range === 1 && (this.farOf(at) > this.play.touchM || this.reachOf(at) > TOUCH_RANGE))
      return this._skip('cast: out of touch');
    if (at && range === 3 && (this.farOf(at) > this.play.areaM || this.reachOf(at) > this.play.areaM))
      return this._skip('cast: out of the area');
    if (at && (range === 1 || range === 3) && !this.sees(at)) return this._skip('cast: no sight');
    this.lastCast = now;
    if (at) this.face(at);
    this.entity.magicka -= cost;
    const ahead = [Math.sin(this.yaw), 0, Math.cos(this.yaw)];
    const note = {
      spell,
      k,
      at,
      range,
      cost,
      began: now,
      sent: null,
      n: null,
      verdict: null,
      blows: [],
      held: !!held,
      whiff: !at,
      self: range === 0,
    };
    const go = (then, more = {}, eye = true) => {
      const n = (this.castN = (this.castN + 1) % (GS_CAST_N_MAX + 1));
      note.n = n;
      note.sent = then;
      this.casts.set(n, note);
      if (!opts.raise) this.costs.set(n, cost);
      // the spell leaves along the aim as it is at the release: the foe may have stepped out of a touch by then
      const gone = at && (f.d || f.dead);
      const dir = (at && !gone ? this.aimAt(at) : null) ?? ahead;
      // a touch meets the foe the page's own pick finds down the aim, or nobody
      if (
        at &&
        range === 1 &&
        (gone ||
          !pickTouchTarget(this.eye(), dir, [
            { dead: false, ai: { feet: this.feetOf(at), height: this._copy(at).height } },
          ]))
      )
        note.whiff = true;
      const frame = {
        t: 'cast',
        n,
        k,
        h: spellKey(spell),
        ...(eye ? { e: this.eye().map(cm) } : {}),
        d: (eye ? dir : [0, 0, 1]).map(tenThousandth),
        ...more,
        ...carriedPart(spell),
      };
      return this._say(frame, then);
    };
    if (opts.raise) return go(now, { o: 1, rz: 1 });
    const release = now + this.play.releaseMs;
    if (range === 0) {
      // a self cast lands on the page: a heal is the page's own roll, and the server credits the spell's most
      this.later.push({
        at: release,
        run: (then) => {
          this._selfLand(spell);
          go(then);
        },
      });
      return true;
    }
    if ((range === 2 || range === 4) && this.pageFlies) {
      // the page flies its own missile where the server has no ground: it tells which held foes it reached
      if (!held) return true;
      const mid = this.middleOf(at);
      const eye = this.eye();
      const flight = (Math.hypot(mid[0] - eye[0], mid[1] - eye[1], mid[2] - eye[2]) / MISSILE_SPEED) * 1000;
      this.later.push({
        at: release + flight,
        run: (then) => {
          const on = (opts.on ?? [at])
            .map((key) => this._ledFoe(key))
            .filter((h) => h && !h.dead && h.i != null)
            .map((h) => h.i)
            .slice(0, GS_CAST_ON_MAX);
          if (!on.length) return void (note.missed = true);
          go(then, { on }, false);
        },
      });
      return true;
    }
    // a touch that met a body the server does not run says so; a held foe is one the server lands on
    this.later.push({ at: release, run: (then) => go(then, opts.elsewhere ? { o: 1 } : {}) });
    return true;
  }

  /**
   * An item's cast: the bot uses `item`, whose enchantment casts the stock missile `spell`, at its held foe `key`.
   * It costs no magicka. The page flies the missile where the server has no ground, so the frame names the piece
   * (`it`) and the held foe it reached (`on`), and the server casts the piece's own spell.
   */
  useAt(item, spell, key, now) {
    const it = usedPart(this.entity.items, item, spell);
    const held = this._ledFoe(key);
    if (!it || !held || held.i == null || held.dead) return this._skip('use: no piece or no held foe');
    if (!this.alive || this.riseOwed) return this._skip('cast: dead');
    if (now - this.lastCast < this.play.castMs) return this._skip('cast: pace');
    this.lastCast = now;
    this.face(key);
    const note = {
      spell,
      k: -1,
      at: key,
      range: spell.rangeType,
      cost: 0,
      began: now,
      sent: null,
      n: null,
      verdict: null,
      blows: [],
      held: true,
      whiff: false,
      self: false,
      item: true,
    };
    this.later.push({
      at: now + this.play.releaseMs,
      run: (then) => {
        if (held.dead || held.i == null) return void (note.missed = true);
        const n = (this.castN = (this.castN + 1) % (GS_CAST_N_MAX + 1));
        Object.assign(note, { n, sent: then });
        this.casts.set(n, note);
        this._say({ t: 'cast', n, h: spellKey(spell), d: [0, 0, 1], on: [held.i], it }, then);
      },
    });
    return true;
  }

  /** What a self cast gives the caster on its own page: a heal, by the bot's own roll. */
  _selfLand(spell) {
    const e = this.entity;
    for (const fx of spell.effects ?? []) {
      if (fx && isHealHealth(fx))
        e.health = Math.min(e.maxHealth, e.health + rollMagnitude(fx, castingLevel(e), this.rand));
      if (fx && isHealSpellPoints(fx))
        e.magicka = Math.min(e.maxMagicka, e.magicka + rollMagnitude(fx, castingLevel(e), this.rand));
    }
  }

  /** The verdict on a swing, a shaft or a spell's landing. */
  _blow(frame, now) {
    const blow = readGsBlow(frame);
    if (!blow) return void this.unread.push({ at: now, f: frame });
    const key = foeKey(blow.i, blow.xs);
    const said = { at: now, key, d: blow.d, no: blow.no };
    if (blow.sp != null) {
      const cast = this.casts.get(blow.sp);
      if (cast) cast.blows.push(said);
      this.verdicts.push({ ...said, kind: 'spell', n: blow.sp, known: !!cast });
    } else if (blow.sh != null) {
      const shot = this.shots.get(blow.sh);
      if (shot) (shot.verdicts ??= []).push((shot.verdict = said));
      this.verdicts.push({ ...said, kind: 'shot', n: blow.sh, known: !!shot });
    } else {
      const swing = blow.q == null ? null : this.swings.get(blow.q);
      if (swing) swing.verdict = said;
      this.verdicts.push({ ...said, kind: 'swing', n: blow.q, known: !!swing });
    }
  }

  /** The server's word on a cast: its cost is the server's, and one it refused is given back whole. */
  _verdict(frame, now) {
    const v = readGsSpell(frame);
    if (!v) return void this.unread.push({ at: now, f: frame });
    this.castSeen = v.n;
    const paid = this.costs.get(v.n);
    this.costs.delete(v.n);
    const e = this.entity;
    if (paid != null) {
      const owed = (v.no ? 0 : v.c) - paid;
      if (owed) e.magicka = Math.max(0, Math.min(e.maxMagicka ?? Infinity, e.magicka - owed));
    }
    const cast = this.casts.get(v.n);
    if (cast) cast.verdict = { at: now, c: v.c, m: v.m, no: v.no, mine: whole(e.magicka), paid: paid ?? null };
  }

  // ─── held foes ────────────────────────────────────────────────────────────────────────────────────────────────

  _held() {
    /** The foes this bot stands for the server to hold, by the ask's number, and by the room's number once held. */
    this.held = new Map();
    this.heldById = new Map();
    this.heldSeq = 0;
    this.ledAt = -Infinity;
    this.ledReports = 0;
    this.swingAsks = 0;
  }

  // ─── what it wears ────────────────────────────────────────────────────────────────────────────────────────────

  _wears() {
    /** The last worn set told, its number, the one owed an answer, the server's answers, and what it says each other
     *  seat wears. */
    this.wornSent = null;
    this.wearQ = 0;
    this.wearOwed = null;
    this.wornAnswers = [];
    this.kits = new Map();
  }

  /** The worn set told the server, as the page's wear host tells it: when it differs from the one told last. */
  wear(now) {
    const worn = wornOf(this.entity);
    const keep = unnamedSlots(this.entity);
    const key = wornKey(worn, keep);
    if (key === this.wornSent) return false;
    const q = (this.wearQ % GS_WEAR_N_MAX) + 1;
    if (!this._say({ t: 'wear', q, worn, ...(keep.length ? { x: keep } : {}) }, now)) return false;
    this.wearQ = q;
    this.wornSent = key;
    this.wearOwed = { q, at: now };
    return true;
  }

  /** The server's answer to a set: a refusal of the latest is laid back as the server holds it, as the page does. */
  _worn(frame, now) {
    const a = readGsWorn(frame);
    if (!a) return void this.unread.push({ at: now, f: frame });
    this.wornAnswers.push({ at: now, ...a });
    if (a.q === this.wearOwed?.q) this.wearOwed = null;
    if (a.ok || a.q !== this.wearQ || !a.worn) return;
    layWorn(this.entity, wornPieces(this.entity, a.worn));
    this.wornSent = wornKey(wornOf(this.entity), unnamedSlots(this.entity));
  }

  /** What the server says the room's other characters wear, by relay id. */
  _kit(frame, now) {
    const list = readGsKit(frame);
    if (!list) return void this.unread.push({ at: now, f: frame });
    for (const { id, items } of list) {
      if (items) this.kits.set(id, items);
      else this.kits.delete(id);
    }
  }

  _heldByKey(key) {
    return key?.[0] === 'x' ? (this.heldById.get(Number(key.slice(1))) ?? null) : null;
  }

  /**
   * The bot stands a foe of its own for the server to hold: species `m` on the feet `at`, in the room's frame.
   * `leads` says how its page moves it: it walks at the bot (`come`), or stands where it was put. `asks` says
   * whether the page asks for its swings as they come due.
   */
  standHeld({ m, at, wild = this.cell, leads = 'come', asks = true, marks = {} }, now) {
    const n = ++this.heldSeq;
    const h = {
      n,
      m,
      at: [...at],
      i: null,
      key: null,
      dead: false,
      health: null,
      max: null,
      fx: [],
      leads,
      asks,
      wild,
      marks,
      askAt: now,
      askedAt: null,
      tries: 0,
      movedAt: now,
      nextSwing: 0,
      swingAsked: null,
      refusals: [],
      word: null,
      pieces: null,
      claimed: 0,
      gone: false,
    };
    this.held.set(n, h);
    return h;
  }

  _stood(frame, now) {
    const h = this.held.get(frame?.n);
    if (!h) return;
    h.askedAt = null;
    if (Number.isInteger(frame.i) && frame.i > 0) {
      h.i = frame.i;
      h.key = foeKey(frame.i, true);
      h.stoodAt = now;
      this.heldById.set(frame.i, h);
      // a body's list may have come with the welcome, before the answer that names the body
      const list = this.lootLists.get(`enc:${frame.i}`);
      if (h.dead && list) h.pieces = list.pieces.length;
      return;
    }
    h.tries++;
    h.refusals.push(now);
    // this room has no body for it: it stays set aside until the next room, as on the page
    if (h.dead) return void (h.lost = now);
    h.askAt = now + Math.min(this.play.askAgainMostMs, this.play.askAgainMs * 2 ** (h.tries - 1));
  }

  /** The stream's record of an encounter: a held foe of the bot's takes the health and the death the server says. */
  _heldRecord(rec, now) {
    const h = this.heldById.get(rec.i);
    if (!h) return;
    if (Number.isFinite(rec.h)) h.health = rec.h;
    if (Number.isFinite(rec.k)) h.max = rec.k;
    const was = JSON.stringify(h.fx);
    h.fx = rec.fx;
    if (JSON.stringify(h.fx) !== was) (h.fxLog ??= []).push({ at: now, fx: h.fx });
    if (rec.d && !h.dead) {
      h.dead = true;
      h.diedAt = now;
    }
  }

  /** Whether the server holds a held foe paralysed, by its record's word. */
  heldParalysed(h) {
    return h.fx.some((r) => r[0] === PARALYSED);
  }

  /** Each tick of the held foes: the asks, their walk, the report of where they stand, and their swings. */
  _lead(now) {
    if (!this.served || !this.held.size) return;
    const body = this.at();
    const P = this.play;
    const rows = [];
    for (const h of this.held.values()) {
      if (h.gone) continue;
      if (h.i == null) {
        // the server places a foe by its asker's body, so none is asked for before the body was told
        if (h.askedAt != null || now < h.askAt || this.bodyAt == null || now - this.bodyAt < LED_BODY_MS) continue;
        if (h.lost != null) continue;
        h.askedAt = now;
        (h.askLog ??= []).push({ at: now, room: this.room, dead: h.dead });
        // a marked foe stands on its relay's grant, signed once a room as the relay carries it (the stage's grantFor)
        if (this.grantFor && h.grantRoom !== this.room) [h.grant, h.grantRoom] = [this.grantFor(h.marks), this.room];
        if (h.dead) this._say({ t: 'stand', n: h.n, m: h.m, p: h.at, ld: 1, cy: 1 }, now);
        else
          this._say(
            {
              t: 'stand',
              ...(h.grant ?? {}),
              n: h.n,
              m: h.m,
              p: h.at,
              y: 0,
              g: 0,
              ld: 1,
              ...h.marks,
              ...(h.wild ? { wl: 1 } : {}),
            },
            now,
          );
        continue;
      }
      if (h.dead) continue;
      const held = this.heldParalysed(h);
      const dx = body[0] - h.at[0];
      const dz = body[2] - h.at[2];
      const far = Math.hypot(dx, dz);
      if (h.leads === 'come' && !held) {
        const step = Math.min(Math.max(0, far - P.heldNearM), (P.heldSpeed * Math.min(500, now - h.movedAt)) / 1000);
        if (far > 1e-6 && step > 0) {
          h.at[0] += (dx / far) * step;
          h.at[2] += (dz / far) * step;
        }
        h.at[1] = body[1];
      }
      h.movedAt = now;
      // it faces the bot, as a foe that hunts it does, unless the scenario turned it (`yaw`)
      rows.push([h.i, h.at[0], h.at[1], h.at[2], h.yaw ?? Math.atan2(dx, dz)]);
      // its blow at the bot comes due: the page asks, unless the scenario has it never ask
      const near = flat(body, h.at) <= P.heldReachM;
      if (h.asks && near && this.alive && !this.riseOwed && now >= h.nextSwing && (!held || h.asksHeld)) {
        h.nextSwing = now + P.heldSwingMs;
        h.swingAsked = now;
        (h.asked ??= []).push({ at: now, held });
        this.swingAsks++;
        this._say({ t: 'swing', i: h.i }, now);
      }
    }
    if (rows.length && now - this.ledAt >= P.ledReportMs) {
      this.ledAt = now;
      for (let k = 0; k < rows.length; k += GS_LED_MAX) this._say({ t: 'led', f: rows.slice(k, k + GS_LED_MAX) }, now);
      this.ledReports++;
    }
  }

  _loot(frame, now) {
    const read = readGsLoot(frame);
    if (!read) return void this.unread.push({ at: now, f: frame });
    this.lootSaid.push({ at: now, l: read.l.length, s: read.s.length, n: read.n, u: read.u });
    for (const word of read.l) this.lootWords.set(word.k, word);
    for (const row of read.s) {
      this.lootLists.set(row.k, row);
      const h = /^enc:(\d+)$/.exec(row.k) ? this.heldById.get(Number(row.k.slice(4))) : null;
      if (h) h.pieces = row.pieces.length;
    }
    for (const row of read.b) this.lootBonus.set(row.k, row);
    for (const [id, uid] of read.u) this.grantIds.push({ at: now, id, uid });
    for (const c of this.claims) {
      if (c.verdict) continue;
      // a refusal comes as a verdict of nothing and, beside it, the server's word of why
      const no = read.n.find(([id]) => id === c.id);
      if (no) c.verdict = { at: now, granted: 0, refused: no[1] };
      for (const word of read.l) {
        const yes = (Array.isArray(word.y) ? word.y : []).find((v) => v?.[0] === c.id);
        if (yes) c.verdict = { at: now, granted: yes[1], ...(no ? { refused: no[1] } : {}) };
      }
    }
  }

  /** A take of the first piece of a container the room has said a word about, or of place 0 where it has said none. */
  claim(k, now) {
    const word = this.lootWords.get(k) ?? { k, g: 0, lv: 1, tm: 0 };
    const taken = new Set(Array.isArray(word.x) ? word.x : []);
    let place = 0;
    while (taken.has(place)) place++;
    const id = `${this.rid}:${Math.floor(now).toString(36)}:${this.claims.length}`;
    const w = {
      k: word.k,
      g: word.g,
      lv: word.lv,
      ...(word.n > 1 ? { n: word.n } : {}),
      tm: word.tm,
      ...(word.h !== undefined ? { h: word.h } : {}),
      q: [{ id, p: place, n: 1, tm: 0 }],
    };
    // a claim the wire's own reader would refuse closes the socket: none goes that it does not read
    if (!readGsClaim({ w })) return this._skip('claim: a word the wire does not read');
    this.claims.push({
      id,
      k,
      at: now,
      alive: this.alive,
      place: { p: place },
      n: 1,
      verdict: null,
      frame: { t: 'claim', w },
    });
    return this._say({ t: 'claim', w }, now);
  }

  /** A word with no claims: the bot's page opened the container, which rolls its bonus where it stands by it. */
  openBox(k, now) {
    const word = this.lootWords.get(k);
    if (!word) return this._skip('open: no word');
    const w = { k: word.k, g: word.g, lv: word.lv, ...(word.n > 1 ? { n: word.n } : {}), tm: word.tm };
    if (!readGsClaim({ w })) return this._skip('claim: a word the wire does not read');
    return this._say({ t: 'claim', w }, now);
  }

  /** One take of `n` of a place: a base place `{ p }`, a stored piece `{ sp }` or a place of the bot's bonus `{ bp }`. */
  _take(k, place, n, now) {
    const word = this.lootWords.get(k);
    const list = this.lootLists.get(k);
    const mark = `${k}|${word.g}|${JSON.stringify(place)}`;
    if (this.claimedPlaces.has(mark)) return false;
    const id = `${this.rid}:${Math.floor(now).toString(36)}:${this.claims.length}`;
    const bonus = 'bp' in place ? this.lootBonus.get(k) : null;
    const one = { id, ...place, n, tm: 0, ...(bonus?.h ? { bh: bonus.h } : {}) };
    const w = {
      k,
      g: word.g,
      lv: word.lv,
      ...(word.n > 1 ? { n: word.n } : {}),
      tm: word.tm,
      ...(list?.h ? { h: list.h } : {}),
      ...('bp' in place ? { bq: [one] } : { q: [one] }),
    };
    if (!readGsClaim({ w })) return this._skip('claim: a word the wire does not read');
    this.claimedPlaces.add(mark);
    this.claims.push({ id, k, at: now, alive: this.alive, place, n, verdict: null, frame: { t: 'claim', w } });
    return this._say({ t: 'claim', w }, now);
  }

  /**
   * The claims on containers of this room that had no verdict when the socket closed are said again under their
   * own ids, as the page's ledger says them: the server answers one it judged before from what it kept. A body
   * the character carried into another room has another name there, so its claims are not said again.
   */
  resayClaims(now) {
    let said = 0;
    for (const c of this.claims) {
      if (c.verdict || c.lost == null || !c.frame || this.lootWords.get(c.k)?.g !== c.frame.w.g) continue;
      c.lost = null;
      c.at = now;
      c.resaid = (c.resaid ?? 0) + 1;
      this._say(c.frame, now);
      said++;
    }
    return said;
  }

  /**
   * Every piece of a container whose list the server told: each place of it still there at the count left, each
   * piece that reached the foe alive, and each place of the bot's own bonus, one claim a frame as the page sends
   * them. Answers how many claims went.
   */
  takeAll(k, now) {
    const word = this.lootWords.get(k);
    const list = this.lootLists.get(k);
    if (!this.alive) return this._skip('take: dead') ? 0 : 0;
    if (!word || !list || list.g !== word.g) return this._skip('take: no list') ? 0 : 0;
    const gone = new Set(Array.isArray(word.x) ? word.x : []);
    const left = new Map(Array.isArray(word.c) ? word.c : []);
    let sent = 0;
    list.pieces.forEach((piece, p) => {
      if (!gone.has(p) && this._take(k, { p }, left.get(p) ?? pieceCount(piece), now)) sent++;
    });
    (Array.isArray(word.s) ? word.s : []).forEach((piece, i) => {
      if (this._take(k, { sp: word.si?.[i] ?? `s:${i}` }, pieceCount(piece), now)) sent++;
    });
    const bonus = this.lootBonus.get(k);
    (bonus?.g === word.g ? bonus.pieces : []).forEach((piece, bp) => {
      if (this._take(k, { bp }, pieceCount(piece), now)) sent++;
    });
    return sent;
  }

  /** The claims on container `k` and what became of them. */
  takesOf(k) {
    return this.claims.filter((c) => c.k === k);
  }

  /**
   * A gift to a party mate: a spell whose every effect a mate may be given, cast with the mate named (`a`), as a
   * page casts one at the mate under its crosshair. The mate's own page lands it (`gifted`).
   */
  giftTo(spell, mate, now) {
    const k = this.entity.spells?.indexOf(spell) ?? -1;
    if (!spell || k < 0) return this._skip('gift: not in the book');
    if (!allyCastable(spell) || spell.rangeType > 2) return this._skip('gift: no gift');
    if (!this.alive) return this._skip('gift: dead');
    if (now - this.lastCast < this.play.castMs) return this._skip('gift: pace');
    const cost = this.costOf(spell);
    if (cost > 0 && this.silenced) return this._skip('gift: silenced');
    if (cost > this.entity.magicka) return this._skip('gift: no magicka');
    if (flat(this.at(), mate.at()) > this.play.touchM) return this._skip('gift: out of touch');
    this.lastCast = now;
    this.entity.magicka -= cost;
    const note = {
      spell,
      k,
      at: null,
      range: spell.rangeType,
      cost,
      began: now,
      sent: null,
      n: null,
      verdict: null,
      blows: [],
      held: false,
      whiff: false,
      self: false,
      gift: mate.name,
    };
    this.later.push({
      at: now + this.play.releaseMs,
      run: (then) => {
        const n = (this.castN = (this.castN + 1) % (GS_CAST_N_MAX + 1));
        Object.assign(note, { n, sent: then });
        this.casts.set(n, note);
        this.costs.set(n, cost);
        const eye = this.eye();
        const to = mate.at();
        const dir = unit([to[0] - eye[0], to[1] + 1 - eye[1], to[2] - eye[2]]);
        const frame = {
          t: 'cast',
          n,
          k,
          h: spellKey(spell),
          e: eye.map(cm),
          d: dir.map(tenThousandth),
          a: mate.rid,
          ...carriedPart(spell),
        };
        if (!readGsCast(frame)) return void this._skip('gift: a frame the wire does not read');
        this._say(frame, then);
        this.gifts.push({ at: then, n, to: mate.name, spell: spell.name });
        mate.gifted(spell, castingLevel(this.entity));
      },
    });
    return true;
  }

  /** A mate's gift lands on the bot's own page: its heal by this page's roll. What it cures is the server's word. */
  gifted(spell, level) {
    if (!this.alive) return;
    const e = this.entity;
    for (const fx of spell.effects ?? [])
      if (fx && isHealHealth(fx)) e.health = Math.min(e.maxHealth, e.health + rollMagnitude(fx, level, this.rand));
  }

  /** The bot's rest was broken: its page asks the room for the encounter, of the species its own roll named. */
  restAsk(species, band, now) {
    if (!this.alive) return this._skip('rest: dead');
    this.rests.push({ at: now, t: species });
    return this._say(
      {
        t: 'rest',
        rs: {
          t: species,
          lo: band.minDistance,
          hi: band.maxDistance,
          v: band.lineOfSightCheck ? 1 : 0,
          f: this.at().map(cm),
          y: this.yaw,
        },
      },
      now,
    );
  }

  /** Whether the bot's bow carries a Volley's line. */
  get volleys() {
    return this.bow?.affixes?.some((a) => a?.id === 'technique' && a.param === 'volley') === true;
  }

  /**
   * A Volley at the ground under a foe: one frame carries the whole fall (its disc, its shafts and their turn),
   * and each shaft that meets a foe comes back as a verdict under the shot's number.
   */
  volleyAt(key, now) {
    const rule = TECHNIQUES.volley;
    const feet = this.feetOf(key);
    const bow = this.bow;
    const round = this.quiver;
    if (!feet || !this.volleys) return this._skip('volley: no foe or no line');
    if (!this.alive || this.paralysed) return this._skip('volley: dead or paralysed');
    if (this._justPlaced(now) || now - this.lastShot < this.play.shotMs) return this._skip('volley: pace');
    if (now < this.volleyAt_ + rule.cooldown * 1000) return this._skip('volley: cooldown');
    const far = this.farOf(key);
    if (far < rule.range[0] + 0.5 || far > rule.range[1] - 0.5) return this._skip('volley: out of its range');
    if (!round || (round.stackCount ?? 1) < rule.arrows) return this._skip('volley: no arrows');
    const dir = this.aimAt(key);
    const eye = this.eye();
    // the disc is set on the ground the aim meets: the floor under the foe, where the bot's eye sees it
    const floor = floorLanding(this.ground.collider, [feet[0], feet[1] + 0.2, feet[2]]) ?? feet;
    const down = [floor[0] - eye[0], floor[1] + 0.3 - eye[1], floor[2] - eye[2]];
    const reach = Math.hypot(down[0], down[1], down[2]);
    if (
      this.ground.collider.raycast(
        eye,
        down.map((v) => v / reach),
        reach,
      ) < reach
    )
      return this._skip('volley: its ground out of sight');
    const n = (this.shotN = (this.shotN % GS_SHOT_ID_MAX) + 1);
    const frame = {
      t: 'shot',
      n,
      o: eye.map(mm),
      d: dir.map(tenThousandth),
      dr: 0,
      w: [bow.templateIndex, bow.material ?? 0],
      tc: {
        i: 'volley',
        c: [floor[0], floor[1], floor[2]].map(mm),
        n: rule.arrows,
        r: Math.round(this.rand() * 1000) / 1000,
        m: 0,
      },
    };
    if (!readGsShot(frame)) return this._skip('volley: a frame the wire does not read');
    this.lastShot = this.volleyAt_ = now;
    this.face(key);
    round.stackCount -= rule.arrows;
    this.entity.fatigue = Math.max(0, this.entity.fatigue - rule.fatigue);
    this.shots.set(n, { key, at: now, on: false, volley: true, verdict: null, sent: true });
    return this._say(frame, now);
  }

  /**
   * What an honest page is owed and has not heard, `graceMs` after it asked: a swing's verdict, the verdict of a
   * shaft or a missile that met a held foe, a cast's word, a claim's verdict, and the list of a held foe's body.
   * What was in the air when its socket closed, or sent as it lay dead, is owed nothing.
   */
  unanswered(now, graceMs = 1500) {
    const out = [];
    const due = (x, at = x.at) => at != null && !x.lost && now - at >= graceMs;
    for (const [q, x] of this.swings) {
      if (!x.verdict && due(x)) out.push(`swing ${q} at ${x.key} had no verdict`);
      // a swing at a foe that fell as it was swung is refused by no fault; one at a foe that stood is
      const fell = this.foes.get(x.key)?.diedAt ?? this._heldByKey(x.key)?.diedAt ?? null;
      if (x.verdict?.no && !x.lost && !(fell != null && fell <= x.verdict.at + 500))
        out.push(`swing ${q} at ${x.key} was refused while the foe stood`);
    }
    for (const [n, x] of this.shots)
      if (x.on && x.sent && !x.verdict && due(x, x.sentAt))
        out.push(`shaft ${n} that met held foe ${x.key} had no verdict`);
    // a worn set waits at most WEAR_WAIT_MS on its record before the server answers it
    if (this.open && this.wearOwed && now - this.wearOwed.at >= WEAR_WAIT_MS + graceMs)
      out.push(`worn set ${this.wearOwed.q} had no answer`);
    for (const [n, c] of this.casts) {
      if (!c.verdict && due(c, c.sent)) out.push(`cast ${n} (${c.spell.name}) had no word`);
      if (c.verdict?.no && !c.lost) out.push(`cast ${n} (${c.spell.name}) was refused`);
      for (const x of c.blows)
        if (x.no) out.push(`cast ${n} (${c.spell.name}) at ${x.key} came back with no landing`);
        else if (
          c.verdict &&
          !c.verdict.no &&
          c.at &&
          !c.whiff &&
          !c.missed &&
          !c.blows.length &&
          c.range !== 2 &&
          c.range !== 4 &&
          due(c, c.sent)
        )
          out.push(`cast ${n} (${c.spell.name}) at ${c.at} was taken and landed on nothing`);
    }
    for (const c of this.claims)
      if (!c.verdict && c.alive && due(c)) out.push(`claim ${c.id} on ${c.k} had no verdict`);
    for (const h of this.held.values())
      if (h.dead && !h.gone && h.i != null && h.lost == null && h.pieces == null && due(h, h.diedAt))
        out.push(`held foe ${h.key} lies dead with no list`);
    return out;
  }

  /** The bot's page took a held foe's body down: the server forgets it. */
  letGo(h, now) {
    if (h.i == null || h.gone) return false;
    h.gone = true;
    return this._say({ t: 'gone', i: h.i }, now);
  }

  // ─── the tick ─────────────────────────────────────────────────────────────────────────────────────────────────

  _say(frame, now) {
    this.sentLog.push({ at: now, f: frame });
    return this.send(frame) !== false;
  }

  /** The hello a page sends: its token and room, the stats its motor runs on, its claimed sheet, and that it reports. */
  hello(room, tok) {
    this.room = room;
    const s = this.stats;
    const sheet = gsSheetOf(this.entity);
    return {
      t: 'hello',
      tok,
      room,
      id: this.rid,
      stats: { speed: s.speed, running: s.running, swimming: s.swimming, jump: jumpBase(this.motor) },
      ...(sheet ? { sheet } : {}),
      ...(this.pass ? { pass: this.pass } : {}),
      vt: 1,
      bt: this.build,
    };
  }

  /** One tick of `ms`: what was set for later, the scenario's orders, the body, the held foes and the report. */
  act(now, ms = SEND_MS) {
    const due = this.later.filter((x) => x.at <= now);
    this.later = this.later.filter((x) => x.at > now);
    for (const x of due) x.run(now);
    if (this.open) this.brain?.(this, now);
    this._move(now, ms);
    if (!this.open) return;
    this._lead(now);
    this._report(now);
  }
}

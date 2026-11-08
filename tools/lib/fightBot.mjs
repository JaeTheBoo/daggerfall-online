// A load bot that fights as an honest player in a game-server dungeon: it walks to a foe it can see, swings only in
// reach and at its weapon's pace, stops jumping while it fights, and takes from the bodies it felled. It measures what
// it feels with the page's own module (src/net/combatFeel.js), fed from its game-server socket's frames, and times its
// round trip with WebSocket pings. A thread merges its bots' samples for the fleet's step.
import { createCombatFeel, FEEL_MEASURES, spreadOf } from '../../src/net/combatFeel.js';
import { WEAPON_REACH } from '../../src/combat/playerWeapon.js';
import { MELEE_NUM_FRAMES, swingFrameSeconds } from '../../src/characters/weaponStates.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem } from '../../src/systems/equip.js';
import { Walker, WALK } from './fleetBot.mjs';

/** The fighter's weapon, an iron Longsword, and its swing: a long blade handles at 1 and its heft only slows it. */
export const FIGHT_WEAPON = 120;
export const FIGHT_SWING_MS = 1100;

/** A Longsword in `entity`'s hand, so its record fights with one. */
export function armFighter(entity) {
  const sword = createWeapon(FIGHT_WEAPON, 0, () => 0.5);
  entity.items = [...(entity.items ?? []), sword];
  equipItem(entity, sword);
  return sword;
}

/** How a fighter fights: metres it sees and closes to, its share of the reach it swings in, and its loot's paces. */
export const FIGHT = Object.freeze({
  sightM: 24,
  closeM: 1.6,
  reachShare: 0.85,
  upM: 2.5,
  lootM: 2,
  lootWaitMs: 5000,
  lootTries: 3,
  settleMs: 1500,
  stuckMs: 2500,
  stuckM: 0.3,
  banMs: 10_000,
  swingJitterMs: 150,
  pingEveryMs: 1000,
});

/** The most samples of one measure a thread hands its step. */
export const FEEL_KEPT = 4000;

/** Seconds of one melee swing at Speed `speed`, as the client paces it. */
export const swingSecondsAt = (speed = 50) => MELEE_NUM_FRAMES.StrikeDown * swingFrameSeconds(speed);

const ground = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);

/** Whether no wall of `level` stands between two bodies' chests. */
export function seesOver(level, a, b, chestM = 1.2) {
  const collider = level?.collider;
  if (!collider?.raycast) return true;
  const from = [a[0], a[1] + chestM, a[2]];
  const to = [b[0], b[1] + chestM, b[2]];
  const delta = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
  const len = Math.hypot(delta[0], delta[1], delta[2]);
  if (len < 1e-6) return true;
  return !(collider.raycast(from, [delta[0] / len, delta[1] / len, delta[2] / len], len) < len - 0.3);
}

/**
 * What one fighter knows of its room and what it means to do. `rid` names it in a foe's target; it owns the foes
 * whose number falls to its `rank` of `of`, and any foe hunting it, so no two bots of a room swing at one foe.
 */
export class FightBrain {
  constructor({ rid, rank = 0, of = 1, level = null, swingMs = FIGHT_SWING_MS, rand = Math.random }) {
    this.rid = rid;
    this.rank = rank;
    this.of = Math.max(1, of);
    this.level = level;
    this.swingMs = swingMs;
    this.rand = rand;
    this.served = false;
    /** @type {Map<number, { feet: number[] | null, health: number | null, dead: boolean, hunts: boolean, target: string | null }>} */
    this.foes = new Map();
    /** The bodies' loot words, by key. */
    this.words = new Map();
    /** The foes this bot struck, which it takes from once they fall. */
    this.struck = new Set();
    /** Bodies taken from, or given up on. */
    this.done = new Set();
    /** A claim waiting on its verdict, by body. */
    this.asked = new Map();
    this.banned = new Map();
    this.target = null;
    this.chase = null;
    this.nextSwingAt = 0;
    this.claimSeq = 0;
    this.tally = { swings: 0, kills: 0, claims: 0, verdicts: 0, granted: 0 };
  }

  /** A frame the game server sent. */
  heard(frame) {
    if (frame.t === 'welcome') {
      this.served = frame.foes === true;
      this.foes.clear();
      this.words.clear();
      this.asked.clear();
    } else if (frame.t === 'foes') this._foes(frame.data);
    else if (frame.t === 'loot' && Array.isArray(frame.l)) {
      for (const word of frame.l) {
        if (typeof word?.k !== 'string' || !word.k.startsWith('corpse:')) continue;
        this.words.set(word.k, word);
        for (const verdict of Array.isArray(word.y) ? word.y : []) {
          if (this.asked.get(word.k)?.id !== verdict?.[0]) continue;
          this.asked.delete(word.k);
          this.done.add(word.k);
          this.tally.verdicts += 1;
          if (verdict[1] > 0) this.tally.granted += 1;
        }
      }
    }
  }

  _foes(data) {
    for (const rec of Array.isArray(data?.f) ? data.f : []) {
      if (!Number.isInteger(rec?.i)) continue;
      let foe = this.foes.get(rec.i);
      if (!foe) this.foes.set(rec.i, (foe = { feet: null, health: null, dead: false, hunts: false, target: null }));
      if (Array.isArray(rec.f) && rec.f.length === 3) foe.feet = rec.f.slice();
      if (Number.isFinite(rec.h)) foe.health = rec.h;
      if ('g' in rec) {
        foe.target = typeof rec.g === 'string' && rec.g ? rec.g : null;
        foe.hunts = foe.target === this.rid;
      }
      const dead = rec.d === 1 || foe.health === 0;
      if (dead && !foe.dead && this.struck.has(rec.i)) this.tally.kills += 1;
      foe.dead = dead;
    }
  }

  /** A foe hunting this bot, or one hunting nobody whose number falls to it: never one another bot fights. */
  owns(index, foe) {
    return foe.hunts || (!foe.target && index % this.of === this.rank);
  }

  /** The body to take from or the foe to fight from `pos` at `atMs`, or null to wander. */
  pick(pos, atMs) {
    let best = null;
    for (const [index, foe] of this.foes) {
      if (!foe.feet || (this.banned.get(index) ?? 0) > atMs) continue;
      const key = `corpse:${index}`;
      const body = foe.dead && this.struck.has(index) && this.words.has(key) && !this.done.has(key);
      if (!body && (foe.dead || !this.owns(index, foe))) continue;
      const far = ground(pos, foe.feet);
      if (far > FIGHT.sightM || Math.abs(foe.feet[1] - pos[1]) > FIGHT.upM * 2) continue;
      // a body waits; a live foe in sight comes first
      const rank = far + (body ? FIGHT.sightM : 0);
      if (best && rank >= best.rank) continue;
      if (!seesOver(this.level, pos, foe.feet)) continue;
      best = { index, foe, far, rank, body: body ? key : null };
    }
    return best;
  }

  /** Where the walker heads this frame: `{ yaw, forward, run }`, or null to wander. */
  steer(pos, atMs) {
    const aim = this.pick(pos, atMs);
    this.target = aim;
    if (!aim) {
      this.chase = null;
      return null;
    }
    if (!this.chase || this.chase.index !== aim.index) this.chase = { index: aim.index, at: atMs, far: aim.far };
    else if (atMs - this.chase.at >= FIGHT.stuckMs) {
      const closer = this.chase.far - aim.far >= FIGHT.stuckM;
      if (!closer && aim.far > (aim.body ? FIGHT.lootM : FIGHT.closeM)) {
        this.banned.set(aim.index, atMs + FIGHT.banMs);
        this.chase = null;
        return null;
      }
      this.chase = { index: aim.index, at: atMs, far: aim.far };
    }
    const feet = aim.foe.feet;
    const yaw = Math.atan2(feet[0] - pos[0], feet[2] - pos[2]);
    const stop = aim.body ? FIGHT.lootM : FIGHT.closeM;
    return { yaw, forward: aim.far > stop ? 1 : 0, run: aim.far > 6 };
  }

  /** A swing in reach at the weapon's pace, or a take at a felled foe's body. `send` takes a game-server frame. */
  act(pos, atMs, { sendHit, send, settledAt = 0 }) {
    const aim = this.target;
    if (!aim) return;
    if (aim.body) {
      const waiting = this.asked.get(aim.body);
      if (waiting && atMs - waiting.at < FIGHT.lootWaitMs) return;
      if (waiting && waiting.tries >= FIGHT.lootTries) {
        this.done.add(aim.body);
        this.asked.delete(aim.body);
        return;
      }
      if (aim.far > FIGHT.lootM || atMs < settledAt + FIGHT.settleMs) return;
      const frame = this.claimOf(aim.body, atMs);
      if (!frame) {
        this.done.add(aim.body);
        return;
      }
      if (send(frame)) {
        this.tally.claims += 1;
        this.asked.set(aim.body, { id: frame.w.q[0].id, at: atMs, tries: (waiting?.tries ?? 0) + 1 });
      }
      return;
    }
    if (atMs < this.nextSwingAt || aim.far > WEAPON_REACH * FIGHT.reachShare) return;
    if (Math.abs(aim.foe.feet[1] - pos[1]) > FIGHT.upM) return;
    this.nextSwingAt = atMs + this.swingMs + this.rand() * FIGHT.swingJitterMs;
    this.struck.add(aim.index);
    this.tally.swings += 1;
    sendHit({ i: aim.index, kind: 'melee' });
  }

  /** A take of the body's first base place still there, in the words the room's host would read. */
  claimOf(key, atMs) {
    const word = this.words.get(key);
    if (!word) return null;
    const gone = new Set(Array.isArray(word.x) ? word.x : []);
    let place = 0;
    while (gone.has(place)) place++;
    const id = `${this.rid}:${Math.floor(atMs).toString(36)}:${++this.claimSeq}`;
    const terms = { k: word.k, g: word.g, lv: word.lv, ...(word.n > 1 ? { n: word.n } : {}), tm: word.tm };
    return {
      t: 'claim',
      w: { ...terms, ...(word.h !== undefined ? { h: word.h } : {}), q: [{ id, p: place, n: 1, tm: 0 }] },
    };
  }
}

/** A walker that heads where its brain says while it fights and jumps not at all then, and wanders otherwise. */
export class FightWalker extends Walker {
  constructor({ brain, now = () => Date.now(), ...rest }) {
    super({ ...rest, mover: true });
    this.brain = brain;
    this.now = now;
    this.jumpedAt = 0;
  }

  _steer(dt) {
    const plan = this.brain.steer(this.motor.pos, this.now());
    if (!plan) {
      super._steer(dt);
      if (this.input.jump) this.jumpedAt = this.now();
      return;
    }
    this.clock += dt;
    this.input.jump = false;
    this.jumpAt = Math.max(this.jumpAt, this.clock + WALK.jumpEveryS);
    this.yaw = plan.yaw;
    this.input.forward = plan.forward;
    this.input.run = plan.run;
    this.mark = { at: this.clock, pos: this.motor.pos.slice() };
  }
}

/**
 * One bot's feel and fight on its game-server socket. `tap(sock)` hooks the socket the shadow host opens: each frame
 * it sends and hears goes to the feel and the brain, and its pings time the round trip.
 */
export function startFighter({ rid, rank, of, level, pos, sendHit, now = () => performance.now(), fight = true }) {
  const feel = createCombatFeel({ now, rid: () => rid, pos, windowMs: 3_600_000, max: FEEL_KEPT });
  const brain = fight ? new FightBrain({ rid, rank, of, level }) : null;
  let sock = null;
  let pingN = 0;
  /** @type {Map<string, number>} */
  const pings = new Map();
  let pingAt = -Infinity;
  const send = (frame) => {
    if (!sock || sock.readyState !== 1) return false;
    sock.send(JSON.stringify(frame));
    return true;
  };
  return {
    feel,
    brain,
    tap(socket) {
      sock = socket;
      pings.clear();
      socket.on?.('pong', (data) => {
        const sentAt = pings.get(String(data));
        if (sentAt == null) return;
        pings.delete(String(data));
        feel.roundTrip(now() - sentAt);
      });
    },
    said(text) {
      if (text.startsWith('{"t":"in"')) return;
      feel.said(JSON.parse(text));
    },
    heard(text) {
      const frame = JSON.parse(text);
      feel.heard(frame);
      brain?.heard(frame);
    },
    /** A tick of play: a ping when one is due, and the brain's swing or take. */
    act(settledAt = 0) {
      const at = now();
      if (sock?.readyState === 1 && typeof sock.ping === 'function' && at - pingAt >= FIGHT.pingEveryMs) {
        pingAt = at;
        const n = String(++pingN);
        pings.set(n, at);
        if (pings.size > 8) pings.delete(pings.keys().next().value);
        sock.ping(n);
      }
      const body = pos();
      if (body) brain?.act(body, Date.now(), { sendHit, send, settledAt });
    },
    /** The run ends: the seat leaves the room, so the server says its leave line. */
    close() {
      sock?.close(1000, 'done');
    },
    /** A step begins: every measure, count and tally from nought. */
    reset() {
      feel.reset();
      if (brain) for (const k of Object.keys(brain.tally)) brain.tally[k] = 0;
    },
  };
}

/** A thread's bots' feel at a step: each measure's samples kept to FEEL_KEPT, its spread, and every count summed. */
export function feelOfFighters(fighters, rand = Math.random) {
  const samples = Object.fromEntries(Object.keys(FEEL_MEASURES).map((name) => [name, []]));
  const counts = {};
  const fight = {};
  for (const one of fighters) {
    const mine = one.feel.samples();
    for (const name of Object.keys(samples)) keep(samples[name], mine[name] ?? [], rand);
    for (const [k, value] of Object.entries(one.feel.counts)) counts[k] = (counts[k] ?? 0) + value;
    for (const [k, value] of Object.entries(one.brain?.tally ?? {})) fight[k] = (fight[k] ?? 0) + value;
  }
  return { bots: fighters.length, samples, counts, fight };
}

/** Each step's feel over its threads: a measure's samples merged, its unit and spread; the counts summed. */
export function mergeFeel(parts, rand = Math.random) {
  const samples = Object.fromEntries(Object.keys(FEEL_MEASURES).map((name) => [name, []]));
  const counts = {};
  const fight = {};
  let bots = 0;
  for (const part of parts.filter(Boolean)) {
    bots += part.bots;
    for (const name of Object.keys(samples)) keep(samples[name], part.samples[name] ?? [], rand, FEEL_KEPT * 8);
    for (const [k, value] of Object.entries(part.counts)) counts[k] = (counts[k] ?? 0) + value;
    for (const [k, value] of Object.entries(part.fight)) fight[k] = (fight[k] ?? 0) + value;
  }
  const measures = Object.fromEntries(
    Object.entries(FEEL_MEASURES).map(([name, unit]) => [name, { unit, ...spreadOf(samples[name]) }]),
  );
  return { bots, measures, counts, fight };
}

/** `more` added to `kept` with no more than `most` kept, each sample as likely as another to stay. */
function keep(kept, more, rand, most = FEEL_KEPT) {
  let seen = seenOf.get(kept) ?? kept.length;
  for (const value of more) {
    seen += 1;
    if (kept.length < most) kept.push(value);
    else {
      const at = Math.floor(rand() * seen);
      if (at < most) kept[at] = value;
    }
  }
  seenOf.set(kept, seen);
}
/** How many samples each kept list has seen. */
const seenOf = new WeakMap();

/** One line of a step's feel, as the fleet says it. */
export function feelLine(merged) {
  const part = (name) => {
    const measure = merged.measures[name];
    return measure.n ? `${name} ${measure.p50}/${measure.p95}/${measure.p99} (${measure.n})` : `${name} -`;
  };
  const tally = merged.counts;
  return [
    `feel ${merged.bots} bots:`,
    ...['roundTrip', 'blow', 'take', 'foeBlow', 'foeGap', 'snap'].map(part),
    `blows ${tally.blows ?? 0} unanswered ${tally.unanswered ?? 0} fixes ${tally.fixes ?? 0} cuts ${tally.cuts ?? 0}`,
    `kills ${merged.fight.kills ?? 0} claims ${merged.fight.claims ?? 0} granted ${merged.fight.granted ?? 0}`,
  ].join(' ');
}

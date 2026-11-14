// A load bot that stands foes for the game server to hold and fights them as an honest page does (src/scenes/
// gsLedHost.js): in a cell of the open world, in a building, or loose in a dungeon. It asks the server to hold a foe
// it stands (`stand` with `ld`), says where the foe is (`led`), sends each swing up unrolled (`hit`), asks for the
// foe's blow when it comes due (`swing`), takes the blow the server rolled off its own health (`harm`), claims the
// body's list (`claim`) and tells the server when the body is gone (`gone`). When its seat joins another room, as a
// body that crossed a cell's edge does, it asks for the same foe by the same number, and checks the next room stood
// it at the health it had: the carry (game-server/src/ledCarry.js) is measured as well as loaded.
import { GS_LED_MAX, readGsLoot } from '../../src/net/gsWire.js';
import { respawnHealth } from '../../src/systems/deathRespawn.js';

/** How a led fighter fights: its paces in milliseconds, its reaches in metres, and how often its foe is special. */
export const LED_FIGHT = Object.freeze({
  /** The wait before its first foe and between a body let go and the next foe. */
  standEveryMs: 6000,
  /** How often it says where its foe stands: the page's own report pace. */
  reportMs: 200,
  /** Its own swing's pace, and its foe's. */
  swingMs: 1100,
  foeSwingMs: 1600,
  /** How far off a foe is stood, how near it comes, and how fast it walks. */
  standM: 7,
  nearM: 1.4,
  foeSpeed: 3.2,
  /** A refused ask is asked again after this, twice as long each time, to the most. */
  askAgainMs: 2000,
  askAgainMostMs: 30_000,
  /** How long a body waits for its list, how long a claim waits for its verdict, and the most places it tries. */
  listWaitMs: 5000,
  claimWaitMs: 2500,
  claimsMost: 3,
  /** How long the fighter lies dead before it rises where it fell. */
  riseMs: 4000,
  /** One foe in this many is a quest's, and one in this many an elite: marks the ask names. */
  questEvery: 7,
  eliteEvery: 11,
  /** The kinds it stands: a rat, a giant bat, a spider. */
  kinds: Object.freeze([0, 3, 6]),
});

const tallyOf = () => ({ asks: 0, stood: 0, refused: 0, reports: 0, swings: 0, verdicts: 0, landed: 0, blowsRefused: 0, foeSwings: 0, harms: 0, hurt: 0, kills: 0, lists: 0, empty: 0, claims: 0, granted: 0, claimsRefused: 0, gone: 0, rooms: 0, carried: 0, carryKept: 0, carryLost: 0, bodiesAsked: 0, bodiesLaid: 0, deaths: 0, rises: 0 });

/**
 * One fighter's mind. `rid` is its relay id, the name the server's stream gives an asker. `wild` marks a foe of the
 * open country, `entity` is the bot's character, whose health the server's blows come off.
 */
export class LedBrain {
  constructor({ rid, wild = false, entity = null, rand = Math.random, fight = LED_FIGHT }) {
    this.rid = rid;
    this.wild = wild;
    this.entity = entity;
    this.rand = rand;
    this.fight = fight;
    this.tally = tallyOf();
    this.served = false;
    this.seq = 0;
    this.swingQ = 0;
    /** The foe it fights or whose body it searches, or null. */
    this.foe = null;
    this.nextStandAt = null;
    this.nextSwingAt = 0;
    this.nextFoeSwingAt = 0;
    this.reportedAt = -Infinity;
    this.deadAt = null;
    /** Each swing's number and when it went, for the verdict's wait. @type {Map<number, number>} */
    this.sentAt = new Map();
    /** The waits it measured, in milliseconds: a swing's verdict, an ask's answer, a claim's verdict. */
    this.waits = { verdict: [], stood: [], claim: [] };
  }

  /** Where the fight wants the body: at its foe's side, or nowhere. */
  get goal() {
    return this.foe && !this.foe.dead && this.foe.i != null ? this.foe.at : null;
  }

  heard(frame, atMs = Date.now()) {
    const f = this.foe;
    if (frame.t === 'welcome') {
      this.served = frame.foes === true;
      this.tally.rooms += 1;
      this.sentAt.clear();
      if (f) {
        // a new room: the foe is asked for again by its own number, and the room stands the one the character carried
        if (f.i != null) {
          f.carried = { health: f.health, dead: f.dead };
          this.tally.carried += 1;
        }
        Object.assign(f, { i: null, askedAt: null, tries: 0, askAt: atMs + 400, word: null, claim: null });
      }
    } else if (frame.t === 'stood' && f && frame.n === f.n) {
      if (f.askedAt != null) this.waits.stood.push(atMs - f.askedAt);
      f.askedAt = null;
      if (Number.isInteger(frame.i) && frame.i > 0) {
        f.i = frame.i;
        this.tally.stood += 1;
        if (f.dead) this.tally.bodiesLaid += 1;
      } else {
        this.tally.refused += 1;
        // a body the room has nothing for is asked for no more; a foe is asked for again after a wait that doubles
        if (f.dead) return void this._letGo(atMs, null);
        f.tries += 1;
        f.askAt = atMs + Math.min(this.fight.askAgainMostMs, this.fight.askAgainMs * 2 ** (f.tries - 1));
      }
    } else if (frame.t === 'foes') {
      for (const r of Array.isArray(frame.data?.x) ? frame.data.x : []) {
        if (!f || f.i == null || r?.i !== f.i) continue;
        if (Number.isFinite(r.h)) {
          if (f.carried && !f.carried.dead) {
            // the next room stood it: at the health it had, or whole again
            if (f.carried.health != null && r.h <= f.carried.health + 0.5) this.tally.carryKept += 1;
            else this.tally.carryLost += 1;
            f.carried = null;
          }
          f.health = r.h;
        }
        if (r.d === 1 && !f.dead) {
          f.dead = true;
          f.diedAt = atMs;
          this.tally.kills += 1;
        }
      }
    } else if (frame.t === 'blow' && frame.xs === 1 && f && frame.i === f.i) {
      const sent = this.sentAt.get(frame.q);
      if (sent != null) {
        this.sentAt.delete(frame.q);
        this.waits.verdict.push(atMs - sent);
        this.tally.verdicts += 1;
        // a blow the server would not roll (out of reach, too soon, no sight) is not a miss: each is counted apart
        if (frame.no === 1) this.tally.blowsRefused += 1;
        else if (frame.d > 0) this.tally.landed += 1;
      }
    } else if (frame.t === 'harm' && frame.xs === 1 && f && frame.i === f.i) {
      this.tally.harms += 1;
      const dmg = Math.round((Number(frame.dmg) || 0) * f.scale);
      if (dmg > 0 && this.entity && this.entity.health > 0) {
        this.tally.hurt += dmg;
        // a foe's blow never takes a whole character at one stroke: the page leaves 1, as the server's count does
        const whole = this.entity.health >= this.entity.maxHealth && dmg >= this.entity.health;
        this.entity.health = whole ? 1 : Math.max(0, this.entity.health - dmg);
      }
    } else if (frame.t === 'loot' && f && f.i != null) {
      const read = readGsLoot(frame);
      if (!read) return;
      const key = `enc:${f.i}`;
      // the body's own list as the server rolled it, and a claim it refused, with its reason
      for (const row of read.s) if (row.k === key) f.pieces = row.pieces.length;
      for (const [id] of read.n) {
        if (f.claim?.id !== id) continue;
        this.tally.claimsRefused += 1;
        f.claim = null;
      }
      for (const word of read.l) {
        if (word?.k !== key) continue;
        if (!f.word) this.tally.lists += 1;
        f.word = word;
        for (const verdict of Array.isArray(word.y) ? word.y : []) {
          if (f.claim?.id !== verdict?.[0]) continue;
          this.waits.claim.push(atMs - f.claim.at);
          if (verdict[1] > 0) this.tally.granted += 1;
          f.claim = null;
        }
      }
    }
  }

  /** The foe is done with: the server is told its body is gone, and the next one stands after a while. */
  _letGo(atMs, send) {
    const f = this.foe;
    if (f?.i != null && send?.({ t: 'gone', i: f.i })) this.tally.gone += 1;
    this.foe = null;
    this.nextStandAt = atMs + this.fight.standEveryMs * (0.6 + this.rand() * 0.8);
  }

  /**
   * One tick of the fight. `pos` is the body's place in the room's own frame, `send` puts a frame on the game
   * server's socket and answers whether it went.
   */
  act(pos, atMs, { send }) {
    const F = this.fight;
    const e = this.entity;
    // dead: it lies a while, then rises where it fell, as the starting dungeon's respawn does
    if (e && !(e.health > 0)) {
      if (this.deadAt == null) {
        this.deadAt = atMs;
        this.tally.deaths += 1;
      } else if (atMs - this.deadAt >= F.riseMs) {
        e.health = respawnHealth(e.maxHealth);
        this.deadAt = null;
        this.tally.rises += 1;
      }
      return;
    }
    this.deadAt = null;
    if (!this.served || !pos) return;
    this.nextStandAt ??= atMs + F.standEveryMs * this.rand();
    let f = this.foe;
    if (!f) {
      if (atMs < this.nextStandAt) return;
      const n = ++this.seq;
      const a = this.rand() * Math.PI * 2;
      const quest = n % F.questEvery === 0;
      const elite = !quest && n % F.eliteEvery === 0;
      f = this.foe = { n, m: F.kinds[n % F.kinds.length], at: [pos[0] + Math.sin(a) * F.standM, pos[1], pos[2] + Math.cos(a) * F.standM], quest, elite, scale: elite ? 3 : 1, i: null, askAt: atMs, askedAt: null, tries: 0, health: null, dead: false, diedAt: null, word: null, pieces: null, claim: null, claims: 0, carried: null, movedAt: atMs };
    }
    // the ask, and again in each new room: a body it carries is asked for as one
    if (f.i == null) {
      if (f.askedAt != null || atMs < f.askAt) return;
      const marks = { ...(f.elite ? { z: 1, bt: 0 } : {}), ...(f.quest ? { q: 1 } : {}), ...(this.wild ? { wl: 1 } : {}) };
      const frame = f.dead ? { t: 'stand', n: f.n, m: f.m, p: f.at, ld: 1, cy: 1 } : { t: 'stand', n: f.n, m: f.m, p: f.at, y: 0, g: 0, ld: 1, ...marks };
      // noted before it goes, as each frame below is: an answer that comes at once must find what it answers
      f.askedAt = atMs;
      if (!send(frame)) return void (f.askedAt = null);
      this.tally.asks += 1;
      if (f.dead) this.tally.bodiesAsked += 1;
      return;
    }
    if (f.dead) return this._search(f, atMs, send);
    // the foe walks at the fighter, and the server is told where it stands
    const dx = pos[0] - f.at[0];
    const dz = pos[2] - f.at[2];
    const far = Math.hypot(dx, dz);
    const step = Math.min(Math.max(0, far - F.nearM), (F.foeSpeed * Math.min(500, atMs - f.movedAt)) / 1000);
    f.movedAt = atMs;
    if (far > 1e-6 && step > 0) {
      f.at[0] += (dx / far) * step;
      f.at[2] += (dz / far) * step;
    }
    f.at[1] = pos[1];
    if (atMs - this.reportedAt >= F.reportMs) {
      this.reportedAt = atMs;
      if (send({ t: 'led', f: [[f.i, f.at[0], f.at[1], f.at[2], Math.atan2(dx, dz)]].slice(0, GS_LED_MAX) })) this.tally.reports += 1;
    }
    if (far - step > F.nearM + 1.2) return;
    if (atMs >= this.nextSwingAt) {
      this.nextSwingAt = atMs + F.swingMs * (1 + this.rand() * 0.2);
      const q = (this.swingQ = (this.swingQ % 0xffff) + 1);
      this.sentAt.set(q, atMs);
      if (this.sentAt.size > 16) this.sentAt.delete(this.sentAt.keys().next().value);
      if (send({ t: 'hit', i: f.i, xs: 1, kind: 'melee', dmg: 0, q })) this.tally.swings += 1;
      else this.sentAt.delete(q);
    }
    if (atMs >= this.nextFoeSwingAt) {
      this.nextFoeSwingAt = atMs + F.foeSwingMs * (1 + this.rand() * 0.2);
      if (send({ t: 'swing', i: f.i })) this.tally.foeSwings += 1;
    }
  }

  /** The body: its list is waited for, a place of it claimed, the verdict waited for, and the body let go. */
  _search(f, atMs, send) {
    const F = this.fight;
    f.diedAt ??= atMs;
    if (f.claim) {
      if (atMs - f.claim.at < F.claimWaitMs) return;
      f.claim = null;
    }
    if (!f.word) {
      if (atMs - f.diedAt >= F.listWaitMs) this._letGo(atMs, send);
      return;
    }
    if (f.claims >= F.claimsMost) return void this._letGo(atMs, send);
    const word = f.word;
    const taken = new Set(Array.isArray(word.x) ? word.x : []);
    let place = 0;
    while (taken.has(place)) place++;
    // a body whose list is empty, or all taken, has nothing to claim
    if (f.pieces != null && place >= f.pieces) {
      if (f.pieces === 0) this.tally.empty += 1;
      return void this._letGo(atMs, send);
    }
    const id = `${this.rid}:${Math.floor(atMs).toString(36)}:${f.n}:${f.claims}`;
    const terms = { k: word.k, g: word.g, lv: word.lv, ...(word.n > 1 ? { n: word.n } : {}), tm: word.tm };
    f.claim = { id, at: atMs };
    if (send({ t: 'claim', w: { ...terms, ...(word.h !== undefined ? { h: word.h } : {}), q: [{ id, p: place, n: 1, tm: 0 }] } })) {
      f.claims += 1;
      this.tally.claims += 1;
    } else f.claim = null;
  }
}

/** What a thread's led fighters did and felt at a step: every count summed, and each wait's spread. */
export function ledFigures(brains) {
  const sum = tallyOf();
  const waits = { verdict: [], stood: [], claim: [] };
  for (const b of brains) {
    for (const k of Object.keys(sum)) sum[k] += b.tally[k] ?? 0;
    for (const k of Object.keys(waits)) waits[k].push(...b.waits[k]);
  }
  return { fighters: brains.length, ...sum, waits };
}

/** A step begins: a fighter's counts and waits from nought, its fight as it stands. */
export function resetLed(brain) {
  for (const k of Object.keys(brain.tally)) brain.tally[k] = 0;
  for (const k of Object.keys(brain.waits)) brain.waits[k].length = 0;
}

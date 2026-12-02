// A load bot's health, kept as a page keeps it where the game server counts it: a blow the server rolled comes off
// it, at nothing the bot lies a while, and it rises where it fell at the starting dungeon's share of its health. The
// client's shadow host tells the server each change. A bot that stood at full health while the server counted it
// down would send a rise the server refuses with every report, and fight on as a seat the server holds dead.
import { respawnHealth } from '../../src/systems/deathRespawn.js';

/** How long a fallen bot lies before it rises where it fell. */
export const LIFE_RISE_MS = 4000;

export class BotLife {
  /** @param {{ entity: any, riseMs?: number }} deps `entity` is the bot's character, the one its shadow host reports. */
  constructor({ entity, riseMs = LIFE_RISE_MS }) {
    this.entity = entity;
    this.riseMs = riseMs;
    this.deadAt = null;
    /** Every blow the server sent this bot, what they took, and its deaths and rises. */
    this.tally = { harms: 0, hurt: 0, deaths: 0, rises: 0 };
  }

  /** A `harm` frame's damage off the bot's health, times `scale` (an elite's blow). Answers what it took. */
  harm(frame, scale = 1) {
    this.tally.harms += 1;
    const e = this.entity;
    const dmg = Math.round((Number(frame?.dmg) || 0) * scale);
    if (!(dmg > 0) || !e || !(e.health > 0)) return 0;
    this.tally.hurt += dmg;
    // a foe's blow never takes a whole character at one stroke: the page leaves 1, as the server's count does
    const whole = e.health >= e.maxHealth && dmg >= e.health;
    e.health = whole ? 1 : Math.max(0, e.health - dmg);
    return dmg;
  }

  /** A tick of its life: null while it stands, `fell` the tick it is found dead, `lies` after, `rose` the tick it rises. */
  step(atMs) {
    const e = this.entity;
    if (!e || e.health > 0) {
      this.deadAt = null;
      return null;
    }
    if (this.deadAt == null) {
      this.deadAt = atMs;
      this.tally.deaths += 1;
      return 'fell';
    }
    if (atMs - this.deadAt < this.riseMs) return 'lies';
    e.health = respawnHealth(e.maxHealth);
    this.deadAt = null;
    this.tally.rises += 1;
    return 'rose';
  }

  /** A step begins: its counts from nought, its health as it stands. */
  reset() {
    for (const k of Object.keys(this.tally)) this.tally[k] = 0;
  }
}

/** The lives of a thread's bots as one: how many there are and every count summed. */
export function lifeFigures(lives) {
  const out = { bots: lives.length, harms: 0, hurt: 0, deaths: 0, rises: 0 };
  for (const l of lives) for (const k of Object.keys(l.tally)) out[k] += l.tally[k];
  return out;
}

/** The threads' figures as one. */
export function mergeLife(parts) {
  const live = parts.filter(Boolean);
  if (!live.length) return null;
  const out = { bots: 0, harms: 0, hurt: 0, deaths: 0, rises: 0 };
  for (const p of live) for (const k of Object.keys(out)) out[k] += p[k] ?? 0;
  return out;
}

/** A step's lives in a line. */
export const lifeLine = (m) =>
  m
    ? `${m.bots} bots' health follows the server: ${m.harms} blows taken for ${m.hurt}, ${m.deaths} deaths, ${m.rises} rises`
    : '';

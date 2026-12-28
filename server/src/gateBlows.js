// @ts-check
// Dagon's Breach's blows through the game server (bossDoor.js, src/net/bossBlowLaw.js). Under BOSS_BLOWS `server` a blow
// on the Warden, a crystal or one of his host is rolled there on the striker's own record, then judged by the brain's
// referee as the page's number was (reach, court, pace, caps), from where the striker stood when it came. Each change the
// room's body count made to a fighter goes to the game server's count of the character, whose death is the fight's.
// Under `log` the page's number lands as before and the server's is rolled beside it, their sums said now and then.
import { applyCrystalHit, applyHostHit, profileOf, flameProfileOf, HIT_KINDS, HALF, POSE_SLACK, MELEE_REACH, CRYSTAL_R, HOST_KINDS, hostAt, inCourt, nearestCourt, onFloor, planOf } from '../../src/net/gate/gateBrain.js';
import { GATE_SEAM } from '../../src/net/bossSeam.js';
import { bodyStruck } from '../../src/net/bossBody.js';
import { backTurned } from '../../src/net/refereeUses.js';
import { creditBossBlow } from './refereeCredit.js';
import { createBossDoor, bossModeOf, BOSS_LOG_EVERY } from './bossDoor.js';
import { bodyShareOf, strikerRenown } from '../../src/net/bossBlowLaw.js';

/** A change of a count smaller than this is no change: a share's rounding. */
const SHARE_EPS = 1e-6;
const rand01 = () => crypto.getRandomValues(new Uint32Array(1))[0] / 4294967296;

/** The room's door, made once. @param {any} room @param {any} f */
export const gateDoorOf = (room, f) => (room._bossDoor ??= createBossDoor({ env: room.env, room, f: `gate:${f.day}.${f.cn ?? 0}` }));

/** What a fighter's welcome says of the mode: `bb` 1 when the game server rolls (or is asked beside), so the page tells
 *  every blow that reached a body, missed or not, and names its spells. @param {any} room */
export const gateBlowsSaid = (room) => (bossModeOf(room) === 'page' ? {} : { bb: 1 });

/** The body a gate frame strikes, as the game server names it, or null for none standing: a crystal by its place in
 *  its Reckoning, one of his host by its own number. @param {any} f @param {any} m */
function bodyOf(f, m) {
  if (m.k === 'hit') return { k: 'b', b: f.boss };
  if (m.k === 'xhit') return Number.isInteger(m.c) && m.c >= 0 && m.c < 64 && f.cx ? { k: 'x', b: f.boss, m: m.c, i: f.cx.i } : null;
  const a = f.lg?.ads?.find((/** @type {any} */ o) => o.i === m.i);
  return a ? { k: 'a', b: f.boss, m: a.k, ap: profileOf(f).aspect?.id ?? 'burning', i: a.i } : null;
}

/** The share of its health the body frame `m` strikes stands at, as the court holds it (bodyShareOf). @param {any} f @param {any} m */
function shareOf(f, m) {
  if (m.k === 'hit') return bodyShareOf(f.hp, f.max);
  if (m.k === 'xhit') return bodyShareOf(f.cx?.c?.[m.c]?.h, f.cx?.m);
  const a = f.lg?.ads?.find((/** @type {any} */ o) => o.i === m.i);
  return bodyShareOf(a?.h, a?.m);
}

/**
 * Whether the court's law takes a blow on the body frame `m` names from pose `at` at `now`: from the floor as far as it
 * is laid, in the court that body stands in, a melee blow within reach of its body (gateBrain.js applyHit,
 * applyCrystalHit, applyHostHit). Asked before the game server rolls, so a cast or a struck piece's spell the court
 * refuses lays no lasting harm. @param {any} f @param {any} m @param {any} at @param {number} now
 */
export function gateReaches(f, m, at, now) {
  if (!at || !Number.isFinite(at.x) || !Number.isFinite(at.z) || !onFloor(at.x, at.z, f.xa, now, POSE_SLACK, planOf(f))) return false;
  const host = m.k === 'ahit' ? f.lg?.ads?.find((/** @type {any} */ o) => o.i === m.i) : null;
  const flame = m.k === 'hit' && !!f.sd && m.b === HALF.flame;
  const [hx, hz] = host ? hostAt(host, now) : [0, 0];
  if (!inCourt(at.x, at.z, host ? nearestCourt(hx, hz) : flame ? f.sd.fl.court : f.court, POSE_SLACK)) return false;
  if (m.r !== HIT_KINDS.Melee) return true;
  const q = m.k === 'xhit' ? f.cx?.c?.[m.c] : null;
  const B = flame ? f.sd.fl : f;
  const gap = host
    ? Math.hypot(at.x - hx, at.z - hz) - HOST_KINDS[host.k].r
    : q
      ? Math.hypot(at.x - q.x, at.z - q.z) - CRYSTAL_R
      : Math.hypot(at.x - B.pos[0], at.z - B.pos[1]) - (flame ? flameProfileOf(f) : profileOf(f)).bossR;
  return gap <= MELEE_REACH + POSE_SLACK;
}

/** What a frame the wire read (validGateIn) says of its blow for the game server's roll: a swing's way, hand and
 *  technique, a spell's name, an item's cast or a round (bossBlowLaw.js readBossTerms). @param {any} m */
export function blowTermsOf(m) {
  /** @type {any} */
  const out = {};
  for (const k of ['sw', 'oh', 'tc', 'tu', 'hw', 'hu', 'hb', 'sp', 'it', 'rd', 'gn', 'gp']) if (m[k] != null) out[k] = m[k];
  return out;
}

/** The answer's roll landed through the brain, as the page's number was before. */
async function land(/** @type {any} */ room, /** @type {any} */ f, /** @type {any} */ a, /** @type {any} */ m, /** @type {number} */ d, /** @type {any} */ at, /** @type {boolean} */ behind) {
  const now = Date.now();
  if (m.k === 'xhit') return room._gateFan(applyCrystalHit(f, a.sub, m.c, d, m.r, at, now, m.q));
  if (m.k === 'ahit') return room._gateFanKept(f, applyHostHit(f, a.sub, m.i, d, m.r, at, now, m.q, rand01), now);
  const landed = GATE_SEAM.hit(f, a.sub, d, m.r, at, now, m.q, m.b === 1 ? { b: 1 } : undefined);
  if (landed > 0) await creditBossBlow(room, a, m.r, now, f.players[a.sub]?.lv ?? 0, behind);
  if (f.fell && !f.said) await room._gateFall(f, now);
}

/** Under `log`, a character's page and server sums, said every BOSS_LOG_EVERY blows. */
export function logged(/** @type {any} */ door, /** @type {string} */ ci, /** @type {number} */ page, /** @type {number} */ server) {
  const sums = (door.sums ??= new Map());
  const s = sums.get(ci) ?? { n: 0, page: 0, server: 0 };
  sums.set(ci, s);
  s.n++;
  s.page += page;
  s.server += server;
  if (s.n % BOSS_LOG_EVERY === 0) console.log(`[boss] ${door.f}:${ci}: ${s.n} blows, the page's ${Math.round(s.page)}, the game server's ${Math.round(s.server)}`);
}

/**
 * A blow frame (`hit`, `xhit`, `ahit`) under the room's mode. Answers true when it was the game server's to roll (`server`):
 * asked, and landed on the answer; false leaves it to the page's number (`page`, `log`). A blow with no character to roll
 * on, on a body no longer standing, or a spell it does not name lands nothing under `server`.
 * @param {any} room @param {any} f @param {any} a the socket's attachment @param {any} m the frame @param {any} at the
 *   striker's pose in the court's frame, or null @param {number} now
 */
export async function gateBlowAsked(room, f, a, m, at, now) {
  const mode = bossModeOf(room);
  if (mode === 'page') return false;
  const server = mode === 'server';
  const t = bodyOf(f, m);
  const terms = blowTermsOf(m);
  const named = m.r !== HIT_KINDS.Spell || !!(terms.sp || terms.it || terms.rd);
  if (!t || typeof a.ci !== 'string' || !a.ci || typeof a.sub !== 'string' || !named || !f.players[a.sub]) return server;
  const behind = m.k === 'hit' && !f.sd && m.r === HIT_KINDS.Melee && !!at && backTurned(f.yaw, f.pos[0], f.pos[1], at.x, at.z);
  const door = gateDoorOf(room, f);
  const blow = { s: a.sub, ci: a.ci, ...strikerRenown(a.lv), r: m.r, t, at: now, ...(behind ? { bk: 1 } : {}), ...shareOf(f, m), ...terms };
  if (!server) {
    void door.blow(blow).then((d) => logged(door, a.ci, m.d, d));
    return false;
  }
  // judged first: a blow the court refuses from where it stood is never rolled, so a cast lays nothing; a round is
  // still asked, as its clock runs on the game server whether or not this one lands
  if (!terms.rd && !gateReaches(f, m, at, now)) return true;
  const d = await door.blow(blow);
  const g = room._fight;
  if (g && g === f && d > 0) await land(room, g, a, m, d, at, behind);
  return true;
}

/**
 * Under `server`, each change the room's body count made to a fighter since the last beat, told to the game server's
 * count of its character: a fall of the count a share off it, a mend a share back, a new life whole. A character that
 * count says is dead falls in the fight by it, and its game is told. A change with no answer is told with the next.
 * @param {any} room @param {any} f @param {number} now
 */
export const gateBodiesTold = (/** @type {any} */ room, /** @type {any} */ f, /** @type {number} */ now) => (bossModeOf(room) === 'server' ? bodiesTold(room, f, now, gateDoorOf(room, f), 'gate') : undefined);

/**
 * The fight's body counts told through `door` (gateBodiesTold's law), its fall's word `t`; `fell(sub)` what a fall by
 * the game server's count makes of the fighter besides (an Abyss Dungeon's one life). A death the fight saw is a new
 * life on that count only for a cause the fight's law knows: `rose(sub, diedAt)`, else a socket that joined since it
 * died. A living pose alone is none: the count's death stands, and the room's count falls by it.
 * @param {any} room @param {any} f @param {number} now @param {any} door @param {string} t
 * @param {((sub: string) => any) | null} [fell] @param {((sub: string, diedAt: number) => boolean) | null} [rose]
 */
export async function bodiesTold(room, f, now, door, t, fell = null, rose = null) {
  /** @type {Map<string, { ci: string, v: number, dd: number | null }>} */
  const kept = (door.bodies ??= new Map());
  const cis = new Map();
  /** @type {Map<string, number>} */
  const since = new Map();
  for (const [, b] of room._courtSockets()) {
    if (typeof b.sub !== 'string' || typeof b.ci !== 'string' || !b.ci || !f.players[b.sub]?.bd) continue;
    cis.set(b.sub, b.ci);
    since.set(b.sub, Math.max(since.get(b.sub) ?? -Infinity, Number(b.since) || 0));
  }
  const hs = [];
  for (const [sub, ci] of cis) {
    const b = f.players[sub].bd, k = kept.get(sub);
    if (!k || k.ci !== ci) {
      kept.set(sub, { ci, v: b.v, dd: b.dd ?? null });
      continue;
    }
    const dv = b.v - k.v;
    const life = k.dd != null && b.dd == null && (/** @type {number} */ (since.get(sub)) > k.dd || !!rose?.(sub, k.dd));
    if (life) hs.push({ s: sub, ci, l: 1 });
    else if (dv < -SHARE_EPS) hs.push({ s: sub, ci, h: Math.min(1, -dv) });
    else if (dv > SHARE_EPS) hs.push({ s: sub, ci, h: Math.min(1, dv), m: 1 });
    else k.dd = b.dd ?? null;
  }
  if (!hs.length) return;
  const counts = await door.hurts(hs);
  if (!counts) return;
  const line = room._bodyLine();
  for (const h of hs) {
    const p = f.players[h.s], k = kept.get(h.s);
    if (!p?.bd || !k) continue;
    if (counts.get(h.ci)?.dead && !p.bd.dn && p.bd.dd == null) {
      bodyStruck(p, 1, now, line.body);
      if (fell) await fell(h.s);
      p.bd.ta = now;
      room._bodyWord(t, h.s);
    }
    k.v = p.bd.v;
    k.dd = p.bd.dd ?? null;
  }
}

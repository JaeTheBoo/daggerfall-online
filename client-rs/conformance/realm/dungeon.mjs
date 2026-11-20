// The dungeon's client rules (src/systems/dungeon/, src/net/madeDungeonIds.js): the sense pulse, the echoes, a foe's
// levels and marks, the respawn clock, a room's encounter checks, the tiers' words, the made dungeons' ids (TAMRIEL-WIDE:
// lanes past the Bay keyed by worldPixelKey). crates/dfo-realm/tests/dungeon.rs replays every case.
import { rng, PAST_BAY } from './common.mjs';
import * as S from '../../../src/systems/dungeon/dungeonSense.js';
import * as E from '../../../src/systems/dungeon/dungeonEcho.js';
import * as M from '../../../src/systems/dungeon/foeMarks.js';
import * as R from '../../../src/systems/dungeon/dungeonRespawn.js';
import * as RE from '../../../src/systems/dungeon/roomEncounters.js';
import * as TI from '../../../src/systems/dungeon/dungeonTier.js';
import * as ID from '../../../src/net/madeDungeonIds.js';
import { worldLaneMapId, SPAWN_WORLD_LANE, ABYSS_WORLD_LANE } from '../../../src/world/worldWide/worldLanes.js';
import { worldPixelKey } from '../../../src/world/worldWide/worldGrid.js';

const box = (r) => {
  const a = [r() * 20 - 10, r() * 6 - 3, r() * 20 - 10];
  return { min: a, max: a.map((v) => v + r() * 3) };
};
/** The fake collider every case shares: a wall `wall` metres along any ray (scaled by its rise), none past `len`; a
 *  ray asked to skip `skip` meets nothing. */
const collider = (wall, skip) => ({
  raycastHit: (o, d, len, opts) => {
    if (opts?.skip?.includes(skip)) return { dist: Infinity };
    const at = wall == null ? Infinity : wall * (1 + 0.1 * d[1]);
    return { dist: at < len ? at : Infinity };
  },
  sphereOverlaps: (p, r) => p[0] > 9 + r,
});

export default async (rec) => {
  const r = rng(7);
  // ---- sense
  for (const v of ['off', 'on', 'secrets', 'OFF', null, undefined, 3, '']) rec.call('senseTier', S.senseTier, v);
  const keys = ['loot:1', 'corpse:a', 'search:x', 'droppedLoot:', 'srch:9', 'delve:3', 'exit:0', 'act:4', 'door:5', 'npc:7', 'node:2', 'actx'];
  for (const k of keys) for (const t of ['Door', 'Lever', null, undefined, '']) rec.call('senseKind', S.senseKind, k, t);
  for (let i = 0; i < 300; i++) {
    const b = box(r);
    const p = [r() * 24 - 12, r() * 8 - 4, r() * 24 - 12];
    rec.call('boxDistance', S.boxDistance, b, p);
    rec.call('senseCard', S.senseCard, b);
  }
  for (const t of [null, { noSurface: true }, { key: 'loot:1' }, { key: 'corpse:' }, { key: 'droppedLoot:2' }, { key: 'act:1' }, { key: 5 }])
    for (const o of [null, { isFlat: true }, { kind: 'moveFlat' }, { kind: 'action' }]) rec.call('senseFlat', S.senseFlat, t, o);
  for (let i = 0; i < 400; i++) {
    const b = box(r);
    const eye = [r() * 20 - 10, r() * 4, r() * 20 - 10];
    if (i % 50 === 0) eye.splice(0, 3, (b.min[0] + b.max[0]) / 2, (b.min[1] + b.max[1]) / 2, (b.min[2] + b.max[2]) / 2);
    const wall = r() < 0.3 ? null : r() * 14;
    const skip = r() < 0.2 ? 'k' : null;
    const noSurface = r() < 0.3;
    rec.call('inPlainSight', (w, sk, e, bx, ns) => S.inPlainSight(collider(w, 'k'), e, bx, { skip: sk, noSurface: ns }), wall, skip, eye, b, noSurface);
  }
  const titles = { 'loot:1': 'Pile', 'exit:0': 'Exit', 'act:4': 'Door', 'act:5': 'Lever', 'door:5': 'Door', 'npc:7': 'Bob', 'node:2': '', 'search:x': 'Chest' };
  for (let i = 0; i < 120; i++) {
    const n = Math.floor(r() * 30);
    const targets = [];
    for (let k = 0; k < n; k++) {
      const key = Object.keys(titles)[Math.floor(r() * 8)] + (r() < 0.5 ? '' : `#${k}`);
      targets.push(r() < 0.05 ? null : { key: r() < 0.03 ? 7 : key, aabb: r() < 0.04 ? { min: [0, 0] } : box(r) });
    }
    const eye = r() < 0.05 ? [0, NaN, 0] : [r() * 4 - 2, 1.6, r() * 4 - 2];
    const unseen = targets.filter(() => r() < 0.2).map((t) => t?.key);
    const reach = [S.SENSE_M, 4, 20][i % 3];
    const max = [S.SENSE_MAX, 3, 40][i % 3];
    rec.call('senseFinds', (ts, ey, ti, un, rc, mx) => S.senseFinds(ts, ey, { nameOf: (k) => ti[k.split('#')[0]], sees: (t) => !un.includes(t.key), reach: rc, max: mx }), targets, eye, titles, unseen, reach, max);
  }
  const objs = [];
  for (let i = 0; i < 60; i++)
    objs.push({ key: `o${i}`, kind: ['action', 'moveFlat', 'door', 'flat', 'door'][i % 5], special: i % 3 === 0, triggerFlag: [0, 1, 2, 3, 5, 6, 8, 9, 10, undefined, null, '2'][i % 12], state: i % 7 === 0 ? 'end' : 'start', box: i % 11 === 0 ? null : box(r) });
  const chain = objs.filter((_, i) => i % 4 !== 1).map((o) => o.key);
  for (const o of [...objs, null, {}, { key: 3, kind: 'action' }]) {
    rec.call('playerTriggers', S.playerTriggers, o);
    rec.call('isSecretMover', (ob, ch) => S.isSecretMover(ob, new Set(ch)), o, chain);
  }
  for (let i = 0; i < 20; i++) {
    const eye = [r() * 10 - 5, 1, r() * 10 - 5];
    const unseen = objs.filter(() => r() < 0.2).map((o) => o.key);
    rec.call('senseSecrets', (os, ch, ey, un, rc, mx) => S.senseSecrets(os, new Set(ch), ey, { boxOf: (o) => o.box, sees: (o) => !un.includes(o.key), reach: rc, max: mx }), objs, chain, eye, unseen, [8, 15][i % 2], [16, 4][i % 2]);
  }
  for (let i = 0; i < 60; i++) {
    const mk = () => ({ key: `k${Math.floor(r() * 12)}`, d: Math.floor(r() * 10), kind: 'use', at: [0, 0, 0], w: 1, h: 1 });
    const a = Array.from({ length: Math.floor(r() * 12) }, mk), b = Array.from({ length: Math.floor(r() * 12) }, mk);
    const max = [16, 3][i % 2];
    rec.call('senseRound', S.senseRound, a, b, max);
    rec.call('senseMarks', (x, y, m) => S.senseMarks(x, y, [], m), a, b, max);
  }
  {
    const p = S.createSensePulse();
    const finds = [{ key: 'a', kind: 'door', d: 1, at: [1, 2, 3], w: 1, h: 2 }, { key: 'b', kind: 'secret', d: 2, at: [0, 0, 0], w: 0.5, h: 0.5 }, { key: 'c', kind: 'odd', d: 3, at: [0, 1, 0], w: 2, h: 2 }];
    const out = [];
    out.push(p.lit(0), p.marks(0).length);
    out.push(p.pulse(10, finds));
    for (const t of [9.9, 10, 12, 14.5, 15, 15.9, 16, 17]) out.push([t, p.lit(t), p.marks(t).map((m) => ({ ...m }))]);
    out.push(p.pulse(20, finds), p.lit(20));
    p.clear();
    out.push(p.lit(20), p.marks(20).length);
    rec.note('sensePulse', [], out);
  }
  // ---- echo
  for (let i = 0; i < 400; i++) {
    const d = [r() * 20 - 10, r() * 10 - 5, r() * 20 - 10].map((v) => (i % 9 === 0 ? Math.round(v / 3) : v));
    rec.call('wayWord', E.wayWord, d[0], d[1], d[2], i % 2 ? 'it' : 'you');
  }
  for (const o of [...objs.slice(0, 12), null, { kind: 'door', special: true }, { kind: 'door' }, { state: 3, moveState: null }, { state: 'end', moveState: 'open' }]) {
    rec.call('isEchoMover', E.isEchoMover, o);
    rec.call('echoState', E.echoState, o);
    rec.call('echoMoved', E.echoMoved, o, 'start|');
    rec.call('echoVerb', E.echoVerb, o);
    rec.call('echoLine', E.echoLine, o, [0, 1, 0], [r() * 20 - 10, r() * 8 - 4, r() * 20 - 10]);
  }
  for (let i = 0; i < 60; i++) {
    const n = 2 + Math.floor(r() * 40);
    const g = Array.from({ length: n }, (_, k) => ({ i: k, kind: ['action', 'moveFlat', 'door', 'lever', 'flat'][Math.floor(r() * 5)], next: r() < 0.1 ? null : Math.floor(r() * n), box: r() < 0.1 ? null : box(r) }));
    const next = (o) => (o.next == null ? null : g[o.next]);
    rec.call('chainMovers', (gr, start) => E.chainMovers((o) => (o.next == null ? null : gr[o.next]), gr[start]).map((o) => o.i), g, 0);
    rec.call('examineLine', (gr, start) => E.examineLine(gr[start], (o) => (o.next == null ? null : gr[o.next]), (o) => o.box), g, 0);
    void next;
  }
  {
    const book = E.createEchoBook({ max: 4 });
    const out = [];
    const rb = rng(99);
    for (let i = 0; i < 30; i++) {
      out.push(book.add(`m${Math.floor(rb() * 7)}`, [i, i * 2, -i]));
      if (i % 5 === 4) out.push(book.take((e) => e.at[0] % 3 === 0).map((e) => e.key));
      out.push(book.has('m3'), book.points(), book.size);
    }
    book.clear();
    out.push(book.size);
    rec.note('echoBook', [], out);
  }
  // ---- marks
  for (const named of [-3, 0, -0, 0.5, 1, 2.9, 5, 7, 12, 30, NaN, Infinity, -Infinity])
    for (const askers of [1, 2, 5, 10, 30]) {
      rec.call('namedFoeLevelOf', M.namedFoeLevelOf, named, askers);
      rec.call('allyLevelOf', M.allyLevelOf, named, askers);
    }
  for (const named of [null, undefined, '3']) rec.call('allyLevelOf', M.allyLevelOf, named, 4);
  for (const hp of [1, 7, 37.5, 0, -4, 0.2]) for (const mult of [undefined, 1.5]) {
    const ent = { maxHealth: hp, health: hp, healthMult: mult };
    M.wearDungeonMarks(ent, { elite: true, champion: null });
    rec.note('wearEliteDungeon', [hp, mult ?? null], ent);
  }
  // ---- respawn
  for (const k of [{}, { elite: true }, { wild: true }, { superTier: true }, { elite: true, wild: true }]) rec.call('dungeonRespawnMs', R.dungeonRespawnMs, k);
  for (const loc of [null, {}, { hasDungeon: true }, { hasDungeon: true, elite: true }, { hasDungeon: true, superTier: true }, { elite: true }, { hasDungeon: 1, superTier: 1 }])
    for (const wild of [false, true]) rec.call('dungeonRespawnMsAt', R.dungeonRespawnMsAt, loc, { wild });
  for (const [s, n] of [[0, 1200000], [0, 1199999], [null, 5], [5, NaN], [Infinity, 1], [100, 100]]) rec.call('dungeonRespawnDue', R.dungeonRespawnDue, s, n, 1200000);
  for (let i = 0; i < 40; i++) {
    const n = Math.floor(r() * 12);
    const dead = Array.from({ length: n }, () => r() < 0.6);
    const due = dead.map(() => r() < 0.7), ok = dead.map(() => r() < 0.8);
    const layout = Math.floor(r() * 14);
    const got = [];
    const c = R.sweepRespawns(dead.map((d, k) => ({ dead: d, k })), layout, (f) => due[f.k], (k) => (got.push(k), ok[k]));
    rec.note('sweepRespawns', [dead, due, ok, layout], [c, got]);
  }
  // ---- room
  {
    const asked = new Map();
    const out = [];
    for (const [who, t] of [['a', 0], ['a', 100], ['b', 100], ['a', 20000], ['a', 39999], ['b', 20100], ['a', 40000]]) out.push(RE.restAskDue(asked, who, t));
    rec.note('restAskDue', [], out);
  }
  for (let i = 0; i < 300; i++) {
    const feet = [r() * 10 - 5, 0, r() * 10 - 5];
    const spot = [feet[0] + r() * 30 - 15, feet[1] + 1.25 + (r() < 0.7 ? 0 : r() * 0.2 - 0.1), feet[2] + r() * 30 - 15];
    const wall = r() < 0.5 ? null : r() * 25;
    const floorAt = r() < 0.8 ? spot[1] - (feet[1]) : r() * 4;
    const occupiedX = r() * 10, wardX = r() * 10;
    const room = {
      collider: {
        raycastHit: (o, d, len) => (d[1] === -1 ? { dist: floorAt } : { dist: wall == null || wall >= len ? Infinity : wall }),
        sphereOverlaps: (p, rr) => p[0] > 12 + rr,
      },
      occupied: (p, rr) => p.x > occupiedX + 20 + rr,
      warded: (p) => p.z > wardX + 25,
    };
    rec.call('askedSpotStands', (sp, band, ft, w, fl, ox, wx) => RE.askedSpotStands(sp, band, ft, room), spot, { minDistance: 5, maxDistance: 20 }, feet, wall, floorAt, occupiedX, wardX);
  }
  // ---- tiers
  for (const loc of [null, {}, { hasDungeon: true }, { hasDungeon: true, elite: true }, { hasDungeon: true, superTier: true, elite: true }, { hasDungeon: 1, elite: 1 }]) rec.call('dungeonTierText', TI.dungeonTierText, loc);
  for (const o of [true, false, 1, 'true', null]) rec.call('tierShown', TI.tierShown, o);
  for (const l of [null, {}, { text: 'Regular Dungeon' }, { text: 'Elite Dungeon', size: 'Large' }, { text: '', size: 'Small' }, { text: 5, size: 0 }]) rec.call('tierPhrase', TI.tierPhrase, l);
  rec.note('tierText', [], [TI.DUNGEON_TIER_TEXT, TI.DUNGEON_SIZE_TEXT]);
  // ---- made dungeon ids, past the Bay too
  const ids = [0, 1, -1, 1.5, NaN, ID.UNDERCROFT_ID, 0xffffffff, 0x100000000, 2 ** 53, 0x100000 + 123456, 0x100000 + 499999, 0x100000 + 500000, 0x100000 * 2 + 5];
  for (let k = 0; k < 7 + 3; k++) ids.push(833 * 0x100000 + 0x80000 + k);
  for (let k = 0; k < 5; k++) ids.push(0x340 * 0x100000 + 0x80000 + k * 1000, 0x340 * 0x100000 + k);
  for (const [px, py] of [...PAST_BAY, [5, 5], [999, 499], [-1000, -1000], [3000, 2000]]) {
    for (const lane of [SPAWN_WORLD_LANE, ABYSS_WORLD_LANE]) {
      try { ids.push(worldLaneMapId(lane, px, py)); } catch { /* off the grid */ }
    }
    rec.note('worldKey', [px, py], worldPixelKey(px, py));
  }
  for (let i = 0; i < 400; i++) ids.push(Math.floor(r() * 0x100000000), (Math.floor(r() * 0x800) + 0x300) * 0x100000 + Math.floor(r() * 0x100000));
  ids.push(0x600 * 0x100000 + 4999, 0x600 * 0x100000 + 500000, 0x7ff * 0x100000 + 0x80000, 0x800 * 0x100000 + 0x80000, 0x57f * 0x100000 + 0x80001, 0x580 * 0x100000 + 0x80001);
  for (const id of ids) {
    rec.call('made', (x) => [ID.isSpawnBayId(x), ID.spawnBayPixel(x), ID.isSpawnWorldId(x), ID.lairCellOfId(x), ID.capitalOfCastleId(x), ID.isAbyssId(x), ID.madeDungeonId(x), ID.madeDungeonWhole(x), ID.madeDungeonBorrowed(x)], id);
  }
};

// A companion's blow while the game server runs the dungeon's foes. The dungeon numbers a companion at its first blow,
// and the server's foes host sends that blow up the server's socket as an `ally` frame, with the companion's species
// and feet from the body this client stands, where it went to the relay before and reached no one. A corpse spell
// at a server foe's body is dropped, as the server runs no corpse prefab. Nothing changes in a room a client hosts.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as acorn from 'acorn';
import { readGsAlly, readGsAllyBlow } from '../../src/net/gsWire.js';
import { createGsFoesHost, allyBlow, corpseSpell, gsAllyOf } from '../../src/scenes/gsFoesHost.js';
import { allyFrame } from '../../src/scenes/gsAllyFrame.js';

const D = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
const AST = acorn.parse(D, { ecmaVersion: 'latest', sourceType: 'module' });
function find(pred) {
  let hit = null;
  (function walk(n) {
    if (!n || typeof n.type !== 'string' || hit) return;
    if (pred(n)) {
      hit = n;
      return;
    }
    for (const k of Object.keys(n)) {
      const v = n[k];
      if (Array.isArray(v)) v.forEach(walk);
      else if (v && typeof v.type === 'string') walk(v);
    }
  })(AST);
  return hit;
}
const fnSrc = (name) => {
  const node = find((x) => x.type === 'FunctionDeclaration' && x.id?.name === name);
  assert.ok(node, `src has function ${name}`);
  return D.slice(node.start, node.end);
};
const scoped = (state) =>
  new Proxy(state, {
    has: (t, k) => k !== '__s',
    get: (t, k) => (k === Symbol.unscopables ? undefined : k in t ? t[k] : globalThis[k]),
    set: (t, k, v) => {
      t[k] = v;
      return true;
    },
  });
const mount = (body, state) => new Function('__s', `with (__s) { ${body} }`)(scoped(state));

/** My companion as the dungeon holds it, as far as these doors read it. */
const companion = (over = {}) => ({ companion: 'boat:1:Ann', mobileType: 144, dead: false, _ownFrom: null, ai: { feet: [1.234, 2, -3.456] }, ...over });

/** A session whose blows go to the relay, a dungeon holding `foes`, and the game server's foes host over both. */
function client({ foes = [companion({ _ownSeq: 7 })], mode = 'dungeon' } = {}) {
  const relay = [];
  const session = { sendHit: (d) => relay.push(d) > 0, sendAct: () => true };
  const modes = { mode, dungeonCtx: { foes }, setDungeonAuthority: () => {}, applyDungeonFoes: () => true };
  const sent = [];
  const host = createGsFoesHost(() => session, modes, { send: (f) => sent.push(f) > 0, log: () => {} });
  host.route(session);
  return { session, relay, sent, host, modes };
}

const AL = { i: 3, dmg: 6, kind: 'melee', d: [0, 0, 1], al: 1, ac: 7 };

test('companions: while the server runs the foes, my companion\'s blow on a layout foe or an encounter goes up as an `ally` frame the server reads - its number, its species, its feet, and no number of mine', () => {
  const c = client();
  c.host.welcome(true);
  assert.equal(c.session.sendHit(AL), true);
  assert.deepEqual(c.sent, [{ t: 'ally', i: 3, n: 7, m: 144, f: [1.23, 2, -3.46] }]);
  assert.deepEqual(readGsAlly(c.sent[0]), { i: 3, n: 7, m: 144, f: [1.23, 2, -3.46] }, 'a frame the server takes');
  c.session.sendHit({ ...AL, i: 2, xs: 1 });
  assert.deepEqual(c.sent[1], { t: 'ally', i: 2, n: 7, m: 144, f: [1.23, 2, -3.46], xs: 1 }, 'a rest encounter by the room\'s number');
  assert.deepEqual(c.relay, [], 'the relay hears none of it');
});

test('companions: a shaft that meets a foe goes up as a shaft, on a layout foe and an encounter alike, and a swing never does', () => {
  const c = client();
  c.host.welcome(true);
  const frame = { t: 'ally', i: 3, n: 7, m: 144, f: [1.23, 2, -3.46] };
  c.session.sendHit({ ...AL, kind: 'arrow' });
  c.session.sendHit({ ...AL, kind: 'arrow', i: 2, xs: 1 });
  c.session.sendHit(AL);
  assert.deepEqual(c.sent, [{ ...frame, sh: 1 }, { ...frame, i: 2, xs: 1, sh: 1 }, frame]);
  assert.deepEqual(c.sent.map((sent) => readGsAllyBlow(sent).sh), [true, true, undefined], 'as the server reads them');
  assert.deepEqual(c.relay, []);
});

test('companions: a sworn revenant\'s blow names its record, so two of one species are told apart; a crew hand\'s names none, and an id the server would not read is left off', () => {
  const c = client({ foes: [companion({ _ownSeq: 7, revenantCompanion: 'riser' }), companion({ _ownSeq: 8, revenantCompanion: 'keen' })] });
  c.host.welcome(true);
  c.session.sendHit(AL);
  c.session.sendHit({ ...AL, ac: 8 });
  assert.deepEqual(c.sent.map((frame) => [frame.n, frame.rv]), [[7, 'riser'], [8, 'keen']]);
  for (const frame of c.sent) assert.equal(readGsAllyBlow(frame).rv, frame.rv, 'as the server reads it');
  const blow = { foe: 3, number: 7, feet: [1, 2, 3] };
  assert.equal('rv' in allyFrame(companion(), blow), false, 'a crew hand');
  for (const odd of ['', 'x'.repeat(65), 9]) assert.equal('rv' in allyFrame(companion({ revenantCompanion: odd }), blow), false, JSON.stringify(odd));
});

test('companions: a blow from a companion I no longer stand, or a dead one, is taken and dropped; a corpse spell at a server foe\'s body is dropped', () => {
  const c = client({ foes: [companion({ _ownSeq: 7, dead: true }), companion({ _ownSeq: 8, _ownFrom: 'peer' })] });
  c.host.welcome(true);
  assert.equal(c.session.sendHit(AL), true, 'dead');
  assert.equal(c.session.sendHit({ ...AL, ac: 8 }), true, 'another player\'s');
  assert.equal(c.session.sendHit({ ...AL, ac: 9 }), true, 'gone');
  assert.equal(c.session.sendHit({ i: 4, dmg: 0, kind: 'spell', sp: 12, lv: 3, cs: 1 }), true, 'a corpse spell');
  assert.deepEqual([c.sent, c.relay], [[], []]);
});

test('companions: a companion\'s blow on an owned foe still goes to its owner through the relay; with no server running the foes, or out of a dungeon, every blow goes to the relay as before', () => {
  const live = client();
  live.host.welcome(true);
  const owned = { own: 1, to: 'peer', k: 'dungeon:7', i: 2, ...AL };
  live.session.sendHit(owned);
  assert.deepEqual([live.relay, live.sent], [[owned], []], 'an own lane\'s foe is its owner\'s');
  const room = client();
  room.session.sendHit(AL);
  room.session.sendHit({ i: 4, dmg: 0, kind: 'spell', sp: 12, lv: 3, cs: 1 });
  assert.deepEqual([room.relay.length, room.sent], [2, []], 'a room a client hosts: the host lands both');
  const above = client({ mode: 'exterior' });
  above.host.welcome(true);
  above.session.sendHit(AL);
  assert.deepEqual([above.relay, above.sent], [[AL], []]);
});

test('companions: the doors\' reads - a companion\'s blow names its number; a player\'s own blow, a foe\'s blow on a companion and an owned foe\'s blow are none', () => {
  assert.equal(allyBlow(AL), true);
  assert.equal(allyBlow({ ...AL, ac: undefined }), false, 'no number, no companion to find');
  assert.equal(allyBlow({ ...AL, own: 1 }), false);
  assert.equal(allyBlow({ ...AL, xs: 1, i: 0 }), false, 'an encounter counts from 1');
  assert.equal(allyBlow({ i: 3, dmg: 6, kind: 'melee' }), false, 'my own blow');
  assert.equal(allyBlow({ i: 3, dmg: 6, kind: 'melee', fb: 1, sf: 2 }), false, 'a foe\'s blow on a companion');
  assert.equal(corpseSpell({ i: 4, cs: 1 }), true);
  assert.equal(corpseSpell({ i: 4, cs: 1, own: 1 }), false, 'an owned foe\'s body is its owner\'s prefab');
  assert.equal(gsAllyOf(AL, null), null);
  assert.equal(gsAllyOf(AL, companion({ mobileType: undefined })), null);
});

test('companions: the dungeon numbers my companion at its first blow on a room\'s foe, and keeps the number; a foe\'s blow on another\'s companion is as before', () => {
  const state = { _ownSeq: 4, isPuppetFoe: (f) => !!f.puppet, q3: (v) => Math.round(v * 1000) / 1000 };
  const coopHit = mount(`${fnSrc('coopHit')}\nreturn coopHit;`, state);
  const mine = companion();
  const foe = { mobileType: 9 };
  const first = coopHit(foe, 6.4, null, 'melee', mine);
  assert.deepEqual(first, { dmg: 6, kind: 'melee', al: 1, ac: 5 }, 'numbered on the dungeon\'s own count');
  assert.equal(mine._ownSeq, 5);
  assert.equal(coopHit(foe, 2, null, 'melee', mine).ac, 5, 'the same number after');
  const streamed = companion({ _ownSeq: 2 });
  assert.equal(coopHit(foe, 2, null, 'melee', streamed).ac, 2, 'one the own lane numbered keeps its number');
  assert.equal(state._ownSeq, 5);
  const theirs = companion({ companion: 'peer:p:1' });
  assert.deepEqual(coopHit(theirs, 3, null, 'melee', { mobileType: 9, _ownSeq: 11 }), { dmg: 3, kind: 'melee', fb: 1, sf: 11 });
  assert.equal(coopHit(foe, 3, null, 'melee', { mobileType: 9 }), null, 'a plain foe\'s blow is none');
});

test('companions: the dungeon\'s own missile arm asks the server\'s door of a bolt that meets the foe it was cast at, and lands it here only where the door does not take it', () => {
  const arm = find((node) => node.type === 'IfStatement' && D.slice(node.test.start, node.test.end) === 'm.aimFoe && !m.aimFoe.dead');
  assert.ok(arm, 'the arm of a foe\'s spell at another foe');
  const target = { dead: false, entity: { health: 20 } };
  const caster = companion({ entity: { level: 5 } });
  /** One missile of `spell` meeting the foe it was cast at, the door answering `takes`; answers what was asked and landed. */
  const meet = (spell, takes) => {
    const calls = [];
    const missile = { spell, casterFoe: caster, casterLevel: 5, aimFoe: target, pos: [0, 0, 0] };
    const state = {
      missiles: [missile],
      missileHitsFoe: () => true,
      foeSinks: (foe, fromPlayer) => ({ foe, fromPlayer }),
      effectiveLevel: () => 1,
      playerEntity: {},
      playerFeet: [9, 0, 9],
      playerHeight: 1.8,
      magic: { explodeAt: (_pos, blast, level, _feet, by) => calls.push(['blast', blast, level, by.foe]) },
      applySpell: (landed, level, entity, sinks) => calls.push(['landed', landed, level, entity, sinks.fromPlayer]),
      _dled: { spell: (by, foe, asked, level) => calls.push(['asked', asked, level, by.foe, foe]) > 0 && takes },
      showImpactFlash: () => calls.push(['flash']),
      retireMissile: (spent) => (spent.dead = true),
    };
    mount(`for (const m of missiles) { ${D.slice(arm.start, arm.end)} }`, state);
    assert.equal(missile.dead, true, 'the missile is spent');
    return calls;
  };
  const bolt = { index: 31, rangeType: 2 };
  assert.deepEqual(meet(bolt, true), [['asked', bolt, 5, caster, target], ['flash']], 'the server\'s to land');
  assert.deepEqual(meet(bolt, false), [['asked', bolt, 5, caster, target], ['landed', bolt, 5, target.entity, false], ['flash']]);
  const blast = { index: 14, rangeType: 4 };
  assert.deepEqual(meet(blast, true), [['blast', blast, 5, caster], ['flash']], 'a blast asks for each foe it meets, in the cast engine');
});

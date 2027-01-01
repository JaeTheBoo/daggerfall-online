// The client's half of the server's shots. While the game server runs the dungeon's foes, a shot this player looses
// goes up as a `shot` frame and the blow the dungeon's own shaft lands is dropped. A streamed foe's shaft is drawn
// and rolls nothing here, and the server's `harm` lands it once, as a shaft lands. With no game server, nothing
// changes. The dungeon's loose and its door for a served blow are mounted from its source on a stub scope.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as acorn from 'acorn';
import { GS_FOE_OWNER, GS_SHOT_ID_MAX, GS_SHOT_DRAW_MS_MAX, readGsShot, readGsHarm } from '../../src/net/gsWire.js';
import { createGsFoesHost } from '../../src/scenes/gsFoesHost.js';
import { setShotDoor, tellPlayerShot, gsShotOf, carriedShaft } from '../../src/scenes/gsShots.js';
import { playerArrowHitFoe, setShaftMetDoor } from '../../src/combat/arrowFlight.js';
import { setLedHost } from '../../src/systems/ledDoor.js';
import { foeShaftOnPlayer, gsRollsFoe, drawnShaftStops } from '../../src/scenes/foeShaft.js';
import { ARROW_FLIGHT_SPEED, missileHitsFoe } from '../../src/systems/spellcast.js';
import { enemyArrowOrigin } from '../../src/characters/enemy/enemyTargets.js';
import { orbArchiveFor } from '../../src/characters/thunderlockIds.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { ammoCountFor } from '../../src/systems/inventory.js';
import { SKILLS } from '../../src/systems/skills.js';
import { audio } from '../../src/systems/audio.js';
import { hearEnemyAttacks } from '../enemyAttacks.mjs';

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
const srcOf = (node, what) => {
  assert.ok(node, `src has ${what}`);
  return D.slice(node.start, node.end);
};
const fnSrc = (name) => srcOf(find((x) => x.type === 'FunctionDeclaration' && x.id?.name === name), `function ${name}`);
const methodSrc = (name) => srcOf(find((x) => x.type === 'Property' && x.method && x.key?.name === name), `method ${name}`);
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

const LONG_BOW = { templateIndex: 130, material: 0 };
/** A puppet of the stream, or of the player `owner`. */
const puppet = (owner = null) => ({ _ownFrom: owner, dead: false, ai: { feet: [4, 0, 0], yaw: 0 }, entity: { weapon: LONG_BOW } });

/**
 * The dungeon's loose on a stub scope streamed by `from`: the shafts it put in the air. A foe marked `loose` is one
 * this client alone runs, and a weapon marked `offHand` is the one in the off hand of a pair.
 */
function dungeonLoose(from) {
  const playerWeapon = { lastDrawMs: 640, isOffHandItem: (weapon) => weapon?.offHand === true };
  const state = { _foesFrom: from, missiles: [], playerWeapon, playerShotOrigin: (at) => [...at], orbArchiveFor, gsRollsFoe, isRoomFoe: (f) => !f.loose, tellPlayerShot };
  return { fire: mount(`${fnSrc('fireArrow')}\nreturn fireArrow;`, state), missiles: state.missiles };
}

/** The dungeon's door for a served blow on a stub scope, with the real shaft landing and what it rolled, weighed and dealt. */
function dungeonDoor(layout = [puppet()]) {
  const seen = { rolls: 0, weighed: 0, melee: 0, hurt: [] };
  const deps = {
    _weighHit: (f, dmg) => (seen.weighed++, dmg * 2),
    hurtPlayer: (dmg) => seen.hurt.push(dmg),
    say() {},
    minutes: { value: 0 },
  };
  const state = {
    _foesFrom: GS_FOE_OWNER,
    _layoutFoes: layout.length,
    foes: layout,
    _surplus: new Map(),
    _sharedById: new Map(),
    lastPlayerFeet: [0, 0, 0],
    GS_FOE_OWNER,
    playerEntity,
    foeShaftOnPlayer,
    foeDeps: { calculateAttackDamage: () => (seen.rolls++, 9) },
    _shaftDeps: deps,
    resolveFoeMelee: () => seen.melee++,
  };
  const api = mount(`const api = { ${methodSrc('servedFoeBlow')} };\nreturn api;`, state);
  return { servedFoeBlow: api.servedFoeBlow, seen, deps, foeDeps: state.foeDeps };
}

/** The player's health, pack and skill tallies, and the sounds the landing plays, kept and put back after `t`. */
function heard(t) {
  const sounds = { hit: 0, miss: 0 };
  const was = { health: playerEntity.health, maxHealth: playerEntity.maxHealth, items: playerEntity.items, skillUses: playerEntity.skillUses };
  const { playOneShot, play3d } = audio;
  audio.playOneShot = () => sounds.hit++;
  audio.play3d = () => sounds.miss++;
  playerEntity.maxHealth = 100;
  playerEntity.health = 100;
  playerEntity.items = [];
  playerEntity.skillUses = Array.isArray(was.skillUses) ? [...was.skillUses] : was.skillUses;
  t.after(() => {
    Object.assign(playerEntity, was);
    Object.assign(audio, { playOneShot, play3d });
  });
  return sounds;
}
const dodges = () => playerEntity.skillUses?.[SKILLS.Dodging] ?? 0;
const backstabs = () => playerEntity.skillUses?.[SKILLS.Backstabbing] ?? 0;
const arrows = () => ammoCountFor(playerEntity.items, LONG_BOW);

test('gs shots: a shot frame is the shaft\'s point, its unit aim, the draw and the bow, read back by the server as sent', () => {
  const m = { pos: [1.23456, 2, -3], dir: [0, 0, -2], weapon: { templateIndex: 130, material: 2 } };
  const frame = gsShotOf(m, 640.4, 1);
  assert.deepEqual(frame, { t: 'shot', n: 1, o: [1.235, 2, -3], d: [0, 0, -1], dr: 640, w: [130, 2] });
  assert.deepEqual(readGsShot(frame), { n: 1, from: [1.235, 2, -3], dir: [0, 0, -1], drawMs: 640, weapon: [130, 2], summoned: false });
  assert.equal(gsShotOf(m, 0, GS_SHOT_ID_MAX + 1).n, 1, 'the number wraps inside the wire\'s bound');
  assert.equal(gsShotOf(m, 1e9, 2).dr, GS_SHOT_DRAW_MS_MAX, 'and the draw is held to it');
  assert.equal(readGsShot(gsShotOf({ ...m, summoned: true }, 0, 2)).summoned, true, 'a conjured arrow says so');
  const off = gsShotOf(m, 0, 3, true);
  assert.equal(off.oh, 1, 'a shot from a pair\'s off hand says so');
  assert.equal(readGsShot(off).offHand, true);
  assert.equal('oh' in gsShotOf(m, 0, 4), false, 'and the lead hand\'s says nothing');
});

test('gs shots: a technique\'s loose goes up once - a Piercing Shot names its technique, a Volley\'s first shaft carries the fall of them all', () => {
  const bow = { templateIndex: 130, material: 0 };
  const pierce = gsShotOf({ pos: [0, 1.6, 0], dir: [0, 0, -1], weapon: bow, technique: { id: 'pierce', mult: 1.32, pierce: 5, use: {} } }, 0, 1);
  assert.deepEqual(pierce.tc, { i: 'pierce' });
  assert.deepEqual(readGsShot(pierce).technique, { id: 'pierce' }, 'read back by the server as sent');
  const fall = { point: [4.00049, 0, -9], n: 6, turn: 0.3125, conjured: [false, true, false, false, true, false] };
  const shafts = Array.from({ length: 6 }, (_, i) => ({ pos: [4 + i * 0.1, 16, -9], dir: [0, -1, 0], weapon: bow, technique: { id: 'volley', mult: 0.6, pierce: 1, use: {}, fall } }));
  const frame = gsShotOf(shafts[0], 0, 2);
  assert.deepEqual(frame.tc, { i: 'volley', c: [4, 0, -9], n: 6, r: 0.3125, m: 0b10010 }, 'the disc, the count, the turn and the conjured rounds');
  assert.deepEqual(readGsShot(frame).technique, { id: 'volley', centre: [4, 0, -9], shafts: 6, turn: 0.3125, conjured: 0b10010 });
  assert.equal('tc' in gsShotOf({ pos: [0, 1.6, 0], dir: [0, 0, -1], weapon: bow }, 0, 3), false, 'a plain shot carries none');
  assert.deepEqual(shafts.map(carriedShaft), [false, true, true, true, true, true], 'the first goes up, the rest ride it');
  assert.equal(carriedShaft({ technique: { id: 'pierce' } }), false, 'a Piercing Shot is its own loose');
  // Through the host's door: one frame for the whole volley, and every shaft taken.
  const modes = { mode: 'dungeon', setDungeonAuthority() {}, applyDungeonFoes: () => true };
  const sent = [];
  const host = createGsFoesHost(() => ({}), modes, { send: (f) => sent.push(f) > 0, log: () => {} });
  host.welcome(true);
  const again = { ...fall };
  const volley = shafts.map((m) => ({ ...m, technique: { ...m.technique, fall: again } }));
  assert.deepEqual(volley.map((m) => tellPlayerShot(m, 0)), [true, true, true, true, true, true]);
  assert.deepEqual(sent.map((f) => [f.n, f.tc?.n]), [[1, 6]], 'one shot, carrying six shafts');
  host.stop();
});

test('gs shots: while the server runs the foes in a dungeon, a loose goes up as a shot and its shaft\'s blow is dropped; off, nothing changes', () => {
  const modes = { mode: 'dungeon', setDungeonAuthority() {}, applyDungeonFoes: () => true };
  const relay = [];
  const session = { sendHit: (d) => relay.push(d) > 0 };
  const sent = [];
  const host = createGsFoesHost(() => session, modes, { send: (f) => sent.push(f) > 0, log: () => {} });
  host.route(session);
  const m = { pos: [0, 1.5, 0], dir: [1, 0, 0], weapon: { templateIndex: 129, material: 0 } };
  assert.equal(tellPlayerShot(m, 700), false, 'before the welcome, no server takes it');
  host.welcome(true);
  assert.equal(tellPlayerShot(m, 700), true);
  assert.equal(tellPlayerShot(m, 800), true);
  assert.deepEqual(sent.map((f) => [f.t, f.n, f.dr]), [['shot', 1, 700], ['shot', 2, 800]], 'each shot its own number and draw');
  assert.equal(session.sendHit({ i: 3, dmg: 9, kind: 'arrow' }), true, 'the dungeon\'s shaft\'s blow is taken');
  assert.equal(session.sendHit({ i: 3, xs: 1, dmg: 9, kind: 'arrow' }), true, 'on an encounter too');
  assert.equal(session.sendHit({ i: 3, dmg: 9, kind: 'spell' }), true, 'a spell\'s blow is taken too: its cast goes up');
  assert.deepEqual(sent.slice(2), [], 'and no blow went up');
  assert.deepEqual(relay, [], 'nothing to the relay');
  modes.mode = 'exterior';
  assert.equal(tellPlayerShot(m, 700), false, 'out of the dungeon the server takes no shot');
  session.sendHit({ i: 3, dmg: 9, kind: 'arrow' });
  assert.equal(relay.length, 1, 'and the relay has the blow');
  modes.mode = 'dungeon';
  host.stop();
  assert.equal(tellPlayerShot(m, 700), false, 'stopped, none');
  session.sendHit({ i: 3, dmg: 9, kind: 'arrow' });
  assert.equal(relay.length, 2, 'the relay\'s host takes the arrow\'s blow as before');
  assert.equal(sent.length, 2);
});

test('gs shots: the dungeon tells each shot of mine with its draw, and a streamed foe\'s shaft is drawn and rolled nowhere here', (t) => {
  const told = [];
  setShotDoor((m, drawMs, offHand) => told.push([m, drawMs, offHand]) > 0);
  t.after(() => setShotDoor(null));
  const d = dungeonLoose(GS_FOE_OWNER);
  d.fire([0, 1.6, 0], [1, 0, 0], LONG_BOW, true);
  assert.equal(told.length, 1, 'my loose is told once');
  assert.equal(told[0][0], d.missiles[0], 'the shaft the dungeon flies');
  assert.equal(told[0][1], 640, 'with the bow\'s draw');
  assert.equal(told[0][2], false, 'from the lead hand');
  assert.equal(d.missiles[0].visual, undefined, 'my own shaft flies its whole arm, so its blood and sound play here');
  d.fire([4, 1.2, 0], [-1, 0, 0], LONG_BOW, false, puppet());
  assert.equal(d.missiles[1].visual, true, 'a streamed foe\'s shaft is drawn only');
  assert.equal(told.length, 1, 'and is no shot of mine');
  d.fire([4, 1.2, 0], [-1, 0, 0], LONG_BOW, false, puppet('relay0003'));
  assert.equal(d.missiles[2].visual, undefined, 'a foe another player owns still rolls its shaft here');
  d.fire([4, 1.2, 0], [-1, 0, 0], LONG_BOW, false, { ...puppet(), loose: true });
  assert.equal(d.missiles[3].visual, undefined, 'and one this client alone runs, a quest\'s or a loose one');
  d.fire([0, 1.6, 0], [1, 0, 0], { templateIndex: 562, material: 4, offHand: true }, true);
  assert.deepEqual([told.length, told[1][2]], [2, true], 'a shot from a pair\'s off hand is told so');
  for (const from of ['relay0002', null]) {
    const r = dungeonLoose(from);
    r.fire([4, 1.2, 0], [-1, 0, 0], LONG_BOW, false, puppet());
    assert.equal(r.missiles[0].visual, undefined, `${from}: a relay host's foe rolls its shaft here as before`);
  }
});

test('gs shots: a drawn foe\'s shaft leaves its shooter at any frame rate, and stops only on the body it meets after', () => {
  const shooter = { dead: false, ai: { feet: [0, 0, 0], yaw: 0, height: 1.8, radius: 0.45 } };
  const from = enemyArrowOrigin(shooter.ai);
  assert.ok(missileHitsFoe(from, shooter), 'it leaves from inside its shooter\'s reach');
  const feet = [0, 0, 10];
  const aim = [feet[0] - from[0], 0.9 - from[1], feet[2] - from[2]];
  const length = Math.hypot(aim[0], aim[1], aim[2]);
  const dir = aim.map((v) => v / length);
  const between = { dead: false, ai: { feet: [0, 0, 5], height: 1.8, radius: 0.45 } };
  for (const hz of [60, 144, 240]) {
    for (const [foes, on, near, far] of [[[shooter], 'me', 8, 10], [[shooter, between], 'foe between', 3.5, 5]]) {
      const m = { pos: [...from], dir, shooterFoe: shooter };
      for (let frame = 0; frame < hz; frame++) {
        for (let k = 0; k < 3; k++) m.pos[k] += (dir[k] * ARROW_FLIGHT_SPEED) / hz;
        if (drawnShaftStops(m, foes, feet, 1.8)) break;
      }
      assert.ok(m.pos[2] > near && m.pos[2] < far, `${hz} Hz: it stops on the ${on}, at z ${m.pos[2].toFixed(2)}`);
    }
  }
});

test('gs shots: the server\'s harm for a shaft lands once, unweighed, as a shaft lands; the arrow comes where the server says so', (t) => {
  const sounds = heard(t);
  const d = dungeonDoor();
  const before = dodges();
  assert.equal(d.servedFoeBlow(readGsHarm({ t: 'harm', i: 0, dmg: 6, k: 'arrow', ra: 1 })), true);
  assert.deepEqual(d.seen, { rolls: 0, weighed: 0, melee: 0, hurt: [6] }, 'the server\'s number, once: no roll, no weight and no swing here');
  assert.equal(sounds.hit >= 1, true, 'the bow\'s hit sound plays');
  assert.equal(dodges(), before + 1, 'Dodging counts it');
  assert.equal(arrows(), 1, 'and the arrow is mine');
  assert.equal(d.servedFoeBlow(readGsHarm({ t: 'harm', i: 0, dmg: 0, k: 'arrow', ra: 1 })), true);
  assert.deepEqual(d.seen.hurt, [6, 0], 'a shaft that missed my guard deals nothing');
  assert.equal(sounds.miss, 1, 'and rings the miss from the shooter');
  assert.equal(dodges(), before + 2, 'Dodging counts a miss too');
  assert.equal(d.servedFoeBlow(readGsHarm({ t: 'harm', i: 0, dmg: 4, k: 'arrow' })), true);
  assert.equal(arrows(), 2, 'no arrow where the server says none');
  assert.equal(d.servedFoeBlow(readGsHarm({ t: 'harm', i: 0, dmg: 5 })), true);
  assert.equal(d.seen.melee, 1, 'a blow with no kind is a swing\'s');
  assert.deepEqual(d.seen.hurt, [6, 0, 4], 'landed by the swing\'s arm, not the shaft\'s');
});

test('gs shots: with no game server, a foe\'s shaft on me rolls here, is weighed once and leaves its arrow', (t) => {
  heard(t);
  const d = dungeonDoor();
  const shooter = puppet('relay0002');
  const attacks = hearEnemyAttacks(t);
  const before = dodges();
  assert.equal(foeShaftOnPlayer({ shooterFoe: shooter, weapon: LONG_BOW }, d.foeDeps, d.deps), 18);
  assert.deepEqual(d.seen, { rolls: 1, weighed: 1, melee: 0, hurt: [18] }, 'my roll, weighed here once');
  assert.equal(attacks.count, 1, 'told as an attack on me');
  assert.equal(dodges(), before + 1);
  assert.equal(arrows(), 1);
});

test('gs shots: in a cell or a building my shaft that meets a held foe is told to the server and lands nothing here; any other shaft lands as it always did', (t) => {
  const sent = [];
  const modes = { mode: 'exterior', setDungeonAuthority() {} };
  const host = createGsFoesHost(() => ({}), modes, { send: (f) => sent.push(f) > 0, log: () => {} });
  setLedHost({ doorOf: () => ({ held: (f) => f.heldHere === true }) });
  t.after(() => {
    setLedHost(null);
    setShaftMetDoor(null);
    host.stop();
  });
  heard(t);
  host.welcome(true);
  const foeAt = (more = {}) => ({ dead: false, mobileType: 0, ai: { feet: [0, 0, 5], yaw: 0, height: 1.8 }, entity: { health: 30, maxHealth: 30, skills: new Array(40).fill(1), stats: { agility: 10, luck: 10 }, level: 1, career: {}, armorValues: new Array(7).fill(100) }, ...more });
  const shaft = (more = {}) => ({ fromPlayer: true, pos: [0, 1.5, 4.5], dir: [0, 0, 1], weapon: { templateIndex: 130, material: 2, group: 'Weapons' }, ...more });
  const dealt = [];
  const struck = [];
  const weapon = { lastDrawMs: 640, isOffHandItem: () => false, machine: { state: 0 } };
  const opts = { playerEntity, playerWeapon: weapon, playerFeet: [0, 0, 0], dealDamage: (f, d) => dealt.push(d), onAttackFromPlayer: (f, d) => struck.push(d), rolls: () => 0.01 };
  const shots = () => sent.filter((f) => f.t === 'shot');
  // a held foe: the server is told which, with the draw and the bow, and nothing is rolled or dealt here
  const held = foeAt({ heldHere: true, _gs: 12 });
  const backstabsBefore = backstabs();
  assert.equal(playerArrowHitFoe(shaft(), held, opts), 0);
  assert.deepEqual([shots().length, shots()[0].on, shots()[0].dr, shots()[0].w, dealt, struck], [1, 12, 640, [130, 2], [], [0]]);
  assert.equal(backstabs(), backstabsBefore + 1, 'its back was to my feet: Backstabbing counts as the page\'s own roll counts it');
  assert.equal(readGsShot(shots()[0]).on, 12, 'a frame the server reads');
  // each shaft of a Volley that meets a held foe is told by itself: its Volley's number, the Volley's count and
  // conjured bits, and its own place. Nothing is rolled or dealt here
  const fall = { point: [0, 0, 5], n: 3, turn: 0.3, conjured: [false, true, false] };
  const falling = (place, of = fall) => shaft({ technique: { id: 'volley', mult: 0.5, pierce: 1, fall: of, place }, summoned: !!of.conjured[place] });
  assert.equal(playerArrowHitFoe(falling(2), foeAt({ heldHere: true, _gs: 13 }), opts), 0);
  assert.equal(playerArrowHitFoe(falling(1), foeAt({ heldHere: true, _gs: 17 }), opts), 0);
  const [, a, b] = shots();
  assert.deepEqual([a.on, a.tc, b.on, b.tc, b.s], [13, { i: 'volley', v: a.tc.v, k: 2, n: 3, m: 0b010 }, 17, { i: 'volley', v: a.tc.v, k: 1, n: 3, m: 0b010 }, 1]);
  assert.deepEqual(readGsShot(a).technique, { id: 'volley', shafts: 3, conjured: 2, volley: a.tc.v, place: 2 }, 'a frame the server reads');
  assert.ok(a.n !== b.n && a.tc.v >= 1, 'each shaft has its own shot number, for its own verdict');
  playerArrowHitFoe(falling(0, { ...fall }), foeAt({ heldHere: true, _gs: 13 }), opts);
  assert.equal(shots()[3].tc.v, (a.tc.v % GS_SHOT_ID_MAX) + 1, 'the next Volley has the next number');
  assert.deepEqual([dealt, struck], [[], [0, 0, 0, 0]]);
  // a Volley the server flies itself (a dungeon's) still goes up once, with its disc
  assert.deepEqual(gsShotOf(falling(0), 0, 9).tc, { i: 'volley', c: [0, 0, 5], n: 3, r: 0.3, m: 0b010 });
  assert.equal('on' in gsShotOf(falling(0), 0, 9), false);
  const told = shots().length;
  // a foe the server does not hold, and a room that is no cell or building: the page's own law
  playerArrowHitFoe(shaft(), foeAt(), opts);
  playerArrowHitFoe(shaft(), foeAt({ heldHere: true }), opts);
  playerArrowHitFoe(shaft(), foeAt({ _gs: 16 }), opts);
  modes.mode = 'dungeon';
  playerArrowHitFoe(shaft(), foeAt({ heldHere: true, _gs: 14 }), opts);
  assert.equal(shots().length, told, 'none of these went up');
  // a socket that takes no frame, or a server that runs no foes: the page's own law again
  modes.mode = 'exterior';
  host.stop();
  playerArrowHitFoe(shaft(), foeAt({ heldHere: true, _gs: 15 }), opts);
  assert.equal(shots().length, told);
});

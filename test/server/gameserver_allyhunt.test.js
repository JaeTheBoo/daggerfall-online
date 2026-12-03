// A held ally and the foes whose brains the game server runs (game-server/src/allyHunt.js, heldBlows.js): a dungeon's
// layout foe hunts a held ally as it hunts a seat, and the server rolls its blow on the ally's sheet and tells the
// ally's page (`maul` with `fo` and `at`). The ally's own blow at such a foe is its page's word that it came due
// (`swing` with `fo`); the server rolls it and lands it as the asker's. So no page says how hard a summon and a
// dungeon's own foe hit each other.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsSwing, readGsMaul, GS_FOES_MAX, GS_HIT_DMG_MAX } from '../../src/net/gsWire.js';
import { FOE_SEQ_MAX } from '../../src/net/wire.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { FieldBody } from '../../game-server/src/fieldBody.js';
import { seatFrame } from '../../game-server/src/seats.js';
import { LED_SWING_S } from '../../game-server/src/ledFoes.js';
import { heldAllies, allyHunted, allyBlow, ALLY_STRUCK_MS, ALLY_SWITCH_M } from '../../game-server/src/allyHunt.js';
import { mindOnAlly, senseBag } from '../../game-server/src/seatSenses.js';
import { HELD_SHAFT_M } from '../../game-server/src/heldBlows.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const RAT = 0;

/** A seat at `pos` that keeps the frames it is sent. */
function seatAt(pos, account = 'acct-1') {
  const sent = [];
  const shadow = new FieldBody({});
  shadow.push({ frames: [[0.05, 1.5, 0, 1, 0, 0]], pos: [...pos], water: null, free: false, anchor: false, turn: null, fix: 0, jumps: null, phase: null, sheathed: false });
  shadow.step(0);
  return { rid: `rid-${account}`, account, name: account, level: 7, sheet: null, shadow, roomKey: CEMETERY, send: (f) => sent.push(JSON.parse(JSON.stringify(f))), sent };
}
const ask = (n, p, more = {}) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, led: true, ...more });
const by = (p, dx, dz = 0) => [p[0] + dx, p[1], p[2] + dz];
/** The cemetery's foes at level 5, its first foe alone where it stands, a seat 6 m off and the seat's ally 0.8 m
 *  off, on the foe's own floor. */
async function fight() {
  const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), log: () => {} });
  await foes.stand(5);
  const f = foes.foes[0];
  const spot = [...f.ai.feet];
  f.trailN = 0;
  // the other layout foes are gone, so only the first hunts in a step
  for (const o of foes.foes.slice(1)) o.dead = true;
  const seat = seatAt(by(spot, -6));
  const ally = await foes.askStand(seat, ask(1, by(spot, 0, 1), { ally: true }), 1000).stood;
  ally.ai.feet.splice(0, 3, ...by(spot, 0.8));
  return { foes, f, seat, ally, spot };
}
const rollsAre = (t, dmg) => {
  registerFormulaOverride('calculateAttackDamage', () => dmg);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
};
const mauls = (seat) => seat.sent.filter((m) => m.t === 'maul');

test('gs wire: a swing may name a foe of the server’s own by its number as a hit names it, and a maul between it and a held foe names the held one once', () => {
  assert.deepEqual(readGsSwing({ t: 'swing', i: 3, fo: 0 }), { i: 3, fo: 0 });
  assert.deepEqual(readGsSwing({ t: 'swing', i: 3, fo: 12, xs: 1, sh: 1 }), { i: 3, fo: 12, xs: true, shaft: true }, 'a rest’s encounter, by its own number, met by a shaft');
  assert.deepEqual(readGsSwing({ t: 'swing', i: 3, fo: GS_FOES_MAX - 1 }), { i: 3, fo: GS_FOES_MAX - 1 });
  for (const bad of [{ i: 3, fo: -1 }, { i: 3, fo: 1.5 }, { i: 3, fo: GS_FOES_MAX }, { i: 3, fo: 0, xs: 1 }, { i: 3, fo: FOE_SEQ_MAX + 1, xs: 1 }, { i: 3, fo: 2, xs: true }, { i: 0, fo: 2 }, { i: 3, fo: 2, at: 4 }, { i: 3, fo: 2, sh: 2 }, { i: 3, fo: 'x' }])
    assert.equal(readGsSwing({ t: 'swing', ...bad }), null, JSON.stringify(bad));
  assert.deepEqual(readGsMaul({ t: 'maul', i: 3, fo: 0, d: 4 }), { i: 3, fo: 0, xs: false, d: 4, far: false }, 'the held foe struck it');
  assert.deepEqual(readGsMaul({ t: 'maul', fo: 7, xs: 1, at: 3, d: 0, far: 1 }), { at: 3, fo: 7, xs: true, d: 0, far: true }, 'it struck the held foe');
  assert.equal(readGsMaul({ fo: 0, at: 3, d: GS_HIT_DMG_MAX + 9 }).d, GS_HIT_DMG_MAX);
  for (const bad of [{ fo: 0, d: 1 }, { fo: 0, i: 3, at: 4, d: 1 }, { fo: 0, i: 0, d: 1 }, { fo: 0, at: 0, d: 1 }, { fo: -1, i: 3, d: 1 }, { fo: 0, xs: 1, i: 3, d: 1 }, { fo: 0, i: 3 }, { fo: 0, i: 3, d: -1 }, { fo: 0, i: 3, d: NaN }])
    assert.equal(readGsMaul({ t: 'maul', ...bad }), null, JSON.stringify(bad));
});

test('gs ally hunt: a held ally’s blow at a layout foe is the server’s roll, landed as its asker’s, and the foe then hunts the ally; any other swing at such a foe is refused', { skip }, async (t) => {
  rollsAre(t, 4);
  const { foes, f, seat, ally, spot } = await fight();
  const health = f.entity.health;
  const maul = foes.swing(seat, readGsSwing({ t: 'swing', i: ally.i, fo: 0 }), 2000);
  assert.deepEqual(maul, { t: 'maul', i: ally.i, fo: 0, d: 4 });
  assert.deepEqual(mauls(seat), [maul], 'its page is told');
  assert.deepEqual([f.entity.health, f.by, f.allyBy, f.allyByMs], [health - 4, seat, ally, 2000], 'the asker’s blow, and the foe turns on the ally');
  assert.equal(foes.swing(seat, readGsSwing({ t: 'swing', i: ally.i, fo: 0 }), 2000 + LED_SWING_S * 500), null, 'no quicker than a swing');
  assert.equal(foes.swing(seat, readGsSwing({ t: 'swing', i: ally.i, fo: 0 }), 2000 + LED_SWING_S * 1000 + 1)?.d, 4);
  const other = seatAt(spot, 'acct-2');
  assert.equal(foes.swing(other, readGsSwing({ t: 'swing', i: ally.i, fo: 0 }), 9000), null, 'only its asker’s page says its blow came due');
  // a hostile held foe swings at no foe of its own side, and an ally at no held foe through `fo`
  const rat = await foes.askStand(seat, ask(2, by(spot, 0, -1)), 1000).stood;
  assert.deepEqual(heldAllies(foes), [ally], 'a hostile held foe is hunted by no foe of its side');
  assert.equal(foes.swing(seat, readGsSwing({ t: 'swing', i: rat.i, fo: 0 }), 9000), null);
  assert.equal(foes.swing(seat, readGsSwing({ t: 'swing', i: ally.i, fo: rat.i, xs: 1 }), 9000), null, 'a held foe is named by `at`');
  assert.equal(foes.swing(seat, readGsSwing({ t: 'swing', i: ally.i, fo: 1 }), 9000), null, 'a dead foe');
  assert.equal(foes.swing(seat, readGsSwing({ t: 'swing', i: ally.i, fo: 0, sh: 1 }), 9000), null, 'a shaft from a kind with no bow');
  // out of reach: said, and nothing lands
  ally.ai.feet.splice(0, 3, ...by(spot, 12, 12));
  const far = foes.swing(seat, readGsSwing({ t: 'swing', i: ally.i, fo: 0 }), 12_000);
  assert.deepEqual([far.far, far.d, f.entity.health], [1, 0, health - 8]);
  // through the seat's socket: the frame the page sends
  ally.ai.feet.splice(0, 3, ...by(spot, 0.8));
  seat.sent.length = 0;
  foes.nowMs = 20_000;
  seatFrame({ get: () => ({ foes }) }, seat, JSON.stringify({ t: 'swing', i: ally.i, fo: 0 }));
  assert.equal(mauls(seat)[0]?.d, 4, 'read and rolled');
  // a rest's encounter of the server's own is named by its own number with `xs`, and the verdict names it so
  const enc = await foes.askStand(seat, ask(3, by(spot, 0.8, 0.8), { led: false }), 1000).stood;
  assert.ok(enc && enc.enc && !enc.led, 'a rest’s encounter whose brain the server runs');
  enc.ai.feet.splice(0, 3, ...by(spot, 0.8, 0.8));
  const encHealth = enc.entity.health;
  const encMaul = foes.swing(seat, readGsSwing({ t: 'swing', i: ally.i, fo: enc.i, xs: 1 }), 30_000);
  assert.deepEqual(encMaul, { t: 'maul', i: ally.i, fo: enc.i, xs: 1, d: 4 });
  assert.deepEqual([enc.entity.health, enc.allyBy], [encHealth - 4, ally], 'the encounter took the blow, not a layout foe of its number');
  assert.deepEqual(readGsMaul(encMaul), { i: ally.i, fo: enc.i, xs: true, d: 4, far: false }, 'its page finds it among the rest’s');
});

test('gs ally hunt: a layout foe hunts a held ally nearer than the seat, and its blow at the ally is the server’s roll on the ally’s sheet, told to the ally’s page', { skip }, async (t) => {
  rollsAre(t, 3);
  const { foes, f, seat, ally, spot } = await fight();
  assert.deepEqual(heldAllies(foes), [ally], 'the room’s held allies');
  const before = ally.entity.health;
  const players = new Map([[seat.account, seat]]);
  let now = 2000;
  // the ally far off first: the foe hunts the seat, and then turns from it to the ally
  ally.ai.feet.splice(0, 3, ...by(spot, 20));
  foes.step((now += 50), players);
  assert.deepEqual([f.huntAlly, f.target], [null, seat]);
  ally.ai.feet.splice(0, 3, ...by(spot, 0.8));
  foes.step((now += 50), players);
  assert.deepEqual([f.huntAlly === ally, f.target, foes._record(f, now, true).g], [true, null, ''], 'the seat is its target no more, and no page turns its puppet on the seat');
  for (let k = 0; k < 400 && !mauls(seat).length; k++) foes.step((now += 50), players);
  assert.deepEqual([f.huntAlly === ally, f.target, f.scope === ally, f.mindOf === ally], [true, null, true, true], 'it hunts the ally, not the seat, with its memory of the ally');
  const maul = mauls(seat)[0];
  assert.ok(maul, 'its blow came due at the ally');
  assert.deepEqual(readGsMaul(maul), { at: ally.i, fo: 0, xs: false, d: 3, far: false }, 'the page reads it: a blow that reached');
  assert.equal(ally.entity.health, before - 3, 'landed on the server’s copy of the ally');
  assert.ok(!seat.sent.some((m) => m.t === 'harm'), 'no blow at the seat');
  // the ally gone, the foe hunts the seat again
  ally.dead = true;
  foes.step((now += 50), players);
  assert.deepEqual([f.huntAlly, f.target], [null, seat]);
});

test('gs ally hunt: the blow is rolled on the ally’s sheet with the foe’s weapon, lands as nobody’s, and a shaft flies as far as a held foe’s', { skip }, async (t) => {
  const seen = [];
  registerFormulaOverride('calculateAttackDamage', (attacker, target) => {
    seen.push([attacker, target]);
    return 5;
  });
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const { foes, f, seat, ally, spot } = await fight();
  const before = ally.entity.health;
  f.ai._dist = 0.5;
  f.ai.inSight = true;
  // it faces the ally, 0.8 m east of it
  f.ai.yaw = Math.PI / 2;
  const maul = allyBlow(foes, f, ally, 3000, false);
  assert.deepEqual([maul, seen.at(-1)], [{ t: 'maul', fo: 0, at: ally.i, d: 5 }, [f.entity, ally.entity]]);
  assert.deepEqual([ally.entity.health, ally.by ?? null, mauls(seat)], [before - 5, null, [maul]], 'nobody’s blow, told to its asker');
  f.ai.inSight = false;
  assert.deepEqual(allyBlow(foes, f, ally, 3100, false), { t: 'maul', fo: 0, at: ally.i, d: 0, far: 1 }, 'a foe out of reach misses');
  f.ai.inSight = true;
  // a shaft reaches a held foe's band with nothing between
  const sight = [];
  foes.sees = (a, b) => sight.push([a, b]) > 0;
  ally.ai.feet.splice(0, 3, ...by(spot, 0, HELD_SHAFT_M - 2));
  assert.equal(allyBlow(foes, f, ally, 3200, true).d, 5);
  assert.deepEqual(sight.at(-1), [by(f.ai.feet, 0).map((v, k) => (k === 1 ? v + 1 : v)), by(ally.ai.feet, 0).map((v, k) => (k === 1 ? v + 1 : v))], 'chest to chest');
  ally.ai.feet.splice(0, 3, ...by(spot, 0, HELD_SHAFT_M + 2));
  assert.equal(allyBlow(foes, f, ally, 3300, true).far, 1);
  ally.ai.feet.splice(0, 3, ...by(spot, 0, 2));
  foes.sees = () => false;
  assert.equal(allyBlow(foes, f, ally, 3350, true).far, 1, 'a wall between');
  ally.dead = true;
  assert.equal(allyBlow(foes, f, ally, 3400, false), null);
  // a rest's encounter of the server's own is named `xs`
  f.enc = true;
  ally.dead = false;
  assert.equal(allyBlow(foes, f, ally, 3500, false).xs, 1);
});

test('gs ally hunt: which body a foe hunts: the ally that struck it last, a seat that struck it since, the nearest, and a turn only past the switch', () => {
  const at = (x) => ({ ai: { feet: [x, 0, 0] } });
  const a = at(4);
  const b = at(10);
  const seatB = { seat: { name: 's' }, feet: [6, 0, 0] };
  const f = { ai: { feet: [0, 0, 0], isHostile: true }, target: null };
  assert.equal(allyHunted(f, [seatB], [a, b], 1000), a, 'the nearest');
  assert.equal(allyHunted({ ...f, chained: true }, [seatB], [a, b], 1000), null, 'a chained beast hunts no ally');
  assert.equal(allyHunted(f, [{ seat: {}, feet: [3, 0, 0] }], [a, b], 1000), null, 'a seat nearer');
  assert.equal(allyHunted({ ...f, target: seatB.seat }, [{ seat: seatB.seat, feet: [4 + ALLY_SWITCH_M - 0.5, 0, 0] }], [a], 1000), null, 'from a seat only when much nearer');
  assert.equal(allyHunted({ ...f, target: seatB.seat }, [{ seat: seatB.seat, feet: [4 + ALLY_SWITCH_M + 0.5, 0, 0] }], [a], 1000), a);
  assert.equal(allyHunted({ ...f, huntAlly: b }, [{ seat: {}, feet: [10 - ALLY_SWITCH_M + 0.5, 0, 0] }], [a, b], 1000), b, 'the one it hunts holds');
  assert.equal(allyHunted({ ...f, huntAlly: b }, [{ seat: {}, feet: [10 - ALLY_SWITCH_M - 0.5, 0, 0] }], [a, b], 1000), null, 'unless a seat stands much nearer');
  assert.equal(allyHunted({ ...f, huntAlly: at(1) }, [{ seat: {}, feet: [20, 0, 0] }], [b], 1000), b, 'one no longer held is hunted no more');
  // struck
  const far = [{ seat: seatB.seat, feet: [1, 0, 0] }];
  assert.equal(allyHunted({ ...f, allyBy: b, allyByMs: 1000 }, far, [a, b], 1000 + ALLY_STRUCK_MS - 1), b, 'the ally that struck it, whoever is nearer');
  assert.equal(allyHunted({ ...f, allyBy: b, allyByMs: 1000 }, far, [a, b], 1000 + ALLY_STRUCK_MS), null, 'for a while');
  assert.equal(allyHunted({ ...f, allyBy: b, allyByMs: 1000 }, far, [a], 1001), null, 'while it is held');
  assert.equal(allyHunted({ ...f, allyBy: b, allyByMs: 1000, by: seatB.seat, byMs: 1500 }, far, [a, b], 1600), null, 'a seat struck it since');
  assert.equal(allyHunted({ ...f, allyBy: b, allyByMs: 1000, by: seatB.seat, byMs: 1000 }, far, [a, b], 1600), b, 'the same blow: the ally’s, landed as its asker’s');
  assert.equal(allyHunted({ ...f, by: seatB.seat, byMs: 1000 }, [seatB], [a], 1000 + ALLY_STRUCK_MS - 1), null, 'a seat that struck it holds it');
  assert.equal(allyHunted({ ...f, by: seatB.seat, byMs: 1000 }, [seatB], [a], 1000 + ALLY_STRUCK_MS), a);
  assert.equal(allyHunted({ ...f, by: { gone: true }, byMs: 1000 }, [seatB], [a], 1001), a, 'a seat no longer in the room holds nothing');
  assert.equal(allyHunted({ ...f, ai: { ...f.ai, isHostile: false } }, [seatB], [a], 1000), null, 'a calm foe hunts no ally');
});

test('gs ally hunt: the brain’s memory of an ally is its own: one it turns to is undetected, and a seat it turns back to is as it left it', () => {
  const ally = {};
  const seat = { ci: 'ch-1', account: 'acct-1', sheet: { level: 1 }, shadow: { motor: {} } };
  const f = { ai: { detected: true, hasEncounteredPlayer: true, _lastStealthMinute: 9, wouldBeSpawned: true } };
  senseBag({ rolls: Math.random }, f, { seat }, 0, 1);
  f.ai.detected = true;
  mindOnAlly(f, ally);
  assert.deepEqual([f.ai.detected, f.ai.hasEncounteredPlayer, f.ai._lastStealthMinute, f.ai.wouldBeSpawned, f.mindOf], [false, false, -1, false, ally]);
  f.ai.detected = true;
  mindOnAlly(f, ally);
  assert.equal(f.ai.detected, true, 'a second step on the same ally keeps what it sensed');
  senseBag({ rolls: Math.random }, f, { seat }, 0, 2);
  assert.deepEqual([f.ai.detected, f.mindOf], [true, 'ch-1'], 'the seat as it left it');
  f.ai.detected = false;
  mindOnAlly(f, ally);
  assert.equal(f.ai.detected, true, 'and the ally as it left it');
});

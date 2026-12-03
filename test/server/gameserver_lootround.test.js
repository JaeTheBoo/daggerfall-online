// The game server's loot beside its shots and spells: a foe killed by anything the server lands (a seat's shaft, its
// spell, a round of a spell it holds, a path's rider or a blade) leaves the one body the room's loot judges, and an
// arrow lodged in it is a piece of that body, granted as any other piece is.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as acorn from 'acorn';
import { readGsShot } from '../../src/net/gsWire.js';
import { gsGrantValid } from '../../src/net/gsGrantLaw.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { peerHanded } from '../../src/systems/peerWord.js';
import { lootBuiltOf, lifeAddsOf } from '../../src/systems/loot/lifeAdds.js';
import * as RL from '../../src/systems/roomLoot.js';
import { stockSheet } from '../../game-server/src/character.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { skip, roomFoes, seatAt, claimOf, REALM, CEMETERY } from './gsLootSeats.mjs';
import { room, caster, castOf, walled, ROT } from './spellRoom.mjs';

const LONG_BOW = 130;
const ARROWS = 131;

/** A seat on its record that holds a long bow and a quiver, standing at `pos`, its eye 1.6 m up. */
function archer(pos) {
  const seat = seatAt(pos, { ci: REALM.ci });
  const motor = seat.shadow.motor;
  Object.assign(motor, { height: 1.8, crouching: false });
  Object.defineProperty(motor, 'eye', { get: () => [motor.pos[0], motor.pos[1] + 1.6, motor.pos[2]] });
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  const quiver = createWeapon(ARROWS, 0, () => 0.5);
  quiver.stackCount = 20;
  seat.sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true, items: [bow, quiver] });
  seat.sheetFrom = 'record';
  return seat;
}

/** A shot from the seat's eye at `at`, as the client frames it. */
function shotAt(n, seat, at) {
  const o = seat.shadow.motor.eye;
  const d = [at[0] - o[0], at[1] - o[1], at[2] - o[2]];
  const l = Math.hypot(...d);
  return readGsShot({ t: 'shot', n, o, d: d.map((v) => v / l), dr: 1000, w: [LONG_BOW, 0] });
}

/** Every blow the server rolls lands `dmg`. */
function pinnedRoll(t, dmg) {
  registerFormulaOverride('calculateAttackDamage', () => dmg);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
}

/** The room's foe at `index`, alone at `at` in the walled room. */
function alone(foes, index, at) {
  const collider = walled();
  foes.level = { ...foes.level, collider };
  const f = foes.foes[index];
  for (const other of foes.foes) other.dead = other !== f;
  f.ai.collider = collider;
  f.ai.feet.splice(0, 3, ...at);
  f.trailN = 0;
  return f;
}

/** Whether `f` lies dead with its body's container minted, the one the room's loot judges. */
function body(foes, f) {
  assert.ok(f.dead, 'the foe is dead');
  const canon = `corpse:${f.i}`;
  assert.ok(foes.loot.boxes.has(canon), `${canon} is minted`);
  assert.ok(foes.loot.pending.has(canon), 'and its word goes out at the next flush');
  return canon;
}

test('loot round: a shaft that kills a foe lodges in its body, the body says it as a stored piece, and its take is granted', { skip }, async (t) => {
  pinnedRoll(t, 7);
  const grants = [];
  const { foes } = await roomFoes(CEMETERY, { onGrant: (g) => grants.push(g) });
  const f = alone(foes, 0, [0, 0, -6]);
  foes.rolls = () => 0.1;
  f.entity.health = 5;
  const seat = archer([0, 0, 0]);
  assert.ok(foes.shots.loose(seat, shotAt(1, seat, [0, 0.9, -6]), 1000), 'judged and flown');
  for (let k = 0; k < 60 && foes.shots.flights.size; k++) foes.shots.step(0.05, [{ seat, feet: seat.shadow.motor.pos, height: 1.8 }]);
  const canon = body(foes, f);
  const word = foes.loot.word(foes.loot.boxes.get(canon));
  assert.deepEqual(word.si, ['s:0'], 'one stored piece');
  assert.equal(word.s[0].templateIndex, ARROWS, 'the arrow that killed it, lodged after the blow');
  assert.equal(word.s[0].stackCount, 1, 'one arrow, not the stack it joined');

  seat.shadow.motor.pos = [...f.ai.feet];
  const claim = { id: RL.roomClaimId(seat.rid, 'st', 1), sp: 's:0', n: 1, tm: 0 };
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, canon, { q: [claim] })), [[claim.id, 1]], 'the take is granted');
  assert.deepEqual(foes.loot.word(foes.loot.boxes.get(canon)).si, [], 'and the piece leaves the body');
  assert.equal(grants.length, 1, 'one grant');
  const [g] = grants;
  assert.equal(g.p, 's:0', 'named by its stored id');
  assert.equal(g.item.templateIndex, ARROWS);
  assert.equal(g.item.uid, g.uid, 'the piece carries its grant id');
  assert.ok(gsGrantValid(g), 'a record the account service takes');
});

test('loot round: the server reads what reached a body alive by the rule a client host reads it by', () => {
  const src = readFileSync(new URL('../../src/scenes/roomLootHost.js', import.meta.url), 'utf8');
  const ast = acorn.parse(src, { ecmaVersion: 'latest', sourceType: 'module' });
  const fns = {};
  (function walk(n) {
    if (!n || typeof n.type !== 'string') return;
    if (n.type === 'FunctionDeclaration' && ['lootBuiltOf', 'lifeAddsOf'].includes(n.id?.name)) fns[n.id.name] = src.slice(n.start, n.end);
    for (const v of Object.values(n)) if (Array.isArray(v)) v.forEach(walk); else if (v && typeof v.type === 'string') walk(v);
  })(ast);
  assert.deepEqual(Object.keys(fns).sort(), ['lifeAddsOf', 'lootBuiltOf'], 'the client host holds both');
  const host = new Function('peerHanded', `${fns.lootBuiltOf}\n${fns.lifeAddsOf}\nreturn { lootBuiltOf, lifeAddsOf };`)(peerHanded);
  const cases = (made) => {
    const sword = { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 };
    const arrows = { group: 'Weapons', templateIndex: ARROWS, name: 'Arrow', material: 0, value: 1, stackCount: 4 };
    const plain = { entity: { items: [sword, arrows] } };
    plain._lootBuilt = made.lootBuiltOf(plain.entity);
    arrows.stackCount = 6;
    plain.entity.items.push({ ...arrows, templateIndex: LONG_BOW, name: 'Long Bow', stackCount: undefined });
    const replaced = { entity: { items: [sword] } };
    replaced._lootBuilt = made.lootBuiltOf(replaced.entity);
    replaced.entity.items = [sword, arrows];
    return [made.lifeAddsOf(plain), made.lifeAddsOf(replaced), made.lifeAddsOf({ entity: { items: [] }, _lootBuilt: null })];
  };
  const server = cases({ lootBuiltOf, lifeAddsOf });
  assert.equal(server[0].length, 2, 'a stack grown and a piece added');
  assert.deepEqual(server, cases(host), 'one answer from both minters');
});

test('loot round: a foe killed by a spell, a round of a spell it holds, a rider or a blade leaves its body', { skip }, async (t) => {
  const { foes, used, book } = await room([[1.5, 0, 0], [0, 0, 1.5], [-1.5, 0, 0], [0, 0, -1.2]]);
  const [bySpell, byRound, byRider, byBlade] = used;
  foes.rolls = () => 0.99;
  const shock = book.get(8);
  const seat = caster([0, 0, 0], [shock, ROT]);

  bySpell.entity.health = 1;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, shock, bySpell), 1000), { landed: 1 });
  body(foes, bySpell);

  foes.nowMs = 2000;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, ROT, byRound, 2), 2000), { landed: 1 });
  assert.ok(!byRound.dead && foes.spells.held.has(byRound), 'it holds the burn');
  byRound.entity.health = 1;
  foes.nowMs = 2000 + ROUND_MS;
  foes.spells.step(foes.nowMs, 0.05);
  body(foes, byRound);
  assert.equal(byRound.killedBy, seat, 'the round is its caster\'s blow');

  foes.spells._acts(seat, { health: 0, fatigue: 0, magicka: 0, rider: null, riderN: 0 }).hurt(byRider, byRider.entity.health);
  body(foes, byRider);

  pinnedRoll(t, 1e6);
  seat.shadow.motor.pos = [0, 0, 0];
  assert.ok(foes.hit(seat, { i: byBlade.i, kind: 'melee', dmg: 0 }, 9000) > 0, 'the swing reaches');
  body(foes, byBlade);
  assert.equal(new Set(used.map((f) => `corpse:${f.i}`)).size, 4, 'four bodies, one each');
});

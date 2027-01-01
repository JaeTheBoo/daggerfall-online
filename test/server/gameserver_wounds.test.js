// The damage affixes on a blow the server rolled (game-server/src/seatWounds.js, seatPowers.js, seatRolls.js): the wounds
// a seat's hit leaves run in the room and are told to the seat, a shield's block arms its next hit on both ends, and
// Outnumbered counts the room's own foes. A room of the cemetery's foes, and a record that wears the pieces.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { readGsHarm, readGsHit } from '../../src/net/gsWire.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { foesFighting } from '../../src/systems/loot/foesFighting.js';
import { lootBlow } from '../../src/systems/loot/lootPowers.js';
import { inCrowd } from '../../game-server/src/seatPowers.js';
import { asSeat } from '../../game-server/src/seatRolls.js';
import { affix, wearSupport } from '../supportPieces.mjs';
import { caster, room, skip } from './spellRoom.mjs';

/** A seat at the room's middle whose record wears one piece for each affix. */
function wearer(...lines) {
  const seat = caster([0, 0, 0], []);
  Object.assign(seat.sheet, { servedPlayer: true, _online: true, items: [] });
  wearSupport(seat.sheet, ...lines.map((line) => [line]));
  computeEntityMods(seat.sheet);
  return seat;
}
/** Every blow the room rolls lands `damage`, and says what `notes` it is handed. */
function rolls(t, damage, notes = {}) {
  registerFormulaOverride(
    'calculateAttackDamage',
    (_attacker, _target, terms) => (Object.assign(terms.notes, notes), damage),
  );
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
}
/** One foe beside the seat, that resists nothing. */
async function oneFoe() {
  const stood = await room([[1.5, 0, 0]]);
  stood.used[0].entity.career = {};
  return { foes: stood.foes, foe: stood.used[0] };
}
const told = (seat) => seat.sent.filter((frame) => frame.t === 'fu').map((frame) => [frame.i, frame.d, frame.w]);
const swing = (foes, seat, nowMs) => foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 1 }), nowMs);

test(
  'a Venom Strike’s poison runs in the room, comes off the foe as the seat’s blow, and is told by its name',
  { skip },
  async (t) => {
    const { foes, foe } = await oneFoe();
    rolls(t, 40);
    const seat = wearer(affix('venomStrike', 15));
    assert.equal(swing(foes, seat, 1000), 40);
    assert.equal(foe.entity.health, 460, 'the blow alone at first');
    for (let nowMs = 1100; nowMs <= 7200; nowMs += 100) foes.wounds.step(foes, nowMs);
    assert.equal(foe.entity.health, 454);
    assert.deepEqual(told(seat), Array(6).fill([0, 1, 'Venom Strike']));
    assert.equal(foe.by, seat);
  },
);

test('a seat that left takes its wounds with it, and another seat’s run on', { skip }, async (t) => {
  const { foes, foe } = await oneFoe();
  rolls(t, 100);
  const [gone, stays] = [wearer(affix('venomStrike', 12)), wearer(affix('venomStrike', 6))];
  swing(foes, gone, 1000);
  swing(foes, stays, 1000);
  gone.left = true;
  for (let nowMs = 1100; nowMs <= 7200; nowMs += 100) foes.wounds.step(foes, nowMs);
  assert.equal(foe.entity.health, 500 - 200 - 6);
});

test('a shield’s block arms the seat’s next hit on the server, and its page hears of it', { skip }, async (t) => {
  const { foes, foe } = await oneFoe();
  const seat = wearer(affix('shieldCounter', 25));
  const sword = createWeapon(120, 1, () => 0.5);
  const hits = () => asSeat(seat.sheet, () => lootBlow(sword, 100, seat.sheet, foe.entity, null));
  assert.equal(hits(), 100);
  foe.ai.feet.splice(0, 3, 0.2, 0, 0);
  Object.assign(foe.ai, { _dist: 0.2, inSight: true, _blowVerdict: null });
  rolls(t, 3, { shieldBlocked: true });
  const harm = foes.blow(foe, seat, 1000);
  assert.equal(harm.bl, 1);
  assert.equal(readGsHarm(harm)?.blocked, true);
  assert.equal(readGsHarm({ ...harm, bl: undefined })?.blocked, undefined);
  assert.equal(hits(), 125);
  swing(foes, seat, 1500);
  assert.equal(hits(), 100, 'spent by the hit that landed');
});

test('Outnumbered counts the room’s foes that hunt the seat near by, and a page’s led ones', { skip }, async () => {
  const { foes, used } = await room([
    [1, 0, 0],
    [2, 0, 0],
    [2, 0, 1],
    [2, 0, 15],
  ]);
  const [seat, mate] = [wearer(), wearer()];
  used.forEach((foe) => ((foe.ai.isHostile = true), (foe.target = seat)));
  const count = () => inCrowd(foes, seat, () => foesFighting(8));
  assert.equal(count(), 3);
  used[0].target = mate;
  assert.equal(count(), 2);
  used[0].led = true;
  assert.equal(count(), 3);
  assert.equal(foesFighting(8), 0, 'and the count before it is back');
});

// A seat's powers on a shaft the server flew (game-server/src/shots.js, seatPowers.js): Chain Lightning off a shaft
// of the seat's that struck a foe, and the thorns it wears paid back on a foe's shaft that struck it. These pins fly
// real shafts in a dungeon's room on a floor and a wall.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { readGsShot } from '../../src/net/gsWire.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { equipItem } from '../../src/systems/equip.js';
import { stockSheet } from '../../game-server/src/character.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const ARROWS = 131;
const TICK_S = 0.05;
const lcg = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);

/** A floor 40 m square at y 0 and a wall across x = 3. */
function walled() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const back = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room: CEMETERY, buckets: [{ key: 'floor', tris: floor }, { key: 'wall', tris: [...wall, ...back] }] });
}
/** A seat on its record at the room's middle, its eye 1.6 m up, carrying and wearing `kit`. */
function recordSeat(kit) {
  const motor = { pos: [0, 0, 0], height: 1.8, crouching: false, get eye() { return [this.pos[0], this.pos[1] + 1.6, this.pos[2]]; } };
  const sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true, items: [] });
  const sent = [];
  for (const it of kit) {
    sheet.items.push(it);
    if (it.group !== 'Weapons' || it.templateIndex !== ARROWS) equipItem(sheet, it);
  }
  return { rid: 'seat0001', name: 'seat0001', sheet, sheetFrom: 'record', shadow: { anchored: true, motor }, sent, send: (f) => sent.push(f) };
}
const bodiesOf = (seats) => seats.map((seat) => ({ seat, feet: seat.shadow.motor.pos, height: seat.shadow.motor.height }));
function fly(foes, seats) {
  for (let k = 0; k < 60 && foes.shots.flights.size; k++) foes.shots.step(TICK_S, bodiesOf(seats));
}
/** The room's first foes, one at each of `places`, the rest out of the fight, at 500 health. */
async function standing(places) {
  const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls: lcg(3) });
  await foes.stand(5);
  foes.level = { ...foes.level, collider: walled() };
  foes.foes.forEach((f, k) => {
    f.dead = k >= places.length;
    if (f.dead) return;
    f.ai.feet.splice(0, 3, ...places[k]);
    f.ai.yaw = 0;
    f.trailN = 0;
    f.entity.maxHealth = f.entity.health = 500;
  });
  return { foes, used: foes.foes.slice(0, places.length) };
}
function rolls(t, n) {
  registerFormulaOverride('calculateAttackDamage', () => n);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
}
function stormcaller() {
  const rec = LR.legendaryById('stormcaller');
  return Object.assign(LR.applyRarity(createWeapon(rec.templates[0], 3, () => 0.5), 'legendary', lcg(1), [rec]), { isIdentified: true });
}
const quiver = () => Object.assign(createWeapon(ARROWS, 0, () => 0.5), { stackCount: 20 });

test('shot powers: Chain Lightning arcs off a shaft the server flew to the foe beside the struck one, told to the seat by its name', { skip }, async (t) => {
  const { foes, used: [f, g] } = await standing([[0, 0, -6], [-2, 0, -7]]);
  rolls(t, 20);
  const bow = stormcaller();
  const seat = recordSeat([bow, quiver()]);
  const o = seat.shadow.motor.eye;
  const d = [0 - o[0], 0.9 - o[1], -6 - o[2]];
  const l = Math.hypot(...d);
  assert.ok(foes.shots.loose(seat, readGsShot({ t: 'shot', n: 1, o, d: d.map((v) => v / l), dr: 1000, w: [bow.templateIndex, bow.material] }), 1000), 'judged and flown');
  fly(foes, [seat]);
  assert.ok(f.entity.health < 500, `the shaft struck: ${f.entity.health}`);
  assert.ok(g.entity.health < 500, `the arc struck the foe beside it: ${g.entity.health}`);
  assert.equal(g.by, seat, 'the arc is the seat\'s blow');
  assert.deepEqual(seat.sent.filter((m) => m.t === 'fu').map((m) => [m.i, m.w]), [[g.i, 'Chain Lightning']]);
});

test('shot powers: a foe\'s shaft the server flew into a seat in thorned plate pays the thorns back, never its last point', { skip }, async (t) => {
  const { foes, used: [f] } = await standing([[0, 0, -8]]);
  rolls(t, 6);
  const plate = (tpl) => Object.assign(mintCondition({ group: 'Armor', templateIndex: tpl, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { rarity: 'rare', affixes: [{ id: 'thorns', value: 4 }], isIdentified: true });
  const seat = recordSeat([plate(102)]);
  assert.ok(foes.shots.foeLoose(f, { seat }, 1000));
  fly(foes, [seat]);
  assert.ok(seat.sent.some((m) => m.t === 'harm' && m.dmg > 0 && m.w), 'the shaft took the seat\'s health');
  assert.equal(f.entity.health, 498, 'its thorns back: 25% of the shaft\'s 6, rounded');
  assert.equal(f.by, seat);
  f.entity.health = 2;
  foes.shots.foeLoose(f, { seat }, 5000);
  fly(foes, [seat]);
  assert.equal(f.entity.health, 1, 'never the kill');
});

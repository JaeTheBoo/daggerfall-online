// The Burning Court's leftovers (src/world/gate/gateArena.js isGateArena, GATE_BLOCK_SIDE) against the Rust
// (crates/dfo-rulesi gate_court).
import { isGateArena, GATE_BLOCK_SIDE, gateArenaLocation } from '../../../src/world/gate/gateArena.js';
import { rulesiCases } from './cases.mjs';

const { add, write } = rulesiCases();
const court = (gate, id = 0x7ffff000) => ({ gate, dungeon: { recordElement: { header: { locationId: id } } } });
let made = null;
try { made = JSON.parse(JSON.stringify(gateArenaLocation({ day: 20123 }))); } catch { made = null; }
for (const loc of [court(5), court(0), court(-3), court(2.5), court('5'), court(null), court(5, 9), court(2 ** 53), court(2 ** 53 - 1), {}, null, made].filter((l) => l !== undefined))
  add('isGateArena', [loc], isGateArena(loc));
add('side', [], GATE_BLOCK_SIDE);
console.log(`f_gate: ${write('f_gate.json')} cases`);

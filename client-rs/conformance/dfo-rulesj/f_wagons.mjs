// The wagons' rules beside their geometry against the Rust (crates/dfo-rulesj wagon_models): src/world/wagonModels.js
// cargoFor, seatsFor, doorFor, driverSeatFor, traceRootsOf, teamSidesOf, rigLengthOf, rigGrowOf, pitchedPoint and their
// constants.
import * as M from '../../../src/world/wagonModels.js';
import { rulesjCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesjCases();
const rng = mulberry32(97);
const KINDS = ['cart', 'openWagon', 'caravan', 'nope'];

add('consts', [], { lift: M.LIFT, pitch: M.CART_REST_PITCH_DEG, team: M.TEAM, hands: M.DRIVER_HANDS_TOP, shell: M.SHELL_CLEAR_M, read: M.RIG_READ_M, measured: M.MEASURED });
for (const k of KINDS) {
  add('teamSides', [k], M.teamSidesOf(k));
  add('driverSeat', [k], M.driverSeatFor(k));
  add('traceRoots', [k], M.traceRootsOf(k));
  add('seats', [k], M.seatsFor(k));
  add('door', [k], M.doorFor(k));
  if (k !== 'nope') add('cargo', [k], M.cargoFor(k));
  for (const hitch of [null, 0, -2, NaN, 2.5, 9, Infinity]) {
    add('rigLength', [k, hitch], M.rigLengthOf(k, hitch));
    for (const g of [0.5, 1, 1.0001, 2, 10, 37.5]) add('rigGrow', [g, k, hitch], M.rigGrowOf(g, k, hitch));
  }
}
for (let i = 0; i < 20; i++) {
  const axle = [0, rng() * 2 - 1, rng() * 2 - 1], p = [rng() * 4 - 2, rng() * 4 - 2, rng() * 8 - 2];
  const pitch = i % 5 === 0 ? 0 : rng() * 40 - 20;
  add('pitched', [axle, p, pitch], M.pitchedPoint({ axlePivot: axle }, p, pitch));
}
console.log(`dfo-rulesj f_wagons: ${write('f_wagons.json')} cases`);

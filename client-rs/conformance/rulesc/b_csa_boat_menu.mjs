// A boat's one menu (systems/comeSailAway/csaBoatMenu.js) against the Rust port.
import * as M from '../../../src/systems/comeSailAway/csaBoatMenu.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();

// A made boat: nodes { name, pos, children }; a node's model is its name's number after '#'.
const node = (name, pos, children = []) => ({ name, pos, children });
const TREE = node('root', [0, 0, 0], [
  node('hull#5', [0, 0, 0], [node('wheel#1', [0, 2, -3]), node('wheel2#1', [0, 2, 3]), node('plank#2', [2, 0, 0])]),
  node('hold#3', [0, -1, 1], [node('door#7', [1, 1, 1]), node('door#7', [-1, 1, -1]), node('x', [9, 9, 9])]),
  node('status#4', [0, 3, 0]),
  node(null, [0, 0, 0]),
]);
const modelOf = (name) => (typeof name === 'string' && name.includes('#') ? Number(name.split('#')[1]) : null);
const MODELS = { drive: 1, board: 2, cargo: 3, status: 4, position: 4, door: 7, variant: 9 };
const flat = [];
(function walk(n) { flat.push(n); n.children.forEach(walk); })(TREE);
const idOf = (n) => flat.indexOf(n);
const trig = M.boatTriggers(TREE, modelOf, MODELS);
add('boatTriggers', [], [...trig].map(([k, v]) => [k, v.map(idOf)]));
add('boatTriggers', [true], [...M.boatTriggers(null, modelOf, MODELS)]);

const STATES = [];
const B = ['drive', 'board', 'cargo', 'door', 'variant', 'status', 'position'];
for (let k = 0; k < 64; k++) {
  const bit = (i) => ((k * 2654435761) >>> i) & 1;
  STATES.push({
    boxes: B.filter((_, i) => (k + i) % 3 !== 0 || k % 5 === 0),
    sailingThis: !!bit(1), aboard: !!bit(2), cabin: !!bit(3), cabinWhy: bit(4) ? 'locked' : (bit(5) ? '' : null),
    packable: !!bit(6), passengers: bit(7) ? 2 : 0, noDeed: !!bit(8), tooHeavy: !!bit(9), variants: !!bit(10),
    sailing: !!bit(11), naval: !!bit(12), crewed: !!bit(13), companions: bit(14) ? false : (bit(15) ? true : null),
  });
}
const shown = (r) => ({ ...r });
STATES.forEach((s, si) => {
  const rows = M.boatMenuRows({ ...s, boxes: new Set(s.boxes) });
  add('boatMenuRows', [s, si], rows.map(shown));
  for (const box of [null, 'drive', 'door', 'cargo', 'variant', 'nothing'])
    for (const mode of [null, 'steal', 'grab']) add('boatMenuStart', [si, box, mode], M.boatMenuStart(box, rows, mode));
  for (const verb of ['helm', 'board', 'cargo', 'pack', 'variant', 'status', 'position', 'door', 'cabin', 'crew', 'nope'])
    for (const [distance, aimed] of [[1, null], [1, 5], [1, 7], [9, null], [NaN, null]]) {
      const said = [];
      const act = [];
      const r = M.pressBoatVerb({
        distance, reach: 3, rows, verb, boxes: trig, at: [0.5, 1, 0.8], posOf: (n) => n.pos, aimed: aimed == null ? null : flat[aimed],
        mode: 'grab', models: MODELS, hit: { x: 1 }, say: (l) => said.push(l), activate: (model, hit, mode) => act.push([model, idOf(hit.node), hit.distance, mode]),
      });
      add('pressBoatVerb', [si, verb, distance, aimed], [r, said, act]);
    }
});
for (const w of Object.values(M.BOAT_MENU_WHY).concat(['other', null])) add('boatMenuRefusal', [w], M.boatMenuRefusal(w));
console.log('b_csa_boat_menu', write('b_csa_boat_menu.json'));

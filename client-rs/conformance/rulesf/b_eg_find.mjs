// egFind.js's find and weirKey.js's faces against the Rust (crates/dfo-rulesf systems::elite_gates::eg_find): the real
// registerEgFind over made doors (the service's answers scripted, the visit moved mid-ask), and the real face ledger.
import { registerEgFind, egFindPlace, EG_FIND_HANDLER } from '../../../src/systems/eliteGates/egFind.js';
import { setWeirKeyFacesHere, throwWeirKeyFace, weirKeysLying, _resetWeirKeyFacesForTests, isWeirKey } from '../../../src/systems/eliteGates/weirKey.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
add('handler', [], EG_FIND_HANDLER);
for (const [mode, loc] of [['dungeon', null], ['dungeon', { x: 1 }], ['world', { x: 1 }], [null, null]])
  add('place', [mode, !!loc], egFindPlace(mode, loc ? { dungeonLocation: loc, dungeonCtx: 'ctx' } : {}) !== null);

// the find
{
  let place = { tier: 'elite', visit: 1 };
  let online = true;
  const log = [];
  const script = [];
  const reg = registerEgFind({
    ask: async (tier) => {
      const s = script.shift();
      log.push(['ask', tier]);
      if (s?.move !== undefined) place = s.move;
      if (s?.throw) throw new Error('x');
      return s?.a;
    },
    placeNow: () => place,
    selfId: () => 'me',
    online: () => online,
    say: (line) => log.push(['say', line]),
    throwKey: (entity, keys) => log.push(['throw', entity?.id ?? null, keys]),
  });
  const ents = Array.from({ length: 8 }, (_, i) => ({ id: i, eliteFoe: i !== 5, items: [] }));
  const steps = [
    ['death', 0, null, { a: { ok: true, data: { found: true, keys: 3 } } }],
    ['death', 0, null, { a: { ok: true, data: { found: true, keys: 3 } } }],
    ['death', 1, 'other', { a: { ok: true, data: { found: true, keys: 3 } } }],
    ['death', 1, 'me', { a: { ok: true, data: { found: false, keys: 3 } } }],
    ['struck', 2, true, { a: { ok: true, data: { found: true, keys: 4 } } }],
    ['struck', 3, false, { a: { ok: true, data: { found: true, keys: 5 } }, move: { tier: 'elite', visit: 2 } }],
    ['death', 4, null, { throw: true }],
    ['death', 5, null, { a: { ok: true, data: { found: true, keys: 1 } } }],
    ['offline'],
    ['death', 6, null, { a: { ok: true, data: { found: true, keys: 1 } } }],
    ['online'],
    ['place', { tier: null, visit: 3 }],
    ['death', 6, null, { a: { ok: true, data: { found: true, keys: 1 } } }],
    ['place', { tier: 'super', visit: 3 }],
    ['death', 6, null, { a: { ok: 0, data: { found: true, keys: 1 } } }],
    ['death', 7, null, { a: { ok: true, data: { found: true, keys: 2.5 } } }],
  ];
  const out = [];
  for (const s of steps) {
    log.length = 0;
    let got = null;
    if (s[0] === 'offline') online = false;
    else if (s[0] === 'online') online = true;
    else if (s[0] === 'place') place = s[1];
    else {
      script.push(s[3]);
      got = await (s[0] === 'death' ? reg.death(ents[s[1]], s[2]) : reg.struck(ents[s[1]], s[2]));
      script.length = 0;
    }
    out.push([got, [...log]]);
  }
  add('find', [steps, ents.map((e) => e.eliteFoe), ['elite', 1]], out);
  reg.dispose();
}

// the faces
{
  _resetWeirKeyFacesForTests();
  const rnd = mulberry32(3);
  const bodies = Array.from({ length: 5 }, () => [{ junk: 1 }]);
  let here = 1;
  setWeirKeyFacesHere(() => here);
  const steps = [];
  const out = [];
  for (let i = 0; i < 160; i++) {
    const r = rnd();
    let s;
    if (r < 0.1) s = ['here', [1, 2, null, 3][Math.floor(rnd() * 4)]];
    else if (r < 0.5) s = ['throw', Math.floor(rnd() * 5)];
    else if (r < 0.7) s = ['loot', Math.floor(rnd() * 5)];
    else s = ['count'];
    steps.push(s);
    let got = null;
    if (s[0] === 'here') here = s[1];
    else if (s[0] === 'throw') throwWeirKeyFace(bodies[s[1]]);
    else if (s[0] === 'loot') {
      const k = bodies[s[1]].findIndex(isWeirKey);
      if (k >= 0) bodies[s[1]].splice(k, 1);
    } else got = weirKeysLying();
    out.push([got, bodies.map((b) => b.filter(isWeirKey).length)]);
  }
  add('faces', [steps], out);
  setWeirKeyFacesHere(null);
}
console.log(`b_eg_find: ${write('b_eg_find.json')} cases`);

// serviceActs.js against crates/dfo-rulesd systems::service_acts: the standing off the save, a coven's prince of the
// day, the summoner's way at a seat, the tavern a seat names, the rooms still held.
import { factionStanding, covenDraw, summonWay } from '../../../src/systems/serviceActs.js';
import { readFileSync } from 'node:fs';
import { rulesdCases } from './cases.mjs';

// tavernSeat and liveRooms are the module's own: lifted from its text, so the cases are the JS's
const src = readFileSync(new URL('../../../src/systems/serviceActs.js', import.meta.url), 'utf8');
const lift = (start, end) => src.slice(src.indexOf(start), src.indexOf(end));
const own = new Function(`const LAYOUT_TAG = 0x1000000;
${lift('const record =', '/** The words the summoner')}
${lift('function tavernSeat', '/** The character')}
${lift('function liveRooms', '/**\n * Whether a knight')}
return { tavernSeat, liveRooms };`)();

const c = rulesdCases();
const ents = [
  {},
  { savedFactionRep: { ids: [1, 7, 419], rep: [10, -5, 'x'], flags: [0, 64] } },
  { factionRep: { ids: [7], rep: [33], flags: [3] } },
  { savedFactionRep: null, factionRep: { ids: [7], rep: [null], flags: ['2'] } },
];
for (const e of ents) for (const id of [1, 7, 419, 2]) { const s = factionStanding(e, id); c.add('factionStanding', [e, id], [s.rep, s.flags]); }
for (const id of ['abc', '', null, 12345])
  for (const day of [1, 45, 200, 365])
    for (const st of [{}, { daedraSummonDay: day, daedraSummonIndex: 4 }, { daedraSummonDay: day - 1, daedraSummonIndex: 4 }, { daedraSummonDay: day, daedraSummonIndex: 0 }]) {
      const e = { characterId: id ?? undefined, ...st };
      const s = covenDraw(e, day);
      c.add('covenDraw', [id, day, st.daedraSummonDay ?? null, st.daedraSummonIndex ?? null], [s.daedraSummonDay ?? null, s.daedraSummonIndex ?? null]);
    }
const places = [
  null,
  { kind: 'dungeon' }, { kind: 'dungeon', locationType: 13 }, { kind: 'dungeon', locationType: 5 },
  { kind: 'exterior' }, { kind: 'interior' }, { kind: 'interior', building: { type: 14 } }, { kind: 'interior', building: { type: 11, factionId: 40 } },
  { kind: 'interior', building: { type: 11, factionId: 41 } }, { kind: 'interior', building: { type: 15 } },
];
for (const t of [419, 40, 0]) for (const p of places) c.add('summonWay', [t, p], summonWay({ t }, p));
for (const room of ['interior:m12.34', 'interior:m4294967295.16777216', 'interior:m1.0x', 'interior:m.5', 'exterior:m1.2', 'interior:m7.33554437:z', '', 'interior:m1.'])
  c.add('tavernSeat', [room], own.tavernSeat({ room }));
const rooms = [{ expiryMinutes: 100, heldEnd: 50 }, { expiryMinutes: 100 }, { expiryMinutes: '200', heldEnd: 10 }, { expiryMinutes: 20 }, [1], null, { expiryMinutes: 300, heldEnd: -1 }, { expiryMinutes: 300, heldEnd: 1.5 }];
for (const [held, ownM] of [[0, 0], [20, 50], [60, 150], [5, 500]]) c.add('liveRooms', [rooms, held, ownM], own.liveRooms(rooms, held, ownM));
c.add('liveRooms', ['x', 0, 0], own.liveRooms('x', 0, 0));
console.log(`sys_service_acts: ${c.write('sys_service_acts.json')} cases`);

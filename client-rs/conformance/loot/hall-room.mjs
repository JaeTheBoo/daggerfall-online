// The Elite hall's rooms (crates/dfo-loot left::eg_hall::room): every archetype drawn off seededRolls (draws counted),
// built for every pair of its sockets, turned to every heading, boxed and said as a hero record.
import { egRoomDraw, egRoomPairs, egRoomBuild, egRoomTurned, egRoomHero, egTurnFor, EG_ROOM_KINDS } from '../../../src/net/eliteGates/egRoomLaw.js';
import { seededRolls } from '../../../src/systems/seededRolls.js';
import { lootCases } from './cases.mjs';

const out = lootCases();
const kits = ['caverns', 'ossuary', 'gloam', 'forge', 'mist'];
for (const k of EG_ROOM_KINDS) {
  for (let s = 0; s < 40; s++) {
    const name = `room ${k} ${s}`, r0 = seededRolls(name);
    let n = 0;
    const r = () => { n++; return r0(); };
    const p = egRoomDraw(k, r);
    out.add('egRoomDraw', [name, k], { p, n });
    const band = s % 4, kit = kits[s % kits.length];
    egRoomPairs(k).forEach(([i, o], q) => {
      const h = (s + q) % 4;
      const R1 = egRoomBuild(k, p, [i, o], band, kit);
      const t = egTurnFor(R1.sockets[i].yaw, h);
      const R = egRoomTurned(R1, i, t);
      out.add('room', [k, p, i, o, band, kit, h], {
        hero: egRoomHero(R, o, [], `room:${k}`),
        nodes: R.way.nodes, links: R.way.links, climbs: R.climbs, wells: R.wells, walls: R.walls.length,
        socks: R.sockets.map((q) => [q.n, q.ni, q.yaw]),
      });
    });
  }
}
console.log(`loot hall-room: ${out.write('hall-room.json')} cases`);

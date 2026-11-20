// The Elite hall's fragment plans (crates/dfo-loot left::eg_hall::frag): egFragPassage, egFragShaft, egSetPiece,
// egFragChamber and egSetPieceOf, each driven by seededRolls(case name) with its draw count recorded.
import { egFragPassage, egFragShaft, egSetPiece, egFragChamber, egSetPieceOf, EG_FRAGS, EG_SET_PIECES } from '../../../src/net/eliteGates/egFragLaw.js';
import { seededRolls } from '../../../src/systems/seededRolls.js';
import { lootCases } from './cases.mjs';

const out = lootCases();
const counted = (name) => {
  const r = seededRolls(name);
  const f = () => { f.n++; return r(); };
  f.n = 0;
  return f;
};
const kits = [...Object.keys(EG_FRAGS), 'nokit'];
const laws = [undefined, 4, 5, 7, 8, 9, 10];
for (let s = 0; s < 24; s++) {
  for (const kit of kits) {
    for (const law of laws) {
      const deep = s % 4;
      let name = `passage ${kit} ${s} ${deep} ${law}`, r = counted(name);
      out.add('egFragPassage', [name, kit, deep, law ?? null], { plan: egFragPassage(kit, r, { c: 1 + (s % 20), deep, law }), n: r.n });
      const R = [1200, 1400, 1600, 2200, 2600][s % 5];
      name = `chamber ${kit} ${s} ${R} ${law}`; r = counted(name);
      out.add('egFragChamber', [name, kit, R, law ?? null], { plan: egFragChamber(kit, r, R, { law }), n: r.n });
    }
    const name = `shaft ${kit} ${s}`, r = counted(name);
    out.add('egFragShaft', [name, kit], { plan: egFragShaft(kit, r), n: r.n });
  }
  for (const kind of [...EG_SET_PIECES, 'other']) for (const law of laws) for (const short of [false, true]) {
    const name = `set ${kind} ${s} ${law} ${short}`, r = counted(name);
    out.add('egSetPiece', [name, kind, short, law ?? null], { plan: egSetPiece(kind, r, { short, law }), n: r.n });
  }
}
for (let c = 1; c <= 20; c++) for (const kind of ['span', 'brink', 'deepway', 'yard']) for (let b = 0; b < 4; b++) for (const t of [0, 3, 4, 5]) out.add('egSetPieceOf', [c, kind, b, t], egSetPieceOf(c, kind, b, t) ?? null);
console.log(`loot hall-frag: ${out.write('hall-frag.json')} cases`);

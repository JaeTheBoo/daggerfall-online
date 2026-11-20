// src/characters/staticNpc.js: the identity a standing person derives from position and faction, the race tables,
// the exterior gender rule, the child test and the name (the seeded draw recorded beside it, as the Rust port takes
// the draw from the name banks' owner). tests/staticnpc.rs replays them.
import * as N from '../../../src/characters/staticNpc.js';
import { srand } from '../../../src/formats/dfRandom.js';
import { personName } from '../../../src/characters/personNames.js';
import { part, rng } from './enc.mjs';

const P = part('staticnpc');
const R = rng(111);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo));
const FACTIONS = { 1: { race: 3, type: 4, name: 'Lord Kain' }, 2: { race: 7, type: 2, name: 'Order' }, 3: { race: -1, type: 4, name: 'Lady X' },
  4: { race: 17, type: 3, name: 'Orcs' }, 514: { race: 0, type: 1, name: 'Children' } };
const getFaction = (id) => FACTIONS[id] ?? null;
P.put('factions', [], FACTIONS);
for (let r = -2; r < 22; r++) P.put('race', [r], { fromFaction: N.raceFromFactionRace(r), toFaction: N.factionRaceFromRace(r) });
for (let i = 0; i < 1500; i++) {
  const pn = { rawX: int(-40000, 40000), rawY: int(-3000, 3000), rawZ: int(-40000, 40000), flags: int(0, 256),
    factionID: pick([0, 0, 1, 2, 3, 4, 514, 99]), textureArchive: pick([181, 182, 184, 186, 197, 334, 346, 357, 175]),
    textureRecord: int(0, 60), position: int(-(2 ** 31), 2 ** 31) };
  const mapId = int(0, 1e6), locationIndex = int(0, 5000), buildingKey = int(-(2 ** 31), 2 ** 31), regionRace = int(1, 9);
  const ctx = pick([0, 1, 2]), useF = R() < 0.8;
  const d = N.staticNpcData(pn, { mapId, locationIndex, buildingKey, getFaction: useF ? getFaction : null, raceOfCurrentRegion: () => regionRace, context: ctx });
  const bank = pick([null, 0, 3, 7]);
  if (R() < 0.1) d.personName = 'Set Name';
  srand(d.nameSeed);
  const drawn = personName(bank ?? 0, d.gender);
  const name = N.staticNpcName(d, { getFaction: useF ? getFaction : null, nameBank: bank });
  P.put('data', [pn, mapId, locationIndex, buildingKey, useF, regionRace, ctx, bank, d.personName ?? null], { d, drawn, name, child: N.isChildNPCData(d) });
}
for (let i = 0; i < 300; i++) {
  const hash = int(-(2 ** 31), 2 ** 31), gender = pick([0, 1]), f = pick([0, 1, 2, 3, 4]), seed = pick([-1, int(0, 1e6)]), rr = int(1, 9);
  P.put('layout', [hash, gender, f, seed, rr], N.layoutNpcData({ hash, gender, factionID: f, nameSeed: seed, getFaction, raceOfCurrentRegion: () => rr }));
  const flags = int(0, 256), g = pick([null, '0', '1', '2', '?2', '', 'x']);
  P.put('extFlags', [flags, g], N.exteriorNpcFlags(flags, g === null ? null : { gender: g }));
}
console.log(`actors/staticnpc: ${P.done()} cases`);

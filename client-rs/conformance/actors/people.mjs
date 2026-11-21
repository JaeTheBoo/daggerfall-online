// src/characters/exteriorNpcs.js and interiorPeople.js: the street people, the building's people and whether they
// stand. isShop and isBuildingOpen are recorded beside each case (the Rust port takes them as the caller's answers).
// tests/people.rs replays them.
import * as E from '../../../src/characters/exteriorNpcs.js';
import * as I from '../../../src/characters/interiorPeople.js';
import { isShop } from '../../../src/systems/shopStock.js';
import { isBuildingOpen } from '../../../src/systems/buildingLocks.js';
import { part, rng } from './enc.mjs';

const P = part('people');
const R = rng(131);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo));
const flats = Array.from({ length: 200 }, () => {
  const f = { x: R() * 100, y: R() * 5, z: R() * 100, archive: pick([182, 184, 334, 210]), record: int(0, 40),
    flags: R() < 0.2 ? undefined : int(0, 256), rawX: int(0, 4000), rawY: int(-50, 50), rawZ: int(0, 4000), recordPosition: int(0, 1e6) };
  if (R() < 0.8) f.factionID = pick([0, 0, 2, 105, 514]);
  return f;
});
P.put('street', [flats], E.collectExteriorNpcs(flats).map((f) => flats.indexOf(f)));
for (const f of flats.slice(0, 120)) {
  const g = pick([null, '1', '2', '?2', '']);
  P.put('record', [f, g], E.exteriorNpcRecord(f, g === null ? null : { gender: g }));
}
const recs = Array.from({ length: 200 }, () => ({ xPos: int(-4000, 4000), yPos: int(-200, 200), zPos: int(-4000, 4000),
  textureArchive: 182, textureRecord: int(0, 40), factionID: pick([0, 2, 105]), flags: int(0, 64),
  castPos: R() < 0.3 ? [int(0, 99), int(0, 99), int(0, 99)] : undefined, position: R() < 0.9 ? int(0, 1e6) : undefined }));
P.put('interior', [recs], I.collectInteriorPeople({ interior: { blockPeopleRecords: recs } }));
for (let i = 0; i < 1500; i++) {
  const type = pick([undefined, -1, 0, 1, 2, 3, 11, 14, 15, 16, 17, 18, 19, 20, 21, 24, 116]);
  const factionId = pick([0, 0, 42]), hour = int(0, 24), inside = R() < 0.5, owned = R() < 0.1;
  const g = R() < 0.4 ? { hallAccessAnytime: R() < 0.5, isMember: R() < 0.5 } : null;
  const b = { buildingType: type, factionId, buildingKey: 7 };
  const t = type ?? -1;
  P.put('visible', [type ?? null, factionId, isShop(t), isBuildingOpen(t, hour), owned, g?.hallAccessAnytime ?? false, g?.isMember ?? false, inside], {
    visible: I.peopleAreVisible(b, { hour, insideOpenShop: inside, isHouseOwned: () => owned, guildForBuilding: () => g }),
    presence: I.updateNpcPresence(type, { hour, insideOpenShop: inside }),
  });
}
console.log(`actors/people: ${P.done()} cases`);

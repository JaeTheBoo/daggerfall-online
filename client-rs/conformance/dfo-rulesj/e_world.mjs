// The farms' windmills, the curated temple summoners and the line's own bodies against the Rust (crates/dfo-rulesj
// windmills, curated_people, family_bodies): src/world/windmills.js, src/world/curatedPeople.js and
// src/world/familyBodies.js.
import * as W from '../../../src/world/windmills.js';
import { BODY, CLIMATE_SKINS, MACHINERY_CHILDREN } from '../../../src/world/windmillMesh.js';
import { trs } from '../../../src/world/mat4.js';
import * as C from '../../../src/world/curatedPeople.js';
import { familyPeerId, familyShown, createFamilyBodies, familyRoomSprites } from '../../../src/world/familyBodies.js';
import { rulesjCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesjCases();
const rng = mulberry32(83);
const arr = (m) => Array.from(m);

// ── windmills ──
add('millConsts', [], { axis: W.ROTOR_AXIS, sign: W.ROTOR_SIGN, hub: W.ROTOR_HUB, sound: W.MILL_SOUND, calm: W.CALM_ROTOR_DEG_PER_SEC,
  stall: W.STALL_WIND, furl: W.FURL_DEG_PER_SEC, gain: W.ROTOR_GAIN,
  machinery: MACHINERY_CHILDREN.map((c) => ({ name: c.name, position: c.position, rotation: c.rotation, axis: c.axis, degPerSec: c.degPerSec })) });
for (const w of [null, [0, 0], [0.003, 0.002], [0.0046, 0], [0.008, -0.004], [0.0115037, 0], [0.02, 0.03], [0.1, 0.1]]) add('rotorRate', [w], [W.windSpeed(w), W.rotorRate(w)]);
for (let i = 0; i < 30; i++) { const x = (rng() - 0.5) * 4e6, z = (rng() - 0.5) * 4e6; add('rotorPhase', [x, z], W.rotorPhase(x, z)); }
for (const [a, dt, w] of [[0, 1, [0.01, 0]], [359, 0.5, [0.05, 0.05]], [10, -3, [0.05, 0]], [100, undefined, [0.05, 0]], [-20, 0, null], [200, 7.3, [0.012, 0.004]]]) {
  const st = { angle: a };
  add('advanceRotor', [a, dt ?? null, w], W.advanceRotor(st, dt, w));
}
for (let i = 0; i < 8; i++) {
  const t = [rng() * 2000 - 1000, rng() * 50, rng() * 2000 - 1000], yaw = rng() * 360, ang = rng() * 720 - 360;
  const model = trs(t[0], t[1], t[2], 0, yaw, 0);
  const axis = ['z', 'x', 'y'][i % 3];
  add('mill', [t, yaw, ang, axis], {
    sound: W.millSoundPosition(model), mount: arr(W.mountRotor(model, W.ROTOR_HUB, ang, axis)), matrix: arr(W.rotorMatrix(model, W.ROTOR_HUB, ang, axis)),
    kids: MACHINERY_CHILDREN.map((c) => { const st = { angle: ang }; return { m: arr(W.mountMachineryChild(model, c, ang)), pos: W.machineryChildPos(model, c), adv: W.advanceMachinery(st, 0.37 * i, c) }; }),
  });
}
for (const base of [...CLIMATE_SKINS.keys(), 9999])
  for (const winter of [false, true]) add('skinnedBody', [base, winter], W.skinnedBody(base, winter).subMeshes.map((s) => [s.textureArchive, s.textureRecord]));

// ── curatedPeople ──
add('curatedTable', [], { vendor: C.TEMPLE_SUMMONER_VENDOR, factions: C.SUMMONER_FACTIONS, rows: C.CURATED_TEMPLE_SUMMONERS });
for (const [n, v] of [['TEMPASA0.RMB', 'beautiful-villages'], ['TEMPASF1.RMB', 'beautiful-villages'], ['TEMPASA0.RMB', 'other'], ['NOPE.RMB', 'beautiful-villages']])
  add('summonersOf', [n, v], C.curatedSummonersOf(n, v).map((r) => r.record));
{
  const names = C.CURATED_TEMPLE_SUMMONERS.map((r) => r.block);
  for (let k = 0; k < 16; k++) {
    const name = names[k % names.length];
    const recs = 30;
    // each record: interior or none, its building's faction, the people already in it
    const spec = Array.from({ length: recs }, (_, i) => ({
      interior: (i + k) % 7 !== 3,
      faction: (i + k) % 5 === 1 ? 999 : C.CURATED_TEMPLE_SUMMONERS.find((r) => r.block === name && r.record === i)?.deity ?? 21,
      people: (i + k) % 6 === 2 ? [C.SUMMONER_FACTIONS[k % 8]] : (i + k) % 4 === 0 ? [66, 12] : [],
      header: (i + k) % 3 !== 0,
    }));
    const block = {
      name: k % 4 === 1 ? 'OTHER.RMB' : name, servedName: k % 4 === 1 ? name : undefined,
      rmbBlock: { subRecords: spec.map((s) => (s.interior ? { interior: { blockPeopleRecords: s.people.length || (k % 2) ? s.people.map((f) => ({ factionID: f })) : undefined, header: s.header ? { numPeopleRecords: 0 } : undefined } } : {})),
        fldHeader: { buildingDataList: spec.map((s) => ({ factionId: s.faction })) } },
    };
    const vendor = k % 5 === 4 ? 'other' : 'beautiful-villages';
    const stood = C.curateBlockPeople(block, vendor);
    add('curate', [name, spec, vendor], { stood, people: block.rmbBlock.subRecords.map((s) => s.interior?.blockPeopleRecords ?? null), counts: block.rmbBlock.subRecords.map((s) => s.interior?.header?.numPeopleRecords ?? null) });
  }
}

// ── familyBodies ──
for (const id of ['abc', 'lw:12:3', '']) add('familyPeerId', [id], familyPeerId(id));
for (const [feet, yaw, mv, st] of [[[1, 2, 3], 0.5, true, 0], [[-4, 0, 9.5], NaN, false, 2], [[0, 0, 0], undefined, 1, -1], [[7, 7, 7], Infinity, 0, 3]])
  add('familyShown', [feet, yaw ?? null, !!mv, st, Number.isFinite(yaw)], familyShown(feet, yaw, mv, st));
{
  const fam = createFamilyBodies({ dolls: { sync() {}, batches: () => [] } });
  const sprites = { sync: (rest) => { sprites.rest = rest.map((m) => m.key); }, batches: () => [], persons: () => [] };
  const room = familyRoomSprites(sprites, fam);
  const list = ['r1', 'r2', 'res:3', 'x'].map((id, i) => ({ key: `k${i}`, res: i === 3 ? { id } : { id, look: { a: i }, name: `N ${i}`, face: i }, feet: i === 1 ? null : [i, 0, i], yaw: i, moving: !!(i % 2) }));
  room.sync(list);
  add('familyRoom', [list.map((m) => [m.key, m.res.id, !!m.res.look, !!m.feet])], { rest: sprites.rest, seats: room.persons().map((s) => [s.person.living.id, s.person._talkSeed]), size: fam.size });
}
console.log(`dfo-rulesj e_world: ${write('e_world.json')} cases`);

// The region name generators held to the JS: client-rs/crates/dfo-netrest/tests/names.rs reads
// fixtures/netrest/names.json. Run: node client-rs/conformance/netrest/names.mjs
import { netCases } from './cases.mjs';
import * as RN from '../../../src/characters/regionNames.js';
import { seededPersonName } from '../../../src/characters/personNames.js';
import { PROVINCE_FOLK, ZONE_FOLK } from '../../../src/characters/provinceFolk.js';

const { add, write } = netCases();
let s0 = 0x51a7e;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const ri = (lo, hi) => lo + Math.floor(rnd() * (hi - lo + 1));
const homes = [null, ...Object.keys(PROVINCE_FOLK), ...Object.keys(ZONE_FOLK), 'Nowhere'];
// regions on the Bay (0..61), the provinces past it (62..70), area numbers past those, none, and odd ones
const regions = [-1, 0, 1, 17, 61, 62, 63, 66, 70, 71, 140, 999, 1000, 4095, 2.5, NaN, -0];
const classics = ['', 'Aldric Ashley', 'Tura', 'X'];

for (const s of ['', 'a', 'breton', 'Hello, world', 'é']) add('hash', [s], RN.nameHash(s));
for (let i = 0; i < 40; i++) {
  const a = i < 8 ? [0, -1, 1, 2 ** 32, -0, NaN, 1.5, 0xffffffff][i] : ri(0, 0xffffffff);
  const b = ri(0, 0xffffffff) - (i % 3 === 0 ? 2 ** 31 : 0);
  add('mix', [a, b], RN.mixSeed(a, b));
}
for (const race of [null, 'Breton', 'Redguard', 'Nord', 'DarkElf', 'HighElf', 'WoodElf', 'Khajiit', 'Argonian', 'Imperial', 'Orc', 'Reachman', 'Dragon'])
  add('race', [race], RN.cultureOfRace(race));
for (const b of [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 2.5, NaN]) add('bank', [b], RN.cultureOfBank(b));
for (const h of homes) {
  add('province', [h], RN.provinceOfHome(h));
  for (let i = 0; i < 6; i++) {
    const seed = ri(0, 0xffffffff);
    add('at', ['breton', h, seed], RN.cultureAt('breton', h, seed));
  }
}
for (const c of RN.NAME_CULTURES) for (const r of [0, 5, 61, 62, 70, 200]) add('families', [c, r], [...RN.regionFamilies(c, r)]);

for (const culture of RN.NAME_CULTURES) {
  for (let i = 0; i < 260; i++) {
    const region = i < regions.length ? regions[i] : rnd() < 0.5 ? ri(0, 70) : ri(-1, 400);
    const home = homes[i % homes.length];
    const gender = i % 7 === 6 ? 2 : i % 2;
    const seed = i % 50 === 0 ? 0 : ri(0, 0xffffffff);
    const classic = classics[i % classics.length];
    add('name', [culture, gender, seed, region, home, classic], RN.regionName({ culture, gender, seed, region, home, classic }));
  }
}
for (let i = 0; i < 600; i++) {
  const bank = i % 8;
  const gender = (i >> 3) % 2;
  const seed = i < 3 ? [0, 1, 0xffffffff][i] : ri(0, 0xffffffff);
  const race = i % 5 === 0 ? ['Orc', 'Argonian', 'Reachman', 'Nord', null][(i / 5) % 5] : null;
  const region = i % 3 === 0 ? -1 : ri(0, 70);
  const home = homes[(i * 7) % homes.length];
  add('person', [seed, bank, gender, race, region, home], seededPersonName(seed, bank, gender, { race, region, home }));
}
console.log(`netrest names: ${write('names.json')} cases`);

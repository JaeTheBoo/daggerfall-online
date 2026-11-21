// A character crossing into the realm (src/systems/realmCustoms.js crossLeveling, crossDeeds, reclaimCustomsDeeds),
// the online climb's conversions (src/systems/levelClimb.js onlineLevelConvert, onlineLevelAnchor) and a realm
// character's level at its load (src/systems/levelUpAct.js realmLevelAtLoad) against the Rust (crates/dfo-rulesi
// realm_level). Each case is the save before and after.
import { crossLeveling, crossDeeds, reclaimCustomsDeeds } from '../../../src/systems/realmCustoms.js';
import { onlineLevelConvert, onlineLevelAnchor } from '../../../src/systems/levelClimb.js';
import { realmLevelAtLoad } from '../../../src/systems/levelUpAct.js';
import { rulesiCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesiCases();
const rng = mulberry32(45);
const int = (n) => Math.floor(rng() * n);
const pick = (a) => a[int(a.length)];
const snap = (v) => JSON.parse(JSON.stringify(v));

function character() {
  const ids = Array.from({ length: 35 }, (_, i) => i).sort(() => rng() - 0.5);
  const lift = [0, 10, 40, 80, 160][int(5)];
  const skills = Array.from({ length: 35 }, () => 5 + int(30) + (rng() < 0.5 ? lift : 0));
  const s = {
    career: { primarySkills: ids.slice(0, 3), majorSkills: ids.slice(3, 6), minorSkills: ids.slice(6, 12), hitPointsPerLevel: pick([8, 15, 30]) },
    skills: rng() < 0.9 ? skills : skills.slice(0, 20),
    stats: Object.fromEntries(['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'].map((k) => [k, rng() < 0.15 ? 100 : 30 + int(70)])),
    level: pick([1, 3, 10, 20, 30, 44, 45, 50, 2.5, undefined]),
    maxHealth: 50 + int(500),
    health: 50 + int(600),
    readyToLevelUp: pick([true, false, undefined]),
    pendingLevel: pick([null, 4]),
    pendingBonusPool: pick([null, 8]),
    oghmaLevelUp: rng() < 0.1,
    levelingSystem: pick(['classic', 'virtue', 'oblivion', undefined, null]),
    levelProgress: 0.4,
    levelRollUp: 2,
    startingLevelUpSkillSum: pick([undefined, 100, 140, 154, 170, 'x']),
    currentLevelUpSkillSum: pick([undefined, 150, 200, 300, 500, 900]),
  };
  if (rng() < 0.1) delete s.career;
  return s;
}

for (let i = 0; i < 80; i++) {
  const a = character();
  const b = snap(a), c = snap(a), d = snap(a), e = snap(a);
  const r1 = crossLeveling(b);
  add('crossLeveling', [snap(a)], { r: r1, snap: b });
  const r2 = onlineLevelConvert(c);
  add('convert', [snap(a)], { r: r2, snap: c });
  const target = pick([1, 5, 12.7, 30, 45, 60, 0, NaN]);
  onlineLevelAnchor(d, target);
  add('anchor', [snap(a), target], { snap: d });
  const home = rng() < 0.3;
  const r3 = realmLevelAtLoad(e, { _online: false }, home ? { home: () => null } : null);
  add('atLoad', [snap(a), home], { r: r3, snap: e });
}

const decor = () => [{ id: 'a', paid: 50 }, { id: 'b', item: { templateIndex: 3 }, paid: 9 }, null, { id: 'c' }];
const room = (mapId, key) => ({ sceneName: `DaggerfallInterior [MapID=${mapId}, BuildingKey=${key}]`, decor: decor() });
function owner() {
  const houses = Array.from({ length: 4 }, (_, r) =>
    rng() < 0.3 ? null : { regionIndex: r, mapId: 100 + r, buildingKey: rng() < 0.2 ? 0 : 7 + r, location: `Town${r}`, crossed: rng() < 0.2,
      ...(rng() < 0.5 ? { more: [{ mapId: 200 + r, buildingKey: 9, location: null }, { mapId: 300 + r, buildingKey: 0 }] } : {}), ...(rng() < 0.3 ? { layout: 'beautiful-villages@1' } : {}) });
  const scenes = [];
  for (const h of houses) if (h) { scenes.push(room(h.mapId, h.buildingKey)); for (const m of h.more ?? []) scenes.push(room(m.mapId, m.buildingKey)); }
  scenes.push(room(1050578, 16777216), room(2102157, 16777216));
  return { houses, ownedShip: pick([-1, 0, 1, undefined, null]), shipCrossed: rng() < 0.2, sceneCache: { scenes, permanentScenes: scenes.filter(() => rng() < 0.7).map((s) => s.sceneName) } };
}
for (let i = 0; i < 40; i++) {
  const a = owner();
  const b = snap(a);
  add('crossDeeds', [snap(a)], { r: crossDeeds(b), snap: b });
  const realm = owner(), offline = owner();
  if (rng() < 0.5) realm.houses = realm.houses.map(() => null);
  const r = snap(realm);
  add('reclaim', [snap(realm), snap(offline)], { back: reclaimCustomsDeeds(r, offline), realm: r });
}
console.log(`d_realm: ${write('d_realm.json')} cases`);

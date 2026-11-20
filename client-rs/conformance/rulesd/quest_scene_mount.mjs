// quest/sceneMount.js against crates/dfo-rulesd/src/systems/quest/scene_mount.rs: the flat pick and the marker's
// scene position; the mount's walk over two parsed quests (seeded sites, links, standing behaviours, foes killed,
// a load in progress, a dangling quest or Place) through a logging adapter; the scene marker; the stand's box and
// activation targets; the backstop, crowd-clear and beside spots over a recorded collider; and PlaceFoeFreely's ring
// over recorded rolls and rays.
import {
  getFlatData,
  questNpcFlatData,
  markerScenePosition,
  addQuestResourceObjects,
  sceneMarkerOf,
  questStandBox,
  questFlatTargets,
  siteMarkerSpots,
  standSpot,
  crowdingPerson,
  crowdOf,
  buildingStandSpot,
  besideSpot,
  placeFoeFreely,
  freeQuestStand,
} from '../../../src/systems/quest/sceneMount.js';
import { QuestResourceBehaviour } from '../../../src/systems/quest/resourceBehaviour.js';
import { parseQuest, quiet } from './quest_kit.mjs';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add: add0, write } = rulesdCases();
// every case's args an array, as the Rust check reads them
const add = (name, args, answer) => add0(name, Array.isArray(args) ? args : [args], answer);
const rnd = mulberry32(4401);
const b = (p) => rnd() < p;
const n = (k) => Math.floor(rnd() * k);
const pick = (a) => a[n(a.length)];
const r3 = (s = 100) => [Math.round((rnd() - 0.5) * s * 100) / 100, Math.round((rnd() - 0.5) * s * 100) / 100, Math.round((rnd() - 0.5) * s * 100) / 100];
const odd = () => pick([0, -0, 1.5, -7.25, 1e9, NaN, Infinity, -Infinity, 12.75, 300]);

// ---- the flat pick and the position ----
for (let k = 0; k < 60; k++) {
  const flat = pick([0, 127, 128, 129, 182 * 128 + 15, n(1 << 16), -1, -129, 2 ** 31 - 1]);
  add('getFlatData', [flat], getFlatData(flat));
}
for (let k = 0; k < 80; k++) {
  const p = {
    individual: b(0.3),
    questor: b(0.3),
    gender: n(2),
    flat1: n(1 << 15),
    flat2: n(1 << 15),
    arch: n(512),
    rec: n(64),
  };
  const person = {
    isIndividualNPC: p.individual,
    isQuestor: p.questor,
    gender: p.gender,
    factionData: { flat1: p.flat1, flat2: p.flat2 },
    questorData: { billboardArchiveIndex: p.arch, billboardRecordIndex: p.rec },
  };
  add('questNpcFlatData', p, questNpcFlatData(person));
}
for (let k = 0; k < 40; k++) {
  const m = { dx: pick([0, 1, -2, 5, n(20)]), dz: pick([0, 3, -1, n(20)]), pos: k < 6 ? [odd(), odd(), odd()] : r3() };
  const at = markerScenePosition({ dungeonX: m.dx, dungeonZ: m.dz, flatPosition: { x: m.pos[0], y: m.pos[1], z: m.pos[2] } });
  add('markerScenePosition', m, [at.x, at.y, at.z]);
}

// ---- the walk ----
const QUESTS = ['40C00Y00', 'B0B71Y03', 'A0C0XY04'];
for (let k = 0; k < 160; k++) {
  const name = pick(QUESTS);
  const count = 1 + n(2);
  const quests = [];
  const recipe = { name, quests: [], links: [], behaviours: [] };
  for (let qi = 0; qi < count; qi++) {
    const parsed = parseQuest(name);
    const quest = parsed.quest;
    quest.uid = 10 + qi;
    const rs = [...quest.resources.values()];
    const names = rs.map((r) => r.symbol.name);
    const qr = { uid: quest.uid, shelved: b(0.1), res: {}, places: {} };
    if (qr.shelved) quest.shelvedAt = 1000;
    for (const r of rs) {
      if (r.isPerson) {
        const v = { ind: b(0.25), questor: b(0.25), gender: n(2), flat1: n(1 << 15), flat2: n(1 << 15), arch: n(512), rec: n(64) };
        r.isIndividualNPC = v.ind;
        r.isQuestor = v.questor;
        r.npcGender = v.gender;
        r.factionData = { flat1: v.flat1, flat2: v.flat2 };
        r.questorData = { billboardArchiveIndex: v.arch, billboardRecordIndex: v.rec };
        qr.res[r.symbol.name] = v;
      } else if (r.isFoe) {
        const v = { kills: n(3), spawns: n(4), gender: n(2) };
        r.killCount = v.kills;
        r.spawnCount = v.spawns;
        r.humanoidGender = v.gender;
        r.injuredTrigger = true;
        qr.res[r.symbol.name] = v;
      }
    }
    const marker = () => ({
      targets: Array.from({ length: n(4) }, () => (b(0.1) ? 'nosuch' : pick(names))),
      pos: r3(),
      dx: n(4),
      dz: n(4),
    });
    const toJs = (m) => ({
      targetResources: m.targets === null ? null : m.targets.map((t) => ({ name: t })),
      flatPosition: { x: m.pos[0], y: m.pos[1], z: m.pos[2] },
      dungeonX: m.dx,
      dungeonZ: m.dz,
    });
    for (const r of rs) {
      if (!r.isPlace) continue;
      const sel = marker();
      if (b(0.2)) sel.targets = null;
      const p = { selected: sel, spawns: b(0.2) ? null : Array.from({ length: n(3) }, marker) };
      r.siteDetails = { selectedMarker: toJs(p.selected), questSpawnMarkers: p.spawns?.map(toJs) ?? undefined };
      qr.places[r.symbol.name] = p;
    }
    quests.push(quest);
    recipe.quests.push(qr);
  }
  const placeNames = [...quests[0].resources.values()].filter((r) => r.isPlace).map((r) => r.symbol.name);
  for (let li = 0; li < 1 + n(4); li++) {
    const uid = pick(recipe.quests).uid; // a link always names a held quest: dfo-quest keeps links in their quests
    const place = b(0.04) ? 'noplace' : pick(placeNames);
    recipe.links.push([uid, place, pick([2, 3]), pick([500, 501]), pick([0, 7, 8])]);
  }
  for (let bi = 0; bi < n(4); bi++) {
    const qr = pick(recipe.quests);
    recipe.behaviours.push([pick([qr.uid, 77]), b(0.1) ? 'zzz' : pick(Object.keys(qr.res).concat(placeNames)), b(0.2)]);
  }
  const near = b(0.8) ? pick(recipe.links) : null;
  recipe.siteType = near ? near[2] : pick([2, 3]);
  recipe.mapId = near ? near[3] : pick([500, 501]);
  recipe.buildingKey = near && b(0.6) ? near[4] : pick([0, 7, 8]);
  recipe.load = b(0.15);
  recipe.npcs = b(0.85);
  recipe.foes = b(0.85);

  const byUid = new Map(quests.map((q) => [q.uid, q]));
  const machine = {
    beat: 0,
    getQuest: (uid) => byUid.get(uid) ?? null,
    getSiteLinks: (t, m, key = 0) =>
      recipe.links
        .filter(([, , lt, lm, lk]) => lt === t && lm === m && (key === 0 || lk === key))
        .map(([questUID, place, siteType, mapId, buildingKey]) => ({ questUID, placeSymbol: { name: place }, siteType, mapId, buildingKey })),
  };
  const standing = recipe.behaviours.map(([uid, sym, destroyed]) => {
    const bh = new QuestResourceBehaviour(machine);
    bh.questUID = uid;
    bh.targetSymbol = { name: sym };
    bh.isComponentDestroyed = destroyed;
    return bh;
  });
  const log = [];
  const stood = (kind, extra) => (a) => {
    log.push([kind, a.quest.uid, (a.person ?? a.foe ?? a.item).symbol.name, [a.position.x, a.position.y, a.position.z], extra(a)]);
    standing.push(a.behaviour);
    return null;
  };
  const adapter = {
    currentMapId: () => recipe.mapId,
    findBehaviours: () => [...standing],
    loadInProgress: () => recipe.load,
    standNPC: stood('npc', (a) => [a.flatData.archive, a.flatData.record]),
    standFoe: stood('foe', (a) => a.gender),
    standItem: stood('item', () => null),
  };
  let error = null;
  try {
    quiet(() =>
      addQuestResourceObjects(machine, adapter, recipe.siteType, recipe.buildingKey, {
        enableNPCs: recipe.npcs,
        enableFoes: recipe.foes,
      }),
    );
  } catch (e) {
    error = /Place/.test(e.message) ? 'place' : /UID/.test(e.message) ? 'quest' : e.message;
  }
  const injured = quests.map((q) =>
    [...q.resources.values()].filter((r) => r.isFoe).map((r) => r.injuredTrigger),
  );
  add('walk', recipe, { log, error, injured });
}

// ---- the scene marker ----
for (let k = 0; k < 40; k++) {
  const blocks = Array.from({ length: n(4) }, () => ({
    layout: { markers: Array.from({ length: n(4) }, () => ({ record: pick([11, 18, 216, 10]), loadID: pick([1, 2, 3, 4]), position: n(100) })) },
  }));
  const id = pick([1, 2, 3, 4, 9]);
  const at = sceneMarkerOf(blocks, id);
  add('sceneMarkerOf', [blocks.map((bl) => bl.layout.markers.map((m) => [m.record, m.loadID, m.position])), id], at ? [at.index, at.marker.position] : null);
}

// ---- the stand's box and targets ----
const stand = () => ({
  x: odd(),
  y: r3()[1],
  z: r3()[2],
  width: pick([0, 1, 1.5, NaN, 2]),
  height: pick([1, 2.5]),
  active: pick([true, false, undefined]),
  dead: b(0.15),
  batch: b(0.7),
  person: b(0.5),
  off: b(0.4) ? r3(4) : null,
});
const standJs = (s, i) => ({ ...s, batch: s.batch ? {} : null, behaviour: { targetResource: { isPerson: s.person } }, i });
for (let k = 0; k < 40; k++) {
  const s = stand();
  const box = questStandBox(standJs(s));
  add('questStandBox', s, [box.min, box.max]);
}
for (let k = 0; k < 30; k++) {
  const list = Array.from({ length: n(5) }, stand);
  add('questFlatTargets', list, questFlatTargets(list.map(standJs)).map((t) => [t.key, t.aabb.min, t.aabb.max, t.distance]));
}

// ---- the site's markers and the backstop ----
const jsMarker = (p) => ({ flatPosition: { x: p[0], y: p[1], z: p[2] }, dungeonX: 0, dungeonZ: 0 });
for (let k = 0; k < 40; k++) {
  const spawns = Array.from({ length: n(5) }, () => r3(20));
  const items = Array.from({ length: n(4) }, () => r3(20));
  const own = b(0.3) ? pick(spawns.concat(items, [r3(20)])) : r3(20);
  const withItems = b(0.6);
  const sd = { questSpawnMarkers: spawns.map(jsMarker), questItemMarkers: items.map(jsMarker) };
  const out = siteMarkerSpots(sd, jsMarker(own), withItems);
  add('siteMarkerSpots', { spawns, items, own, withItems }, out.map((p) => [p.x, p.y, p.z]));
}
for (let k = 0; k < 30; k++) {
  const spots = Array.from({ length: n(4) }, () => r3(10));
  const floors = Array.from({ length: spots.length + 1 }, () => b(0.4));
  let i = 0;
  const own = r3(10);
  const answers = [];
  const at = standSpot(own, spots, () => {
    const f = floors[i++];
    answers.push(f);
    return f;
  });
  add('standSpot', { own, spots, floors }, at);
}

const person = () => ({ stood: b(0.85), active: pick([true, false, undefined]), x: r3(6)[0], y: r3(6)[1], z: r3(6)[2], width: pick([0.8, 1, NaN, 0, undefined]) });
for (let k = 0; k < 60; k++) {
  const people = Array.from({ length: n(4) }, person);
  const p = r3(6);
  const w = pick([0.5, 1, 1.2]);
  const hit = crowdingPerson(p, w, people);
  add('crowdingPerson', { p, w, people }, hit ? people.indexOf(hit) : null);
}
for (let k = 0; k < 40; k++) {
  const people = b(0.2) ? null : Array.from({ length: n(3) }, person);
  const stands = b(0.2) ? null : Array.from({ length: n(4) }, stand);
  const self = stands?.length && b(0.4) ? n(stands.length) : null;
  const js = stands?.map(standJs) ?? null;
  const out = crowdOf(people, js, self == null ? null : js[self]);
  add('crowdOf', { people, stands, self }, out == null ? null : out.map((q) => [q.stood, q.active, q.x, q.y, q.z, q.width]));
}

/** A collider whose rays answer a seeded stream, every call logged for the Rust side to replay. */
function recordedCollider(seed, hits) {
  const r = mulberry32(seed);
  const calls = [];
  return {
    calls,
    raycast: (o, d, max) => {
      const v = r();
      const a = v < 0.15 ? null : v < 0.2 ? NaN : v < 0.25 ? Infinity : Math.round(r() * hits * 1000) / 1000;
      calls.push([o, d, max, a]);
      return a;
    },
  };
}
for (let k = 0; k < 120; k++) {
  const spawns = Array.from({ length: n(3) }, () => r3(8));
  const spots = Array.from({ length: n(3) }, () => r3(8)).concat(spawns);
  const own = r3(8);
  const lift = pick([0.9, 0.2]);
  const w = b(0.25) ? null : pick([0.8, 1.1]);
  const people = Array.from({ length: n(4) }, () => ({ ...person(), x: own[0] + (rnd() - 0.5) * 2, y: own[1], z: own[2] + (rnd() - 0.5) * 2 }));
  const stands = Array.from({ length: n(3) }, stand);
  const c = recordedCollider(7000 + k, 6);
  const arr = [...spots];
  arr.spawns = spawns;
  const at = buildingStandSpot(own, arr, c, lift, w, people, stands.map(standJs), null);
  add('buildingStandSpot', { own, spots, spawns, lift, w, people, stands, rays: c.calls.map((x) => x[3]) }, [at, c.calls.map((x) => x.slice(0, 3))]);
}
for (let k = 0; k < 60; k++) {
  const at = r3(8);
  const lift = pick([0.9, 0.2]);
  const w = pick([0.8, 1.1]);
  const crowd = Array.from({ length: n(4) }, () => ({ ...person(), x: at[0] + (rnd() - 0.5) * 4, y: at[1], z: at[2] + (rnd() - 0.5) * 4 }));
  const c = recordedCollider(9000 + k, 1.2);
  const out = besideSpot(at, c, lift, w, crowd);
  add('besideSpot', { at, lift, w, crowd, rays: c.calls.map((x) => x[3]) }, [out, c.calls.map((x) => x.slice(0, 3))]);
}

// ---- PlaceFoeFreely ----
for (let k = 0; k < 120; k++) {
  const r = mulberry32(12000 + k);
  const rolls = [];
  const rays = [];
  const calls = [];
  const overlaps = [];
  const env = {
    playerPosition: { x: r3(50)[0], y: r3(4)[1], z: r3(50)[2] },
    playerYawRadians: (rnd() - 0.5) * 7,
    fovDegrees: pick([60, 65, 90]),
    rolls: () => {
      const v = r();
      rolls.push(v);
      return v;
    },
    raycast: (o, d, max) => {
      const v = r();
      const a =
        v < 0.3
          ? null
          : {
              point: { x: o.x + d.x * v * max, y: o.y + d.y * v * max - (d.y ? 0 : 0), z: o.z + d.z * v * max },
              normal: b(0.1) ? { x: 0, y: 0, z: 0 } : { x: -d.x + (rnd() - 0.5), y: rnd() - 0.5, z: -d.z + (rnd() - 0.5) },
              distance: v * max,
            };
      rays.push(a);
      calls.push([o, d, max]);
      return a;
    },
    overlapSphere: (p, rad) => {
      const hit = b(0.2);
      calls.push(['sphere', p, rad]);
      overlaps.push(hit);
      return hit;
    },
  };
  const opts = { minDistance: pick([5, 8, undefined]), maxDistance: pick([20, 25, undefined]), lineOfSightCheck: pick([true, false, undefined]) };
  const out = placeFoeFreely(env, opts);
  add(
    'placeFoeFreely',
    { player: env.playerPosition, yaw: env.playerYawRadians, fov: env.fovDegrees, opts, rolls, rays, overlaps },
    [out, calls],
  );
}

// ---- the lodged Person (no collider: as given) ----
add('freeQuestStand', [[1, 2, 3], 2], freeQuestStand(null, [1, 2, 3], 2));

console.log(`quest_scene_mount: ${write('quest_scene_mount.json')} cases`);

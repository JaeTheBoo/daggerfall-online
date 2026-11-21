// quest/questRepair.js against crates/dfo-rulesd/src/systems/quest/quest_repair.rs: parsed quests given seeded state
// (placements done, people destroyed or at home, items taken, foes dead, Places' sites and marker targets, links,
// stamps) put through the repair pass, the online and moved-layout re-lays and the built dungeon's re-lay, with the
// pin, the link, the map, the topics, the mount and the dungeon builds as logging stand-ins; and the repair's line.
import {
  repairActiveQuests,
  relayQuestOnline,
  relayMovedLayouts,
  relayBuiltDungeon,
  questRepairText,
  relayOnlineDungeons,
} from '../../../src/systems/quest/questRepair.js';
import { parseQuest } from './quest_kit.mjs';
import { rulesdCases, mulberry32 } from './cases.mjs';

// two files, each under 1 MB: the pass and the line, then the re-lays
const first = rulesdCases();
const second = rulesdCases();
let add = first.add;
const rnd = mulberry32(5150);
const b = (p) => rnd() < p;
const n = (k) => Math.floor(rnd() * k);
const pick = (a) => a[n(a.length)];

const QUESTS = ['C0B00Y01', 'M0B00Y17', 'K0C00Y06'];
const LOCATIONS = ['Lysandus Tomb', 'Castle Wayrest', 'Old Barbara', 'Zenepi'];

const markerList = (names, k) =>
  Array.from({ length: k }, () => ({
    dx: n(3),
    dz: n(3),
    id: n(6),
    targets: b(0.5) ? null : Array.from({ length: n(3) }, () => pick(names)),
  }));
const markerJs = (m) => ({
  targetResources: m.targets === null ? null : m.targets.map((t) => ({ name: t })),
  dungeonX: m.dx,
  dungeonZ: m.dz,
  markerID: m.id,
  flatPosition: { x: 0, y: 0, z: 0 },
});
const readMarkers = (m) =>
  m.map((x) => [x.targetResources?.map((t) => t.name) ?? null, x.dungeonX ?? 0, x.dungeonZ ?? 0, x.markerID ?? 0]);

/** One scenario's quests and world, both as the recipe the Rust side replays and as the live JS objects. */
function build() {
  const recipe = { quests: [], links: [], reads: {}, discover: {}, carried: [], topics: [], mount: pick(['ok', 'elsewhere', 'throw']) };
  const quests = [];
  for (let qi = 0; qi < 1 + n(2); qi++) {
    const name = pick(QUESTS);
    const quest = parseQuest(name).quest;
    quest.uid = 20 + qi;
    const rs = [...quest.resources.values()];
    const names = rs.map((r) => r.symbol.name);
    const placeNames = rs.filter((r) => r.isPlace).map((r) => r.symbol.name);
    const qr = {
      name,
      uid: quest.uid,
      complete: b(0.08),
      tombstoned: b(0.05),
      shelved: b(0.08),
      state: pick([0, 1, 2, 3, 4]),
      done: [],
      res: {},
      places: {},
    };
    quest.questComplete = qr.complete;
    quest.questTombstoned = qr.tombstoned;
    if (qr.shelved) quest.shelvedAt = 50;
    quest.smallerDungeonsState = qr.state;
    let ti = 0;
    for (const task of quest.tasks.values()) {
      (task.actions ?? []).forEach((a, ai) => {
        const placing = ['PlaceNpc', 'PlaceItem', 'PlaceFoe', 'CreateNpc', 'RevealLocation'].includes(a.typeName);
        a.isComplete = b(placing ? 0.75 : 0.3);
        if (a.isComplete) qr.done.push([ti, ai, a.typeName]);
      });
      ti++;
    }
    const foes = rs.filter((r) => r.isFoe);
    for (const r of rs) {
      const v = {};
      if (r.isPerson) {
        v.destroyed = r.isDestroyed = b(0.1);
        v.individual = r.isIndividualNPC = b(0.15);
        v.atHome = r.isIndividualAtHome = b(0.4);
        v.questor = r.isQuestor = b(0.15);
        v.assigned = r.assignedPlaceSymbol = b(0.4) ? { name: pick(placeNames) } : null;
        v.home = r.homePlaceSymbol = b(0.6) ? { name: pick(placeNames) } : null;
        v.assigned = v.assigned?.name ?? null;
        v.home = v.home?.name ?? null;
      } else if (r.isItem) {
        v.hidden = r.isHidden = b(0.1);
        v.permanent = r.madePermanent = b(0.08);
        v.dropped = r.playerDropped = b(0.08);
        if (b(0.1)) recipe.carried.push([quest.uid, r.symbol.name]);
        r.daggerfallUnityItem ??= {};
        if (foes.length && b(0.1)) {
          const f = pick(foes);
          f.itemQueue = [...(f.itemQueue ?? []), r.daggerfallUnityItem];
          v.givenTo = f.symbol.name;
        }
      } else if (r.isFoe) {
        v.hidden = r.isHidden = b(0.1);
        v.kills = r.killCount = n(3);
        v.spawns = r.spawnCount = n(3);
      } else if (r.isPlace) {
        const p = {
          type: pick([2, 2, 3]),
          map: pick([700, 701]),
          region: pick([3, 17, 61]),
          regionName: pick(['Wayrest', 'Sentinel', 'Black Marsh']),
          location: pick(LOCATIONS),
          selected: markerList(names, 1)[0],
          spawns: b(0.15) ? [] : markerList(names, n(3)),
          items: b(0.3) ? [] : markerList(names, n(3)),
        };
        r.siteDetails = {
          siteType: p.type,
          mapId: p.map,
          buildingKey: 0,
          magicNumberIndex: 0,
          regionIndex: p.region,
          regionName: p.regionName,
          locationName: p.location,
          selectedMarker: markerJs(p.selected),
          questSpawnMarkers: p.spawns.map(markerJs),
          questItemMarkers: p.items.map(markerJs),
        };
        r.assignQuestResource = (sym, marker, pref, cull) => {
          log.push(['assign', quest.uid, r.symbol.name, sym.name, marker, pref, cull]);
          const sd = r.siteDetails;
          if (!(sd.questSpawnMarkers?.length || sd.questItemMarkers?.length)) throw new Error('no markers');
          sd.selectedMarker.targetResources = [...(sd.selectedMarker.targetResources ?? []), sym.clone?.() ?? { name: sym.name }];
        };
        qr.places[r.symbol.name] = p;
        continue;
      }
      qr.res[r.symbol.name] = v;
    }
    for (const p of placeNames) if (b(0.4)) recipe.links.push([quest.uid, p]);
    if (b(0.5)) recipe.topics.push(quest.uid);
    quests.push(quest);
    recipe.quests.push(qr);
  }
  for (const loc of LOCATIONS) {
    recipe.discover[loc] = pick([true, false, 'throw']);
    const names = recipe.quests.flatMap((q) => Object.keys(q.res));
    recipe.reads[loc] = b(0.15)
      ? 'unread'
      : {
          distinct: b(0.5),
          markers: b(0.1)
            ? 'throw'
            : { spawn: b(0.1) ? null : markerList(names, n(3)).map((m) => ({ ...m, targets: null })), item: b(0.2) ? null : markerList(names, n(3)).map((m) => ({ ...m, targets: null })) },
        };
  }
  const log = [];
  const byUid = new Map(quests.map((q) => [q.uid, q]));
  const machine = {
    quests: byUid,
    siteLinks: [],
    getQuest: (uid) => byUid.get(uid) ?? null,
    getSiteLinks(t, m, key = 0) {
      return this.siteLinks.filter((l) => l.siteType === t && l.mapId === m && (key === 0 || l.buildingKey === key));
    },
    createSiteLink(quest, sym) {
      log.push(['link', quest.uid, sym.name]);
      const sd = quest.getPlace(sym).siteDetails;
      this.siteLinks.push({ questUID: quest.uid, placeSymbol: { name: sym.name }, siteType: sd.siteType, mapId: sd.mapId, buildingKey: 0 });
    },
  };
  for (const [uid, p] of recipe.links) {
    const sd = byUid.get(uid).getPlace({ name: p }).siteDetails;
    machine.siteLinks.push({ questUID: uid, placeSymbol: { name: p }, siteType: sd.siteType, mapId: sd.mapId, buildingKey: 0 });
  }
  const toJsMarkers = (list) => (list === null ? undefined : list.map(markerJs));
  const world = {
    getBlock: () => ({}),
    maps: {
      getRegion: () => ({ mapNameLookup: { get: (loc) => (recipe.reads[loc] === 'unread' ? undefined : LOCATIONS.indexOf(loc)) } }),
      getLocation: (_r, i) => ({ dungeon: { blocks: [1], distinct: recipe.reads[LOCATIONS[i]].distinct }, name: LOCATIONS[i] }),
    },
  };
  for (const q of quests) {
    q.hooks = { ...(q.hooks ?? {}), world };
    for (const r of q.resources.values()) {
      if (!r.isPlace) continue;
      r._enumerateDungeonQuestMarkers = (_w, location) => {
        const read = recipe.reads[location.name ?? r.siteDetails.locationName];
        if (read.markers === 'throw') throw new Error('enumerate');
        return { questSpawnMarkers: toJsMarkers(read.markers.spawn), questItemMarkers: toJsMarkers(read.markers.item) };
      };
    }
  }
  const env = {
    discoverLocation: (region, loc) => {
      log.push(['discover', region, loc]);
      if (recipe.discover[loc] === 'throw') throw new Error('unknown');
      return recipe.discover[loc];
    },
    hasQuestTopics: (q) => recipe.topics.includes(q.uid),
    addQuestTopics: (q) => log.push(['topics', q.uid]),
    carriesQuestItem: (res) => recipe.carried.some(([u, s]) => u === res.parentQuest.uid && s === res.symbol.name),
    mountCurrentSite: () => {
      log.push(['mount']);
      if (recipe.mount === 'throw') throw new Error('mount');
      return recipe.mount === 'elsewhere' ? 'elsewhere' : true;
    },
  };
  return { recipe, quests, machine, env, log };
}

/** What the Rust side compares: each quest's stamp, Places' marker lists, people's assigned Place and links. */
function state(quests, machine) {
  return quests.map((q) => ({
    state: q.smallerDungeonsState,
    places: [...q.resources.values()]
      .filter((r) => r.isPlace)
      .map((r) => [
        r.symbol.name,
        readMarkers([r.siteDetails.selectedMarker]),
        readMarkers(r.siteDetails.questSpawnMarkers ?? []),
        readMarkers(r.siteDetails.questItemMarkers ?? []),
      ]),
    assigned: [...q.resources.values()].filter((r) => r.isPerson).map((r) => r.assignedPlaceSymbol?.name ?? null),
    links: machine.siteLinks.filter((l) => l.questUID === q.uid).map((l) => l.placeSymbol.name),
  }));
}

for (let k = 0; k < 100; k++) {
  const s = build();
  const report = repairActiveQuests(s.machine, s.env);
  add('repair', [s.recipe], { report, log: s.log, state: state(s.quests, s.machine) });
}
add = second.add;
for (let k = 0; k < 25; k++) {
  const s = build();
  const one = relayQuestOnline(s.quests[0], s.env);
  add('relayOnline', [s.recipe], { moved: one, log: s.log, state: state(s.quests, s.machine) });
}
for (let k = 0; k < 15; k++) {
  const s = build();
  const count = relayOnlineDungeons(s.machine, s.env);
  add('relayOnlineAll', [s.recipe], { count, log: s.log, state: state(s.quests, s.machine) });
}
for (let k = 0; k < 35; k++) {
  const s = build();
  const online = b(0.5);
  const count = relayMovedLayouts(s.machine, s.env, online);
  add('relayMoved', [s.recipe, online], { count, log: s.log, state: state(s.quests, s.machine) });
}
for (let k = 0; k < 45; k++) {
  const s = build();
  const loc = pick(LOCATIONS);
  const mapId = pick([700, 701]);
  const count = relayBuiltDungeon(s.machine, { dungeon: { blocks: [1] }, name: loc }, s.env, mapId);
  add('relayBuilt', [s.recipe, loc, mapId], { count, log: s.log, state: state(s.quests, s.machine) });
}

// the line alone
add = first.add;
for (let k = 0; k < 120; k++) {
  const r = {
    quests: pick([0, 1, 1, 2, 5]),
    people: pick([0, 0, 1, 2]),
    items: pick([0, 0, 1, 3]),
    foes: pick([0, 0, 1, 4]),
    relinked: pick([0, 0, 1, 2]),
    revealed: pick([0, 0, 1, 2]),
    topics: pick([0, 0, 1, 2]),
    failed: pick([0, 0, 0, 1, 2]),
    elsewhere: b(0.3),
  };
  add('text', [r], questRepairText(r));
}
add('text', [null], questRepairText(null));

console.log(`quest_repair: ${first.write('quest_repair.json')} + ${second.write('quest_repair_relays.json')} cases`);

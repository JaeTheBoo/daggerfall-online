// Binds the vendored quests' Places and Persons to the real world (ARENA2's freeware data, the world past the Bay as
// the build stands it - test/systems/quest/r25World.mjs) through the JS quest engine, and writes what the Rust binding
// in crates/dfo-quest/src/bind.rs must reproduce:
//   fixtures/questworld/world.json  the world's answers the binding asked for, keyed by query (the Rust `Places` trait
//                                   replays them; it never reads a game file)
//   fixtures/questworld/runs.json   per scenario (where the questor stands) and quest: the draw sites, and each bound
//                                   Place and Person as a digest (QUEST_FIXTURE_FULL=1 writes them in full)
// The world's answers are recorded at the trait's level, not the JS's: a wrapper around the JS function that answers a
// trait question records the answer and keeps the queries made inside it out of the tape.
// Without ARENA2_PATH (or its files) nothing is written and the Rust test skips.
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const out = join(here, 'fixtures', 'questworld');
const FULL = process.env.QUEST_FIXTURE_FULL === '1';
const ARENA2 = process.env.ARENA2_PATH;
const NEED = ['MAPS.BSA', 'BLOCKS.BSA', 'WOODS.WLD', 'CLIMATE.PAK', 'POLITIC.PAK', 'FACTION.TXT', 'TMAP00I0.IMG', 'TAMRIEL2.IMG', 'ART_PAL.COL'];

if (!ARENA2 || !NEED.every((f) => existsSync(join(ARENA2, f)))) {
  console.log('questworld: ARENA2_PATH not set (or a file missing) - no fixture written');
} else {
  await run();
}

async function run() {
  const imp = (p) => import(pathToFileURL(join(root, p)).href);
  await imp('test/modsOff.js');
  const { loadQuestTables } = await imp('src/systems/quest/tables.js');
  const { resetUid } = await imp('src/systems/quest/quest.js');
  const { Place, townBuildings, siteWorldPixel, siteIndexGives } = await imp('src/systems/quest/place.js');
  const { Person } = await imp('src/systems/quest/person.js');
  const { mapTablePixel } = await imp('src/systems/quest/questReach.js');
  const { QUEST_REACH_TUNING } = await imp('src/systems/quest/questReach.js');
  const { isMainStoryDungeon } = await imp('src/world/dungeon/dungeonTextures.js');
  const { surname, getNameBankOfRegion } = await imp('src/characters/nameHelper.js');
  const { getSeed, setSeed } = await imp('src/formats/dfRandom.js');
  const { standWorldPastBay, questLayerAt } = await imp('test/systems/quest/r25World.mjs');

  const read = (p) => readFileSync(join(root, p), 'utf8').replace(/^﻿/, '');
  {
    const sources = {};
    for (const f of readdirSync(join(root, 'vendor/dfu-quests/Tables'))) {
      if (f.endsWith('.txt')) sources[f.replace('.txt', '')] = read(join('vendor/dfu-quests/Tables', f));
    }
    loadQuestTables(sources);
  }
  mkdirSync(out, { recursive: true });

  const quiet = (fn) => {
    const { warn, log, error } = console;
    console.warn = () => {};
    console.log = () => {};
    console.error = () => {};
    try {
      return fn();
    } finally {
      Object.assign(console, { warn, log, error });
    }
  };

  // ---- the tape ----
  const tape = {}; // key -> answer (pure questions)
  const queues = { surname: [], firstName: [] }; // DFRandom's draws, in call order
  let hush = 0; // > 0 while inside a trait-level answer
  const rec = (key, value) => {
    if (hush <= 0 && !(key in tape)) tape[key] = value;
    return value;
  };
  const hushed = (fn) => {
    hush++;
    try {
      return fn();
    } finally {
      hush--;
    }
  };
  const pixel = (p) => (p ? [p.x, p.y] : null);
  const locSum = (l) =>
    l?.loaded
      ? {
          region: l.regionIndex,
          mapId: l.mapTableData.mapId,
          locationId: l.exterior?.exteriorData?.locationId ?? null,
          regionName: l.regionName,
          name: l.name,
          pixel: pixel(mapTablePixel(l.mapTableData)),
          worldPixel: pixel(siteWorldPixel(l)),
          hasDungeon: !!l.hasDungeon,
          hasExterior: !!l.exterior?.exteriorData,
          buildings: l.exterior?.buildings?.length ?? 0,
          directory: [...new Set((l.exterior?.buildings ?? []).map((b) => b.buildingType))].sort((a, b) => a - b),
        }
      : null;
  const markerPos = (m) => [m.flatPosition.x, m.flatPosition.y, m.flatPosition.z];

  // Place: the trait-level questions it asks
  const P = Place.prototype;
  const wrap = (obj, name, fn) => {
    const orig = obj[name];
    obj[name] = function (...args) {
      return fn.call(this, orig, ...args);
    };
  };
  wrap(P, '_townBuildingsOfType', function (orig, location, blocks, ...rest) {
    if (hush === 0) {
      const mapId = location.mapTableData.mapId;
      if (!(`town:${mapId}` in tape)) {
        const list = [];
        hushed(() => {
          for (const { b, i, summary, buildingKey } of townBuildings(location, blocks)) {
            const { questSpawnMarkers: s, questItemMarkers: it } = this._enumerateBuildingQuestMarkers(b.dfBlock, i);
            list.push([buildingKey, summary.buildingType, summary.factionId ?? 0, summary.nameSeed ?? 0, s?.length ?? 0, it?.length ?? 0]);
          }
        });
        rec(`town:${mapId}`, list);
      }
    }
    return orig.call(this, location, blocks, ...rest);
  });
  wrap(P, '_enumerateDungeonQuestMarkers', function (orig, world, location) {
    const r = hushed(() => orig.call(this, world, location));
    hush -= 1000; // asked inside a fixed site's hushed lookup too: always the trait's question
    const m = (list) => (list ?? []).map((q) => [...markerPos(q), q.dungeonX, q.dungeonZ, q.markerID]);
    try {
      if (hush <= 0) rec(`dungeon:${location.mapTableData.mapId}`, { spawn: m(r.questSpawnMarkers), item: m(r.questItemMarkers) });
    } finally {
      hush += 1000;
    }
    return r;
  });
  wrap(P, '_modsTookKind', function (orig, world, location, p2, p3) {
    return rec(`modsTook:${location?.mapTableData?.mapId}:${p2}:${p3}`, hushed(() => orig.call(this, world, location, p2, p3)));
  });
  wrap(P, '_modsTookKindFromRegion', function (orig, world, r, req) {
    return rec(`modsTookRegion:${r}:${req}:${this.p2}:${this.p3}`, hushed(() => orig.call(this, world, r, req)));
  });
  wrap(P, '_citySites', function (orig, world, location, p2, p3) {
    const list = hushed(() => [...(world.capitalSlicesNear?.(location, (index) => siteIndexGives(index, p2, p3)) ?? [])].map(locSum));
    rec(`slices:${location.mapTableData.mapId}:${p2}:${p3}`, list);
    return orig.call(this, world, location, p2, p3);
  });
  wrap(P, '_getBuildingName', function (orig, world, buildingType, location, summary, buildingKey) {
    const residence = buildingType >= 17 && buildingType <= 20;
    if (!residence) {
      const name = hushed(() => orig.call(this, world, buildingType, location, summary, buildingKey));
      return rec(`bname:${location.mapTableData.mapId}:${summary.nameSeed}:${summary.buildingType}:${summary.factionId ?? 0}`, name);
    }
    const before = getSeed();
    const name = hushed(() => orig.call(this, world, buildingType, location, summary, buildingKey));
    const after = getSeed();
    // the surname the draw made, read again from the same DFRandom state
    setSeed(before);
    const b = getNameBankOfRegion(location.regionIndex);
    rec(`bank:${location.regionIndex}`, b);
    const s = surname(b);
    setSeed(after);
    queues.surname.push(s);
    if (!s) queues.firstName.push(name.replace(/^The /, '').replace(/ Residence$/, ''));
    return name;
  });
  wrap(P, '_setupFixedLocation', function (orig, world) {
    for (const id of [this.p1, this.p1 - 1]) rec(`locid:${id}`, hushed(() => locSum(findQuestLocation(world.maps, id))));
    const r = hushed(() => orig.call(this, world));
    const sd = this.siteDetails;
    if (sd?.siteType === 3) {
      rec(`fixedb:${sd.mapId}:${this.p1}`, { key: sd.buildingKey, spawn: (sd.questSpawnMarkers ?? []).map(markerPos), item: (sd.questItemMarkers ?? []).map(markerPos) });
    }
    return r;
  });

  // Person: the names and banks it asks for
  const Q = Person.prototype;
  wrap(Q, '_assignRace', function (orig, world) {
    const r = orig.call(this, world);
    rec(`bank:${world.currentRegionIndex()}`, this.nameBank);
    return r;
  });
  wrap(Q, '_assignDisplayName', function (orig) {
    const r = orig.call(this);
    const fd = this.factionData;
    const byFaction = (fd?.type === 4 || fd?.type === 0) && fd?.id !== 0;
    if (!byFaction) rec(`pname:${this.nameBank}:${this.npcGender}:${this.nameSeed}`, this.displayName);
    return r;
  });

  /** GetQuestLocation's index (place.js findQuestLocation), the harness's own copy. */
  const idCache = new WeakMap();
  function findQuestLocation(maps, id) {
    let index = idCache.get(maps);
    if (!index) {
      index = new Map();
      for (let r = 0; r < maps.regionCount; r++) {
        const region = maps.getRegion(r);
        if (!region) continue;
        for (let l = 0; l < region.locationCount; l++) {
          const k = maps.readLocationIdFast(r, l);
          if (!index.has(k)) index.set(k, [r, l]);
        }
      }
      idCache.set(maps, index);
    }
    const hit = index.get(id);
    return hit ? maps.getLocation(hit[0], hit[1]) : null;
  }

  /** The world layer's questions, wrapped on the quest world object. */
  function wrapWorld(qw, scenario) {
    const maps = qw.maps;
    const getRegion = maps.getRegion.bind(maps);
    const getLocation = maps.getLocation.bind(maps);
    qw.maps = Object.create(maps, {
      getRegion: {
        value: (r) => {
          const region = getRegion(r);
          if (hush === 0 && !(`region:${r}` in tape)) {
            const rows = [];
            const barred = [];
            for (let i = 0; i < (region?.locationCount ?? 0); i++) {
              const e = region.mapTable[i];
              if (!e) {
                rows.push(null);
                continue;
              }
              rows.push([e.mapId, e.locationType, e.dungeonType, ...(pixel(mapTablePixel(e)) ?? [])]);
              if (isMainStoryDungeon(e.mapId)) barred.push(e.mapId);
            }
            rec(`region:${r}`, region ? { name: region.name, rows, barred } : null);
          }
          return region;
        },
      },
      getLocation: { value: (r, i) => { const l = getLocation(r, i); if (hush === 0) rec(`loc:${r}:${i}`, locSum(l)); return l; } },
    });
    const fact = (name, key = () => name) => {
      const orig = qw[name];
      if (!orig) return;
      qw[name] = (...a) => {
        const v = orig(...a);
        if (hush === 0) {
          const k = key(...a);
          if (!(k in scenario.facts)) scenario.facts[k] = v ?? null;
        }
        return v;
      };
    };
    for (const n of ['currentRegionPeople', 'currentRegionCourt', 'currentRegionFaction', 'currentRegionVampireClan', 'playerVampireClan', 'currentRegionRace', 'currentRegionName']) fact(n);
    const facOf = (f) => (f ? { id: f.id, parent: f.parent ?? 0, type: f.type, name: f.name ?? '', race: f.race ?? 0, flat1: f.flat1 ?? 0, flat2: f.flat2 ?? 0 } : null);
    const gf = qw.getFactionData;
    qw.getFactionData = (id) => { const f = gf(id); rec(`faction:${id}`, facOf(f)); return f; };
    const ft = qw.findFactionsOfType;
    qw.findFactionsOfType = (t) => { const l = ft(t); rec(`ftype:${t}`, l.map((f) => f.id)); return l; };
    const hasOwn = qw.isHouseOwned;
    qw.isHouseOwned = (k) => { const v = hasOwn(k); if (v) rec(`owned:${k}`, true); return v; };
    const home = qw.isPlayerHome;
    qw.isPlayerHome = (m, k) => { const v = home(m, k); if (v) rec(`home:${m}:${k}`, true); return v; };
    const fc = qw.flatCaption;
    qw.flatCaption = (a, r) => rec(`flat:${a}:${r}`, fc(a, r) ?? null);
    const sir = qw.siteIndexRefuses;
    qw.siteIndexRefuses = (r, i, gives) => {
      let seen = null;
      const v = sir(r, i, (index) => ((seen = index.map((s) => [s.buildingType, s.factionId ?? 0, s.buildingKey])), gives(index)));
      if (hush === 0) rec(`slice:${r}:${i}`, seen);
      return v;
    };
  }

  // ---- the run ----
  const world = await standWorldPastBay(ARENA2);
  QUEST_REACH_TUNING.override = true; // Nearby quests, the game's default

  function mulberry32(seed) {
    let a = seed >>> 0;
    return () => {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }
  function drawSite() {
    for (const line of new Error().stack.split('\n').slice(2)) {
      const m = /at (?:[A-Za-z0-9_$]+\.)?([A-Za-z0-9_$<>]+) .*systems\/quest\/([A-Za-z]+)\.js/.exec(line);
      if (m) return `${m[2]}.${m[1]}`;
    }
    return 'other';
  }
  const canonical = (v) =>
    Array.isArray(v)
      ? `[${v.map(canonical).join(',')}]`
      : v && typeof v === 'object'
        ? `{${Object.keys(v).sort().filter((k) => v[k] !== undefined).map((k) => `${JSON.stringify(k)}:${canonical(v[k])}`).join(',')}}`
        : JSON.stringify(v ?? null);
  function digest(v) {
    if (FULL) return v;
    let h = 0xcbf29ce484222325n;
    for (const b of Buffer.from(canonical(v), 'utf8')) h = ((h ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
    return `fnv:${h.toString(16).padStart(16, '0')}`;
  }
  const num = (v) => Math.round(v * 1e6); // micro-units, an integer both sides print alike
  const markers = (list) => (list ?? []).map((m) => [...markerPos(m).map(num), m.dungeonX, m.dungeonZ, m.markerID]);
  function placeOut(p) {
    const sd = p.siteDetails;
    if (sd?.siteType === 3 && (sd.questSpawnMarkers?.length || sd.questItemMarkers?.length) && !(`fixedb:${sd.mapId}:${p.p1}` in tape)) {
      rec(`bmark:${sd.mapId}:${sd.buildingKey}`, [(sd.questSpawnMarkers ?? []).map(markerPos), (sd.questItemMarkers ?? []).map(markerPos)]);
    }
    const site = sd
      ? {
          siteType: sd.siteType, mapId: sd.mapId, locationId: sd.locationId ?? null, regionIndex: sd.regionIndex, regionName: sd.regionName,
          locationName: sd.locationName, worldPixel: pixel(sd.worldPixel), buildingKey: sd.buildingKey, buildingName: sd.buildingName ?? null,
          magic: sd.magicNumberIndex, nearSite: !!sd.nearSite, layout: sd.layout ?? null, spawn: markers(sd.questSpawnMarkers), item: markers(sd.questItemMarkers),
        }
      : null;
    const macros = [1, 2, 3, 4].map((k) => { try { return quiet(() => p.expandMacro(k)); } catch { return '!'; } });
    return { kind: 'place', symbol: p.symbol.name, p2: p.p2, site, macros, here: quiet(() => p.isPlayerHere()) };
  }
  function personOut(p) {
    const macros = [1, 2, 3, 4, 5, 6].map((k) => { try { return quiet(() => p.expandMacro(k)); } catch { return '!'; } });
    return {
      kind: 'person', symbol: p.symbol.name, factionId: p.factionData?.id ?? null, tableKey: p.factionTableKey, race: p.race, factionRace: p.factionRace,
      bank: p.nameBank, gender: p.npcGender, face: p.faceIndex, seed: p.nameSeed, name: p.displayName, questor: p.isQuestor,
      individual: p.isIndividualNPC, atHome: p.isIndividualAtHome, home: p.homePlaceSymbol?.name ?? null, macros,
    };
  }

  // Where the questor stands: a guild hall of Daggerfall (the Bay), the street of Solitude and of Mournhold (past the
  // Bay), and the wilderness off Daggerfall's walls (no town: a local site cannot be had there).
  const findHall = (loc, type) => {
    const blocks = [];
    const ex = loc.exterior.exteriorData;
    for (let y = 0; y < ex.height; y++) for (let x = 0; x < ex.width; x++) blocks.push({ dfBlock: world.blocks.getBlockByName(world.maps.getRmbBlockName(loc, x, y)), x, y });
    for (const { summary, buildingKey } of townBuildings(loc, blocks)) if (summary.buildingType === type) return { buildingKey, buildingType: type, factionId: summary.factionId ?? 0, name: 'hall' };
    return null;
  };
  const { standAt } = world.places.provinceQuestPlaces;
  const dag = world.maps.getLocationByName('Daggerfall', 'Daggerfall');
  const dagPixel = mapTablePixel(dag.mapTableData);
  const scenarios = [
    { name: 'daggerfall-hall', pixel: dagPixel, location: dag, inside: { building: findHall(dag, 11) }, factionId: 41 },
    { name: 'solitude-street', pixel: { x: 1569, y: -430 }, location: standAt(1569, -430), inside: null, factionId: 0 },
    { name: 'mournhold-street', pixel: { x: 3293, y: 550 }, location: standAt(3293, 550), inside: null, factionId: 0 },
    { name: 'daggerfall-wild', pixel: { x: dagPixel.x + 3, y: dagPixel.y + 3 }, location: null, inside: null, factionId: 0 },
  ];
  const names = readdirSync(join(root, 'vendor/dfu-quests/Quests')).filter((f) => f.endsWith('.txt')).map((f) => f.slice(0, -4)).sort();
  const runs = [];
  for (const sc of scenarios) {
    const L = await questLayerAt(world, { pixel: sc.pixel, location: sc.location });
    L.state.inside = sc.inside;
    const scenario = { name: sc.name, factionId: sc.factionId, facts: {}, quests: [] };
    wrapWorld(L.questWorld, scenario);
    const qw = L.questWorld;
    const npc = { hash: 1, mapID: sc.location?.mapTableData?.mapId ?? 0, nameSeed: 7, buildingKey: sc.inside?.building?.buildingKey ?? 0, factionID: sc.factionId || 1, gender: 1 };
    Object.assign(scenario, {
      current: locSum(qw.currentLocation()),
      regionIndex: qw.currentRegionIndex(),
      locationIndex: qw.currentLocationIndex(),
      playerPixel: pixel(qw.playerPixel()),
      inside: sc.inside?.building ? { building: sc.inside.building } : null,
      inRect: !sc.inside,
      npc,
    });
    let prev = null;
    let seed = 1;
    for (const name of names) {
      resetUid();
      L.machine.quests.clear();
      if (prev) L.machine.quests.set(prev.uid, prev);
      L.machine.setLastNPCClicked(npc);
      const draws = [];
      const dice = mulberry32(seed++);
      const rolls = () => {
        const v = dice();
        draws.push(drawSite());
        return v;
      };
      const lines = read(`vendor/dfu-quests/Quests/${name}.txt`).split(/\r?\n/);
      let error = null;
      const warn = console.warn;
      console.warn = (m) => {
        if (typeof m === 'string' && m.startsWith('[quest] Parsing quest FAILED!')) error = m.split('\n').slice(1).join('\n');
      };
      const log = console.log;
      console.log = () => {};
      let quest;
      try {
        quest = L.machine.parseQuestForLists(lines, sc.factionId, { rolls });
      } finally {
        console.warn = warn;
        console.log = log;
      }
      const res = quest ? [...quest.resources.values()].filter((r) => r.isPlace || r.isPerson).map((r) => (r.isPlace ? placeOut(r) : personOut(r))) : null;
      const rle = [];
      for (const d of draws) {
        if (rle.length && rle[rle.length - 1][0] === d) rle[rle.length - 1][1]++;
        else rle.push([d, 1]);
      }
      scenario.quests.push({ name, seed: seed - 1, draws: rle, error, order: quest ? [...quest.resources.values()].map((r) => r.symbol.name) : null, bound: res ? res.map(digest) : null });
      prev = quest ?? null; // the quest before stands in the machine: its sites are kept off
    }
    runs.push(scenario);
  }
  QUEST_REACH_TUNING.override = null;
  writeFileSync(join(out, 'world.json'), JSON.stringify({ tape, queues }));
  writeFileSync(join(out, 'runs.json'), JSON.stringify(runs));
}

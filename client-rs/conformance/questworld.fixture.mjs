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
const NEED = ['MAPS.BSA', 'BLOCKS.BSA', 'WOODS.WLD', 'CLIMATE.PAK', 'POLITIC.PAK', 'FACTION.TXT', 'TMAP00I0.IMG', 'TAMRIEL2.IMG', 'ART_PAL.COL', 'TEXT.RSC'];

if (!ARENA2 || !NEED.every((f) => existsSync(join(ARENA2, f)))) {
  console.log('questworld: ARENA2_PATH not set (or a file missing) - no fixture written');
} else {
  await run();
}

async function run() {
  const imp = (p) => import(pathToFileURL(join(root, p)).href);
  await imp('test/modsOff.js');
  const { loadQuestTables } = await imp('src/systems/quest/tables.js');
  const { resetUid, Quest } = await imp('src/systems/quest/quest.js');
  const { Place, townBuildings, siteWorldPixel, siteIndexGives } = await imp('src/systems/quest/place.js');
  const { Person } = await imp('src/systems/quest/person.js');
  const { mapTablePixel } = await imp('src/systems/quest/questReach.js');
  const { QUEST_REACH_TUNING } = await imp('src/systems/quest/questReach.js');
  const { isMainStoryDungeon } = await imp('src/world/dungeon/dungeonTextures.js');
  const { surname, getNameBankOfRegion } = await imp('src/characters/nameHelper.js');
  const { getSeed, setSeed } = await imp('src/formats/dfRandom.js');
  const { standWorldPastBay, questLayerAt } = await imp('test/systems/quest/r25World.mjs');
  // the message macros (crates/dfo-quest/src/macros.rs) and what they read outside the quest
  const { expandQuestMessage, macroTableCoverage } = await imp('src/systems/quest/questMacros.js');
  const { Item } = await imp('src/systems/quest/item.js');
  const { Foe } = await imp('src/systems/quest/foe.js');
  const { itemLongName, shownItemName } = await imp('src/systems/item/itemInfo.js');
  const { isParchment } = await imp('src/systems/useItem.js');
  const { TextRsc } = await imp('src/formats/textRsc.js');
  const { srand, randomRangeInclusive } = await imp('src/formats/dfRandom.js');
  const { personName, randomPersonName } = await imp('src/characters/personNames.js');
  const { fullName, getNameBank, getRandomNameBank } = await imp('src/characters/nameHelper.js');
  const { REGION_TEMPLES } = await imp('src/formats/mapsFile.js');
  const { REGION_NAMES, isProvinceRegion } = await imp('src/formats/mapsTables.js');
  const { enemyDisplayName } = await imp('src/characters/enemy/enemyBasics.js');
  const { liveStat } = await imp('src/systems/statMods.js');
  const { SKILL_NAMES, permanentSkillValue } = await imp('src/systems/skills.js');
  const F = await imp('src/combat/formulas.js');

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
  // ---- the macros' tape: what the world answers the message macros, in call order where it draws ----
  Object.assign(queues, { mints: [], monster: [], text: [], tavern: [], fullName: [], surname2: [], engine: [], travel: [] });
  // a clock's trip (World::quest_travel_seconds) is the host's to measure: the quest's own seams answer in call order
  for (const [prop, call] of [
    ['travelSeconds', (fn, a) => [null, !!a?.home, fn(a)]],
    ['travelSecondsTo', (fn, p) => [p?.symbol?.name ?? null, false, fn(p)]],
  ]) {
    Object.defineProperty(Quest.prototype, prop, {
      configurable: true,
      set(fn) {
        this[`_${prop}`] = fn;
      },
      get() {
        const fn = this[`_${prop}`];
        return (a) => {
          const [place, home, v] = call((x) => hushed(() => fn(x)), a);
          queues.travel.push([place, home, v ?? null]);
          return v;
        };
      },
    });
  }
  const seeded = (seed) => {
    let a = seed >>> 0;
    return () => {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  };
  const engine = seeded(77);
  let inEngine = false;
  // UnityEngine.Random, seeded: a quest letter's variant is the trait's engine roll; %ln's seed is answered whole
  Math.random = () => {
    const v = engine();
    if (inEngine) return v;
    const stack = new Error().stack;
    if (stack.includes('questLetterName')) queues.engine.push(v);
    else if (stack.includes('getRandomNameBank')) {
      inEngine = true;
      const saved = getSeed();
      const mr = Math.random;
      Math.random = () => v;
      try {
        queues.surname2.push(surname(getRandomNameBank()));
      } finally {
        Math.random = mr;
        setSeed(saved);
        inEngine = false;
      }
    }
    return v;
  };
  let currentDraws = null; // the quest being parsed: its draws' sites
  const IP = Item.prototype;
  const itemSet = IP.setResource;
  IP.setResource = function (line) {
    const at = currentDraws?.length ?? 0;
    itemSet.call(this, line);
    const it = this.daggerfallUnityItem;
    if (this.isGold || !it) return;
    const sites = (currentDraws ?? []).slice(at);
    const name = this.artifact
      ? (it.shortName ?? shownItemName(it) ?? null)
      : (quiet(() => itemLongName(it, { differentiatePlantIngredients: false, getQuest: () => null })) || it.name || it.shortName || null);
    queues.mints.push({ sites, name, parchment: !!isParchment(it) });
  };
  const FP = Foe.prototype;
  const foeName = FP._setFoeName;
  FP._setFoeName = function (world) {
    const range = this._range;
    let seed = null;
    this._range = (n) => (seed = range.call(this, n));
    try {
      foeName.call(this, world);
    } finally {
      delete this._range;
    }
    rec(`enemy:${this.foeType}`, enemyDisplayName(this.foeType) ?? null);
    if ((this.foeType & 128) === 0) queues.monster.push(this.displayName);
    else rec(`pname:${getNameBankOfRegion(world.currentRegionIndex())}:${this.humanoidGender}:${seed}`, this.displayName);
  };
  const keepSeed = (fn) => {
    const saved = getSeed();
    try {
      return fn();
    } finally {
      setSeed(saved);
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
    const facOf = (f) => (f ? { id: f.id, parent: f.parent ?? 0, type: f.type, name: f.name ?? '', race: f.race ?? 0, flat1: f.flat1 ?? 0, flat2: f.flat2 ?? 0, children: [...(f.children ?? [])], ruler: f.ruler ?? 0, rulerNameSeed: f.rulerNameSeed ?? 0 } : null);
    // the message macros' world: keyed where the answer is the world's alone, a scenario's fact where it is where the
    // player stands, a queue where the world draws
    const sfact = (k, v) => {
      if (hush <= 0 && !(k in scenario.facts)) scenario.facts[k] = v ?? null;
      return v;
    };
    const lcd = qw.locationCompassDirection;
    qw.locationCompassDirection = (place) => sfact(`compass:${place?.siteDetails?.locationName ?? ''}`, lcd(place));
    const bcd = qw.buildingCompassDirection;
    qw.buildingCompassDirection = (key) => {
      let v;
      try {
        v = bcd(key);
      } catch {
        v = null; // the test host has no talk window
      }
      return sfact(`bcompass:${key}`, v);
    };
    for (const m of ['currentBuildingName', 'factionNPC', 'factionNPCAlly', 'factionNPCEnemy', 'factionName', 'factionPC', 'locationRevealedByMapItem', 'legalRepNow', 'playerVampireClanName', 'showClocksAsCountdown', 'currentLocationType']) {
      const orig = qw[m];
      if (typeof orig !== 'function') continue;
      qw[m] = (...a) => sfact(m, orig(...a));
    }
    const tav = qw.randomTavernName;
    qw.randomTavernName = (...a) => {
      const v = tav(...a);
      if (hush <= 0) queues.tavern.push(v ?? null);
      return v;
    };
    qw.getRandomText = (id) => {
      const v = textRsc.randomTextById(id, textPick);
      if (hush <= 0) queues.text.push([id, v]);
      return v;
    };
    const ffr = qw.findFactionByTypeAndRegion;
    qw.findFactionByTypeAndRegion = (t, r) => {
      const f = ffr(t, r);
      rec(`ftr:${t}:${r}`, facOf(f));
      // %rn's random full name, drawn next from DFRandom's running state when no Individual rules the region
      if (new Error().stack.includes('%rn') && !(f?.children ?? []).some((c) => gf(c)?.type === 4)) {
        queues.fullName.push(keepSeed(() => randomPersonName(getNameBankOfRegion(qw.currentRegionIndex()))));
      }
      return f;
    };
    const lord = qw.lordNameForFaction;
    qw.lordNameForFaction = (id, old = false) => rec(`lord:${id}:${!!old}`, lord(id, old) ?? null);
    qw.oldLeaderFate = (i) => FATES[i];
    const gri = maps.getRegionIndex?.bind(maps);
    if (gri) Object.defineProperty(qw.maps, 'getRegionIndex', { value: (n) => rec(`rindex:${n}`, gri(n) ?? null) });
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

  // ---- the player and the world's own words the macros read ----
  const textRsc = new TextRsc().load(new Uint8Array(readFileSync(join(ARENA2, 'TEXT.RSC'))));
  const textPick = seeded(91);
  const FATES = ['was exiled', 'was murdered', 'died in battle', 'abdicated', 'vanished']; // the fixture's own stand-ins
  const SKY = 523530 * 60 + 7 * 86400 + 3 * 3600 + 17 * 60; // a week and three hours past the classic start
  const ENTITY = {
    stats: { strength: 62, intelligence: 71, willpower: 58, agility: 47, endurance: 66, personality: 39, speed: 55, luck: 50 },
    magicka: 37,
    maxMagicka: 142,
    career: { primarySkills: [29, 27, 5] },
    skills: { 29: 100, 27: 64, 5: 41 },
  };
  const FACTION_RACE_KEYS = { 0: 'Nord', 1: 'Khajiit', 2: 'Redguard', 3: 'Breton', 4: 'Argonian', 5: 'WoodElf', 6: 'HighElf', 7: 'DarkElf' };
  {
    const e = ENTITY;
    tape.entity = {
      magicka: e.magicka,
      maxMagicka: e.maxMagicka,
      maxEncumbrance: F.entityMaxEncumbrance(e),
      willpower: liveStat(e, 'willpower'),
      toHit: F.toHitModifier(liveStat(e, 'agility')),
      damage: F.damageModifier(liveStat(e, 'strength')),
      hitPoints: F.hitPointsModifier(liveStat(e, 'endurance')),
      healingRate: F.healingRateModifier(liveStat(e, 'endurance')),
      primary: e.career.primarySkills.map((id) => [SKILL_NAMES[id] ?? String(id), permanentSkillValue(e, id)]),
    };
    tape.fates = FATES;
    tape.player = { name: 'Lysandra Vael', race: 'Dark Elf', gender: 1, sky: SKY, gold: 1234 };
  }
  const PROBE = [...macroTableCoverage().handled, ...macroTableCoverage().nulls, '%zzq'];
  const probeTokens = (quest) => [
    ...PROBE.map((text) => ({ formatting: 0, text })),
    ...[...quest.resources.values()].map((r) => {
      const n = r.symbol.name;
      return { formatting: 0, text: `_${n}_ __${n}_ ___${n}_ ____${n}_ =${n}_ ==${n}_ =#${n}_` };
    }),
  ];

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
    let reveals = null;
    Object.assign(L.machine.deps, {
      playerName: () => tape.player.name,
      playerRaceName: () => tape.player.race,
      playerGender: () => (tape.player.gender === 1 ? 'female' : 'male'),
      playerEntity: ENTITY,
      skySeconds: () => tape.player.sky,
      getGoldPieces: () => tape.player.gold,
      addDialog: (_uid, symbol, kind) => reveals?.push([symbol, kind]),
    });
    {
      const r = qw.currentRegionIndex();
      scenario.facts.rtemple = REGION_TEMPLES[r] ?? 0;
      scenario.facts.province = isProvinceRegion(r) ? REGION_NAMES[r] : null;
      scenario.probe = PROBE;
      rec(`bank:${r}`, getNameBankOfRegion(r));
      const region = qw.maps.getRegion(r);
      const here = qw.currentLocationIndex() ?? -1;
      const i = (region?.mapTable ?? []).findIndex((row, k) => k !== here && row?.locationType === 0);
      if (i >= 0) scenario.facts[`mapname:${r}:${i}`] = region.mapNames?.[i] ?? null;
      const fd = qw.getFactionData(qw.currentRegionFaction());
      const g = ((fd?.ruler ?? 0) + 1) % 2;
      const seed = (fd?.rulerNameSeed ?? 0) & 0xffff;
      const bank = getNameBank(FACTION_RACE_KEYS[fd?.race ?? 0]);
      rec(`cfull:${bank}:${g}:${seed}`, keepSeed(() => (srand(seed), fullName(bank, g))));
    }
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
      currentDraws = draws;
      try {
        quest = L.machine.parseQuestForLists(lines, sc.factionId, { rolls });
      } finally {
        console.warn = warn;
        console.log = log;
        currentDraws = null;
      }
      // every message of the quest, every variant, expanded in script order, then the probe
      let messages = null;
      if (quest) {
        const uid = quest.uid;
        const r = qw.currentRegionIndex();
        const bank = getNameBankOfRegion(r ?? -1);
        rec(`sname:${bank}:coin:${uid >>> 0}`, keepSeed(() => (srand(uid), personName(bank, randomRangeInclusive(0, 1) === 1 ? 1 : 0))));
        rec(`sname:${bank}:1:${uid >>> 0}`, keepSeed(() => (srand(uid), personName(bank, 1))));
        rec(`sname:${bank}:0:${(uid + 3457) >>> 0}`, keepSeed(() => (srand(uid + 3457), personName(bank, 0))));
        reveals = [];
        const texts = [];
        const expand = (id, tokens) => {
          quest.currentLogMessageId = id;
          try {
            quiet(() => expandQuestMessage(quest, tokens, true));
            quest.currentLogMessageId = -1;
            return tokens.map((t) => t.text);
          } catch (e) {
            return { error: String(e?.message ?? e) };
          }
        };
        for (const m of quest.messages.values()) {
          for (let v = 0; v < m.variants.length; v++) texts.push([m.id, v, expand(m.id, m.variants[v].tokens.map((t) => ({ ...t })))]);
        }
        texts.push(['probe', 0, expand(-1, probeTokens(quest))]);
        messages = { texts, reveals };
        reveals = null;
      }
      const res = quest ? [...quest.resources.values()].filter((r) => r.isPlace || r.isPerson).map((r) => (r.isPlace ? placeOut(r) : personOut(r))) : null;
      const rle = [];
      for (const d of draws) {
        if (rle.length && rle[rle.length - 1][0] === d) rle[rle.length - 1][1]++;
        else rle.push([d, 1]);
      }
      scenario.quests.push({ name, seed: seed - 1, uid: quest?.uid ?? null, draws: rle, error, order: quest ? [...quest.resources.values()].map((r) => r.symbol.name) : null, bound: res ? res.map(digest) : null, messages: messages ? digest(messages) : null });
      prev = quest ?? null; // the quest before stands in the machine: its sites are kept off
    }
    runs.push(scenario);
  }
  QUEST_REACH_TUNING.override = null;
  writeFileSync(join(out, 'world.json'), JSON.stringify({ tape, queues }));
  writeFileSync(join(out, 'runs.json'), JSON.stringify(runs));
}

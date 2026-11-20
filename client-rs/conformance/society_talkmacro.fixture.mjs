// The talk system's macros, sessions and world reads (crates/dfo-society: talk_macros, talk_session, talk_world,
// talk_buildings). Each case runs through the real JS and is written down for tests/talkmacro.rs to match exactly.
// The talk partner, the answer pipeline and the world's global rows are stubs whose every answer and call is
// written down too, so the Rust stubs can replay them. Nothing here reads ARENA2.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as tm from '../../src/systems/talk/talkMacros.js';
import * as ts from '../../src/systems/talk/talkSession.js';
import * as tk from '../../src/systems/talk/talk.js';
import * as tt from '../../src/systems/talk/talkTopics.js';
import { getMacroValue, setMacroWorld } from '../../src/systems/quest/questMacros.js';
import { srand } from '../../src/formats/dfRandom.js';
import { fullName, getNameBank } from '../../src/characters/nameHelper.js';
import { liveStat } from '../../src/systems/statMods.js';
import { skillValue } from '../../src/systems/skills.js';
import { racialSuppressCrime } from '../../src/systems/lycanthropy.js';
import { setCrimeGuildClock } from '../../src/systems/crimeGuilds.js';
import { setWorldDataDoor } from '../../src/formats/worldData/worldDataDoor.js';
import { generateBuildingName } from '../../src/world/buildingNames.js';
import { REGION_NAMES } from '../../src/formats/mapsTables.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'society_talkmacro');
mkdirSync(out, { recursive: true });
const write = (name, data) => writeFileSync(join(out, name), JSON.stringify(data));

// The cases' own generator (mulberry32), so every run writes the same fixtures.
const caseRng = (s) => {
  let a = s >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
};
const R = caseRng(0x7a1c3);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (list) => list[Math.floor(R() * list.length)];
const chance = (p) => R() < p;
const nul = (v) => (v === undefined ? null : v);

// Math.random rides the case generator too, so a world row that rolls one is the same every run.
Math.random = caseRng(0x51);

// ─── THE TABLE ────────────────────────────────────────────────────────────────────────────────────────────────────────
// Each row asked with a source that answers every method by its name: which method a row reads, and whether its
// answer is capitalised.
const table = tm.MACRO_SYMBOLS.map((sym) => {
  const calls = [];
  const source = new Proxy({}, { get: (_, m) => (typeof m === 'string' ? () => (calls.push(m), 'x' + m) : undefined) });
  const v = getMacroValue(sym, { source }, {});
  return [sym, calls.length ? calls[0] : null, v, calls.length];
});
const rowOf = Object.fromEntries(table.map(([s, m, v]) => [s, v.endsWith('[unhandled]') ? 'null' : m === 'guildTitle' ? 'title' : m ? 'source' : 'world']));

// ─── THE GLOBALS ──────────────────────────────────────────────────────────────────────────────────────────────────────
// Two worlds: one with a player and a place, one with nothing. A row whose answer moves with the random streams
// (a drawn surname) is left out of every case: its answer is the world's, not the talk's.
const HOOKS = [
  {
    playerName: () => 'Wobbles Ironfoot',
    playerRaceName: () => 'Dark Elf',
    playerGender: () => 'male',
    getGoldPieces: () => 317,
    nowSeconds: () => (1 * 1440 + 65) * 60,
    world: {
      currentLocation: () => ({ loaded: true, name: 'Daggerfall' }),
      maps: { getRegion: () => ({ name: 'Betony' }) },
      currentRegionIndex: () => 17,
      currentLocationType: () => 0,
      currentRegionRace: () => 1,
      legalRepNow: () => 11,
      factionNPCAlly: () => 'the allies',
      factionNPCEnemy: () => 'the enemies',
      factionPC: () => 'the PC faction',
      factionName: () => 'Kynareth',
    },
  },
  {},
  // a talk window with a pipeline mounts a world, so a host with none still has an empty one
  { world: {} },
];
const globalRows = tm.MACRO_SYMBOLS.filter((s) => rowOf[s] === 'world' || rowOf[s] === 'title');
const answerAll = (hooks, seed) => {
  Math.random = caseRng(seed);
  return globalRows.map((s) => {
    srand(seed);
    try {
      return getMacroValue(s, null, hooks);
    } catch {
      return 'THROW';
    }
  });
};
const globals = HOOKS.map((h) => answerAll(h, 3));
const stable = globalRows.filter((s, i) => HOOKS.every((h, v) => answerAll(h, 9)[i] === globals[v][i] && globals[v][i] !== 'THROW'));
const globalsOut = globals.map((list) => Object.fromEntries(globalRows.map((s, i) => [s, list[i]]).filter(([s]) => stable.includes(s))));
const usable = tm.MACRO_SYMBOLS.filter((s) => rowOf[s] !== 'world' && rowOf[s] !== 'title' ? true : stable.includes(s));

// ─── THE TALK CASES ───────────────────────────────────────────────────────────────────────────────────────────────────
const QT = [undefined, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const KEY_TYPES = [undefined, 'Building', 'Person', 'Thing', 'Organization', 'Work', 'QuestTopic', 'Other'];
const RACES = [undefined, '', 'Nord', 'Breton', 'Khajiit', 'DarkElf', 'Argonian', 'Imperial'];
const maybe = (v, p = 0.15) => (chance(p) ? pick([null, undefined]) : v);

function makeCase() {
  const c = {
    hooks: int(0, 1),
    pipeline: chance(0.8)
      ? {
          item: chance(0.8) ? { questionType: pick(QT), caption: maybe(pick(['The Bank', 'Work', 'a ring'])) } : null,
          greeting: pick([undefined, null, '', 'Gretta Moss']),
          keyType: pick(KEY_TYPES),
          keySubject: maybe(pick(['The Gilded Mug', 'Lord Kain', 'the dagger'])),
          mark: chance(0.5),
          regional: maybe('Wayrest'),
          nulls: chance(0.2),
        }
      : null,
    session: chance(0.8)
      ? {
          npcRace: pick(RACES),
          questorName: maybe('Ulfric Brandt'),
          questorLocation: maybe('the Fighters Guild'),
          reaction: chance(0.7) ? int(-40, 60) : undefined,
          nameNPC: chance(0.7) ? pick(['Hilda', '']) : undefined,
        }
      : null,
    seams: {
      fullName: chance(0.85),
      randomFullName: chance(0.85),
      randomText: chance(0.85),
      localizedText: chance(0.3),
      raceOfCurrentRegion: chance(0.8) ? pick(['Breton', 'Redguard', '', null]) : undefined,
      factionRaceId: chance(0.85),
      bumpSeed: chance(0.85),
      questorGender: chance(0.85) ? pick([0, 1, null]) : undefined,
      playerGender: chance(0.5) ? pick(['male', 'female']) : undefined,
      toneIndex: chance(0.6) ? pick([0, 1, 2]) : undefined,
    },
  };
  return c;
}

const FACTION_RACE = { Nord: 0, Khajiit: 1, Redguard: 2, Breton: 3, Argonian: 4, WoodElf: 5, HighElf: 6, DarkElf: 7 };

/** The JS context for a case, its every call written to `log`. */
function makeCtx(c, log) {
  const s = c.seams;
  const n = { fn: 0, rfn: 0 };
  const ctx = { hooks: HOOKS[c.hooks] };
  if (c.pipeline) {
    const p = c.pipeline;
    const v = (tag) => (p.nulls ? null : tag);
    ctx.pipeline = {
      currentQuestionListItem: p.item,
      greetingNameNPC: p.greeting,
      currentKeySubjectType: p.keyType,
      currentKeySubject: p.keySubject,
      markLocationOnMap: p.mark,
      locationOfRegionalBuilding: p.regional,
      getKeySubjectLocationCompassDirection: () => (log.push('compass'), v('north')),
      getKeySubjectBuildingHint: () => (log.push('buildingHint'), v('bh')),
      getKeySubjectPersonHint: () => (log.push('personHint'), v('ph')),
      getDialogHint: () => (log.push('dialogHint'), v('dh')),
      getDialogHint2: () => (log.push('dialogHint2'), v('dh2')),
      getOrganizationInfo: () => (log.push('orgInfo'), v('org')),
      getWorkString: () => (log.push('work'), v('work')),
      markKeySubjectLocationOnMap: () => log.push('mark'),
      getHonoric: (g) => (log.push(`honoric:${g}`), v(`hon:${g}`)),
      getPCGreetingOrFollowUpText: (tone, reaction, name) => (log.push(`pcg:${tone}:${reaction}:${name}`), v(`pcg:${tone}:${reaction}:${name}`)),
    };
  }
  if (c.session) {
    const z = c.session;
    ctx.session = {
      npcData: { race: z.npcRace },
      getQuestorName: () => z.questorName,
      getQuestorLocation: () => z.questorLocation,
      reactionToPlayer: z.reaction,
      nameNPC: z.nameNPC,
    };
  }
  if (s.fullName) ctx.fullName = (g) => (log.push(`fullName:${g}`), `${g}-name#${++n.fn}`);
  if (s.randomFullName) ctx.randomFullName = () => (log.push('randomFullName'), `stranger#${++n.rfn}`);
  if (s.randomText) ctx.randomText = (id) => (log.push(`randomText:${id}`), `text:${id}`);
  if (s.localizedText) ctx.localizedText = (k) => (k.startsWith('pronounH') ? `L:${k}` : null);
  if (s.raceOfCurrentRegion !== undefined) ctx.raceOfCurrentRegion = () => s.raceOfCurrentRegion;
  if (s.factionRaceId) ctx.factionRaceId = (race) => (log.push(`factionRaceId:${race}`), FACTION_RACE[race] ?? null);
  if (s.bumpSeed) ctx.bumpSeed = (d) => log.push(`bump:${d}`);
  if (s.questorGender !== undefined) ctx.questorGender = () => s.questorGender;
  if (s.playerGender !== undefined) ctx.playerGender = () => s.playerGender;
  if (s.toneIndex !== undefined) ctx.toneIndex = () => s.toneIndex;
  return ctx;
}

const UNKNOWN = ['%zz', '%2com', '%pql', '%'];
const talk = [];
for (let i = 0; i < 220; i++) {
  const c = makeCase();
  const log = [];
  const ctx = makeCtx(c, log);
  // the talk rows every case, the whole table for a few
  const syms = i < 4 ? [...usable, ...UNKNOWN] : [...tm.TALK_MACROS, '%1com', '%hnr', '%fcn', '%key', '%loc', '%pct', '%lev', ...Array.from({ length: 8 }, () => pick(usable)), pick(UNKNOWN)];
  const values = syms.map((sym) => {
    log.length = 0;
    const h = tm.talkMacroHandlers(ctx);
    const v = sym in h ? h[sym]() : `${sym}[undefined]`;
    return [sym, nul(v), [...log]];
  });
  // a record's walk: one value per symbol per call, the pipe eaten
  const tokens = [{ text: '%fn met %fn and %mn|s %g3 %2com. %G said "%oth"' }, { text: '%key|s %loc, %hnt? %di' }, { text: null }];
  log.length = 0;
  const copy = tokens.map((t) => ({ ...t }));
  tm.expandTalkMacros(copy, tm.talkMacroHandlers(ctx));
  const walk = [copy.map((t) => nul(t.text)), [...log]];
  log.length = 0;
  const box = [tm.expandMessageBoxTokens(tokens, ctx).map((t) => nul(t.text)), [...log]];
  log.length = 0;
  ctx.randomTokens = (id) => [{ text: `%n says ${id}` }, { text: '' }, { text: ' %pqn at %pqp %2com.' }];
  const record = [tm.expandRandomTextRecord(7, ctx), [...log]];
  talk.push({ c: JSON.parse(JSON.stringify(c, (k, v) => (v === undefined ? '__u' : v))), values, walk, box, record });
}

// ─── THE ATTRIBUTE BOXES ──────────────────────────────────────────────────────────────────────────────────────────────
const STATS = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];
const statRows = [];
for (let i = 0; i < 60; i++) {
  const entity = { stats: Object.fromEntries(STATS.map((k) => [k, pick([0, 9, 10, 35, 50, 89, 90, 99, 100, 1000, int(0, 120)])])) };
  const rows = [
    '%ark %str is %ark',
    pick(['%int and %ark', '%luc%ark', '%spd %ark %agi %ark', '%dam %enc %spc %spt', '%n %g %zz']),
    '%end %per %wil %ark',
    '',
  ];
  const live = Object.fromEntries(STATS.map((k) => [k, liveStat(entity, k)]));
  const hooks = { playerEntity: () => entity };
  const g = Object.fromEntries(globalRows.map((s) => [s, getMacroValue(s, null, hooks)]));
  statRows.push({ rows, live, globals: g, out: tm.statDescriptionRows(rows, entity) });
}
const statNone = tm.statDescriptionRows(['%str'], null);

// ─── THE SESSION ──────────────────────────────────────────────────────────────────────────────────────────────────────
const greetings = [-100, -21, -20, -1, 0, 9.5, 10, 29, 30, 1000, NaN].map((r) => [Number.isNaN(r) ? 'NaN' : r, ts.greetingTextId(r)]);
const firsts = ['', 'Wobbles Ironfoot', ' lead', 'a b c'].map((n) => [n, ts.firstName(n)]);
const races = [null, '', 'Breton', 'DarkElf', 'Dark Elf', 'High\tElf', 'Imperial', 'wood elf'].map((r) => [r, ts.raceDisplayName(r)]);
const oaths = ['Nord', 'Khajiit', 'Breton', 'DarkElf', 'Imperial', ''].map((r) => [r, ts.oathTextId(r)]);
const honorifics = ['male', 'female', ''].map((g) => [g, ts.honorificOf(g)]);
const TEMPLATES = [
  'Hello %pcf, welcome to %cn. %oth!',
  '%pcn? %ra %hnr %key %hnt %hnt2 %fn %fn2 %mn %mn2',
  '%%pcn %_x %pcn_x %reg %crn %n %str %zz 100% %',
  'Ah, %pcf. Know anything about work possibilities %2com?',
  '%pg %pg2 %pg3 %vam %cri %1hn',
];
const PLAYERS = ['', 'Wobbles Ironfoot', 'Jo$\'hn Doe'];
const expand = [];
for (let i = 0; i < 80; i++) {
  const world = pick([null, 0, 1]);
  setMacroWorld(world == null ? null : () => ({ hooks: HOOKS[world] }));
  const text = pick(TEMPLATES);
  const a = { playerName: pick(PLAYERS), oath: pick(['', 'By Arkay']), cityName: pick(['', 'Wayrest']) };
  const answer = {
    ...a,
    hint: pick(['', 'to the north']),
    key: pick(['', 'the bank']),
    honorific: pick([undefined, 'Sir', "Ma'am"]),
    race: pick([undefined, 'Nord']),
  };
  const draws = { f: 0, m: 0 };
  const fn = pick(['none', 'fn', 'null']);
  const femaleName = fn === 'none' ? null : () => (fn === 'null' ? null : `F${++draws.f}`);
  const maleName = fn === 'none' ? null : () => (fn === 'null' ? null : `M${++draws.m}`);
  expand.push({
    world,
    text,
    a,
    answer: { ...answer, honorific: answer.honorific ?? null, race: answer.race ?? null, names: fn },
    macros: ts.expandMacros(text, a),
    record: ts.expandAnswerRecord(text, { ...answer, femaleName, maleName }),
  });
}
const mobile = [];
for (let i = 0; i < 60; i++) {
  const world = pick([null, 0]);
  setMacroWorld(world == null ? null : () => ({ hooks: HOOKS[world] }));
  const variants = {};
  for (const id of [7205, 7206, 7207, 7208, 7209, 201, 202, 203, 204, 205, 206, 207, 208]) {
    if (chance(0.15)) continue;
    variants[id] = chance(0.1) ? [] : Array.from({ length: int(1, 3) }, (_, k) => pick(['Hi %pcf.', '%oth, %pcn!', 'In %cn, %oth.', `v${id}.${k}`]));
  }
  const rolls = [];
  const rng = caseRng(i + 1);
  const args = {
    reaction: pick([-30, -20, -5, 0, 15, 45, NaN]),
    playerName: pick(PLAYERS),
    npcRace: pick(['Nord', 'Redguard', 'Breton', 'Imperial']),
    cityName: pick(['', 'Wayrest']),
  };
  const r = ts.startMobileTalk({ ...args, textVariants: (id) => variants[id] ?? null, rolls: () => { const v = rng(); rolls.push(v); return v; } });
  mobile.push({ world, args: { ...args, reaction: Number.isNaN(args.reaction) ? 'NaN' : args.reaction }, variants, rolls, r });
}
setMacroWorld(null);
write('talk.json', { table, rowOf, symbols: tm.MACRO_SYMBOLS, talkMacros: tm.TALK_MACROS, methods: tm.TALK_SOURCE_METHODS, oathBase: tm.OATH_BASE_TEXT_ID, hooksGender: HOOKS.map((h) => h.playerGender?.() ?? null), globals: globalsOut, cases: talk });
write('session.json', { statRows, statNone, greetings, firsts, races, oaths, honorifics, expand, mobile, raceIndex: ts.OATH_RACE_INDEX });

// ─── THE WORLD ────────────────────────────────────────────────────────────────────────────────────────────────────────
const factions = [];
for (let id = 0; id < 70; id++) {
  factions.push({
    id: id * 3 + int(0, 2),
    name: `Faction ${id}`,
    type: pick([4, 7, 9, 14, 15, 15, 15, 12]),
    region: pick([-1, 0, 1, 2, 3, 17]),
    sgroup: pick([-1, 0, 1, 2, 3, 0, 0, 12]),
    ggroup: pick([4, 4, 15, 15, 10, -1]),
    rep: int(-50, 50),
    children: chance(0.5) ? Array.from({ length: int(1, 3) }, () => int(0, 215)) : [],
    ...(id % 7 === 0 ? { type: 4 } : {}),
    ruler: int(-2, 9),
    race: int(-1, 9),
    rulerNameSeed: int(0, 0xffffffff),
  });
}
const dict = new Map(factions.map((f) => [f.id, f]));
const finds = [];
for (let i = 0; i < 80; i++) {
  const f = { type: pick([-1, 4, 7, 9, 14, 15]), socialGroup: pick([-1, 0, 1, 12]), guildGroup: pick([-1, 4, 15, 10]), region: pick([-1, 0, 1, 2, 17]) };
  finds.push({ f, ids: tk.findFactions(dict, f).map((x) => x.id), one: nul(tk.findFactionByTypeAndRegion(dict, f.type, f.region)?.id) });
}
const regions = [-1, 0, 1, 2, 3, 17, 40].map((r) => [r, nul(tk.getPeopleOfCurrentRegion(dict, r)?.id), nul(tk.getCourtOfCurrentRegion(dict, r)?.id)]);
const reactions = [];
for (let i = 0; i < 100; i++) {
  const p = {};
  if (chance(0.7)) p.biographyReactionMod = int(-10, 10);
  if (chance(0.6)) p.reactionMods = Array.from({ length: pick([11, 3]) }, () => int(-5, 5));
  if (chance(0.6)) p.sGroupReputations = Array.from({ length: pick([11, 2]) }, () => int(-20, 20));
  if (chance(0.4)) p._dressStanding = { temple: int(0, 6) };
  const before = JSON.parse(JSON.stringify(p));
  const fac = pick(factions);
  reactions.push({ p: before, f: fac.id, r: tk.getReactionToPlayer(fac, p), after: [p.reactionMods, p.sGroupReputations] });
}
const lords = [];
const nameTable = {};
for (let i = 0; i < 80; i++) {
  const id = chance(0.9) ? pick(factions).id : 999;
  const old = chance(0.5);
  srand(int(0, 1000));
  lords.push({ id, old, name: tk.lordNameForFaction(dict, id, old) });
}
// every name a lord could be drawn as, by race key, gender and seed (the Rust bank replays them)
for (const f of [...factions, { race: 0, rulerNameSeed: 0 }]) {
  for (const seed of [f.rulerNameSeed >>> 16, f.rulerNameSeed & 0xffff]) {
    for (const g of [0, 1]) {
      const race = tk.FACTION_RACE_KEYS[f.race] ?? null;
      srand(seed);
      nameTable[`${race}/${g}/${seed}`] = fullName(getNameBank(race), g);
    }
  }
}
// the compass to a remote place: a few regions' tables, a player's pixel
const NAMES = ['Wayrest', 'Sentinel', 'wayrest', 'Daggerfall', 'Origin', 'Lost'];
const mapRegions = {};
for (const region of [-1, 0, 5, 17, 62, 70]) {
  const names = Array.from({ length: int(region === 62 ? 0 : 3, 8) }, () => pick(NAMES));
  const lookup = new Map();
  names.forEach((n, i) => lookup.has(n) || lookup.set(n, i));
  if (chance(0.2)) lookup.delete(names[0]);
  const table = names.map(() => (chance(0.1) ? { longitude: 0, latitude: 499 * 128 } : { longitude: int(0, 1000 * 128) + 0.5, latitude: int(0, 500 * 128) }));
  if (chance(0.15)) table.pop();
  mapRegions[region] = { mapNames: names, lookup: [...lookup.entries()], mapTable: table };
}
const compass = [];
for (let i = 0; i < 200; i++) {
  const politic = pick([null, 0, 127, 128, 133, 133, 145, 145, 190, 198, 198, 199, 250]);
  const px = int(0, 999);
  const py = int(0, 499);
  const pixel = chance(0.9) ? { x: px, y: py } : null;
  const maps = chance(0.95)
    ? {
        getPoliticIndex: () => politic,
        getRegion: (r) => {
          const m = mapRegions[r];
          return m ? { mapNames: m.mapNames, mapNameLookup: chance(0.9) ? new Map(m.lookup) : null, mapTable: m.mapTable } : null;
        },
      }
    : null;
  // the lookup's presence is a roll inside getRegion: write down what it was
  let hadLookup = null;
  if (maps) {
    const inner = maps.getRegion;
    maps.getRegion = (r) => {
      const v = inner(r);
      hadLookup = v ? v.mapNameLookup != null : null;
      return v;
    };
  }
  const name = pick([...NAMES, 'WAYREST', '']);
  const d = tk.locationCompassDirection({ playerMapPixel: pixel && (() => pixel), maps }, name);
  compass.push({ politic, pixel: pixel && [pixel.x, pixel.y], maps: !!maps, name, hadLookup, d });
}
// pickpocketing: the JS player, what the trait reads off it, and what changed
setCrimeGuildClock(() => 1000);
const picks = [];
for (let i = 0; i < 120; i++) {
  const player = { level: int(1, 30), skills: { 15: int(0, 100) }, goldPieces: int(0, 50) };
  if (chance(0.2)) player.timeForThievesGuildLetter = 5;
  const target = chance(0.2) ? { level: int(1, 30) } : null;
  const told = chance(0.25) ? { ok: chance(0.5), g: pick([0, 1, 4]) } : null;
  const rng = caseRng(1000 + i);
  const rolls = [];
  const skill = skillValue(player, 15);
  const suppress = racialSuppressCrime(player);
  const gold0 = player.goldPieces;
  const r = tk.pickpocket(player, { target, told, rolls: () => { const v = rng(); rolls.push(v); return v; } });
  picks.push({
    level: player.level, skill, suppress, letter: !!player.timeForThievesGuildLetter, target: target?.level ?? null, told, rolls, r,
    gold: player.goldPieces - gold0, tally: player.thievesGuildRequirementTally ?? 0, crime: player.crimeCommitted ?? null,
  });
}
setCrimeGuildClock(null);
write('world.json', { factions, finds, regions, reactions, lords, nameTable, mapRegions, compass, picks, regionCount: REGION_NAMES.length, nothing: tk.FOUND_NOTHING_VALUABLE_TEXT_ID });

// ─── THE BUILDINGS ────────────────────────────────────────────────────────────────────────────────────────────────────
const TYPES = [0, 1, 2, 3, 5, 9, 11, 11, 14, 15, 15, 16, 17, 18, 20, 23];
const bd = (type) => ({
  nameSeed: int(0, 0xffff), serviceTimeLimit: int(0, 9), unknown: int(0, 3), unknown2: 0, unknown3: int(0, 5), unknown4: 0,
  factionId: type === 11 ? pick([40, 41, 1000, 0]) : pick([0, 0, 22, 41]), sector: int(-5, 5), locationId: int(0, 99), buildingType: type, quality: int(1, 20),
});
const towns = [];
for (let t = 0; t < 22; t++) {
  const dfBlocks = Array.from({ length: int(1, 4) }, (_, k) => {
    const n = int(0, 6);
    const subs = Array.from({ length: n }, () => ({
      xPos: int(0, 4096), zPos: int(0, 4096), yRotation: int(0, 2048),
      exterior: { block3dObjectRecords: chance(0.85) ? [{ modelId: String(int(100, 99999)), modelIdNum: int(100, 99999) }] : [] },
      interior: chance(0.8) ? { header: { num3dObjectRecords: pick([0, 3, 7]) } } : chance(0.5) ? { made: true } : undefined,
      ...(chance(0.15) ? { footprintM2: pick([0, 120.5]) } : {}),
    }));
    const list = Array.from({ length: 32 }, () => bd(pick(TYPES)));
    const count = chance(0.2) ? Math.max(0, n - 1) : n;
    return {
      name: `BLOCK${k}.RMB`, index: k, ownNamedBuildings: chance(0.08) || undefined,
      rmbBlock: { fldHeader: { buildingDataList: list, numBlockDataRecords: chance(0.85) ? count : undefined, otherNames: chance(0.3) ? Array.from({ length: n }, () => pick(['KRAVE01.HS2', 'X', ''])) : undefined }, subRecords: subs },
    };
  });
  const blocks = Array.from({ length: int(1, 6) }, (_, i) => ({ x: int(0, 3), y: int(0, 3), originX: i * 102.4, originZ: int(0, 3) * 102.4, dfBlock: pick(dfBlocks) }));
  const exterior = Array.from({ length: int(0, 20) }, () => bd(pick(TYPES)));
  const locationIndex = int(0, 5000);
  const repl = chance(0.4) ? Object.fromEntries(Array.from({ length: 4 }, () => [`BLOCK${int(0, 3)}.RMB/${int(0, 3)}/${int(0, 5)}`, { factionId: pick([0, 77]), quality: int(1, 20), nameSeed: int(0, 70000), buildingType: pick([9, 15, 11]) }])) : null;
  setWorldDataDoor(repl ? { getBuildingReplacementData: (name, index, i) => repl[`${name}/${index}/${i}`] ?? null } : null);
  const nameOpts = { locationName: 'Wayrest', regionName: 'Wayrest', locationIndex };
  const drawn = tt.drawNamedBuildings(exterior, blocks, { locationIndex });
  const merged = blocks.map((b) => drawn.out.get(b) ?? []);
  const drawnBy = blocks.map((b) => drawn.drawn.get(b) ?? []);
  const doors = Array.from({ length: 5 }, () => {
    const b = pick(blocks);
    const door = { dfBlock: b.dfBlock, recordIndex: int(0, 8), position: [b.originX + int(-3, 105), 0, b.originZ + int(-3, 105)] };
    return { df: dfBlocks.indexOf(b.dfBlock), recordIndex: door.recordIndex, position: door.position, r: nul(tt.buildingDataForDoor(exterior, blocks, door, { locationIndex })) };
  });
  const located = tt.locationBuildings(exterior, blocks, { locationIndex });
  const directory = tt.buildBuildingDirectory(exterior, blocks, nameOpts);
  const questors = tt.questorCandidateBuildings(exterior, blocks, { locationIndex, nameOpts });
  // every name the namer is asked for
  const names = {};
  for (const list of merged) for (const d of list) names[`${d.nameSeed}/${d.buildingType}/${d.factionId}`] = generateBuildingName(d.nameSeed, d.buildingType, { ...nameOpts, factionId: d.factionId });
  towns.push({
    dfBlocks: dfBlocks.map((d) => ({ ...d, ownNamedBuildings: !!d.ownNamedBuildings })),
    blocks: blocks.map((b) => ({ x: b.x, y: b.y, originX: b.originX, originZ: b.originZ, df: dfBlocks.indexOf(b.dfBlock) })),
    exterior, locationIndex, repl, merged, drawnBy, doors, located, directory, questors, names,
  });
}
setWorldDataDoor(null);
write('buildings.json', { towns, counts: [null, {}, { rmbBlock: { subRecords: [1, 2] } }, { rmbBlock: { fldHeader: { numBlockDataRecords: 1 }, subRecords: [1, 2] } }].map((b) => tt.blockBuildingCount(b)) });

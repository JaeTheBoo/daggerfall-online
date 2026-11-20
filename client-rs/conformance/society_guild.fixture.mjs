// The guild group of the society rules (crates/dfo-society): the Standing page's every-organization list and its
// name sort, the classic guilds (memberships, joining, the review, titles, services, the hall's flow and its
// services' acts), and the player guild's book, powers, vault, stock and arms. Each case runs through the real JS
// and is written down for tests/guild.rs to match exactly. FACTION.TXT is read from ARENA2_PATH for the sort and the
// Standing groups; what is written of it stays in the git-ignored fixtures folder.
import { mkdirSync, writeFileSync, readFileSync, existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import { FactionFile } from '../../src/formats/factionFile.js';
import { createFactionRep } from '../../src/systems/faction/factionRep.js';
import { standingGroups, ORG_STANDING_GROUPS } from '../../src/systems/faction/factionStanding.js';
import * as G from '../../src/systems/guild/guilds.js';
import * as V from '../../src/systems/guild/guildVariants.js';
import * as S from '../../src/systems/guild/guildServices.js';
import * as F from '../../src/systems/guild/guildServiceFlow.js';
import * as A from '../../src/systems/guild/guildServiceActions.js';
import { revealingMemberships, revealGuildHallsOnMap } from '../../src/systems/guild/guildHallReveal.js';
import { setStandingOwed } from '../../src/systems/standingOwed.js';
import { formatMessage } from '../../src/systems/textManager.js';
import { calculateCost, calculateTradePrice, essentialPrice } from '../../src/systems/shopStock.js';
import * as P from '../../src/net/guild/guildPowers.js';
import * as VL from '../../src/net/guild/guildVaultLaw.js';
import * as ST from '../../src/net/guild/guildStock.js';
import * as AB from '../../src/net/guild/guildArmsBook.js';
import * as GB from '../../src/net/guild/guildBook.js';
import { guildPowersOf } from '../../src/net/guild/guildLaw.js';
import { heraldryOf, heraldryKey } from '../../src/net/heraldryLaw.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'society_guild');
mkdirSync(out, { recursive: true });
const write = (name, data) => writeFileSync(join(out, name), JSON.stringify(data));

const caseRng = (s) => {
  let a = s >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
};
const R = caseRng(0x6e11d);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (list) => list[Math.floor(R() * list.length)];
const chance = (p) => R() < p;
const sign = (n) => (n < 0 ? '-' : n > 0 ? '+' : '0');
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

// ─── THE NAME SORT ────────────────────────────────────────────────────────────────────────────────────────────────
const arena = process.env.ARENA2_PATH ?? '/home/claude/dfdata/arena2';
const factionPath = join(arena, 'FACTION.TXT');
if (!existsSync(factionPath)) throw new Error(`FACTION.TXT missing at ${factionPath}: run sh tools/fetch-data.sh`);
const ff = new FactionFile();
ff.load(readFileSync(factionPath));
const factions = [...ff.factionDict.values()];
{
  const ascii = [];
  for (let c = 0x20; c <= 0x7e; c++) ascii.push(String.fromCharCode(c));
  const asciiSigns = ascii.map((a) => ascii.map((b) => sign(a.localeCompare(b))).join(''));
  const names = factions.map((f) => String(f.name));
  const nameSigns = names.map((a) => names.map((b) => sign(a.localeCompare(b))).join(''));
  const alphabet = " '-abcdeABCDEz Zy0129_.,!";
  const pairs = [];
  for (let i = 0; i < 1000; i++) {
    const word = () => Array.from({ length: int(0, 7) }, () => pick(alphabet)).join('');
    const a = word();
    const b = chance(0.3) ? a.split('').map((c) => (chance(0.3) ? c.toUpperCase() : c)).join('') : word();
    pairs.push([a, b, sign(a.localeCompare(b))]);
  }
  write('collation.json', { ascii: ascii.join(''), asciiSigns, names, nameSigns, pairs });
}

// ─── STANDING ─────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const store = createFactionRep(ff.factionDict);
  for (const f of store.dict.values()) f.rep = int(-100, 100);
  const dictRows = [...store.dict.values()].map((f) => ({ id: f.id, type: f.type, name: String(f.name ?? f.id), rep: f.rep }));
  const cases = [];
  const memberSets = [
    {},
    { 11: { guild: 'FightersGuild', rank: 3, lastRankChange: 0 } },
    { 17: { guild: 'Temple:Mara', rank: 0, lastRankChange: 0 }, 9: { guild: 'Order:Rose', rank: 5, lastRankChange: 0 } },
    { 4: { guild: 'ThievesGuild', rank: 1, lastRankChange: 0 }, 3: { guild: 'DarkBrotherhood', rank: -1, lastRankChange: 0 } },
  ];
  for (const book of memberSets) {
    const entity = { factionRep: store, guildMemberships: { mortal: clone(book), vampire: {} } };
    cases.push({ book, out: standingGroups(entity) });
  }
  write('standing.json', {
    groups: ORG_STANDING_GROUPS.map((g) => ({ id: g.id, title: g.title, ids: g.ids ?? null, type: g.type ?? null })),
    dict: dictRows,
    cases,
    none: standingGroups({}),
  });
}

// ─── THE CLASSIC GUILDS ───────────────────────────────────────────────────────────────────────────────────────────
const ALL = [
  ...Object.values(G.GUILDS),
  ...Object.keys(V.DIVINES).map((d) => V.templeOf(d)),
  ...Object.keys(V.ORDERS).map((o) => V.orderOf(o)),
];
const guildRow = (g) => ({
  name: g.name,
  group: g.guildGroup,
  factionId: g.factionId,
  skills: [...g.skills],
  text: g.text,
  neverExpels: !!g.neverExpels,
  questReqByLevel: !!g.questReqByLevel,
  initiationQuest: g.initiationQuest ?? null,
  nonMemberTitle: g.nonMemberTitle ?? null,
  femaleTitleRanks: g.femaleTitleRanks ?? [],
  femaleRankTitles: Object.fromEntries((g.femaleTitleRanks ?? []).map((r) => [r, g.femaleRankTitles?.[r] ?? null])),
  rankTitles: [...g.rankTitles],
  promotionByRank: g.promotionByRank ?? null,
  divine: g.divine ?? null,
  order: g.order ?? null,
  services: g.services ?? null,
  trainingSkills: S.trainingSkills(g),
});
const SKILL_N = 35;
const entityOf = () => {
  const skills = {};
  for (let i = 0; i < SKILL_N; i++) skills[i] = chance(0.5) ? int(0, 30) : int(0, 100);
  return { skills, name: pick(['Ada Lovelace', 'Bo', 'Cyrus the Bold', '']), gender: pick(['male', 'female']), level: int(1, 30) };
};
const skillsOf = (e) => Array.from({ length: SKILL_N }, (_, i) => e.skills[i]);
const storeOf = (reps) => ({ dict: new Map(Object.entries(reps).map(([id, rep]) => [Number(id), { id: Number(id), rep }])) });
const dateOf = () => ({ year: int(400, 410), month: int(0, 11), day: int(0, 29) });
const membershipOf = (g, now) => {
  const roll = R();
  if (roll < 0.15) return null;
  const today = G.daySinceZero(now);
  const m = {
    guild: roll < 0.25 ? pick(ALL.filter((o) => o.guildGroup === g.guildGroup)).name : g.name,
    rank: chance(0.1) ? -1 : int(0, 9),
    lastRankChange: chance(0.05) ? undefined : today - int(0, 60),
  };
  if (chance(0.3)) m.probation = true;
  return m;
};
const ruleOf = (g) =>
  (g.name === 'ThievesGuild' || g.name === 'DarkBrotherhood') && chance(0.4)
    ? { expulsion: chance(0.5) ? ['You are out, %pcn.', 'Begone.'] : null, joinReputationFloor: chance(0.5) ? int(-5, 20) : null }
    : null;
const setRule = (g, rule) => G.setUnderworldRule(rule ? (name) => (name === g.name ? rule : null) : null);

{
  const reviews = [];
  for (let i = 0; i < 250; i++) {
    const g = pick(ALL);
    const now = dateOf();
    const e = entityOf();
    const m = membershipOf(g, now);
    const book = m ? { [g.guildGroup]: m } : {};
    const reps = chance(0.9) ? { [g.factionId]: chance(0.3) ? int(-30, 5) : int(-20, 100) } : {};
    const store = storeOf(reps);
    const rule = ruleOf(g);
    setRule(g, rule);
    const reveals = Array.from({ length: 3 }, () => chance(0.5));
    const revealCalls = [];
    let k = 0;
    const house = chance(0.5);
    const ctx = {
      promoteWhenEarned: chance(0.3),
      rankCeiling: chance(0.3) ? int(5, 9) : chance(0.1) ? 7.5 : null,
      owed: chance(0.2) ? int(0, 20) : 0,
      revealLocation: (key) => (revealCalls.push(key), reveals[k++ % 3]),
      ownsHouse: () => house,
    };
    const before = clone(book);
    const outR = G.updateRank(book, g, e, store, now, ctx);
    reviews.push({
      guild: g.name,
      now,
      skills: skillsOf(e),
      book: before,
      reps,
      rule,
      reveals,
      house,
      ctx: { promoteWhenEarned: ctx.promoteWhenEarned, rankCeiling: ctx.rankCeiling, owed: ctx.owed },
      out: outR,
      after: clone(book),
      revealCalls,
      rep: store.dict.get(g.factionId)?.rep ?? null,
    });
  }
  G.setUnderworldRule(null);
  const needs = [];
  const titles = [];
  const joins = [];
  for (let i = 0; i < 300; i++) {
    const g = pick(ALL);
    const now = dateOf();
    const e = entityOf();
    const m = membershipOf(g, now);
    const book = m ? { [g.guildGroup]: m } : {};
    const reps = chance(0.9) ? { [g.factionId]: int(-30, 100) } : {};
    const store = chance(0.95) ? storeOf(reps) : null;
    const ceiling = chance(0.4) ? int(5, 9) : null;
    needs.push({
      guild: g.name,
      skills: skillsOf(e),
      book,
      reps,
      noStore: !store,
      ceiling,
      out: G.rankNeeds(book, g, e, store, ceiling == null ? null : { rankCeiling: ceiling }),
    });
    const rank = pick([undefined, -1, 0, 3, 5, 6, 8, 9, 10]);
    titles.push({
      guild: g.name,
      rank: rank ?? null,
      name: e.name,
      female: e.gender === 'female',
      out: G.getTitle(rank === undefined ? null : { rank }, e, g),
      noGuild: G.getTitle(rank === undefined ? null : { rank }, e, null),
    });
    const store2 = storeOf(reps);
    const withBook = chance(0.5);
    joins.push({
      guild: g.name,
      skills: skillsOf(e),
      reps,
      book: withBook ? book : null,
      decision: G.joinDecision(e, g, store2, withBook ? book : null),
      eligible: G.isEligibleToJoin(e, g, store2),
      quest: ((r, lvl) => [r, lvl, G.questRankFor(g, r, lvl)])(int(0, 9), int(1, 20)),
    });
  }
  // joining, leaving, the initiation quests, the stores
  const joinsDone = [];
  for (let i = 0; i < 200; i++) {
    const g = pick(ALL);
    const now = dateOf();
    const book = chance(0.5) ? { [g.guildGroup]: { guild: g.name, rank: 2, lastRankChange: 1 } } : {};
    const reps = { [g.factionId]: int(-20, 30) };
    const store = storeOf(reps);
    const rule = ruleOf(g);
    setRule(g, rule);
    const quest = pick([g.initiationQuest ?? 'X', 'O0A0AL00', 'L0A01L00', 'NOPE']);
    const success = chance(0.7);
    const b2 = clone(book);
    const s2 = storeOf(reps);
    const joined = G.guildInitiationQuestEnded(b2, quest, success, now, s2).map((x) => x.name);
    const m = G.joinGuild(book, g, now, store);
    joinsDone.push({
      guild: g.name,
      now,
      reps,
      rule,
      m,
      book,
      rep: store.dict.get(g.factionId).rep,
      left: G.leaveGuild(clone(book), g),
      quest,
      success,
      joined,
      questBook: b2,
      questRep: s2.dict.get(g.factionId).rep,
      travel: ((min, tm) => [min, tm, V.guildFastTravel(null, min, { memberships: { 17: tm } })])(int(0, 5000), { guild: pick(['Temple:Akatosh', 'Temple:Mara']), rank: int(0, 9) }),
    });
  }
  G.setUnderworldRule(null);
  const stores = [];
  for (let i = 0; i < 100; i++) {
    const mk = () => (chance(0.5) ? {} : Object.fromEntries(pick([[[4, { guild: 'ThievesGuild', rank: 2 }]], [[3, { guild: 'DarkBrotherhood', rank: 1 }]], [[11, { guild: 'FightersGuild', rank: 4 }]]])));
    const store = { mortal: mk(), vampire: mk() };
    const vampire = chance(0.5);
    const before = clone(store);
    const entity = { guildMemberships: store, racialOverride: vampire ? { racial: 'vampirism' } : null };
    const active = clone(G.activeMemberships(entity));
    const reveal = revealingMemberships({ guildMemberships: clone(before), racialOverride: vampire ? { racial: 'vampirism' } : null });
    stores.push({ before, vampire, active, after: clone(store), reveal });
  }
  // dictionary walks over synthetic factions
  const dict = new Map();
  for (const [d, id] of Object.entries(V.DIVINES)) dict.set(id, { id, type: 1, ggroup: -1, parent: 0, children: [id + 1000] });
  for (const [, id] of Object.entries(V.DIVINES)) dict.set(id + 1000, { id: id + 1000, type: 9, ggroup: 17, parent: id, children: [] });
  dict.set(5000, { id: 5000, type: 2, ggroup: 11, parent: 0, children: [] });
  dict.set(5001, { id: 5001, type: 2, ggroup: 4, parent: 0, children: [] });
  dict.set(510, { id: 510, type: 2, ggroup: 11, parent: 0, children: [] });
  dict.set(5002, { id: 5002, type: 1, ggroup: -1, parent: 0, children: [9999] });
  dict.set(5003, { id: 5003, type: 1, ggroup: -1, parent: 0, children: [5001] });
  const ids = [...dict.keys(), 41, 40, 42, 108, 411, 368, 416, 1, 0, 9999];
  const walks = ids.map((id) => ({
    id,
    group: G.guildGroupOfFaction(dict, id),
    groupNoDict: G.guildGroupOfFaction(null, id),
    divine: V.getDivine(dict, id),
    order: V.getOrder(id),
    variant: V.resolveVariantGuild(dict)(id)?.name ?? null,
    ofFaction: G.guildOfFaction(id, V.resolveVariantGuild(dict), dict)?.name ?? null,
    ofFactionBare: G.guildOfFaction(id)?.name ?? null,
    forGroup: [-1, 3, 4, 9, 10, 11, 17, 22].map((grp) => V.createGuildForGroup(grp, id, dict)?.name ?? null),
    factionOfGroup: G.guildFactionIdOfGroup(id % 30),
  }));
  const rewards = [];
  for (let i = 0; i < 200; i++) {
    const grp = pick([11, 10, 4]);
    const rank = int(-2, 12);
    const reward = pick([int(0, 2000), int(0, 100000000), -int(1, 500)]);
    rewards.push({ grp, rank, reward, out: G.alterReward(grp, rank, reward) });
  }
  write('guilds.json', {
    guilds: ALL.map(guildRow),
    templeData: V.TEMPLE_DATA,
    promotions: ALL.flatMap((g) => [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((r) => ({ guild: g.name, rank: r, house: r % 2 === 0, reveal: r % 3 === 0 }))).map((c) => {
      const g = ALL.find((x) => x.name === c.guild);
      const calls = [];
      return { ...c, out: G.promotionTextId(g, c.rank, { ownsHouse: () => c.house, revealLocation: (k) => (calls.push(k), c.reveal) }), calls };
    }),
    reviews,
    needs,
    titles,
    joins,
    joinsDone,
    stores,
    walks,
    rewards,
    divineWords: ['Akatosh', 'Mara', 'Nobody'].map((d) => V.getDivineLocalized(d)),
    templePromotion: V.TEMPLE_PROMOTION,
  });
}

// ─── SERVICES ─────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const ranks = [null, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
  const access = [];
  for (const g of ALL)
    for (const r of ranks) {
      const m = r === null ? null : { guild: g.name, rank: r };
      access.push({
        guild: g.name,
        rank: r,
        services: S.GUILD_SERVICES.map((s) => S.canAccessService(g, m, s)),
        library: S.canAccessLibrary(g, m),
        rest: S.canRest(g, m),
        anytime: S.hallAccessAnytime(g, m),
        healing: S.freeHealing(g, m),
        recharge: [S.freeMagickaRecharge(g, m, { career: { abilityFlagsAndSpellPointsBitfield: 8 } }), S.freeMagickaRecharge(g, m, null)],
        rooms: [S.freeTavernRooms(g, m), S.freeTavernRooms(g, m, { regionIndex: 3, orderRegion: 3 }), S.freeTavernRooms(g, m, { regionIndex: 3, orderRegion: 4 })],
        ships: S.freeShipTravel(g, m),
        price: S.trainingPrice(m, 7),
        prices: [100, 255, 1000, 37].map((p) => [S.alterReward(g, m, p), S.reducedRepairCost(g, m, p), S.reducedCureCost(g, m, p)]),
      });
    }
  const deaths = [];
  for (let i = 0; i < 300; i++) {
    const book = {};
    if (chance(0.7)) book[17] = { guild: pick(['Temple:Stendarr', 'Temple:Mara']), rank: chance(0.9) ? int(0, 9) : undefined };
    if (chance(0.3)) book[11] = { guild: 'FightersGuild', rank: 3 };
    const rolls = Array.from({ length: 3 }, () => R());
    let k = 0;
    const submerged = chance(0.2);
    deaths.push({ book: clone(book), submerged, rolls, out: S.avoidDeath(book, { submerged, rolls: () => rolls[k++] }), used: k });
  }
  write('services.json', {
    services: S.GUILD_SERVICES,
    npc: S.NPC_SERVICE,
    training: S.TRAINING_SKILLS,
    templeTraining: S.TEMPLE_TRAINING_SKILLS,
    deity: { ...S.DEITY_DESCRIPTIONS },
    access,
    deaths,
    avoidText: S.avoidDeathText(),
    kinds: [0, 60, 61, 806, 851, 999].map((id) => [S.hasGuildService(id), S.npcServiceKind(id)]),
  });
}

// ─── THE HALL'S FLOW ──────────────────────────────────────────────────────────────────────────────────────────────
{
  const routes = [];
  for (let i = 0; i < 200; i++) {
    const npcFactionId = pick([0, 60, 63, 240, 806, 810, 851, 845, 1, 5, 200]);
    const npcFaction = chance(0.9) ? { id: npcFactionId, ggroup: pick([-1, 3, 4, 9, 10, 11, 17]), sgroup: pick([-1, 0, 1, 4, 7]), type: pick([2, 8, 9, 12]) } : null;
    const buildingFaction = chance(0.6) ? { id: pick([0, 26, 21, 24, 41, 411, 1000]), ggroup: pick([-1, 11, 17, 9]), sgroup: 0, type: 2 } : null;
    const buildingType = int(0, 20);
    const insideBuilding = chance(0.8);
    const flags = [chance(0.3), chance(0.3), chance(0.3), chance(0.3), chance(0.1)];
    routes.push({
      npcFactionId,
      npcFaction,
      buildingFaction,
      buildingType,
      insideBuilding,
      flags,
      out: F.staticNpcRoute({
        npcFactionId,
        npcFaction,
        buildingFaction,
        buildingType,
        insideBuilding,
        isShop: () => flags[0],
        isRepairShop: () => flags[1],
        isBank: () => flags[2],
        isTavern: () => flags[3],
        hasCustomMerchantService: () => flags[4],
      }),
    });
  }
  const joinsShown = [];
  for (const grp of [3, 4, 9, 10, 11, 17, 22])
    for (const r of [null, -1, 0, 5]) {
      const book = r === null ? {} : { [grp]: { guild: 'x', rank: r } };
      joinsShown.push({ grp, rank: r, out: F.showsJoinButton(book, grp) });
    }
  const accessCases = [];
  for (const g of ALL)
    for (const r of [null, 0, 7])
      for (const ceiling of [null, 7])
        for (const s of S.GUILD_SERVICES) {
          const m = r === null ? null : { guild: g.name, rank: r };
          accessCases.push({ guild: g.name, rank: r, ceiling, service: s, out: F.serviceAccess(g, m, s, ceiling == null ? null : { rankCeiling: ceiling }) });
        }
  const effects = [];
  for (let i = 0; i < 200; i++) {
    const list = Array.from({ length: int(0, 4) }, () => {
      const kind = pick(['drainAttribute', 'transferAttribute', 'disease', 'poison', 'fortifyAttribute']);
      const a = { kind };
      if (chance(0.7)) a.magnitude = int(-2, 5);
      if (chance(0.7)) a.statMods = { strength: int(-5, 5), luck: int(-3, 3), agility: chance(0.5) ? null : int(-2, 2) };
      return a;
    });
    const before = clone(list);
    const damaged = F.hasDamagedAttributes({ activeEffects: list });
    const n = F.cureAllAttributes({ activeEffects: list });
    effects.push({ before, damaged, n, after: list });
  }
  const probation = [];
  for (const d of [0, 1, 2, 5, 28, -3, 2.5, NaN]) for (const kind of ['ends', 'skills', 'expel']) for (const online of [false, true]) probation.push({ d: Number.isNaN(d) ? 'NaN' : d, kind, online, out: F.probationWords(d, kind, online) });
  const lines = [];
  for (let i = 0; i < 150; i++) {
    const g = pick(ALL);
    const now = dateOf();
    const e = entityOf();
    const m = membershipOf(g, now);
    const book = m ? { [g.guildGroup]: m } : {};
    const reps = chance(0.9) ? { [g.factionId]: chance(0.4) ? int(-40, 5) : int(-10, 100) } : {};
    const store = chance(0.95) ? storeOf(reps) : null;
    const rule = ruleOf(g);
    setRule(g, rule);
    const owed = chance(0.3) ? int(1, 30) : 0;
    setStandingOwed(owed ? { [g.factionId]: owed } : null);
    const ceiling = chance(0.4) ? int(5, 9) : null;
    const pace = chance(0.4) ? { ceiling: chance(0.7) ? int(3, 8) : undefined, waitDays: int(-1, 5) } : null;
    const withNow = chance(0.8);
    const ctx = {
      now: withNow ? dateOf() : null,
      rankCeiling: ceiling,
      ...(pace ? { pace: { ceiling: pace.ceiling, wait: (r) => pace.waitDays + (r % 2) } } : {}),
    };
    const flags = { shut: chance(0.3), online: chance(0.5), paced: chance(0.5) };
    const bare = chance(0.1);
    lines.push({
      guild: g.name,
      skills: skillsOf(e),
      name: e.name,
      female: e.gender === 'female',
      book,
      reps,
      noStore: !store,
      rule,
      owed,
      ceiling,
      pace: pace ? { ceiling: pace.ceiling ?? null, waitDays: pace.waitDays } : null,
      ctxNow: ctx.now,
      flags,
      warnings: F.reviewWarnings(e, g, book, store, { now: ctx.now, online: flags.online, rankCeiling: ceiling }),
      bare,
      needs: F.rankNeedsLines(e, g, book, store, bare ? null : ctx),
      noCtx: F.rankNeedsLines(e, g, book, store, null),
      wayBack: F.wayBackLines(g, e, book, store, flags),
      quest: F.wayBackQuestLine(g, book, store),
    });
  }
  G.setUnderworldRule(null);
  setStandingOwed(null);
  const pushes = [];
  for (let i = 0; i < 150; i++) {
    const g = pick(ALL);
    const now = dateOf();
    const e = entityOf();
    e.health = int(1, 50);
    e.maxHealth = int(1, 50);
    e.magicka = int(0, 50);
    e.maxMagicka = int(0, 50);
    e.activeEffects = chance(0.4) ? [{ kind: 'drainAttribute', magnitude: int(0, 3) }] : [];
    const m = membershipOf(g, now);
    const book = m ? { [g.guildGroup]: m } : {};
    const reps = { [g.factionId]: int(-30, 100) };
    const rule = ruleOf(g);
    setRule(g, rule);
    const freeHealing = chance(0.5);
    const freeMagickaRecharge = chance(0.5);
    const reveal = chance(0.5);
    const promote = chance(0.3);
    const vitals = { health: e.health, maxHealth: e.maxHealth, magicka: e.magicka, maxMagicka: e.maxMagicka };
    const effects0 = clone(e.activeEffects);
    const before = clone(book);
    const steps = F.onPushEffects(e, g, book, storeOf(reps), now, { freeHealing, freeMagickaRecharge, revealLocation: () => reveal, ownsHouse: () => true, rankCeiling: null, promoteWhenEarned: promote });
    pushes.push({
      guild: g.name,
      skills: skillsOf(e),
      name: e.name,
      now,
      book: before,
      reps,
      rule,
      vitals,
      effects: effects0,
      freeHealing,
      freeMagickaRecharge,
      reveal,
      promote,
      steps: steps.map((s) => ({ ...s, onYes: s.onYes ? true : undefined })),
      after: { book, health: e.health, magicka: e.magicka },
    });
  }
  G.setUnderworldRule(null);
  const messages = [
    ['{n, plural, =0 {none} one {# thing} other {# things}}', { n: 0 }],
    ['{n, plural, =0 {none} one {# thing} other {# things}}', { n: 1 }],
    ['{n, plural, =0 {none} one {# thing} other {# things}}', { n: 2.5 }],
    ['{n, plural, offset:1 =1 {just you} one {you and # other} other {you and # others}}', { n: 2 }],
    ['{n, selectordinal, one {#st} two {#nd} few {#rd} other {#th}}', { n: 22 }],
    ['{n, selectordinal, one {#st} two {#nd} few {#rd} other {#th}}', { n: 13 }],
    ["It's '{literal}' and ''quoted''", {}],
    ['{x, select, a {A} other {O}} {missing}', { x: 'a' }],
    ['{n, number} and {n, number, integer}', { n: 1234.5678 }],
    ['broken {', {}],
    ['{a}{b}', { a: 'x', b: 3 }],
  ].map(([p, a]) => ({ p, a, out: formatMessage(p, a) }));
  write('flow.json', {
    labels: S.GUILD_SERVICES.map((s) => [F.serviceLabel(s), F.serviceDestination(s), F.serviceShortcutButton(s)]),
    routes,
    joinsShown,
    accessCases,
    effects,
    probation,
    lines,
    pushes,
    messages,
  });
}

// ─── THE SERVICES' ACTS ───────────────────────────────────────────────────────────────────────────────────────────
{
  const texts = ['%pcn greets %pcf at %cn.', 'You pay %a gold (%gii) to %god, %gdd.', 'Rank %lev, %pct; %dng; %dwr; %cpn; %fon/%kno; %ra %hnr %oth.', '%unknown %pcnx 100% %% %_a', ''];
  const macros = [];
  for (let i = 0; i < 200; i++) {
    const ctx = {
      amount: chance(0.5) ? int(0, 999) : null,
      gold: chance(0.5) ? int(0, 999) : null,
      god: chance(0.5) ? 'Mara' : null,
      godDesc: chance(0.5) ? 'Goddess of Love' : null,
      guildTitle: chance(0.5) ? 'Squire' : null,
      dungeon: chance(0.5) ? 'Castle Wayrest' : null,
      roomHours: chance(0.5) ? int(0, 30) : null,
      race: chance(0.5) ? 'Breton' : null,
      honorific: chance(0.5) ? 'Sir' : null,
      shopName: chance(0.5) ? 'The Shop' : null,
      factionName: chance(0.5) ? 'Order of the Rose' : null,
      playerName: pick(['', 'Ada Lovelace', 'Bo']),
      cityName: pick(['', 'Wayrest']),
    };
    const t = pick(texts);
    macros.push({ ctx, t, out: A.expandGuildMacros(t, ctx), rows: A.expandGuildRows([t, { text: t, center: true }, 5, null, { other: 1 }], ctx) });
  }
  const training = [];
  for (let i = 0; i < 300; i++) {
    const g = pick(ALL);
    const m = chance(0.2) ? null : { guild: g.name, rank: int(-1, 9) };
    const last = chance(0.2) ? undefined : int(0, 5000);
    const now = int(0, 6000);
    const level = int(1, 30);
    const f = pick([1, 0.5, 1.25, 0.01, 3]);
    const gold = int(0, 20000);
    const skill = int(0, 34);
    const roll = R();
    const perm = int(0, 100);
    const e = { timeOfLastSkillTraining: last, level, goldPieces: gold };
    training.push({
      guild: g.name,
      m,
      last: last ?? null,
      now,
      level,
      f,
      gold,
      skill,
      roll,
      perm,
      soon: A.trainingTooSoon(e, now),
      tooSkilled: A.tooSkilledToTrain({ skills: { [skill]: perm } }, g, skill),
      lesson: A.trainSkill({}, skill, now, () => roll),
      trainable: A.trainableSkills(g),
      offer: A.trainingOffer(e, g, m, now, f),
      afford: A.canAffordTraining({ goldPieces: gold, level }, m, f),
    });
  }
  const donations = [];
  for (let i = 0; i < 300; i++) {
    const id = pick([26, 24, 33]);
    const reps = chance(0.9) ? { [id]: int(-100, 100) } : {};
    const store = storeOf(reps);
    const amount = pick([int(0, 5000), 12.5, -int(1, 10), int(0, 100)]);
    const gold = int(0, 6000);
    const roll = R();
    const e = { goldPieces: gold };
    donations.push({ id, reps, amount, gold, roll, out: A.donate(e, store, id, amount, () => roll), rep: store.dict.get(id)?.rep ?? null });
  }
  const cures = [];
  const oracle = { cost: {}, trade: {}, essential: {} };
  for (let i = 0; i < 400; i++) {
    const g = pick(ALL);
    const m = chance(0.2) ? null : { guild: g.name, rank: int(-1, 9) };
    const diseases = pick([0, 0, 1, 2, 3]);
    const becoming = chance(0.2);
    const holidayId = pick([0, 4, 13, 21, 50, 7]);
    const quality = int(1, 20);
    const priceAdjustment = pick([1000, 800, 1300]);
    const mercantile = int(0, 100);
    const personality = int(0, 100);
    const online = pick([undefined, false, true]);
    // the shop's rules, run on the same arguments the offer gives them
    const n = diseases + (becoming ? 1 : 0);
    const base = S.reducedCureCost(g, m, 250 * n);
    const before0 = calculateCost(base, quality, priceAdjustment);
    oracle.cost[`${base}|${quality}|${priceAdjustment}`] = before0;
    const before = holidayId === 50 ? Math.trunc(before0 / 2) : before0;
    const haggled = calculateTradePrice(before, quality, { mercantile, personality }, false);
    oracle.trade[`${before}|${quality}|${mercantile}|${personality}`] = haggled;
    oracle.essential[`${haggled}|${online}`] = essentialPrice(haggled, { online });
    // the offer itself, with curableDiseaseCount and the holiday as it reads them
    const offer = (() => {
      let k = diseases;
      if (becoming) k++;
      if (k > 0 && [4, 13, 21].includes(holidayId)) return { kind: 'freeHoliday', holidayId, diseases: k };
      if (k === 0) return { kind: 'noDisease', textId: 30 };
      const cost = oracle.essential[`${haggled}|${online}`];
      return { kind: 'offer', diseases: k, cost, holidayId, textId: 260 + A.cureOfferMessageOffset(before, haggled) };
    })();
    cures.push({ guild: g.name, m, diseases, becoming, holidayId, quality, priceAdjustment, mercantile, personality, online: online ?? null, offer });
  }
  const offsets = [];
  for (let i = 0; i < 200; i++) {
    const b = int(0, 2000);
    const c = int(0, 2000);
    offsets.push([b, c, A.cureOfferMessageOffset(b, c)]);
  }
  const pays = [];
  for (let i = 0; i < 50; i++) {
    const gold = int(0, 1000);
    const cost = int(0, 1000);
    pays.push({ gold, cost, out: A.payForCure({ goldPieces: gold, activeEffects: [] }, cost) });
  }
  write('actions.json', { macros, training, donations, cures, oracle, offsets, pays, free: A.cureForFree({ activeEffects: [] }) });
}

// ─── THE HALLS REVEALED ───────────────────────────────────────────────────────────────────────────────────────────
{
  const reveals = [];
  for (let i = 0; i < 100; i++) {
    const book = {};
    if (chance(0.5)) book[4] = { guild: 'ThievesGuild', rank: 1 };
    if (chance(0.5)) book[3] = { guild: 'DarkBrotherhood', rank: 1 };
    const buildings = Array.from({ length: int(0, 5) }, (_, k) => (chance(0.1) ? null : { id: k, factionId: pick([42, 108, 41, null]) }));
    const said = Array.from({ length: 10 }, () => chance(0.7));
    const calls = [];
    let k = 0;
    const names = chance(0.5) ? { 42: 'The Thieves Guild', 108: '' } : null;
    const loc = chance(0.9) ? int(0, 100) : null;
    const n = revealGuildHallsOnMap(chance(0.95) ? book : null, loc, buildings, {
      factionName: names ? (id) => names[id] : null,
      discover: (l, b, name) => (calls.push([l, b.id, name]), said[k++]),
    });
    reveals.push({ book, buildings, said, names, loc, n, calls });
  }
  write('reveal.json', { reveals });
}

// ─── THE PLAYER GUILD: POWERS, VAULT, STOCK, ARMS ─────────────────────────────────────────────────────────────────
{
  const rankNames = [undefined, ['Guildmaster', 'Officer', 'Member', 'Recruit'], ['Boss', 'The Hand', 'Blade', 'Kid', 'Pup', 'the Last'], ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H']];
  const powerRaws = [null, { invite: [2, 3], withdraw: [1], vaultGrant: [1], hallEntry: [2], decorate: [] }, { shop: [1, 2, 3], logo: [5], notes: [3] }];
  const lines = [];
  for (const names of rankNames)
    for (const raw of powerRaws) {
      const n = names?.length ?? 4;
      const powers = raw ? guildPowersOf(raw, n) : null;
      lines.push({ names: names ?? null, raw, powers, out: names ? P.guildRankLines(names, powers) : P.guildRankLines(undefined, powers) });
    }
  const acts = [];
  for (let r = -1; r <= 8; r++) acts.push({ rank: r, acts: P.guildRankActsOf(r), text: P.guildRankActsText(r), vault: P.guildVaultActsOf(r) });
  const actRanks = P.GUILD_RANK_ACTS.map((row) => [4, 6, 8, 9, 4.5].map((n) => P.guildActRanks(row, null, n)));
  const vaultCases = [];
  const grants = [null, false, 5, {}, { level: 'withdraw' }, { level: 'withdraw', limit: 3 }, { level: 'withdraw', limit: 101 }, { level: 'deposit', limit: 7 }, { level: 'none' }, { level: 'nope' }, { level: null }, { level: 'withdraw', limit: null }, { level: 'withdraw', limit: '3' }, [1], { level: 'withdraw', limit: 2.5 }];
  for (const rank of [0, 1, 2, 3, 4, 7, 8, -1, 1.5]) for (const g of grants) vaultCases.push({ rank, g, out: VL.vaultStanding(rank, g) });
  const grantOf = grants.map((g) => ({ g, out: VL.vaultGrantOf(g) }));
  const within = [];
  const st = [{ level: 'withdraw', limit: 0 }, { level: 'withdraw', limit: 10 }, { level: 'withdraw', limit: 3 }, { level: 'deposit', limit: 0 }, { level: 'none', limit: 0 }, { level: 'odd', limit: 0 }];
  for (const a of st) for (const b of st) within.push({ a, b, out: VL.vaultGrantWithin(a, b) });
  const mays = st.flatMap((s) => [0, 2, 3, 10, 2.7, -1].map((t) => ({ s, t, put: VL.vaultMayPut(s), take: VL.vaultMayTake(s, t), text: VL.vaultStandingText(s) })));
  // the stock
  const stock = [];
  const shops = [
    null,
    { wares: [{ key: 'chair', payer: 'guild', owned: 3 }, { key: 'sail', payer: 'account', held: true }, { key: 'flag', payer: 'account', held: 0 }, { key: 7, payer: 'guild', owned: '2' }, { key: 'x', payer: 'guild' }] },
    { wares: 'nope' },
    { wares: [] },
  ];
  for (const shop of shops)
    for (const none of [false, true]) {
      ST._resetGuildStock();
      let asked = 0;
      ST.setGuildStockReader(() => asked++);
      ST.noteGuildShop(shop, none);
      stock.push({
        shop,
        none,
        owned: ['chair', 'sail', '7', 'x', 'zzz'].map((w) => ST.guildStockOwned(w)),
        held: ['chair', 'sail', 'flag', 'zzz'].map((w) => ST.guildWareHeld(w)),
        left: ST.guildPieceLeft({ guild: 'chair', model: 5 }, [{ model: 5 }, { model: 6 }, null, { model: 5 }]),
        asked,
      });
    }
  ST._resetGuildStock();
  // heraldry
  const colours = ['azure', 'crimson', 'gold', 'argent', 'ash', 'nope', null];
  const heraldries = [];
  for (let i = 0; i < 350; i++) {
    const raw = {};
    if (chance(0.95)) raw.field = pick(colours);
    if (chance(0.95)) raw.border = pick(colours);
    if (chance(0.95)) raw.device = pick(['wolf', 'anvil', 'cat', 5]);
    if (chance(0.5)) raw.division = pick(['plain', 'pale', 'bend-sinister', 'zig', null]);
    if (chance(0.5)) raw.field2 = pick(colours);
    if (chance(0.4)) raw.charge = pick(colours);
    const r = chance(0.03) ? pick([null, [raw], 'x']) : raw;
    heraldries.push({ raw: r, of: heraldryOf(r), key: heraldryKey(r) });
  }
  // the arms book, driven through a scripted run
  const armsRun = [];
  {
    AB._resetArmsBook();
    // the book's gap timer runs on the scripted clock, firing at the end of the step it falls due in
    const realSetTimeout = globalThis.setTimeout;
    let fake = null;
    globalThis.setTimeout = (fn, ms) => (fake = { fn, at: now + ms });
    let now = 1000;
    const asks = [];
    let answerQueue = [];
    AB.setArmsDoor(
      {
        arms: (tags) => {
          asks.push([...tags]);
          return answerQueue.shift() ?? { ok: false };
        },
      },
      () => now,
    );
    const steps = [];
    const tags = ['ABC', 'XY', 'Q1', 'bad', 'ZZZZ', 'ABCDE'];
    for (let i = 0; i < 60; i++) {
      const op = pick(['of', 'of', 'note', 'tick', 'hall', 'own']);
      now += pick([0, 500, 1500, 3000, 700000]);
      const tag = pick(tags);
      if (op === 'of') steps.push({ op, now, tag, out: clone(AB.guildArmsOf(tag)) });
      if (op === 'note') {
        const h = pick([{ field: 'azure', border: 'gold', device: 'wolf' }, { field: 'crimson', border: 'argent', device: 'anvil' }, null]);
        const logo = pick([null, 'L1', '']);
        const name = pick([null, 'The Name']);
        AB.noteGuildArms(tag, h, logo, name);
        steps.push({ op, now, tag, h, logo, name });
      }
      if (op === 'hall') {
        const arms = pick([null, { tag, heraldry: { field: 'vert', border: 'gold', device: 'owl' }, logo: 'H' }, { heraldry: null }]);
        AB.noteHallArms(arms);
        steps.push({ op, now, arms, hall: clone(AB.hallArms()) });
      }
      if (op === 'own') {
        AB.noteOwnGuild(tag);
        steps.push({ op, now, tag, out: clone(AB.ownGuildArms()) });
      }
      if (op === 'tick') {
        answerQueue = [{ ok: true, data: { arms: { ABC: { heraldry: { field: 'gold', border: 'sable', device: 'sun' }, logo: 'Z', name: 'Abc' }, XY: null } } }];
        steps.push({ op, now });
      }
      // let the promise chain settle so every ask lands before the next step
      await new Promise((r) => setImmediate(r));
      await new Promise((r) => setImmediate(r));
      if (fake && now >= fake.at) {
        const { fn } = fake;
        fake = null;
        fn();
        await new Promise((r) => setImmediate(r));
        await new Promise((r) => setImmediate(r));
      }
      steps[steps.length - 1].version = AB.armsVersion();
      steps[steps.length - 1].asks = asks.splice(0);
    }
    armsRun.push(...steps);
    AB._resetArmsBook();
    globalThis.setTimeout = realSetTimeout;
  }
  write('net.json', {
    lines,
    acts,
    actRanks,
    note: P.GUILD_RANK_ACTS_NOTE,
    vaultCases,
    grantOf,
    within,
    mays,
    slots: [VL.guildVaultSlots(true), VL.guildVaultSlots(false)],
    stock,
    heraldries,
    armsRun,
  });
}

// ─── THE PLAYER GUILD'S BOOK ──────────────────────────────────────────────────────────────────────────────────────
{
  const rid = new Map();
  const norm = (v) => {
    if (typeof v === 'string' && /^m[0-9a-z]{15}$/.test(v)) {
      if (!rid.has(v)) rid.set(v, `rid#${rid.size}`);
      return rid.get(v);
    }
    if (Array.isArray(v)) return v.map(norm);
    if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, norm(x)]));
    return v;
  };
  const scripts = [];
  for (let run = 0; run < 6; run++) {
    rid.clear(); // each script numbers its request ids from 0, in the order they are first sent
    let now = 1_000_000;
    let gold = pick([0, 5000, 20000]);
    let character = 'Hero';
    const log = [];
    let queue = [];
    const answer = (method) => queue.shift() ?? { ok: false, error: 'offline' };
    const door = new Proxy(
      { logoUrl: (id) => `/logo/${id}` },
      {
        get(t, method) {
          if (method in t) return t[method];
          if (method === 'then') return undefined;
          return (...args) => {
            log.push({ method, args: norm(clone(args)) });
            return Promise.resolve(answer(method));
          };
        },
      },
    );
    const realm = run % 2 === 1 ? { act: async ({ reserve, call, apply }) => {
      const back = reserve?.();
      const r = await call('AT');
      if (r?.ok) apply?.(r);
      else if (typeof back === 'function') back();
      return r;
    } } : null;
    const wallet = {
      gold: () => gold,
      pay: (n) => {
        gold -= n;
        log.push({ wallet: 'pay', n });
      },
      credit: (n, o) => {
        gold += n;
        log.push({ wallet: 'credit', n, letter: !!o?.letter });
      },
      paper: (n) => n > 50000,
      region: () => 7,
    };
    const orders = [];
    let ranks = 0;
    const halls = [];
    const pack = realm ? { items: () => packItems, add: (rec) => packItems.push(rec), changed: () => {}, refuses: (it) => it?.bad === true } : null;
    const packItems = [{ id: 'a', stackCount: 5 }, { id: 'b' }, { id: 'c', bad: true }];
    const book = new GB.GuildBook({
      door,
      character: () => character,
      wallet: () => wallet,
      now: () => now,
      onOrders: (o) => orders.push(o),
      onRank: () => ranks++,
      onHall: (m) => halls.push(m),
      realm,
      pack,
    });
    const guildA = { id: 'g1', tag: 'ABC', name: 'Alpha', rank: 0, hall: run % 3 === 0 ? { mapId: 44 } : null, heraldry: { field: 'azure', border: 'gold', device: 'wolf' }, members: [{ member: 'Hero', you: true, seenAt: 5 }, { member: 'Ann', seenAt: 9 }] };
    const looks = () => [
      { ok: true, data: { guild: pick([guildA, { ...guildA, rank: 1 }, null, { ...guildA, members: guildA.members.map((m) => ({ ...m, seenAt: m.seenAt + 1 })) }]), order: pick(['ord-1', undefined]) } },
      pick([{ ok: true, data: { invites: [{ guild: 'g2' }], requests: [] } }, { ok: true, data: {} }]),
    ];
    const ops = [];
    const plan = [
      'refresh', 'refresh', 'found', 'deposit', 'withdraw', 'invite', 'rename', 'rename', 'readShop', 'buyWare', 'submitLogo',
      'readVault', 'vaultTake', 'vaultPut', 'buyCastle', 'buyCastle', 'setHeraldry', 'setHeraldry', 'sellHall', 'setHallEntry',
      'answer', 'withdrawRequest', 'moveMarks', 'leave', 'refresh',
    ];
    for (const op of plan) {
      now += pick([1000, 40000]);
      if (chance(0.05)) character = character ? null : 'Hero';
      const pre = op === 'refresh' ? [] : [pick([{ ok: true, data: { outOrder: 'out-1', shop: { wares: [{ key: 'chair', payer: 'guild', owned: 2 }] }, vault: { items: [{ slot: 1, at: 77 }] }, item: { id: 'z' } } }, { ok: false, error: pick(['bad-gold', 'offline', 'server', 'guild-rank', 'auth', 'heraldry-same']), why: 'w', at: 5, keeps: [1] }, { ok: true }])];
      queue = [...pre, ...looks(), ...looks(), ...looks()];
      const answers = clone(queue);
      let args = [];
      let r;
      const goldBefore = gold;
      if (op === 'refresh') r = await book.refresh();
      if (op === 'found') r = await book.found('Alpha', 'ABC');
      if (op === 'deposit') r = await book.deposit((args = [pick([500, 0, 2.5])])[0]);
      if (op === 'withdraw') r = await book.withdraw((args = [pick([500, 60000])])[0]);
      if (op === 'invite') r = await book.invite('Bob');
      if (op === 'rename') r = await book.rename('New Name', 'NEW');
      if (op === 'readShop') r = await book.readShop();
      if (op === 'buyWare') r = await book.buyWare('chair');
      if (op === 'submitLogo') r = await book.submitLogo('aGVsbG8=');
      if (op === 'readVault') r = await book.readVault();
      if (op === 'vaultTake') r = await book.vaultTake(1, 2);
      if (op === 'vaultPut') r = await book.vaultPut(packItems[0], (args = [pick([null, 2, 9])])[0]);
      if (op === 'buyCastle') r = await book.buyCastle(12);
      if (op === 'setHeraldry') r = await book.setHeraldry((args = [pick([{ field: 'azure', border: 'gold', device: 'wolf' }, { field: 'ash', border: 'gold', device: 'wolf' }])])[0]);
      if (op === 'sellHall') r = await book.sellHall((args = [pick([{}, { mapId: 3, buildingKey: 9 }])])[0]);
      if (op === 'setHallEntry') r = await book.setHallEntry((args = [pick(['guild', 'nope'])])[0]);
      if (op === 'answer') r = await book.answer('g2', true);
      if (op === 'withdrawRequest') r = await book.withdrawRequest('g3');
      if (op === 'moveMarks') r = await book.moveMarks(5);
      if (op === 'leave') r = await book.leave();
      ops.push({
        op,
        args,
        now,
        character,
        goldBefore,
        answers,
        used: answers.length - queue.length,
        r: norm(clone(r)),
        calls: log.splice(0),
        orders: orders.splice(0),
        ranks,
        halls: halls.splice(0),
        gold,
        snap: {
          state: book.state,
          error: book.error,
          guild: book.guild,
          invites: book.invites,
          requests: book.requests,
          version: book.version,
          at: book.at,
          busy: book.busy,
          shopView: book.shopView,
          shopError: book.shopError,
          vaultView: book.vaultView,
          vaultError: book.vaultError,
          vaultNow: book.vaultNow(),
          stale: book.stale(now),
        },
        pack: clone(packItems),
      });
    }
    scripts.push({ realm: !!realm, ops });
  }
  const members = [];
  for (let i = 0; i < 100; i++) {
    const m = pick([null, {}, { seenAt: int(0, 2000) }, { seenAt: 1.5 }, { seenAt: int(0, 2000), you: true }, { seenAt: 100, you: true, hidden: true }]);
    const nowMs = int(0, 3000) * 1000;
    members.push({ m, nowMs, online: GB.guildMemberOnline(m, nowMs), text: GB.guildSeenText(m ?? {}, nowMs) });
  }
  const badges = [null, 5, {}, { id: 'g', tag: 'T', members: [{ member: 'x' }, { you: true, member: 'me' }] }, { id: null, members: 'x' }].map((g) => ({ g, key: GB.guildBadgeKey(g) }));
  write('book.json', { scripts, members, badges, refused: ['auth', 'offline', 'no-guild', 'x'].map((e) => GB.guildRefused(e)), unsure: GB.GUILD_DEPOSIT_UNSURE });
}
console.log('society_guild fixtures written');

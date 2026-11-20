// The rest loop, the camp, the hearth, the tavern and Foraging's loot (crates/dfo-travel: rest_session.rs, rest_items.rs,
// camp.rs, hearth.rs, tavern.rs, forage_loot.rs): the real JS run over many inputs, each answer written down as
// [name, args, answer] for the Rust tests to match exactly. Rolls come from a seeded list both sides read in turn. No
// ARENA2 data.
import { travelCases } from './travelCases.mjs';

import * as rs from '../../src/systems/rest/restSession.js';
import * as ri from '../../src/systems/rest/restItems.js';
import { restAilmentLines } from '../../src/systems/rest/restWarning.js';
import { bedInReach } from '../../src/systems/rest/restAct.js';
import * as camp from '../../src/systems/survival/camp.js';
import * as hearth from '../../src/systems/survival/hearth.js';
import * as tv from '../../src/systems/survival/tavernMenu.js';
import * as fl from '../../src/systems/foraging/foragingLaw.js';
import { SURVIVAL_RULES, SURVIVAL_STORED } from '../../src/systems/survival/difficulty.js';
import { createSurvivalItem } from '../../src/systems/survival/items.js';
import { setPref, getPref } from '../../src/systems/uiPrefs.js';
import { maxFatigue } from '../../src/systems/statMods.js';

const { add, write } = travelCases();
const clone = (o) => JSON.parse(JSON.stringify(o));
const N = [NaN, Infinity, -Infinity, -0];

// A seeded list of rolls in [0, 1): both sides read it in turn, from the start again when it runs out.
function mulberry(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const rollsOf = (seed, n) => {
  const r = mulberry(seed);
  return Array.from({ length: n }, r);
};
const reader = (list) => {
  let i = 0;
  return () => list[i++ % list.length];
};

// ---- restSession.js: the dispatch, CanRest, the interior's place and spot, the loiter lines ----
for (let m = 0; m < 64; m++) {
  const bag = {
    enemiesNearby: !!(m & 1),
    swimming: !!(m & 2),
    grounded: !(m & 4),
    racialOverrideBlocks: !!(m & 32),
  };
  for (const prevented of [null, '', 'A ritual holds you awake.']) {
    for (const offer of [false, true]) {
      if (m & 8 && prevented !== null && offer) continue;
      const calls = [];
      const r = rs.restDecision({
        ...bag,
        preventedMessage: () => (calls.push('p'), prevented),
        giveOffer: () => (calls.push('o'), offer),
      });
      add('restDecision', [bag, prevented, offer], { r, calls: calls.join('') });
    }
  }
}
const rooms = [null, { expiryMinutes: 1000 }, { expiryMinutes: 1001, allocatedBedIndex: 2 }, { expiryMinutes: 940, allocatedBedIndex: 5 }, { expiryMinutes: 900 }, { expiryMinutes: 2000.5, allocatedBedIndex: -1 }];
for (let m = 0; m < 512; m += 7) {
  for (const room of m % 2 ? rooms.slice(0, 3) : rooms.slice(2)) {
    for (const buildingType of m % 3 ? [null, rs.BUILDING_TAVERN] : [9]) {
      const bag = {
        inTownOutside: !!(m & 1) && !!(m & 256),
        inTownLocation: !!(m & 2),
        insideBuilding: !(m & 4),
        buildingType,
        permanentScene: !!(m & 8),
        isShip: !!(m & 16) && !!(m & 128),
        houseOwned: !!(m & 32) && !!(m & 128),
        room,
        nowMinutes: 941,
        restMarkers: m & 64 ? 3 : 0,
        guildCanRest: !!(m & 128),
        alreadyWarned: !!(m & 256),
      };
      add('canRest', [bag], rs.canRest(bag));
    }
  }
}
for (const now of [NaN, Infinity, 0, 999.5]) add('canRest', [{ inTownLocation: true, insideBuilding: true, permanentScene: true, room: { expiryMinutes: 1000 }, nowMinutes: now, restMarkers: 1 }], rs.canRest({ inTownLocation: true, insideBuilding: true, permanentScene: true, room: { expiryMinutes: 1000 }, nowMinutes: now, restMarkers: 1 }));
for (let m = 0; m < 64; m += 2) {
  for (const building of [null, { buildingType: rs.BUILDING_SHIP }, { buildingType: rs.BUILDING_TAVERN }, { buildingType: 3 }]) {
    const bag = {
      inTownLocation: !!(m & 1),
      building,
      nowMinutes: 500,
      restMarkers: m & 2 ? 2 : 0,
      permanentScene: !!(m & 4),
      houseOwned: !!(m & 8),
      room: m & 16 ? { expiryMinutes: 700, allocatedBedIndex: 1 } : null,
      guildCanRest: !!(m & 32),
      homeBed: !!(m & 2) && !!(m & 8),
    };
    const place = rs.interiorRestPlace(bag);
    add('interiorRestPlace', [bag], { place, verdict: rs.canRest(place) });
    for (const [pressedBed, fireNear] of [[false, false], [true, false], [false, true]]) add('interiorRestSpot', [{ houseOwned: place.houseOwned, isShip: place.isShip, room: !!place.room }, pressedBed, fireNear], rs.interiorRestSpot(place, { pressedBed, fireNear }));
  }
}
add('interiorRestSpot', [null, false, true], rs.interiorRestSpot(null, { fireNear: true }));
add('cannotLoiterLines', [rs.loiterLimitHours()], clone(rs.cannotLoiterLines()));

// ---- the session: scripted deps, each frame's answer and the calls in order ----
function runSession(sc) {
  const log = [];
  const n = { dead: 0, vit: 0, enemy: 0, prev: 0, top: 0, cancel: 0, tick: 0 };
  const deps = {
    dead: () => sc.deadAt.includes(n.tick),
    enemiesNearby: () => sc.enemiesAt.includes(++n.enemy),
    advanceMinutes: (m) => log.push(`a${m}`),
    tickVitals: () => (log.push('v'), sc.healAt !== null && ++n.vit >= sc.healAt),
  };
  if (sc.healAt !== null) deps.fullyHealed = () => n.vit >= sc.healAt;
  if (sc.cancelAt.length) deps.canceledByFollower = () => sc.cancelAt.includes(n.tick);
  if (sc.prevented) deps.preventedRestMessage = () => sc.prevented[String(++n.prev)] ?? null;
  if (sc.quests) deps.tickQuests = () => log.push('q');
  if (sc.onBreak) deps.onEnemyBreak = () => log.push('b');
  const top = sc.covered ? () => !sc.covered.includes(++n.top) : null;
  const s = new rs.RestSession(sc.mode, sc.hours, deps, sc.rented, top);
  const frames = [];
  for (const dt of sc.dts) {
    if (sc.abortAt.includes(n.tick)) s.abortForEnemySpawn();
    const r = sc.endEarlyAt === n.tick ? s.endEarly() : s.tick(dt);
    n.tick++;
    frames.push(r);
    if (r) break;
  }
  return { frames, log: log.join(','), hoursRemaining: s.hoursRemaining, totalHours: s.totalHours, rented: s.remainingHoursRented };
}
const sessionRng = mulberry(77);
const pick = (r, list) => list[Math.floor(r() * list.length)];
const scripts = [];
for (const mode of ['timed', 'full', 'loiter']) {
  for (const hours of [0, 1, 3, 8, -2, 2.5, NaN, undefined]) {
    for (const rented of [-1, 1, 3, 0]) {
      scripts.push({ mode, hours, rented, dts: Array(60).fill(0.1), deadAt: [], healAt: mode === 'full' ? 4 : null, enemiesAt: [], prevented: null, covered: null, cancelAt: [], abortAt: [], endEarlyAt: -1, quests: true, onBreak: true });
    }
  }
}
for (let i = 0; i < 170; i++) {
  const r = sessionRng;
  const mode = pick(r, ['timed', 'full', 'loiter']);
  const dts = Array.from({ length: 30 }, () => pick(r, [0, 0.016, 0.05, 0.075, 0.1, 0.125, 0.3, 1, 2.5]));
  if (i % 17 === 0) dts[3] = NaN;
  if (i % 23 === 0) dts[2] = Infinity;
  const prev = r() < 0.35 ? { [String(1 + Math.floor(r() * 12))]: pick(r, ['', 'The ritual is not done.']) } : null;
  scripts.push({
    mode,
    hours: pick(r, [1, 2, 4, 6, 12]),
    rented: pick(r, [-1, -1, 1, 2, 5]),
    dts,
    deadAt: r() < 0.1 ? [Math.floor(r() * 20)] : [],
    healAt: mode === 'full' || r() < 0.3 ? 1 + Math.floor(r() * 6) : null,
    enemiesAt: r() < 0.3 ? [1 + Math.floor(r() * 5)] : [],
    prevented: prev,
    covered: r() < 0.3 ? [1 + Math.floor(r() * 30), 1 + Math.floor(r() * 30), 1 + Math.floor(r() * 30)] : null,
    cancelAt: r() < 0.15 ? [Math.floor(r() * 25)] : [],
    abortAt: r() < 0.15 ? [Math.floor(r() * 25)] : [],
    endEarlyAt: r() < 0.1 ? Math.floor(r() * 25) : -1,
    quests: r() < 0.7,
    onBreak: r() < 0.7,
  });
}
for (const sc of scripts) add('session', [sc], runSession(sc));
for (const k of ['MINUTES_PER_TICK', 'REST_WAIT_PER_HOUR', 'LOITER_WAIT_PER_HOUR', 'MAX_REST_HOURS', 'PROMPT_MAX_CHARS', 'PROMPT_INITIAL', 'REST_PROMPT', 'LOITER_PROMPT', 'HAVE_NOT_RENTED_ROOM', 'ILLEGAL_REST_WARNING', 'EXPIRED_RENTED_ROOM', 'CANNOT_REST_MORE_THAN_99_HOURS_ID', 'BUILDING_TAVERN', 'BUILDING_SHIP', 'BUILDING_NONE']) add('restConst', [k], rs[k]);
add('restConst', ['REST_TEXT'], rs.REST_TEXT);

// ---- restWarning.js and restAct.js bedInReach ----
const effects = [
  { kind: 'poison' },
  { kind: 'poison', ended: true },
  { kind: 'disease' },
  { kind: 'disease', infection: true },
  { kind: 'disease', ended: 1 },
  { kind: 'curse' },
];
for (let m = 0; m < 64; m++) {
  const list = effects.filter((_, i) => m & (1 << i));
  add('restAilmentLines', [list], restAilmentLines({ activeEffects: list }));
}
add('restAilmentLines', [[]], restAilmentLines(null));
const beds = [
  { aabb: { min: [0, 0, 0], max: [2, 0.6, 1] } },
  { aabb: { min: [10, 3, -4], max: [11, 3.5, -2] } },
];
const bedR = mulberry(5);
for (let i = 0; i < 300; i++) {
  const pos = [bedR() * 16 - 3, bedR() * 5 - 1, bedR() * 10 - 6];
  if (i % 31 === 0) pos[i % 3] = N[i % 4];
  const reach = i % 7 === 0 ? pick(bedR, [0, 2.5, NaN, Infinity, 3.2]) : undefined;
  const list = i % 5 === 0 ? [beds[1]] : beds;
  add('bedInReach', [list, pos, reach ?? 4], bedInReach(list, pos, reach));
}
add('bedInReach', [beds, null, 4], bedInReach(beds, null));
add('bedInReach', [[], [0, 0, 0], 4], bedInReach([], [0, 0, 0]));

// ---- restItems.js: rows, card lines, charges, uses, shelves, loot ----
add('restItemRows', [], ri.REST_ITEM_ROWS.map((r) => ({ index: r.index, name: r.name, baseWeight: r.baseWeight, hitPoints: r.hitPoints, basePrice: r.basePrice, rarity: r.rarity, icon: [r.worldTextureArchive, r.worldTextureRecord], stackable: r.stackable, isNotRepairable: r.isNotRepairable })));
for (let t = 1698; t <= 1708; t++) {
  add('isRestItem', [t], ri.isRestItem({ templateIndex: t }));
  for (const c of [undefined, 0, 1, 2, 10, 1.5, NaN]) add('restItemLines', [t, c ?? null], ri.restItemLines({ templateIndex: t, currentCondition: c }));
}
for (const n of [0, 1, 3, 8, 2.5]) add('firewoodFed', [n], ri.REST_ITEM_TEXT.firewoodFed(n));
add('restItemText', [], Object.fromEntries(Object.entries(ri.REST_ITEM_TEXT).filter(([, v]) => typeof v === 'string')));
for (const c of [undefined, 3, 2, 1, 0, -1, 0.5, 1.5, NaN, Infinity]) {
  const it = { templateIndex: 1704, currentCondition: c };
  const list = [it];
  const gone = ri.spendCharge(it, list);
  add('spendCharge', [c ?? null], { gone, condition: it.currentCondition });
}
// the tonic, the salts, the draught: with Climates & Calories off and on
const keptTier = getPref('survival');
const fresh = (now, o = {}) => ({ lastAte: now - 10, thirst: 0, wet: 0, sleepDebt: 0, awakeSince: now, exposure: 0, fed: 0, drunk: 0, rotMinutes: 0, rotDays: 0, stiffUntil: 0, notes: {}, ...o });
for (const tier of ['off', 'hard']) {
  setPref('survival', SURVIVAL_STORED[tier]);
  for (const fatigue of [undefined, 0, 100, 7000, 7680]) {
    for (const debt of [0, 2, 6]) {
      const entity = { fatigue, stats: { strength: 60, endurance: 60 }, survival: fresh(1000, { sleepDebt: debt }) };
      const max = maxFatigue(entity);
      const it = { templateIndex: 1703, stackCount: 2 };
      const r = ri.useTonic(it, [it], entity, 1000);
      add('useTonic', [fatigue ?? null, max, tier !== 'off', debt], { text: r.text, fatigue: entity.fatigue, sleepDebt: entity.survival.sleepDebt });
    }
  }
  for (const debt of [0, 3, 4, 9]) {
    for (const waking of [undefined, 0, 1030, 990]) {
      const e = { survival: fresh(1000, { sleepDebt: debt, ...(waking === undefined ? {} : { wakingUntil: waking }) }) };
      const it = { templateIndex: 1705, currentCondition: 2 };
      const r = ri.useSalts(it, [it], e, 1000);
      add('useSalts', [tier !== 'off', debt, waking ?? null, 1000], { text: r.text, wakingUntil: e.survival.wakingUntil ?? null, condition: it.currentCondition });
    }
  }
}
setPref('survival', keptTier);
for (const draught of [false, true]) {
  const e = { survival: fresh(0, { draught }) };
  const it = { templateIndex: 1706 };
  const r = ri.useDraught(it, [it], e, 0);
  add('useDraught', [draught], { text: r.text, draught: e.survival.draught });
}
for (const [mag, max, c] of [[0, 100, 3], [80, 100, 1], [undefined, 55, 2], [10, undefined, 1], [10, 0, 0]]) {
  const entity = { magicka: mag, maxMagicka: max, items: [] };
  const candle = { templateIndex: 1704, currentCondition: c };
  entity.items.push(candle);
  ri.useCandle(candle, entity.items, entity);
  const text = ri.meditate(entity);
  add('meditate', [mag ?? null, max ?? null, c], { text, magicka: entity.magicka, condition: candle.currentCondition });
}
for (const kind of ['GeneralStore', 'Alchemist', 'Pawn']) {
  for (const quality of [1, 10, 14, 15, 20, NaN]) {
    for (const online of [false, true]) {
      for (let seed = 0; seed < 4; seed++) {
        const rolls = rollsOf(1000 + seed, 8);
        const stock = ri.restItemsStock(kind, quality, reader(rolls), { online });
        add('restItemsStock', [kind, quality, rolls, online, ri.restItemsAvailable(online)], stock.map((i) => i.templateIndex));
      }
    }
  }
}
for (const q of [0, 1, 2, 3, 4, 5, 2.5, NaN]) {
  add('restLootChances', ['pile', q], ri.restLootChances(ri.REST_PILE_CHANCES, q));
  add('restLootChances', ['foe', q], ri.restLootChances(ri.REST_FOE_CHANCES, q));
}
for (let seed = 0; seed < 60; seed++) {
  const rolls = rollsOf(2000 + seed, 6).map((x) => x * 0.12);
  for (const table of ['pile', 'foe']) {
    const chances = table === 'pile' ? ri.REST_PILE_CHANCES : ri.REST_FOE_CHANCES;
    add('rollRestLoot', [table, rolls, true], ri.rollRestLoot([], chances, reader(rolls), { online: true }).map((i) => i.templateIndex));
  }
}
for (const key of ['A', 'I', 'J', 'K', 'O', 'P', 'j', 'Jx', '', 'Ω', '😀', null]) add('isDeepPileKey', [key], ri.isDeepPileKey(key));

// ---- camp.js ----
const kinds = [camp.CAMP_KIND.Tent, camp.CAMP_KIND.Fire];
for (const kind of kinds) {
  for (let m = 0; m < 32; m++) {
    for (const ground of [0, 12.5, null, NaN]) {
      const place = { insideBuilding: !!(m & 1), insideDungeon: !!(m & 2), inTown: !!(m & 4), enemiesNearby: !!(m & 8), inWater: !!(m & 16) };
      add('campDecision', [kind, place, ground], camp.campDecision(kind, { ...place, ground }));
    }
  }
}
const campR = mulberry(42);
const yaws = [0, Math.PI / 2, -Math.PI, Math.PI, 3 * Math.PI, -7.5, 1e9, 0.3, NaN, Infinity, -0];
for (let i = 0; i < 160; i++) {
  const feet = [campR() * 2000 - 1000, campR() * 50, campR() * 2000 - 1000];
  const yaw = i < yaws.length ? yaws[i] : campR() * 20 - 10;
  const probe = pick(campR, [null, 0, 1, 5.5, 6, 6.5, -2, NaN]);
  add('campSpot', [feet, yaw, probe], camp.campSpot(feet, yaw, probe === null ? null : () => probe));
  add('wrapAngle', [yaw], camp.newCamp({ id: 1, pos: [0, 0, 0], yaw }).yaw);
  add('tentPos', [[1, 2, 3], yaw], camp.tentPos({ pos: [1, 2, 3], yaw }));
}
for (const m of [[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0.5, 0, 0, 0, 0, 1], [0, 0, 0, 0, 0, 0, 0, 0, -0.3, 0, -0.9, 0, 0, 0, 0, 1], [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]]) add('deckYaw', [m], camp.deckYaw(m));
const decks = [
  { mine: true, uid: 3, local: [1, 2, 3], yaw: 7 },
  { peer: 'Bob_1', uid: 4, local: [-120, 60, 120], yaw: -4 },
  { peer: 'Bob 1', uid: 4, local: [0, 0, 0], yaw: 0 },
  { mine: false, peer: 'x', uid: 0, local: [0, 0, 0], yaw: 0 },
  { mine: true, uid: 1.5, local: [0, 0, 0], yaw: 0 },
  { mine: true, uid: 2 ** 53, local: [0, 0, 0], yaw: 0 },
  { mine: true, uid: 2, local: [0, 61, 0], yaw: 0 },
  { mine: true, uid: 2, local: [121, 0, 0], yaw: 0 },
  { mine: true, uid: 2, local: [0, 0], yaw: 0 },
  { mine: true, uid: 2, local: [0, 0, NaN], yaw: 0 },
  { mine: true, uid: 2, local: [0, 0, 0], yaw: NaN },
  { mine: true, uid: 2, local: [0, 0, 0] },
  { mine: 'yes', peer: 'p', uid: 2, local: [0, 0, 0], yaw: 1 },
  { mine: true, peer: 'p', uid: 9, local: [0, 0, 0], yaw: 1 },
  { peer: 'a'.repeat(48), uid: 9, local: [0, 0, 0], yaw: 1 },
  { peer: 'a'.repeat(49), uid: 9, local: [0, 0, 0], yaw: 1 },
  { peer: '', uid: 9, local: [0, 0, 0], yaw: 1 },
  [1, 2],
  null,
  'deck',
];
for (const d of decks) add('validDeck', [d], camp.validDeck(d));

const baseCamps = [
  { id: 'a', owner: 'me', kind: 'tent', pos: [0, 0, 0], yaw: 0, litUntil: 500, wear: 5, placedAt: 20 },
  { id: 'b', owner: 'me', kind: 'tent', pos: [3, 0, 0], yaw: 1, litUntil: 100, wear: 0, placedAt: 20 },
  { id: 'c', owner: 'me', kind: 'fire', pos: [0, 1, 3], yaw: 0, litUntil: 500, wear: 3, placedAt: 20, fuel: true, gear: { templateIndex: 541, currentCondition: 3, maxCondition: 8 } },
  { id: 'd', owner: 'me', kind: 'fire', pos: [1, 0, 1], yaw: 0, litUntil: 100, wear: 1, placedAt: 20, fuel: true },
  { id: 'e', owner: 'me', kind: 'fire', pos: [2, 0, 2], yaw: 0, litUntil: 380, wear: 1, placedAt: 200, jar: true },
  { id: 'f', owner: 'bo', kind: 'fire', pos: [0, 0, -2], yaw: 0, litUntil: 100, wear: 0, placedAt: 20 },
  { id: 'g', owner: null, kind: 'tent', pos: [5, 0, 5], yaw: 0, litUntil: null, wear: 2.7, placedAt: null, gear: { templateIndex: 530, currentCondition: 2, maxCondition: 50 } },
  { id: 'h', owner: 'me', kind: 'fire', pos: [-3, 0, 0], yaw: 0, litUntil: 300, wear: 8, placedAt: 20, fuel: true, gear: { templateIndex: 541, currentCondition: 8 } },
];
const pc = (c) => {
  const o = { id: c.id, owner: c.owner, kind: c.kind, pos: c.pos, yaw: c.yaw, litUntil: c.litUntil ?? null, wear: c.wear, placedAt: c.placedAt ?? null };
  if (c.jar) o.jar = true;
  if (c.fuel) o.fuel = true;
  if (c.gear) o.gear = item(c.gear);
  if (c.deck) o.deck = c.deck;
  return o;
};
const item = (it) => (it ? { templateIndex: it.templateIndex, currentCondition: it.currentCondition, maxCondition: it.maxCondition, stackCount: it.stackCount } : null);
for (const c of baseCamps) {
  for (const now of [0, 99.5, 100, 300, 499, 500, 1000, NaN]) {
    add('fireLit', [c, now], camp.fireLit(c, now));
    add('campExpired', [c, now], camp.campExpired(c, now));
    for (const mine of [false, true]) {
      add('campInfoText', [c, now, mine], camp.campInfoText(c, now, mine));
      add('canStoke', [c, now, mine], camp.canStoke(c, now, mine));
      for (const online of [false, true]) add('campMenu', [c, now, mine, online], camp.campMenu(c, now, mine, { online }));
    }
  }
  for (const from of [0, 200, 1000, NaN]) {
    const k = clone(c);
    add('stokeFire', [c, from], { ok: camp.stokeFire(k, from), camp: pc(k) });
  }
  add('fieldCookKeeps', [c], camp.fieldCookKeeps(c));
  for (const fc of [false, true]) {
    const k = clone(c);
    add('spendCampNight', [c, 700, fc], { r: camp.spendCampNight(k, 700, fc), camp: pc(k) });
  }
  add('packCamp', [c], ((r) => ({ item: item(r.item), text: r.text }))(camp.packCamp(clone(c))));
  add('strikeCamp', [c], ((r) => ({ item: item(r.item), text: r.text }))(camp.strikeCamp(clone(c))));
}
add('baseCamps', [], baseCamps.map(pc));
add('packSavedFires', ['base'], camp.packSavedFires(clone(baseCamps)).map(item));
add('packSavedFires', [null], camp.packSavedFires(null));
add('campWorn', [], (() => {
  const k = clone(baseCamps[2]);
  k.wear = -3;
  camp.campWorn(k);
  return pc(k);
})());
for (const now of [0, 150, 400, NaN]) {
  for (const pos of [[0, 0, 0], [0, 1, 0.5], [2.5, 0, 2.5], [-3, 0, 3.9], [100, 0, 0], [NaN, 0, 0]]) {
    for (const reach of [4, 1, 0, Infinity]) {
      const f = camp.nearestFire(baseCamps, pos, now, reach);
      add('nearestFire', [pos, now, reach], f ? f.id : null);
    }
    add('byFire', [pos, now], camp.byFire(baseCamps, pos, now));
    add('tentNear', [pos, 4], camp.tentNear(baseCamps, pos));
    add('tentNear', [pos, 1], camp.tentNear(baseCamps, pos, 1));
  }
}
add('tentNear', [null, 4], camp.tentNear(baseCamps, null));
for (const [id, owner, kind, pos, yaw, now, wear] of [['x', 'me', 'tent', [1, 2, 3], 9, 100, 7.9], ['y', null, 'fire', [0, 0, 0], -4, 0, -2.5], ['z', 'p', 'fire', [1, 1, 1], 0, 50.5, 2 ** 32 + 3]]) {
  add('newCamp', [id, owner, kind, pos, yaw, now, wear], pc(camp.newCamp({ id, owner, kind, pos, yaw, now, wear })));
}
// the placing: Camping Equipment, a Campfire, an Ember Jar (one and a stack), and something no camp stands from
const placeItems = [
  { templateIndex: 530, currentCondition: 50, maxCondition: 50 },
  { templateIndex: 530, currentCondition: 0, maxCondition: 50 },
  { templateIndex: 541, currentCondition: 3, maxCondition: 8 },
  { templateIndex: 541, currentCondition: 0 },
  { templateIndex: 541 },
  { templateIndex: 1701, stackCount: 3 },
  { templateIndex: 1701 },
  { templateIndex: 531 },
  { templateIndex: 530, currentCondition: 2.6 },
];
const placeR = mulberry(9);
for (let i = 0; i < 140; i++) {
  const it = clone(placeItems[i % placeItems.length]);
  const list = [{ templateIndex: 999 }, it, { templateIndex: 1 }];
  const place = { insideBuilding: placeR() < 0.1, insideDungeon: placeR() < 0.3, inTown: placeR() < 0.1, enemiesNearby: placeR() < 0.1, inWater: placeR() < 0.1 };
  const probe = pick(placeR, [null, 1, 2.5, 7]);
  const ctx = {
    now: Math.floor(placeR() * 5000),
    owner: pick(placeR, [null, 'me', 'P_2']),
    feet: [placeR() * 100, placeR() * 10, placeR() * 100],
    yaw: placeR() * 7 - 3.5,
    place,
    standing: pick(placeR, [0, 3, 4, 6, 2.5, -1]),
    id: pick(placeR, [null, null, 'camp-1']),
  };
  const before = clone(list);
  const r = camp.placeCampItem(it, list, { ...ctx, probe: probe === null ? null : () => probe });
  add('placeCampItem', [before, ctx, probe], {
    ok: r.ok,
    text: r.text,
    camp: r.camp ? pc(r.camp) : null,
    spent: r.spent,
    strike: r.strike ?? null,
    list: list.map(item),
  });
}
// cooking: the raw foods, a stage nearer fresh
const foods = [535, 538, 536, 531, 532];
for (const t of foods) {
  for (const stage of [0, 1, 2, 3, 4]) {
    const raw = createSurvivalItem(t, { foodStage: stage });
    for (const skillet of [false, true]) {
      const r = camp.cookFood(raw, null, { skillet });
      add('cookFood', [{ templateIndex: t, foodStage: raw.foodStage ?? 0, name: raw.name }, skillet], r ? { templateIndex: r.item.templateIndex, foodStage: r.item.foodStage ?? 0, name: r.item.name, minutes: r.minutes, text: r.text } : null);
    }
  }
}
const pack = foods.map((t) => createSurvivalItem(t)).concat([createSurvivalItem(540)]);
add('cookables', [pack.map((i) => i.templateIndex)], camp.cookables(pack).map((i) => pack.indexOf(i)));
add('hasSkillet', [pack.map((i) => i.templateIndex)], camp.hasSkillet(pack));
add('hasSkillet', [[535]], camp.hasSkillet([createSurvivalItem(535)]));
// the wire
const wireCamps = [
  ...baseCamps,
  { id: 'dk', owner: 'me', kind: 'fire', pos: [10.123456, -2.005, 3.3333], yaw: 2.71828, litUntil: 1234.5, wear: 4, placedAt: 0, deck: { mine: true, uid: 7, local: [1.23456, 2, -3.0005], yaw: 0.12345 } },
  { id: 'dp', owner: 'me', kind: 'tent', pos: [0.005, 0.015, -0.005], yaw: -0.0005, litUntil: NaN, wear: 3, placedAt: 0, deck: { peer: 'Pal', uid: 8, local: [0, 0, 0], yaw: 9 } },
  { id: 'db', owner: 'me', kind: 'fire', pos: [0, 0, 0], yaw: 0, litUntil: 10, wear: 1, placedAt: 0, deck: { mine: true, uid: 0, local: [0, 0, 0], yaw: 0 } },
];
for (const c of wireCamps) add('campWire', [{ ...pc(c), litUntil: c.litUntil }], camp.campWire(c));
const records = [
  { i: 'a1', k: 0, p: [1, 2, 3], y: 7, u: 500, w: 3 },
  { i: 'a2', k: 1, p: [1, 2, 3], y: -7, u: -1, w: 0, j: 1 },
  { i: 'a3', k: 0, p: [1, 2, 3], y: 0, u: 5, w: 3, j: 1 },
  { i: 'a4', k: 1, p: [268435456, 100000, -268435456], y: 0, u: 2 ** 31, w: 255 },
  { i: 'a5', k: 1, p: [268435457, 0, 0], y: 0, u: 0, w: 0 },
  { i: 'a6', k: 1, p: [0, 100001, 0], y: 0, u: 0, w: 0 },
  { i: 'a7', k: 2, p: [0, 0, 0], y: 0, u: 0, w: 0 },
  { i: 'a8', k: 1, p: [0, 0], y: 0, u: 0, w: 0 },
  { i: 'a9', k: 1, p: [0, 0, 0], y: 0, u: -2, w: 0 },
  { i: 'b1', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 1.5 },
  { i: 'b2', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 256 },
  { i: 'b3', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 0, j: 2 },
  { i: 'b4', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 0, d: ['', 4, 1, 2, 3, 9] },
  { i: 'b5', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 0, d: ['Pal', 4, 1, 2, 3, -9] },
  { i: 'b6', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 0, d: ['bad id', 4, 1, 2, 3, 0] },
  { i: 'b7', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 0, d: ['', 0, 1, 2, 3, 0] },
  { i: 'b8', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 0, d: ['', 4, 1, 2] },
  { i: 'b9', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 0, d: 'x' },
  { i: 'c1', k: 1, p: [0, 0, 0], y: NaN, u: 0, w: 0 },
  { i: 'c2', k: 1, p: [0, NaN, 0], y: 0, u: 0, w: 0 },
  { i: 'c3', k: 1, p: [0, 0, 0], y: 0, u: Infinity, w: 0 },
  { i: '', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 0 },
  { i: 'x'.repeat(49), k: 1, p: [0, 0, 0], y: 0, u: 0, w: 0 },
  { i: 'Me', k: 1, p: [0, 0, 0], y: 0, u: 0, w: 0, d: ['Me', 4, 1, 2, 3, 1] },
  { i: 'a1', k: 1, p: [9, 9, 9], y: 0, u: 0, w: 0 },
  { i: 'a10', k: 0, p: [4, 4, 4], y: 1, u: 4, w: 4 },
  { i: 'a11', k: 0, p: [4, 4, 4], y: 1, u: 4, w: 4 },
  { k: 1 },
  null,
  [1],
];
for (const r of records) {
  const v = camp.validCampRecord(r);
  add('validCampRecord', [r], v);
  if (v) for (const [owner, self] of [['Pal', null], [null, 'Me'], ['Zed', 'Pal']]) add('campFromWire', [v, owner, self], pc(camp.campFromWire(v, owner, (p) => [p[0] + 1, p[1], p[2] - 1], self)));
}
for (const owner of ['me', 'bo', 'zz', null]) {
  for (const recs of [records, records.slice(12, 16), [], null]) {
    const out = camp.mergeOwnerCamps(clone(baseCamps), owner, recs, (p) => [p[0], p[1] + 1, p[2]], 'Me');
    add('mergeOwnerCamps', [owner, recs, 'Me'], out.map(pc));
  }
}
add('campText', [], Object.fromEntries(Object.entries(camp.CAMP_TEXT).filter(([, v]) => typeof v === 'string')));
for (const n of [0, 1, 2, 7.5]) add('fuelLeft', [n], camp.CAMP_TEXT.fuelLeft(n));
add('cookedText', ['Raw Fish'], camp.CAMP_TEXT.cooked('Raw Fish'));

// ---- hearth.js ----
const flats = [
  { archive: 210, record: 0, x: 0, y: 1, z: 0, foot: 0, w: 1, h: 2 },
  { record: 1, x: 3, y: 1, z: 0 },
  { archive: 210, record: 20, x: 0, y: 0, z: 3.5, foot: -1, w: 0.5, h: 1.5 },
  { archive: 210, record: 6, x: 1, y: 1, z: 1 },
  { archive: 211, record: 0, x: 1, y: 1, z: 1 },
  { x: 2, y: 2, z: 2 },
  null,
  { archive: 210, record: 1, x: 10, y: 0, z: 10, foot: 0, w: 0, h: 2 },
  { archive: 210, record: 0, x: -2, y: 0, z: 0, foot: NaN, w: 1, h: 2 },
  { archive: 210, record: 20, x: 0, y: -4, z: 0, foot: 0, w: 1, h: -1 },
];
for (const [a, r] of [[210, 0], [210, 1], [210, 20], [210, 2], [211, 1], [210, null], [NaN, 0]]) add('isHearthFlat', [a, r], hearth.isHearthFlat(a, r));
const hs = hearth.collectHearths(flats);
add('collectHearths', [flats], hs);
add('collectHearths', [null], hearth.collectHearths(null));
for (const h of [...hs, { x: 1, z: 1, foot: 0, w: 2 }, null]) add('hearthAabb', [h], hearth.hearthAabb(h));
for (const pos of [[0, 0, 0], [3, 1, 0], [0, 0, 3.4], [1, 1, 1], [10, 0, 10], [NaN, 0, 0], [100, 0, 0]]) {
  for (const reach of [4, 1, 0, 3, Infinity, NaN]) {
    for (const n of [-1, 0, 1, 2, 2.5, 10, NaN, -0, Infinity]) {
      const h = hearth.nearestHearth(hs, pos, reach, n);
      add('nearestHearth', [pos, reach, n], h ? hs.indexOf(h) : null);
      add('hearthNear', [pos, reach, n], hearth.hearthNear(hs, pos, reach, n));
    }
  }
}

// ---- tavernMenu.js ----
for (let region = -1; region <= 71; region++) {
  for (const climate of [223, 224, 226, 228, 229, 230, 231, 232, 233]) add('regionMenuDay', [region, climate], tv.regionMenuDay(region, climate));
}
for (const [r, c] of [[NaN, 226], [-0, 0], [1.5, 228], [Infinity, NaN], [0, 224.5]]) add('regionMenuDay', [r, c], tv.regionMenuDay(r, c));
for (const q of [-1, 0, 4, 4.9, 5, 12, 12.99, 13, 20, NaN]) add('menuTier', [q], tv.menuTier(q));
const menuR = mulberry(3);
const regionsHit = [-1, 0, 5, 9, 16, 22, 23, 26, 33, 49, 57, 61, 64, 70];
for (let i = 0; i < 100; i++) {
  const args = {
    climateIndex: pick(menuR, [223, 224, 225, 226, 227, 228, 229, 230, 231, 232]),
    regionIndex: pick(menuR, regionsHit),
    quality: pick(menuR, [1, 4, 5, 9, 12, 13, 17, 20]),
    hour: pick(menuR, [0, 4, 5, 6, 8, 10, 11, 12, 18, 23, 5.5, 10.5]),
    minutes: pick(menuR, [null, 523530, 523530 + 1440 * 236, 523530 + 1440 * 236 + 700, 518400 * 3 + 1440 * 236, 1440 * 359, NaN, 518400 * 2 + 10]),
    online: menuR() < 0.5,
  };
  add('tavernMenu', [args], tv.tavernMenu(args));
}
for (const drinks of [[{ price: 3, strength: 10 }, { price: 1, strength: 0 }, { price: 2 }], [{ price: 5, strength: 10 }, { price: 4, strength: 12 }], []]) add('innWaterPrice', [drinks], tv.innWaterPrice(drinks));
const sOf = (o) => ({ lastAte: 0, thirst: 40, wet: 0, sleepDebt: 0, awakeSince: 0, exposure: 0, fed: 0, drunk: 0, rotMinutes: 0, rotDays: 0, stiffUntil: 0, notes: {}, ...o });
for (const lastAte of [1000, 900, 780, 761, 760, 700, 500, 0, -2000]) {
  for (const worth of [240, 100]) {
    const s = sOf({ lastAte });
    const r = tv.tavernEat(s, 1000, worth);
    add('tavernEat', [sOf({ lastAte }), 1000, worth], { r, lastAte: s.lastAte, mealUntil: s.mealUntil ?? null, thirst: s.thirst });
  }
  add('mealHunger', [sOf({ lastAte }), 1000], tv.mealHunger(sOf({ lastAte }), 1000));
}
add('mealHunger', [null, 1000], tv.mealHunger(null, 1000));
const tiers = { hard: SURVIVAL_RULES.hard, casual: SURVIVAL_RULES.casual, boons: SURVIVAL_RULES.boons, none: null };
for (const [tier, rules] of Object.entries(tiers)) {
  for (const drunk of [0, 20, 30, 45, 49, 50, 60]) {
    for (const strength of drunk % 20 ? [0, 12, 40, NaN] : [10, 25, -5, 2.7]) {
      for (const endurance of [50, 40, 100]) {
        add('tavernPour', [drunk, strength, endurance, tier], tv.tavernPour(sOf({ drunk }), strength, { endurance, rules }));
        const s = sOf({ drunk });
        const r = tv.tavernDrink(s, strength, { endurance, rules });
        add('tavernDrink', [drunk, strength, endurance, tier], { r, drunk: s.drunk, thirst: s.thirst });
      }
    }
  }
  add('tavernPour', [null, 10, 50, tier], tv.tavernPour(null, 10, { endurance: 50, rules }));
  const skinsSets = [[], [{ templateIndex: 539, water: 2 }], [{ templateIndex: 539, water: 2 }, { templateIndex: 539, water: 0.5 }], [{ templateIndex: 531 }], [{ templateIndex: 539 }]];
  for (const lastAte of [1000, 700, 0]) {
    for (const row of [{ kind: 'food', worth: 240 }, { kind: 'food' }, { kind: 'drink', strength: 40 }, { kind: 'drink' }, { kind: 'header' }]) {
      add('tavernOrder', [sOf({ lastAte, drunk: 45 }), 1000, row, 50, tier, []], tv.tavernOrder(sOf({ lastAte, drunk: 45 }), 1000, row, { endurance: 50, rules, items: [] }));
    }
  }
  for (const items of skinsSets) add('tavernOrder', [sOf({}), 1000, { kind: 'water' }, 50, tier, items], tv.tavernOrder(sOf({}), 1000, { kind: 'water' }, { endurance: 50, rules, items }));
}
for (const r of [{ fatigue: 10, magicka: 10 }, { fatigue: 5, magicka: 0 }, {}, { fatigue: 200, magicka: 200 }]) {
  for (const [fatigue, maxF, mag, maxM] of [[0, 7680, 0, 100], [7000, 7680, 95, 100], [undefined, 6400, undefined, undefined]]) {
    const e = { fatigue, magicka: mag, maxMagicka: maxM };
    // maxFatigue reads live stats: the fixture's entity is given a plain fatigue max through the stats it reads
    const stats = maxF / 64 / 2;
    e.stats = { strength: stats, endurance: stats };
    const before = clone(e);
    tv.tavernRefresh(e, r);
    add('tavernRefresh', [before.fatigue ?? null, maxF, before.magicka ?? null, maxM ?? null, r], { fatigue: e.fatigue ?? null, magicka: e.magicka ?? null });
  }
}
for (const sky of [0, 359, 360, 361, 1439, 1440 + 300, -60, -1500, 5000.5, NaN]) {
  for (const endurance of [50, 47, 0]) {
    const s = sOf({ drunk: 99 });
    const r = tv.blackout(s, sky, { endurance });
    add('blackout', [sky, endurance], { minutes: r.minutes, drunk: s.drunk });
  }
  add('blackoutWaking', [sky], tv.blackoutWaking(sky));
}
add('tavernText', [], tv.TAVERN_MENU_TEXT);

// ---- foragingLaw.js: names, checks, yields, foods, loot ----
add('foragingTemplates', [], fl.FORAGING_TEMPLATES.map((t) => [t.index, t.name]));
for (const t of [1599, 1600, 1604, 1605, 1607, 1611, 1612, 1605.5]) {
  add('isForagingTemplate', [t], fl.isForagingTemplate(t));
  add('isForagingTool', [t], fl.isForagingTool(t));
  add('brokeMessage', [t, null], fl.brokeMessage(t));
  add('brokeMessage', [t, 'Skinning Knife'], fl.brokeMessage(t, 'Skinning Knife'));
  add('toolQuest', [t], fl.TOOL_QUESTS[t] ?? null);
  add('forageFood', [t], fl.FOODS[t] ?? null);
}
const worldR = mulberry(11);
for (let i = 0; i < 300; i++) {
  const w = {
    inside: worldR() < 0.15,
    insideDungeon: worldR() < 0.1,
    insideCastle: worldR() < 0.05,
    locationType: pick(worldR, [0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 14, 65535]),
    inLocationRect: worldR() < 0.5,
    hour: pick(worldR, [0, 6, 6.5, 12, 17.9, 18, 23]),
    climate: pick(worldR, [223, 224, 226, 228, 231]),
    region: pick(worldR, [17, 31, 40]),
    enemiesNear: worldR() < 0.1,
    carriedWeight: pick(worldR, [10, 200, 300, NaN]),
    maxEncumbrance: 250,
    swimming: worldR() < 0.2,
    exteriorWater: pick(worldR, ['None', 'Swimming', 'WaterWalking']),
  };
  const t = fl.TOOL_TEMPLATES[i % 6];
  const skip = i % 9 === 0 ? ['inside', 'town', 'daylight', 'sea'] : null;
  add('foragingRefusal', [t, w, skip], fl.foragingRefusal(t, w, skip));
  if (i % 6 === 3) add('netHasWater', [w], fl.netHasWater(w));
}
add('foragingRefusal', [1605, {}, null], fl.foragingRefusal(1605, {}, null));
const attrs = [0, 39, 40, 59, 60, 79, 80, 100, 39.5, NaN];
const yieldR = mulberry(21);
for (const a of attrs) {
  for (const b of attrs) {
    const rolls = [yieldR(), yieldR()];
    for (const climate of [224, 231]) add('woodAxeBundles', [a, b, climate, rolls], fl.woodAxeBundles({ intelligence: a, strength: b, climate }, reader(rolls)) ?? null);
    add('fishingCount', [a, b, rolls], fl.fishingCount({ intelligence: a, agility: b }, reader(rolls)) ?? null);
    add('pickAxeQuest', [a, b], fl.pickAxeQuest({ intelligence: a, agility: b }));
    add('spadeQuest', [a, b, false], fl.spadeQuest({ intelligence: a, endurance: b }));
    add('spadeQuest', [a, b, true], fl.spadeQuest({ intelligence: a, endurance: b }, true));
  }
}
for (const n of [0, 1, 2, 3, 4, -1, 5]) {
  add('woodAxeMessage', [n], fl.woodAxeMessage(n));
  add('fishingMessage', [n], fl.fishingMessage(n));
}
for (const climate of [223, 224, 225, 226, 227, 228, 229, 230, 231, 232]) for (const month of [0, 1, 2, 7, 8, 11, 1.5, NaN]) add('sickleQuest', [climate, month], fl.sickleQuest(climate, month));
for (let i = 0; i < 200; i++) {
  const rolls = [yieldR(), yieldR()];
  if (i % 50 === 0) rolls[0] = -0.1;
  if (i % 50 === 1) rolls[1] = NaN;
  const args = { intelligence: pick(yieldR, attrs), climate: pick(yieldR, [224, 226, 227, 228, 229, 231, 232]), monthValue: pick(yieldR, [0, 3, 8, 11]) };
  const d = fl.basketDraw(args, reader(rolls));
  add('basketDraw', [args.intelligence, args.climate, args.monthValue, rolls], { block: d.block, count: d.count ?? null, food: d.food ?? null });
  for (const cc of [false, true]) add('basketFind', [{ block: d.block, count: d.count ?? null, food: d.food ?? null }, cc], fl.basketFind(d, cc));
}
for (const [h, m] of [[1, 30], [-1, 5], [0, -3], [2.5, 0.5], [NaN, 1]]) add('raiseTimeSeconds', [h, m], fl.raiseTimeSeconds(h, m));
for (const [c, mx, p] of [[1000, 2000, 10], [100, 2000, 50], [0, 0, 0], [500.5, 1000, 33], [NaN, 1, 1]]) add('reduceFatigueBy', [c, mx, p], fl.reduceFatigueBy(c, mx, p));
for (const code of [0, 1, 4, 5, 7, 8, -1, null, 2.5]) add('determineForagingItem', [code], fl.determineForagingItem(code ?? undefined));
for (const rarity of [10, 1, 5, 13, 20]) for (const luck of [0, 50, 51, 77, 100, NaN]) for (const quality of [-1, 0, 7, 20, 3.3, NaN]) add('foragingItemCount', [rarity, luck, quality], fl.foragingItemCount(rarity, luck, quality));
const lootR = mulberry(31);
const tables = { common: fl.FORAGING_LOOT_TABLES.common, prisonMine: fl.FORAGING_LOOT_TABLES.prisonMine, stronghold: fl.FORAGING_LOOT_TABLES.stronghold, templeCoven: fl.FORAGING_LOOT_TABLES.templeCoven, haunt: fl.FORAGING_LOOT_TABLES.haunt };
add('forageLootTables', [], tables);
for (let i = 0; i < 300; i++) {
  const rolls = [lootR(), lootR(), lootR()];
  if (i % 40 === 0) rolls[0] = NaN;
  if (i % 40 === 1) rolls[1] = NaN;
  const luck = pick(lootR, [0, 30, 50, 80, 100]);
  const quality = pick(lootR, [-1, 1, 10, 20]);
  const name = pick(lootR, Object.keys(tables));
  add('rollForagingItemUsed', [luck, quality, rolls], fl.rollForagingItemUsed(fl.FORAGING_ITEM_CODES, luck, quality, reader(rolls)) ?? null);
  add('foragingLootItem', [name, luck, quality, rolls], fl.foragingLootItem(tables[name], luck, quality, reader(rolls)));
  const containerType = pick(lootR, [0, 4, 5, 3]);
  const buildingType = pick(lootR, [12, 9, 16, 0]);
  add('containerLootDraw', [containerType, buildingType, rolls], fl.containerLootDraw({ containerType, buildingType }, reader(rolls)).count);
  const di = pick(lootR, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 15, 18, 19, 255, -0, 2.5]);
  const dd = fl.dungeonLootDraw(di, reader(rolls));
  add('dungeonLootDraw', [di, rolls], { table: dd.table, count: dd.count });
  const isClass = lootR() < 0.5;
  const careerIndex = pick(lootR, [1, 7, 8, 12, 13, 16, 3, 0]);
  add('corpseLootDraw', [isClass, careerIndex, rolls], fl.corpseLootDraw({ isClass, careerIndex }, reader(rolls)).count ?? null);
}
add('foragingItemCodes', [], [fl.FORAGING_ITEM_CODES, fl.FORAGING_ITEM_RARITIES, fl.CORPSE_CLASS_CAREERS, fl.CORPSE_MONSTER_CAREERS]);

const n = write('camp.json');
console.log(`travel camp: ${n} cases`);

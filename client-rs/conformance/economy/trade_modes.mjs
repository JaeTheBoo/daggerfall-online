// The counter's trade window (src/systems/tradeModes.js), a paid service's floor and realm rule (tradeActs.js) and a
// pack's side of a trade (tradePack.js), run over generated pieces and written to fixtures/economy/trade_modes.json.
// The page state the JS reads live (isOnlinePage, Roleplay & Realism: Items' condition prices, the wagon upkeep tier)
// is set before each case and its effective value written into the case, so the Rust reads what the JS read.
import { economyCases } from './cases.mjs';

const src = '../../../src/';
await import('../items/boot.mjs');
await import(`${src}systems/gems.js`);
const tm = await import(`${src}systems/tradeModes.js`);
const ta = await import(`${src}systems/tradeActs.js`);
const tp = await import(`${src}systems/tradePack.js`);
const { GROUP_TEMPLATE_INDICES: G } = await import(`${src}systems/item/itemTemplatesData.js`);
const { setModSetting } = await import(`${src}systems/modSettings.js`);
const { rriModule } = await import(`${src}systems/roleplayRealismItems/rriItems.js`);
const { isOnlinePage } = await import(`${src}systems/online/onlineLane.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { wagonUpkeepRules } = await import(`${src}systems/upkeep/upkeepSwitch.js`);
const { calculateTradePrice } = await import(`${src}systems/shopStock.js`);
const { getHolidayId } = await import(`${src}systems/holidays.js`);
const { setActPlaces } = await import(`${src}systems/actPlace.js`);
const { setShopSky } = await import(`${src}systems/spell/spellPrices.js`);
const { totalGoldAmount } = await import(`${src}systems/court.js`);
const { setRealmLocked } = await import(`${src}systems/item/itemBound.js`);
const { itemWeight, GOLD_PIECE_WEIGHT_KG } = await import(`${src}systems/inventory.js`);
const { ALL_GEM_IDS } = await import(`${src}systems/loot/gemGrades.js`);

const c = economyCases();
const clone = (v) => JSON.parse(JSON.stringify(v));

// mulberry32: the pieces are drawn from one seed, so the fixture is the same each run
let seed = 0x7a3e1d;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = (a) => a[Math.floor(rnd() * a.length)];
const int = (lo, hi) => lo + Math.floor(rnd() * (hi - lo + 1));
const chance = (p) => rnd() < p;

/** The page as a case reads it; answers what the JS then reads. */
function env({ online = false, cond = true, wear = false } = {}) {
  globalThis.location = { search: online ? '?online=1' : '' };
  setModSetting('roleplay-realism-items', 'conditionBasedPrices', cond);
  setPref('skin', 'enhanced');
  setPref('wagonUpkeep', wear ? 'hard' : 'boons');
  return { online: isOnlinePage(), cond: rriModule('conditionBasedPrices'), wear: wagonUpkeepRules()?.wearPrices === true };
}
const ENVS = [
  { online: false, cond: true, wear: false },
  { online: false, cond: false, wear: true },
  { online: true, cond: true, wear: false },
  { online: true, cond: true, wear: true },
];

const PLATE = Array.from({ length: 10 }, (_, i) => 0x200 + i);
const GEMS = ['empty', ...ALL_GEM_IDS];
const AFFIX = ['damage', 'armor', 'stat', 'resist', 'skill', 'leech', 'technique', 'nope'];

/** One piece of some kind, with some of the fields the counter reads. */
function piece() {
  const kind = pick(['weapon', 'weapon', 'armor', 'armor', 'potion', 'misc', 'cloth', 'gem', 'cart', 'horse', 'essential', 'bag', 'gold', 'arrow']);
  let it;
  switch (kind) {
    case 'weapon':
      it = { group: 'Weapons', templateIndex: pick(G.Weapons.filter((t) => t !== 131)), material: int(0, 9) };
      break;
    case 'arrow':
      it = { group: 'Weapons', templateIndex: 131, material: pick([0, 9]), stackCount: int(1, 40) };
      break;
    case 'armor':
      it = { group: 'Armor', templateIndex: pick(G.Armor), material: pick([0, 0x100, 0x103, ...PLATE, 0x209, 0x209]) };
      break;
    case 'potion':
      it = { group: 'UselessItems1', templateIndex: 83, stackCount: int(1, 6), value: pick([5, 40, 250, undefined]) };
      break;
    case 'misc':
      it = { group: 'UselessItems1', templateIndex: pick(G.UselessItems1) };
      break;
    case 'cloth':
      it = { group: 'MensClothing', templateIndex: pick(G.MensClothing) };
      break;
    case 'gem':
      it = { group: 'Gems', templateIndex: int(0, 7), stackCount: int(1, 3) };
      break;
    case 'cart':
      it = { group: 'Transportation', templateIndex: 93, wagonKind: pick(['cart', 'openWagon', 'caravan', 'nope']) };
      break;
    case 'horse':
      it = { group: 'Transportation', templateIndex: 94 };
      break;
    case 'essential':
      it = { group: pick(['UselessItems2', 'MiscItems']), templateIndex: pick([541, 1702]), stackCount: int(1, 4) };
      break;
    case 'bag':
      it = { group: 'UselessItems2', templateIndex: 600 };
      break;
    case 'gold':
      it = { group: 'Currency', templateIndex: 276, stackCount: int(1, 500) };
      break;
  }
  if (chance(0.6)) it.value = pick([0, 1, 7, 55, 300, 1200, 9000, 76800, 153600, 2.5]);
  if (chance(0.7)) {
    const max = int(1, 4000);
    it.maxCondition = max;
    it.currentCondition = chance(0.3) ? max : int(0, max);
    if (chance(0.4)) {
      it.foundCondition = int(0, it.currentCondition);
      if (chance(0.6)) it.selfMended = int(0, 800);
    }
  }
  if (chance(0.15)) it.enchantments = pick([[{ type: 5, param: 1 }], [{ type: -1 }], [], [null, { type: 0 }]]);
  if (chance(0.2)) it.isIdentified = chance(0.5);
  if (chance(0.15)) {
    if (chance(0.6)) it.provenance = `craft:${int(1, 999)}`;
    else it.imbued = true;
    it.rarity = pick(['magic', 'rare', 'legendary', 'common']);
    it.affixes = Array.from({ length: int(0, 3) }, () => ({ id: pick(AFFIX), value: int(1, 12) }));
    if (chance(0.4)) it.imbueWorth = int(0, 900);
  }
  if (chance(0.15)) it.sockets = Array.from({ length: int(1, 3) }, () => pick(GEMS));
  else if (chance(0.05)) it.socket = pick(GEMS);
  if (chance(0.1) && it.sockets) it.socketBought = it.sockets.map((g, i) => [i, chance(0.8) ? int(0, 900) : null]);
  if (chance(0.25)) {
    it.counterBought = chance(0.85);
    if (chance(0.8)) it.counterPaid = pick([0, 1, 12, 300, 4000, 1.5]);
    if (chance(0.6)) it.counterValue = pick([1, 50, 600, 20000, 2.5]);
  }
  if (chance(0.1)) it.repairData = { buildingKey: 1, timeStarted: 0, repairTime: 1440 };
  if (chance(0.15) && it.stackCount === undefined) it.stackCount = pick([1, 2, 5]);
  if (chance(0.08)) it.equipSlot = 'RightHand';
  if (chance(0.05)) it.questItem = true;
  if (chance(0.05)) it.timeForItemToDisappear = 1000;
  if (chance(0.05)) it.bound = true;
  if (chance(0.05)) it.templateIndex = pick([1320, 1321]);
  if (chance(0.2)) it.uid = `u${int(1, 9)}`;
  if (chance(0.05)) it.stolen = true;
  return clone(it);
}
const pieces = (n) => Array.from({ length: n }, piece);

const MODES = ['Buy', 'Sell', 'SellMagic', 'Repair', 'Identify', 'Inventory'];
const HOLIDAYS = [0, 29, 38, 43, 49, 50];
const GUILDS = [null, 40, 41, 108];
const REDUCED = { none: null, fighters: (c) => Math.trunc(c * 0.85), half: (c) => c >> 1 };
const SKILLS = () => ({ mercantile: pick([0, 5, 20, 50, 75, 100, 140, 250, -10]), personality: pick([0, 30, 50, 80, 100, 160]) });

// ---- the counter, end to end: the cost strip, the haggle, the offer box ----
for (let n = 0; n < 120; n++) {
  const e = env(pick(ENVS));
  const mode = pick(MODES);
  const staged = pieces(int(0, 5));
  const o = {
    quality: int(1, 20),
    priceAdjustment: pick([1000, 600, 850, 1300, 1700, 1]),
    holidayId: pick(HOLIDAYS),
    guildFactionId: pick(GUILDS),
    reducedRepair: pick(['none', 'fighters']),
    reducedIdentify: pick(['none', 'half']),
    usingIdentifySpell: chance(0.2),
  };
  const skills = SKILLS();
  const gold = pick([0, 10, 500, 100000]);
  const tc = tm.tradeCost(mode, clone(staged), {
    ...o,
    reducedRepairCost: REDUCED[o.reducedRepair],
    reducedIdentifyCost: REDUCED[o.reducedIdentify],
    isBeingRepaired: (it) => it?.repairData != null,
  });
  let price;
  try {
    price = tm.getTradePrice(mode, tc.cost, o.quality, skills, tc.pieces, tc.resale ?? null);
  } catch {
    price = 'throw';
  }
  const decision = price === 'throw' ? null : tm.tradeDecision(mode, { cost: tc.cost, tradePrice: price, gold });
  c.add('counter', [e, mode, staged, o, skills, gold], { tc, price, decision });
}

// ---- the Identify mode over enchanted pieces, and a value sweep over every weapon and armour template ----
for (let n = 0; n < 60; n++) {
  const e = env(pick(ENVS));
  const staged = pieces(int(1, 4)).map((it) => ({ ...it, enchantments: [{ type: 5, param: 1 }], isIdentified: chance(0.2) }));
  const o = { quality: int(1, 20), priceAdjustment: 1000, holidayId: pick([0, 43]), guildFactionId: null, reducedRepair: 'none', reducedIdentify: pick(['none', 'half']), usingIdentifySpell: chance(0.2) };
  const tc = tm.tradeCost('Identify', clone(staged), { ...o, reducedIdentifyCost: REDUCED[o.reducedIdentify] });
  const price = tm.getTradePrice('Identify', tc.cost, o.quality, {}, tc.pieces, null);
  c.add('counter', [e, 'Identify', staged, o, { mercantile: 0, personality: 50 }, 100], { tc, price, decision: tm.tradeDecision('Identify', { cost: tc.cost, tradePrice: price, gold: 100 }) });
}
for (const [group, ts, mats] of [
  ['Weapons', G.Weapons, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]],
  ['Armor', G.Armor, [0, 0x100, 0x103, ...PLATE]],
]) {
  for (const t of ts)
    for (const material of mats) {
      const e = env(ENVS[(t + material) % ENVS.length]);
      const it = { group, templateIndex: t, material, maxCondition: 1000, currentCondition: 400 };
      if ((t + material) % 3 === 0) it.foundCondition = 300;
      if ((t + material) % 4 === 0) it.sockets = ['ruby', 'flawless-emerald'];
      if ((t + material) % 5 === 0) it.value = 5000;
      c.add('sweep', [e, it], {
        value: tm.counterValueOf(clone(it)),
        sell: tm.tradeCost('Sell', [clone(it)], { quality: 10 }).cost,
        buy: tm.buyItemPrice(clone(it), { quality: 10 }),
        repair: tm.tradeCost('Repair', [clone(it)], { quality: 10 }).cost,
      });
    }
}

// ---- getTradePrice alone: the floor, the resale cap, every mode ----
for (let n = 0; n < 350; n++) {
  const e = env(pick(ENVS));
  const mode = pick(MODES);
  const cost = pick([0, 1, 2, 3, 17, 250, 4096, 99999, int(0, 50000)]);
  const q = int(1, 20);
  const skills = SKILLS();
  const pieces = chance(0.3) ? null : int(0, 12);
  const resale = chance(0.5) ? null : { cost: pick([0, 1, int(1, cost + 1)]), paid: pick([0, 1, int(0, cost + 1)]) };
  let ans;
  try {
    ans = pieces === null ? tm.getTradePrice(mode, cost, q, skills, undefined, resale) : tm.getTradePrice(mode, cost, q, skills, pieces, resale);
  } catch {
    ans = 'throw';
  }
  c.add('price', [e, mode, cost, q, skills, pieces, resale], ans);
}

// ---- calculateTradePrice: both arms, both lanes ----
for (let n = 0; n < 250; n++) {
  const cost = pick([0, 1, 2, 9, 100, 777, 12345, int(0, 300000)]);
  const q = int(1, 20);
  const skills = SKILLS();
  const selling = chance(0.5);
  const online = chance(0.5);
  c.add('tradePrice', [cost, q, skills, selling, online], calculateTradePrice(cost, q, skills, selling, { online }));
}

// ---- a piece's own prices ----
for (let n = 0; n < 140; n++) {
  const e = env(pick(ENVS));
  const it = piece();
  const q = int(1, 20);
  const adj = pick([1000, 700, 1400]);
  const holidayId = pick(HOLIDAYS);
  const guildFactionId = pick(GUILDS);
  c.add('piece', [e, it, q, adj, holidayId, guildFactionId], {
    buy: tm.buyItemPrice(clone(it), { quality: q, priceAdjustment: adj, holidayId, guildFactionId }),
    halves: tm.buyHolidayHalvesPrice(clone(it), { holidayId, guildFactionId }),
    value: tm.counterValueOf(clone(it)),
    daedric: tm.isDaedricGear(clone(it)),
    cond: tm.saleConditionPercentage(clone(it), { online: e.online }),
    click: Object.fromEntries(
      MODES.map((m) => [
        m,
        tm.localClickDecision(m, clone(it), {
          inBasket: () => true,
          allowMagicRepairs: false,
          usingIdentifySpell: false,
          wagonLoaded: true,
          usedWagon: null,
          bagLoaded: true,
        }),
      ]),
    ),
    refusal: tp.tradeRefusal(clone(it)),
  });
}

// ---- a click's options, a wagon among the pack ----
for (let n = 0; n < 80; n++) {
  const items = pieces(int(1, 5));
  if (chance(0.5)) items.push({ group: 'Transportation', templateIndex: 93, wagonKind: pick(['cart', 'caravan']) });
  const at = int(0, items.length - 1);
  const o = {
    inBasket: chance(0.5),
    allowMagicRepairs: chance(0.3),
    usingIdentifySpell: chance(0.3),
    wagonLoaded: chance(0.5),
    bagLoaded: chance(0.5),
  };
  const mode = pick(MODES);
  const entity = { items, wagonItems: o.wagonLoaded ? [{}] : [], bagItems: o.bagLoaded ? [{}] : [] };
  const guard = tm.sellGuardOf(entity);
  const ans = tm.localClickDecision(mode, items[at], { ...o, inBasket: () => o.inBasket, usedWagon: guard.usedWagon });
  c.add('click', [mode, items, at, o], {
    ans,
    guard: { ...guard, usedWagon: guard.usedWagon ? items.indexOf(guard.usedWagon) : null },
    accepts: tm.localListAccepts(mode, items[at], { accepts: (x) => x.group === 'Weapons', enchanted: (x) => !!x.enchantments }),
  });
}

// ---- the identify cost, the spell's pass, the words ----
for (const v of [0, 1, 10, 11, 100, 1000, 12345, -50, 2.5, 1e10, null]) {
  for (const h of [0, 43, 29])
    for (const r of ['none', 'half'])
      c.add('identifyCost', [v, h, r], tm.calculateItemIdentifyCost(v ?? undefined, { holidayId: h, reducedIdentifyCost: REDUCED[r] }));
}
for (let n = 0; n < 60; n++) {
  const items = pieces(int(0, 6));
  const ch = pick([0, 10, 50, 99, 100, 150]);
  const rolls = Array.from({ length: items.length }, () => rnd());
  let k = 0;
  const list = clone(items);
  const pass = tm.identifySpellPass(list, ch, () => rolls[k++]);
  c.add('spell', [items, ch, rolls], {
    successCount: pass.successCount,
    total: pass.total,
    spendMagicka: pass.spendMagicka,
    identified: pass.identified.map((it) => list.indexOf(it)),
    text: tm.identifiedTallyText(pass.successCount, pass.total),
  });
}
for (const mode of MODES)
  for (const cost of [0, 4, 7, 100])
    for (const tp_ of [0, 1, 3, 4, 5, 6, 75, 76, 2000])
      for (const gold of [0, 75, 5000])
        c.add('decision', [mode, cost, tp_, gold], { offset: tm.tradeMessageOffset(mode, cost, tp_), d: tm.tradeDecision(mode, { cost, tradePrice: tp_, gold }) });
for (const p of [0, 1, 100, 40000, 400000])
  for (const carried of [0, 50, 99.75, 100])
    for (const max of [100, 1000, Infinity]) c.add('proceeds', [p, carried, max], tm.sellProceeds(p, { carriedWeightKg: carried, maxEncumbranceKg: max }));
for (const m of MODES) c.add('art', [m], tm.modeActionArt(m));
c.add('words', [], {
  spell: tm.notEnoughSpellPointsText(),
  credit: tm.letterOfCreditText(),
  identify: tm.doesntNeedIdentifyText(),
  bag: tp.BAG_TRADE_TEXT,
  wagon: tp.WAGON_LOADED_TRADE_TEXT,
  market: tp.WAGON_LOADED_MARKET_WORDS,
  art: tm.SELL_GOLD_ART,
  modes: tm.WINDOW_MODES,
});

// ---- the counter's marks on a lot bought ----
for (let n = 0; n < 70; n++) {
  const e = env(pick(ENVS));
  const items = pieces(int(0, 5));
  const price = pick([null, 0, 1, 3, 50, 1234, 99999, -5, 2.5]);
  const holidayId = pick(HOLIDAYS);
  const guildFactionId = pick(GUILDS);
  const road = items.map(() => chance(0.2));
  const lot = clone(items);
  lot.forEach((it, i) => road[i] && tm.roadBought([it]));
  const marked = tm.markCounterBought(lot, { online: e.online, price, holidayId, guildFactionId });
  c.add('mark', [e, items, price, holidayId, guildFactionId, road], { marked, lot });
}

// ---- a paid service: its floor, and its realm rule ----
for (let n = 0; n < 150; n++) {
  const e = env({ online: chance(0.5), cond: chance(0.7) });
  const k = pick(['repair', 'identify']);
  const lot = pieces(int(0, 4));
  const q = int(1, 20);
  const region = int(0, 70);
  const minute = pick([0, int(0, 518400 * 3), 42 * 1440 + 100, 43 * 1440 - 3, 41 * 1440 + 1439, 354 * 1440]);
  c.add('floor', [e, k, lot, q, region, minute], ta.serviceFloor(k, clone(lot), q, region, minute));
}
for (let n = 0; n < 110; n++) {
  const e = env({ online: true, cond: chance(0.7) });
  const k = pick(['repair', 'identify']);
  // half the lots are pieces the service takes: damaged, or enchanted and unknown, each with its id and a value
  const open = (i) => ({ group: 'Weapons', templateIndex: pick(G.Weapons), material: int(0, 9), value: int(10, 20000), maxCondition: 1000, currentCondition: int(0, 999), enchantments: [{ type: 5 }], uid: `u${i}`, ...(chance(0.3) ? { stackCount: int(1, 3) } : {}) });
  const served = chance(0.5);
  const items = served ? Array.from({ length: int(1, 3) }, (_, i) => open(i + 1)) : pieces(int(0, 5));
  const other = served ? [] : pieces(int(0, 2));
  const uids = [...items, ...other].map((it) => it.uid).filter(Boolean);
  const distinct = [...new Set(uids)].sort(() => rnd() - 0.5).slice(0, int(1, 3));
  const u = chance(0.1) ? 'u1' : chance(0.7) ? distinct : Array.from({ length: int(0, 3) }, () => (chance(0.85) && uids.length ? pick(uids) : pick(['u7', 3, null])));
  const place = pick([
    null,
    null,
    false,
    { kind: 'interior', regionIndex: int(0, 70), building: { quality: int(1, 20) } },
    { kind: 'interior', regionIndex: int(0, 70), building: { quality: int(1, 20) } },
    { kind: 'interior', regionIndex: int(0, 70), building: { quality: null } },
    { kind: 'interior', regionIndex: int(0, 70), building: null },
    { kind: 'town', regionIndex: 3 },
  ]);
  const minute = pick([int(0, 518400), 42 * 1440 + 5]);
  let g = pick([0, 1, 5, 40, 400, 5000, int(0, 3000)]);
  const entity = clone({ items, otherItems: other, goldPieces: pick([0, 30, 1000, 100000]) });
  if (chance(0.2)) entity.items.push({ group: 'UselessItems2', templateIndex: 275, value: int(0, 4000) }); // a letter of credit
  const gold = totalGoldAmount(entity);
  if (chance(0.8) && Array.isArray(u)) {
    // the price at the floor's edge: the realm's floor for those very pieces
    const held = new Map([...entity.items, ...entity.otherItems].filter((it) => typeof it.uid === 'string').map((it) => [it.uid, it]));
    const named = u.map((id) => held.get(id)).filter(Boolean);
    const q = place?.building?.quality ?? 1;
    g = Math.max(0, ta.serviceFloor(k, named, q, place?.regionIndex ?? 0, minute) + pick([-1, -1, 0, 1]));
  }
  setActPlaces(() => (place === false ? null : place));
  setShopSky(() => minute);
  const a = { u, g, ...(place === null ? {} : { at: 'room' }) };
  const ans = ta.TRADE_RULES[k](entity, a);
  c.add('verdict', [e, k, place, [...items, ...other], u, g, gold, minute], ans);
}
setActPlaces(null);
setShopSky(null);
for (let m = -1440; m < 518400 * 2; m += 1440 * int(4, 30) + int(0, 1439))
  for (const r of [0, 1, 17, 24, 25, 43, 44, 59, 60, 61, 70]) c.add('holiday', [m, r], getHolidayId(m, r));

// ---- the pack: what may go, its weight, a lot clamped whole ----
for (let n = 0; n < 90; n++) {
  const items = pieces(int(1, 5));
  if (chance(0.5)) items.push({ group: 'Transportation', templateIndex: 93, wagonKind: pick(['cart', 'caravan']) });
  const at = int(0, items.length - 1);
  const wagonItems = pick([0, 0, 3]);
  const locked = chance(0.3) ? ['u1', 'u2', 'craft:5'] : [];
  setRealmLocked(locked);
  const entity = { items, wagonItems: Array.from({ length: wagonItems }, () => ({})) };
  c.add('pack', [items, at, wagonItems, locked], {
    pack: tp.packTradeRefusal(items[at], entity),
    held: tp.wagonLoadedHeld(items[at], entity),
    one: tp.tradeRefusal(items[at]),
  });
}
setRealmLocked([]);
c.add('pack', [[], 0, 0, []], { pack: tp.tradeRefusal(null), held: false, one: tp.tradeRefusal(undefined) });
for (let n = 0; n < 50; n++) {
  const entries = pieces(int(0, 4)).map((item) => ({ item, count: int(1, 6) }));
  const gold = pick([0, 1, 400, 12345]);
  let w = gold * GOLD_PIECE_WEIGHT_KG;
  for (const e of entries) w += itemWeight({ ...e.item, stackCount: e.count });
  c.add('weight', [entries, gold], w);
}
for (let n = 0; n < 90; n++) {
  const plain = () => ({ group: 'Weapons', templateIndex: pick(G.Weapons), material: int(0, 9), ...(chance(0.5) ? { uid: `u${int(1, 4)}` } : {}) });
  const recs = Array.from({ length: int(0, 4) }, () => (chance(0.5) ? plain() : chance(0.1) ? { nope: 1 } : piece()));
  const locked = chance(0.3) ? ['u1', 'u3'] : [];
  setRealmLocked(locked);
  c.add('unwire', [recs, locked], tp.createTradePack({ items: [] }).unwire(clone(recs)));
}
setRealmLocked([]);

console.log(`trade_modes.json: ${c.write('trade_modes.json')} cases`);

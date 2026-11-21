// tradePack.js's rest (crates/dfo-rulesv market_goods): the pack's wire, a market piece by name, and createMarketGoods
// (goods, good with its take and undo, goodName, receive), over pieces drawn as conformance/economy/trade_modes.mjs
// draws them. A piece's identity is its index in the pack, which the Rust keys on.
await import('../items/boot.mjs');
await import('../../../src/systems/gems.js');
const src = '../../../src/';
const tp = await import(`${src}systems/tradePack.js`);
const { GROUP_TEMPLATE_INDICES: G } = await import(`${src}systems/item/itemTemplatesData.js`);
const { setRealmLocked } = await import(`${src}systems/item/itemBound.js`);
const { ALL_GEM_IDS } = await import(`${src}systems/loot/gemGrades.js`);
const { rulesvCases } = await import('./cases.mjs');
const { MINED_KEYS, PLANT_GROUP_TEMPLATES } = await import(`${src}net/professionLaw.js`);
const { material } = await import(`${src}net/nodeLaw.js`);

const c = rulesvCases();
// the Stores' forms goodRefusal reads, as conformance/economy/market.mjs writes them
const herbs = Object.entries(PLANT_GROUP_TEMPLATES).flatMap(([g, ts]) => ts.map((t) => `${g}:${t}`));
c.add('storesForms', [], [...new Set([...MINED_KEYS, ...herbs].map((k) => material(k)).filter((m) => m && Number.isSafeInteger(m.templateIndex)).map((m) => (m.group ? `${m.group}:${m.templateIndex}` : `*:${m.templateIndex}`)))]);
const clone = (v) => JSON.parse(JSON.stringify(v));
let seed = 0x51ab7e;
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

/** A pack: pieces, maybe the wagon, maybe a lit light. */
function pack() {
  const items = pieces(int(0, 6));
  if (chance(0.4)) items.push({ group: 'Transportation', templateIndex: 93, wagonKind: pick(['cart', 'caravan']) });
  return items;
}
const LOCKS = [[], [], ['u1', 'u2', 'craft:5']];
const KEPT = [[], ['craft:5', 'craft:77']];

for (let n = 0; n < 100; n++) {
  const items = pack();
  const wagon = pick([0, 0, 2]);
  const locked = pick(LOCKS);
  const kept = pick(KEPT);
  setRealmLocked(locked);
  const args = clone([items, wagon, locked, kept]);
  const entity = { items, wagonItems: Array.from({ length: wagon }, () => ({})), goldPieces: 50 };
  const said = [];
  const mg = tp.createMarketGoods(entity, { kept: (p) => kept.includes(p), say: (t) => said.push(t) });
  c.add('goods', args, mg.goods().map((g) => ({ at: items.indexOf(g.item), name: g.name, why: g.why })));
  if (items.length) {
    const at = int(0, items.length - 1);
    const g = mg.good(items[at]);
    const before = clone(items);
    const undo = g.take();
    const took = clone(entity.items);
    if (undo) undo();
    c.add('good', [before, wagon, locked, at], { offered: g.offered, pick: g.pick, took: undo ? took : null, back: clone(entity.items) });
  }
  // a whole lot on the wire, at counts drawn under and over each stack
  const entries = items.slice(0, int(0, items.length)).map((item) => ({ item, count: chance(0.3) ? int(1, 6) : Math.max(1, item.stackCount ?? 1) }));
  c.add('wire', [clone(entries.map((e) => [items.indexOf(e.item), e.count])), clone(items)], tp.createTradePack(entity).wire(entries));
  // a collected record into the pack
  const rec = chance(0.15) ? pick([null, { nope: 1 }, 'sword']) : chance(0.2) ? { group: 'Currency', templateIndex: 276, stackCount: int(1, 90) } : piece();
  const why = pick([null, 'bought', 'returned', 'other']);
  const before = clone(items);
  const ok = mg.receive(clone(rec), why);
  c.add('receive', [before, 50, rec, why, locked], { ok, said: said.slice(-1)[0] ?? null, items: clone(entity.items), gold: entity.goldPieces });
  c.add('goodName', [rec], mg.goodName(clone(rec)));
}
setRealmLocked([]);
console.log(`a_market_goods.json: ${c.write('a_market_goods.json')} cases`);

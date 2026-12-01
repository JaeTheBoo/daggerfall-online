// Made-up answers for the Create Item tab (the item list and a gift's preview), in the shapes the staff routes answer.
// The list is a few of the game's own rows (server-account/src/staffGive.js giveCatalogue) so the form shows each field.

/** The made-up item list: a weapon, an armour, a stack, a two-group gem and a letter of credit. */
const MOCK_CATALOGUE = Object.freeze({
  items: [
    { i: 120, name: 'Longsword', groups: ['Weapons'], stacks: false },
    { i: 113, name: 'Dagger', groups: ['Weapons'], stacks: false },
    { i: 131, name: 'Arrow', groups: ['Weapons'], stacks: true },
    { i: 102, name: 'Cuirass', groups: ['Armor'], stacks: false },
    { i: 0, name: 'Ruby', groups: ['Gems', 'Deeds'], stacks: true },
    { i: 275, name: 'Letter of Credit', groups: ['MiscItems'], stacks: false },
  ],
  letter: 275,
  materials: {
    Weapons: [[0, 'Iron'], [1, 'Steel'], [2, 'Silver'], [3, 'Elven'], [7, 'Ebony'], [9, 'Daedric']],
    Armor: [[0, 'Leather'], [256, 'Chain'], [512, 'Iron'], [513, 'Steel'], [519, 'Ebony'], [521, 'Daedric']],
  },
  enchants: [
    { key: 'CastWhenStrikes', name: 'Cast When Strikes', side: false, weaponOnly: true, params: [[50, 'Paralysis', 1620], [53, 'Hand of Sleep', 780]] },
    { key: 'GoodRepWith', name: 'Good Rep With', side: false, weaponOnly: false, params: [[0, 'Commoners', 1000], [1, 'Merchants', 1000]] },
    { key: 'FeatherWeight', name: 'Feather Weight', side: false, weaponOnly: false, params: [[-1, '', 100]] },
    { key: 'ItemDeteriorates', name: 'Item Deteriorates', side: true, weaponOnly: false, params: [[0, 'all the time', -3000], [1, 'in sunlight', -1500]] },
    { key: 'ExtraWeight', name: 'Extra Weight', side: true, weaponOnly: false, params: [[-1, '', -100]] },
    { key: 'LowDamageVs', name: 'Low Damage Vs', side: true, weaponOnly: true, params: [[0, 'Undead', -800], [1, 'Daedra', -900]] },
  ],
  enchantMax: 11,
  reasons: ['bug-refund', 'event-prize', 'compensation', 'testing', 'other'],
});
/** What a made-up piece may hold before the law finds its enchantments. */
const MOCK_POWER = 2000;

/** The made-up piece a gift's body makes: its name, worth, cost and what the law finds. @param {any} body */
function mockGift(body) {
  const item = MOCK_CATALOGUE.items.find((row) => row.i === body.template) ?? MOCK_CATALOGUE.items[0];
  const group = body.group ?? item.groups[0];
  const material = (MOCK_CATALOGUE.materials[group] ?? []).find(([value]) => value === body.material)?.[1] ?? null;
  const enchant = Array.isArray(body.enchant) ? body.enchant : [];
  let cost = 0;
  for (const row of enchant) cost += MOCK_CATALOGUE.enchants.find((known) => known.key === row.key)?.params.find((param) => param[0] === row.param)?.[2] ?? 0;
  const power = enchant.length ? MOCK_POWER : 0;
  const piece = { name: [material, item.name].filter(Boolean).join(' '), templateIndex: item.i, group, ...(body.count > 1 ? { stackCount: body.count } : {}), ...(body.gold ? { value: body.gold } : {}) };
  return { piece, cost, power, findings: cost > power ? ['enchantments'] : [], worth: body.gold ?? 400 + Math.max(0, cost) };
}

/**
 * The data a staff route would answer, or null when this file has none for it.
 * @param {string} path @param {any} body @param {number} _nowSeconds the made-up item list keeps no time
 */
export function itemMockData(path, body, _nowSeconds) {
  if (path === '/v1/staff/item/catalogue') return MOCK_CATALOGUE;
  if (path !== '/v1/staff/item/give') return null;
  const gift = mockGift(body ?? {});
  if (body?.confirm !== true) {
    return { character: { id: body?.id ?? null, name: null, account: null }, seq: 12, piece: gift.piece, findings: gift.findings, cost: gift.cost, power: gift.power, worth: gift.worth, playing: false };
  }
  return { ok: true, seq: 13, piece: gift.piece, playing: false, live: false };
}

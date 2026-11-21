// The Fleet's refits and ledger against the Rust (crates/dfo-rulesn fleet): upgradeCost over every hull, line and tier
// (and the hull spellings the JS reads as a key), materialsFor over random stores (ingots, bundles, pieces melted down,
// pieces never melted), and fleetShips after a save read back, ships known and ships forgotten.
const src = '../../../src/';
const F = await import(`${src}systems/fleet.js`);
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8801);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const LINES = ['hold', 'rigging', 'hull', 'guns', 'mast', ''];

// ── upgradeCost ──
for (const hull of [0, 1, 2, 3, 4, 5, -1, '2', '04', 1.5, null, undefined]) {
  for (const id of LINES) {
    for (const tier of [-1, -0, 0, 1, 2, 2.5, 3, 4, 7, 10, 11, 12, 13, NaN]) {
      let ans;
      try {
        ans = F.upgradeCost(hull, id, tier);
      } catch {
        ans = 'throws';
      }
      add('upgradeCost', [hull === undefined ? '#undefined' : hull, id, tier], ans);
    }
  }
}

// ── materialsFor ──
const ALL_TPL = Object.values(F.MATERIALS).flatMap((m) => m.templates);
const metalPiece = () => {
  const weapon = rng() < 0.6;
  const it = weapon
    ? { group: 'Weapons', templateIndex: rng() < 0.1 ? 131 : 100 + Math.floor(rng() * 20), material: Math.floor(rng() * 12) - 1 }
    : { group: 'Armor', templateIndex: 102, material: pick([0, 0x100, 0x200, 0x201, 0x203, 0x205, 0x207, 0x209, 0x20a]) };
  if (rng() < 0.08) it.equipSlot = 3;
  if (rng() < 0.05) it.locked = true;
  if (rng() < 0.05) it.bound = true;
  if (rng() < 0.04) it.timeForItemToDisappear = 100;
  if (rng() < 0.04) it.questItem = true;
  if (rng() < 0.04) it.provenance = 'p:1';
  if (rng() < 0.04) it.enchantments = [{ type: 1 }];
  if (rng() < 0.03) it.enchantments = [];
  if (rng() < 0.04) it.rarity = pick(['common', 'rare']);
  if (rng() < 0.03) it.affixes = [1];
  if (rng() < 0.03) it.socket = null;
  if (rng() < 0.03) it.socket = 0;
  if (rng() < 0.03) it.magic = true;
  if (rng() < 0.03) it.material = 2.5;
  return it;
};
const item = () => {
  const r = rng();
  if (r < 0.05) return null;
  if (r < 0.55) {
    const it = { group: 'Ingredients', templateIndex: pick(ALL_TPL) };
    if (rng() < 0.6) it.stackCount = pick([0, 1, 2, 3, 5, 8, 12, -2, '4', 2.7]);
    return it;
  }
  if (r < 0.65) return { group: 'Ingredients', templateIndex: 900 + Math.floor(rng() * 5), stackCount: 9 };
  return metalPiece();
};
const KINDS = Object.keys(F.MATERIALS);
for (let i = 0; i < 600; i++) {
  const lists = Array.from({ length: 1 + Math.floor(rng() * 3) }, () =>
    Array.from({ length: Math.floor(rng() * 9) }, item),
  );
  let mats;
  if (rng() < 0.6) {
    const c = F.upgradeCost(pick([0, 1, 2, 3, 4]), pick(LINES.slice(0, 4)), Math.floor(rng() * 12));
    mats = c.mats;
  } else
    mats = Array.from({ length: 1 + Math.floor(rng() * 3) }, () => ({ kind: pick(KINDS), n: pick([0, 1, 2, 3, 4, 6, 10, 15]) }));
  const before = JSON.stringify(lists);
  const ans = F.materialsFor(lists, mats);
  if (JSON.stringify(lists) !== before) throw new Error('materialsFor changed its lists');
  add('materialsFor', [lists, mats], ans);
}

// ── fleetShips: a save read back, then ships known and forgotten ──
const view = () => ({
  ships: F.fleetShips().map((r) => ({
    uid: r.uid, hull: r.hull, variant: r.variant, value: r.value, name: r.name,
    upgrades: [r.upgrades.hold, r.upgrades.rigging, r.upgrades.hull, r.upgrades.guns],
    credit: r.credit, port: r.port ? [r.port.name, r.port.ether === true] : null, plaque: r.plaque,
  })),
  book: F.fleetBook().map((d) => d.UID),
});
const NAMES = ['Laden Gull', '  Sea   Wolf ', 'x'.repeat(30), '', 'Tab\tName', 'Café', 42, null, 'Shit'];
const PORTS = [{ name: 'Daggerfall' }, { name: '  Port\n\tHunding  ', ether: true }, { name: 'é'.repeat(70) + 'Sentinel' }, { name: 7 }, null, 'x', { name: 'y'.repeat(80) }];
const UIDS = [1, 2, 3, 5, 8, 13, 2 ** 53, 2 ** 53 - 1, 0, -4, 1.5, '6'];
const ship = () => {
  const s = {
    uid: pick(UIDS), hull: pick([0, 1, 2, 3, 4, 5, -1, 1.5, '2']), variant: pick([0, 1, 3, 6, 7, -1, 2.5, undefined]),
    value: pick([undefined, 0, 500, -20, 2e7, NaN, '900', 123.5]), name: pick(NAMES),
    upgrades: rng() < 0.2 ? undefined : { hold: pick([0, 1, 5, 12, 13, -2, '3', 4.9]), rigging: pick([0, 2, 9]), hull: pick([undefined, 1, 11]), guns: pick([0, 12, 99]) },
    credit: pick([null, undefined, { region: 3, due: 100 }, { region: -1, due: 5 }, { region: 2.5 }, { region: 0, due: NaN }, { region: 7, due: '9' }]),
    port: pick(PORTS), plaque: pick([true, false, 'yes', undefined]), title: pick([true, false, 1, 0, undefined]),
  };
  return rng() < 0.05 ? pick([null, 0, 'ship']) : s;
};
for (let run = 0; run < 90; run++) {
  const save = {
    ships: Array.from({ length: Math.floor(rng() * 8) }, ship),
    crossed: rng() < 0.5 ? undefined : Array.from({ length: Math.floor(rng() * 5) }, () => pick(UIDS)),
  };
  F.restoreFleetSaveData(save);
  const steps = [['view', view(), UIDS.map((u) => F.fleetCrossed(u))]];
  const ops = [];
  for (let k = 0; k < 6; k++) {
    if (rng() < 0.6) {
      const a = [pick(UIDS.filter((u) => typeof u === 'number')), pick([0, 1, 2, 4, 5, 1.5]), pick([0, 1, 4, 6, 7, -1]), pick([undefined, 0, 300, NaN, 1e9])];
      const r = F.knowShip(...a);
      ops.push(['know', a.map((v) => (v === undefined ? '#undefined' : v))]);
      steps.push(['know', r ? r.uid : null, view()]);
    } else {
      const u = pick(UIDS);
      F.forgetShip(u);
      ops.push(['forget', u]);
      steps.push(['forget', view()]);
    }
  }
  add('fleet', [JSON.parse(JSON.stringify(save)), ops], steps);
}

console.log(`dfo-rulesn a_fleet: ${write('a_fleet.json')} cases`);

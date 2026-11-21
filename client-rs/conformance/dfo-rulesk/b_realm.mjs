// systems/online/onlineHomes.js holdRealmDeeds (realmDeedsOf, homeClaimLayout), scenes/realmHoldHost.js stowedKeysOf and
// systems/realmSaves.js realmRefusalText against the Rust (crates/dfo-rulesk realm_deeds, stowed, realm_refusal):
// fixtures/dfo-rulesk/b_realm.json. No layout mod is loaded here, so every deed's town stands and every layout is
// Daggerfall's own (homeClaimLayout null): the Rust side reads the same world.
const src = '../../../src/';
const { holdRealmDeeds, realmDeedsOf, homeClaimLayout } = await import(`${src}systems/online/onlineHomes.js`);
const { stowedKeysOf } = await import(`${src}scenes/realmHoldHost.js`);
const { realmRefusalText } = await import(`${src}systems/realmSaves.js`);
const { ruleskCases } = await import('./cases.mjs');

const { add, write } = ruleskCases();

// ── holdRealmDeeds ──
const houseSets = [
  null, 'x', [], [null],
  [null, { mapId: 77, buildingKey: 5 }],
  [null, { mapId: 77, buildingKey: 5, more: [{ mapId: 78, buildingKey: 6, crossed: true }, { mapId: 79, buildingKey: 0 }, { mapId: -3, buildingKey: 9 }] }],
  [{ mapId: 90, buildingKey: 3, crossed: 1 }, { mapId: '91', buildingKey: 4 }, { mapId: 92, buildingKey: '4' }],
  [{ mapId: 2102157, buildingKey: 1 << 24 }, { mapId: 5, buildingKey: 2.5 }, { mapId: 5, buildingKey: -1 }, 'slot', { mapId: 0, buildingKey: 7 }],
  Array.from({ length: 72 }, (_, r) => (r % 9 === 0 ? { mapId: 1000 + r, buildingKey: r + 1, more: [{ mapId: 2000 + r, buildingKey: 2 }] } : null)),
];
/** The service's stand-in: a hold answers ok, `repeat` for a building held already, `bad` for an odd key. */
function homes() {
  const held = new Set();
  const asked = [];
  return {
    asked,
    async holdDeed(d) {
      asked.push(d);
      const k = `${d.mapId}:${d.buildingKey}`;
      if (d.buildingKey % 2 === 1 && d.buildingKey > 4) return { ok: false, error: 'bad' };
      if (held.has(k)) return { ok: true, repeat: true };
      held.add(k);
      return { ok: true };
    },
  };
}
for (const houses of houseSets) {
  add('realmDeedsOf', [houses], realmDeedsOf(houses));
  const h = homes();
  const out = await holdRealmDeeds(h, { houses });
  add('holdRealmDeeds', [houses], { out, asked: h.asked });
}
for (const m of [0, 77, 2102157, -1, NaN]) add('homeClaimLayout', [m], homeClaimLayout(m));

// ── stowedKeysOf ──
const hex = (n) => n.toString(16).padStart(16, '0');
const it = (n, extra = {}) => ({ name: `piece ${n}`, templateIndex: n, rarity: 'rare', uid: hex(n), ...extra });
const interior = (m, k) => `DaggerfallInterior [MapID=${m}, BuildingKey=${k}]`;
const full = {
  items: [it(1), it(2)],
  wagonItems: [it(3)],
  bagItems: [it(4)],
  furnishings: [it(5)],
  otherItems: [it(6)],
  houses: [null, { mapId: 77, buildingKey: 5 }],
  rentedRooms: [{ mapId: 500, buildingKey: 9 }],
  sceneCache: {
    scenes: [
      { sceneName: interior(77, 5), lootContainers: [{ items: [it(20), it(21, { provenance: 'fedcba9876543210' }), it(22, { rarity: 'common' })] }] },
      { sceneName: interior(500, 9), lootContainers: [{ items: [it(23), it(1)] }] },
      { sceneName: interior(600, 9), lootContainers: [{ items: [it(24)] }] },
      { sceneName: 'OnlineHome [x]', lootContainers: [{ items: [it(25), it(25)] }], decorOwn: { a: it(26) } },
    ],
  },
  modData: {
    'come-sail-away': { placedBoats: [{ Items: [it(40)] }], packedCargoes: { 1: [it(41, { stackCount: 3 })] } },
    NavalCombat: { party: { party: [{ items: [it(43)] }] } },
  },
  dragonKeep: { bags: [it(50), it(51, { bound: true }), it(52, { uid: 'nope' })] },
};
const saves = [full, { ...full, items: 'x' }, { items: [it(1)] }, {}, null, 5, 'save', [it(1)], { sceneCache: { scenes: [{ sceneName: 'OnlineHome [y]', lootContainers: [{ items: [it(9)] }] }] } }];
for (const s of saves) add('stowedKeysOf', [s], [...stowedKeysOf(s)]);

// ── realmRefusalText ──
const words = ['signed-out', 'no-data', 'left', 'held', 'too-large', 'customs-load-once', 'test-room', 'private', 'no-room', 'unknown', 'home',
  'server', 'banned', 'gold', 'repeat', 'bad-home', 'nonsense', '', 'busy', 'offline', 'rate', 'taken', 'full', 'name-taken', 'version'];
for (const w of words) add('realmRefusalText', [w], realmRefusalText(w));

console.log(`b_realm: ${write('b_realm.json')} cases`);

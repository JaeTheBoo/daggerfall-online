// The game server's loot base beside a client's, each in a process of its own (test/server/gameserver_loot.test.js).
// `server` stands a dungeon's foes on the server, kills some bodies, and prints each container's terms and base as
// the server's loot rolls it. `client` boots as an online page does (the loot hooks, the game's magic tables, the
// dungeon host's modules), reads those terms from stdin, builds the bodies and piles as the dungeon host builds them,
// and prints the base each one rolls. `past` moves the dungeon's place past the Bay; PARITY_ALL=1 kills every foe and
// rolls every pile. Not a .test.js: a fixture.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

const [mode, roomKey, past] = process.argv.slice(2);
const ARENA2 = process.env.ARENA2_PATH ?? '';
const LEVEL = 9;
const CLOCK = 1_760_000_000_000;
const BODIES = 6;
const PILES = 3;
const BAY_PAST_REGION = 64;

/** The dungeon's place moved past the Bay: a region and a world pixel the Bay's map does not hold. */
const pastBay = (loc) => ({ ...loc, regionIndex: BAY_PAST_REGION, mapTableData: { ...loc.mapTableData, longitude: 1500 * 128, latitude: (499 - 320) * 128 } });
const lcg = (seed) => {
  let s = seed >>> 0;
  return () => (s = (s * 1664525 + 1013904223) >>> 0) / 4294967296;
};
const out = (value) => process.stdout.write(`${JSON.stringify(value)}\n`, () => process.exit(0));
// Stdout carries the rows alone: a module's own lines go to stderr.
console.log = console.info = (...said) => console.error(...said);

async function server() {
  const { loadGameFiles, dungeonLevel } = await import('../../game-server/src/levels.js');
  const { RoomFoes } = await import('../../game-server/src/foes.js');
  const files = loadGameFiles(ARENA2);
  const built = dungeonLevel(files, roomKey);
  const level = past ? { ...built, location: pastBay(built.location) } : built;
  const foes = new RoomFoes({ level, rolls: lcg(7) });
  foes.loot.clock = () => CLOCK;
  await foes.stand(LEVEL);
  const seat = { account: 'acct0001', level: LEVEL };
  foes.loot.players = new Map([[seat.account, seat]]);
  // Monsters and class foes, and a champion and an elite where the layout marks one.
  const marked = (key) => foes.foes.filter((f) => foes.loot.marks.get(f.src)?.[key]).slice(0, 1);
  const kinds = [...foes.foes.filter((f) => !f.entity.isClass).slice(0, BODIES / 2), ...foes.foes.filter((f) => f.entity.isClass).slice(0, BODIES / 2)];
  const bodies = process.env.PARITY_ALL ? foes.foes : [...new Set([...kinds, ...marked('champion'), ...marked('eliteFoe')])];
  for (const f of bodies) foes._land(f, seat, 1e9, 1000);
  const rows = [];
  const piles = [...foes.loot.boxes.keys()].filter((canon) => canon.startsWith('loot:')).slice(0, process.env.PARITY_ALL ? undefined : PILES);
  for (const canon of [...bodies.map((f) => `corpse:${f.i}`), ...piles]) {
    const box = foes.loot.boxes.get(canon);
    const base = foes.loot._base(box);
    const f = box.holder.foe;
    rows.push({ canon, name: base.name, terms: box.terms, h: base.h, items: base.items, rec: f ? { t: f.t, x: f.src.x, y: f.src.y, z: f.src.z, isClass: !!f.entity.isClass, marks: foes.loot.marks.get(f.src) } : null });
  }
  out({ key: foes.key, rows });
}

async function client() {
  globalThis.location = /** @type {any} */ ({ search: '?online' });
  // The page's file server: a book's text is in the books folder, found whatever case the disk gives it.
  const within = (dir, name) => join(dir, readdirSync(dir).find((n) => n.toUpperCase() === name.toUpperCase()) ?? name);
  const fetchBytes = async (name) => new Uint8Array(readFileSync(/^BOK\d+\.TXT$/i.test(name) ? within(within(ARENA2, 'BOOKS'), name) : join(ARENA2, name)));
  const shared = await import('../../src/scenes/shared.js');
  shared.ensureAudio(fetchBytes);
  await shared.loadMagicRegistries(fetchBytes);
  await (await import('../../src/systems/books.js')).loadBookPrices(fetchBytes);
  await import('../../src/scenes/dungeonContext.js');
  const { setSigilOnline, setSigilRenown } = await import('../../src/systems/sigil/sigil.js');
  setSigilOnline(true);
  // A page's own renown: the room's base must not read it.
  setSigilRenown(30);
  const { loadGameFiles, dungeonLevel } = await import('../../game-server/src/levels.js');
  const { collectDungeonEnemies, dungeonPlace } = await import('../../src/characters/dungeonEnemies.js');
  const { ENEMY_BASICS } = await import('../../src/characters/enemy/enemyBasics.js');
  const { makeEnemyEntity, loadEnemyCareer } = await import('../../src/characters/enemy/enemyEntity.js');
  const { markDungeonChampions } = await import('../../src/systems/champions.js');
  const { pickDungeonElites, promoteEliteFoe } = await import('../../src/systems/eliteFoes.js');
  const { lootPlace, lootPileMarkers, rollPileLoot, eliteLootOptions, rollContainerBase } = await import('../../src/scenes/roomBaseRoll.js');
  const { roomContainerName } = await import('../../src/systems/roomLoot.js');
  const said = JSON.parse(readFileSync(0, 'utf8'));
  const files = loadGameFiles(ARENA2);
  const built = dungeonLevel(files, roomKey);
  const location = past ? pastBay(built.location) : built.location;
  const blocks = built.dungeon.blocks;
  // The dungeon host's build: its layout's records, their champions and elites, and its piles.
  const place = dungeonPlace(location);
  const layout = blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.layout.waterLevel, originX: b.originX, originZ: b.originZ }));
  const enemies = collectDungeonEnemies(layout, { ...place, dungeonType: location.mapTableData.dungeonType, playerLevel: LEVEL, alternate: false });
  markDungeonChampions(enemies, place.locationId);
  pickDungeonElites(enemies, place.locationId, { elite: !!location.elite, count: null, classLevel: Infinity });
  const piles = lootPileMarkers(blocks).map(({ pos, marker, isFixed, stopKey }) => ({ pos, record: marker.record, items: [], isFixed, batch: null, ...(stopKey ? { stopKey } : {}) }));
  // The place the room's base rolls in, as createRoomLoot hands it over the host's own wrappers.
  const own = lootPlace({ location, superTier: false, wild: false, ring: 0, deepCleared: new Set() });
  const roll = { location, wild: false, ring: 0, deepCleared: new Set(), rollPile: (terms) => rollPileLoot(own, terms), lootOptions: (record) => eliteLootOptions(record, own) };
  const rows = [];
  for (const row of said.rows) {
    let holder = { pile: piles[Number(row.canon.slice(5))] };
    if (row.rec) {
      const e = enemies.find((r) => r.mobileType === row.rec.t && r.x === row.rec.x && r.y === row.rec.y && r.z === row.rec.z);
      const entity = makeEnemyEntity(e.mobileType, ENEMY_BASICS[e.mobileType], await loadEnemyCareer(e.mobileType, fetchBytes), LEVEL, Math.random);
      if (e.eliteFoe) promoteEliteFoe(entity, { eliteDungeon: false, superDungeon: false, checkLevel: false });
      holder = { foe: { entity, mobileType: e.mobileType, src: e } };
    }
    const name = roomContainerName(`dungeon:${place.locationId}`, row.canon, row.terms.g);
    const base = rollContainerBase(roll, holder, name, row.terms);
    rows.push({ canon: row.canon, name: base.name, h: base.h, items: base.items });
  }
  out({ key: `dungeon:${place.locationId}`, rows });
}

await (mode === 'server' ? server() : client());

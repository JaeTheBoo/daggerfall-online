// The game server's loot base beside a client's, each in a process of its own (test/server/gameserver_loot.test.js).
// `server` stands a dungeon's foes on the server, kills some bodies, and prints each container's terms and base as
// the server's loot rolls it, with each body's marks as its foes stream says them. `client` boots as an online page
// does (the loot hooks, the game's magic tables, the dungeon host's modules), reads those rows from stdin, builds the
// bodies and piles as the dungeon host builds them, takes the stream's species and marks, and prints the base each
// one rolls. `kit` prints the kit a few foes stand with, in a server's thread or (PARITY_SIDE=client) on an online
// page. `past` moves the dungeon's place past the Bay. PARITY_ALL=1 kills every foe and rolls every pile;
// PARITY_LEVEL is the server's level, PARITY_CLIENT_LEVEL the client's, and PARITY_BODIES the foes to kill.
// Not a .test.js: a fixture.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

const [mode, roomKey, past] = process.argv.slice(2);
const ARENA2 = process.env.ARENA2_PATH ?? '';
const LEVEL = Number(process.env.PARITY_LEVEL ?? 9);
const CLIENT_LEVEL = Number(process.env.PARITY_CLIENT_LEVEL ?? LEVEL);
const CLOCK = 1_760_000_000_000;
const BODIES = 6;
const PILES = 3;
const KITS = 8;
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

/** The page's file server: a book's text is in the books folder, found whatever case the disk gives it. */
const within = (dir, name) => join(dir, readdirSync(dir).find((n) => n.toUpperCase() === name.toUpperCase()) ?? name);
const fetchBytes = async (name) => new Uint8Array(readFileSync(/^BOK\d+\.TXT$/i.test(name) ? within(within(ARENA2, 'BOOKS'), name) : join(ARENA2, name)));

/** The dungeon's layout records as a client's dungeon build collects them at `level`. */
async function layoutAt(level) {
  const { loadGameFiles, dungeonLevel } = await import('../../game-server/src/levels.js');
  const { collectDungeonEnemies, dungeonPlace } = await import('../../src/characters/dungeonEnemies.js');
  const built = dungeonLevel(loadGameFiles(ARENA2), roomKey);
  const location = past ? pastBay(built.location) : built.location;
  const place = dungeonPlace(location);
  const layout = built.dungeon.blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.layout.waterLevel, originX: b.originX, originZ: b.originZ }));
  const { stoodAsPage } = await import('./pageLayout.mjs');
  const laid = collectDungeonEnemies(layout, { ...place, dungeonType: location.mapTableData.dungeonType, playerLevel: level, alternate: false });
  const enemies = stoodAsPage(laid, location, level);
  return { built, location, place, enemies };
}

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
  const named = process.env.PARITY_BODIES ? process.env.PARITY_BODIES.split(',').map((i) => foes.foes[Number(i)]) : null;
  const bodies = named ?? (process.env.PARITY_ALL ? foes.foes : [...new Set([...kinds, ...marked('champion'), ...marked('eliteFoe')])]);
  // whole: a strong foe far from a city does not fall to one blow
  for (const f of bodies) foes._land(f, seat, 1e9, 1000, { kind: 'melee', weapon: null, whole: true });
  const rows = [];
  const piles = named ? [] : [...foes.loot.boxes.keys()].filter((canon) => canon.startsWith('loot:')).slice(0, process.env.PARITY_ALL ? undefined : PILES);
  for (const canon of [...bodies.map((f) => `corpse:${f.i}`), ...piles]) {
    const box = foes.loot.boxes.get(canon);
    const base = foes.loot._base(box);
    const f = box.holder.foe;
    const r = f ? foes._record(f, 1000, true) : null;
    const rec = f ? { t: f.t, x: f.src.x, y: f.src.y, z: f.src.z, isClass: !!f.entity.isClass, marks: foes.loot.marks.get(f.src), mark: { i: r.i, t: r.t, z: r.z, ...(r.cp !== undefined ? { cp: r.cp } : {}) } } : null;
    rows.push({ canon, name: base.name, terms: box.terms, h: base.h, items: base.items, rec });
  }
  out({ key: foes.key, rows });
}

/** Boots as an online page does: the loot hooks, the magic tables, the books' prices and the dungeon host's modules. */
async function onlinePage() {
  globalThis.location = /** @type {any} */ ({ search: '?online' });
  const shared = await import('../../src/scenes/shared.js');
  shared.ensureAudio(fetchBytes);
  await shared.loadMagicRegistries(fetchBytes);
  await (await import('../../src/systems/books.js')).loadBookPrices(fetchBytes);
  await import('../../src/scenes/dungeonContext.js');
  const { setSigilOnline, setSigilRenown } = await import('../../src/systems/sigil/sigil.js');
  setSigilOnline(true);
  // A page's own renown: the room's base must not read it.
  setSigilRenown(30);
}

async function client() {
  await onlinePage();
  const { ENEMY_BASICS } = await import('../../src/characters/enemy/enemyBasics.js');
  const { makeEnemyEntity, loadEnemyCareer } = await import('../../src/characters/enemy/enemyEntity.js');
  const { markDungeonChampions } = await import('../../src/systems/champions.js');
  const { pickDungeonElites, promoteEliteFoe } = await import('../../src/systems/eliteFoes.js');
  const { lootPlace, lootPileMarkers, rollPileLoot, eliteLootOptions, rollContainerBase } = await import('../../src/scenes/roomBaseRoll.js');
  const { roomContainerName } = await import('../../src/systems/roomLoot.js');
  const { pageLootGround } = await import('../../src/scenes/dungeonIdentity.js');
  const { adoptGsMarks } = await import('../../src/scenes/gsFoeMarks.js');
  const { farTermsAsPage } = await import('./pageLayout.mjs');
  const { dungeonFarGrade } = await import('../../src/systems/dungeon/farDungeon.js');
  const said = JSON.parse(readFileSync(0, 'utf8'));
  // The dungeon host's build at its own level: its layout's records, their champions and elites, and its piles.
  const { built, location, place, enemies } = await layoutAt(CLIENT_LEVEL);
  const far = farTermsAsPage(location, CLIENT_LEVEL);
  markDungeonChampions(enemies, place.locationId, far.championPerMille);
  pickDungeonElites(enemies, place.locationId, { elite: !!location.elite, count: null, classLevel: Infinity, extra: far.elites });
  const piles = lootPileMarkers(built.dungeon.blocks).map(({ pos, marker, isFixed, stopKey }) => ({ pos, record: marker.record, items: [], isFixed, batch: null, ...(stopKey ? { stopKey } : {}) }));
  // The place the room's base rolls in, as createRoomLoot hands it over the host's own wrappers.
  const own = lootPlace({ location, superTier: false, wild: false, ring: 0, farGrade: dungeonFarGrade(location), deepCleared: new Set() });
  const roll = { location, wild: false, ring: 0, deepCleared: new Set(), rollPile: (terms) => rollPileLoot(own, terms), lootOptions: (record, level) => eliteLootOptions(record, own, level), ...pageLootGround(location) };
  /** A body's base as this client rolls it: its record (`src`) stood as the stream's species, under the server's judging. */
  const bodyOf = async (src, t, name, terms) => {
    const entity = makeEnemyEntity(t, ENEMY_BASICS[t], await loadEnemyCareer(t, fetchBytes), CLIENT_LEVEL, Math.random);
    if (src.eliteFoe) promoteEliteFoe(entity, { eliteDungeon: false, superDungeon: false, checkLevel: false });
    return rollContainerBase(roll, { foe: { entity, mobileType: t, src, eliteFoe: !!src.eliteFoe } }, name, terms);
  };
  const rows = [];
  for (const row of said.rows) {
    const name = roomContainerName(`dungeon:${place.locationId}`, row.canon, row.terms.g);
    if (!row.rec) {
      const base = rollContainerBase(roll, { pile: piles[Number(row.canon.slice(5))] }, name, row.terms);
      rows.push({ canon: row.canon, name: base.name, h: base.h, items: base.items });
      continue;
    }
    // The record at the body's marker, as this client collected it, then the stream's word on its marks.
    const at = (r) => r.x === row.rec.x && r.y === row.rec.y && r.z === row.rec.z;
    const e = enemies.find((r) => at(r) && r.mobileType === row.rec.t) ?? enemies.find(at);
    const mine = { ...e };
    const ctx = { foes: [] };
    ctx.foes[row.rec.mark.i] = { src: e, mobileType: e.mobileType, dead: true };
    adoptGsMarks(ctx, { k: said.key, f: [row.rec.mark] }, () => {});
    // A record of another species is stood again from the record as the stream's species.
    const t = row.rec.mark.t;
    const base = await bodyOf({ ...e, mobileType: t }, t, name, row.terms);
    const ownBase = await bodyOf({ ...mine, mobileType: t }, t, name, row.terms);
    rows.push({ canon: row.canon, name: base.name, h: base.h, items: base.items, own: ownBase.h, marks: [!!mine.eliteFoe, mine.champion ?? null] });
  }
  out({ key: `dungeon:${place.locationId}`, rows });
}

/** A few layout foes' kit, built as the server's room builds one, in a server's thread or (PARITY_SIDE=client) on an
 *  online page. */
async function kit() {
  if (process.env.PARITY_SIDE === 'client') await onlinePage();
  else {
    await import('../../game-server/src/foes.js');
    (await import('../../game-server/src/mods.js')).installRoomMods();
  }
  const { ENEMY_BASICS, enemyEntityType } = await import('../../src/characters/enemy/enemyBasics.js');
  const { makeEnemyEntity, loadEnemyCareer } = await import('../../src/characters/enemy/enemyEntity.js');
  const { equipEnemy } = await import('../../src/scenes/hostCombat.js');
  const { enemies } = await layoutAt(LEVEL);
  const kinds = [...new Set(enemies.map((e) => e.mobileType))].filter((t) => ENEMY_BASICS[t]?.maleTexture && ['monster', 'class'].includes(enemyEntityType(t))).slice(0, KITS);
  const rows = [];
  for (const [n, t] of kinds.entries()) {
    const rolls = lcg(100 + n);
    const entity = makeEnemyEntity(t, ENEMY_BASICS[t], await loadEnemyCareer(t, fetchBytes), LEVEL, rolls);
    entity.items = [];
    equipEnemy(entity, t, LEVEL, rolls);
    rows.push({ t, items: entity.items, weapon: entity.weapon ?? null, armor: entity.armorValues ?? null });
  }
  out({ rows });
}

await (mode === 'server' ? server() : mode === 'kit' ? kit() : client());

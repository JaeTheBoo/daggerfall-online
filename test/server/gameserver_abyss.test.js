// An Ocean Hole's abyss (src/world/oceanHoles.js) as the online world builds it: the pit an abyss's id names, and the
// one template every page in its room borrows; the relay leaving its room to the game server at its template's size;
// the server's level, its template's layout renamed and flooded (game-server/src/levels.js drownAbyss); and its foes,
// the page's own pass by index (game-server/src/abyssFoes.js): a flame foe destroyed for good, the deep's kinds, the
// aquatic quota, a rest's spawn and the fires the abyss puts out.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { abyssPitOfId, getAbyssMapId, isAbyssMapId, onlineAbyssTemplate, tryFindTemplate, isSuitableTemplate, cloneDungeon, buildDungeonName, abyssWaterLevel, isFlameEnemy } from '../../src/world/oceanHoles.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { ABYSS_WORLD_LANE, WORLD_LANE_RUN } from '../../src/world/worldWide/worldLanes.js';
import { isAbyssId, ABYSS_BAY_LANE, ABYSS_WORLD_STEPS, madeDungeonId, madeDungeonWhole, madeDungeonBorrowed, SPAWN_BAY_LANE } from '../../src/net/madeDungeonIds.js';
import { gsDungeonRoom, gsRunsLayout } from '../../server/src/gsDungeons.js';
import { roomKeyFor } from '../../src/net/online.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { collectDungeonEnemies, dungeonPlace, enemyHierarchyOrder } from '../../src/characters/dungeonEnemies.js';
import { enemyEntityType } from '../../src/characters/enemy/enemyBasics.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { enemyRoster } from '../../src/world/underwater/underwaterEnemies.js';
import { DUNGEON_FIRE_FLAT } from '../../src/world/dungeon/dungeonFires.js';
import { createOceanHolesAbyss } from '../../src/scenes/oceanHolesAbyss.js';
import { loadGameFiles, dungeonLevel, drownAbyss } from '../../game-server/src/levels.js';
import { madeDungeonOf } from '../../game-server/src/madeDungeons.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { keepRoom } from '../../game-server/src/roomKeep.js';
import { standElite } from '../../game-server/src/eliteStand.js';
import { stoodAsPage } from './pageLayout.mjs';
import { drownFoes, drownedSpawn, abyssFires, standsAs } from '../../game-server/src/abyssFoes.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';
import { rollContainerBase } from '../../src/scenes/roomBaseRoll.js';
import { pageLootGround } from '../../src/scenes/dungeonIdentity.js';
import { ohLootUpgrades } from '../../src/scenes/ohLootHost.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const REACH = Object.freeze({ GAME_SERVER_FOES: 'wss://gs.example.test' });
/** The game's own rows of `maps`, as the online template reads them. */
const rowsOf = (maps) => ({ regionCount: maps.regionCount, baseLocationCount: (r) => maps.baseLocationCount(r), location: (r, i) => maps.getLocation(r, i) });
/** Pits in the Bay and past it: the Bay's ids keep the mod's own, the others the world's abyss lane. */
const PITS = [[392, 338], [0, 0], [999, 499], [512, 120], [-40, 610], [1300, -200]];
/** Pits whose foes the server stands against its page's pass, at a level; the second's template has flame foes. */
const STOOD = [[[392, 338], 10], [[740, 464], 10], [[-40, 610], 10]];
const TAGS = { full: '', medium: '.m', small: '.s' };
const seatAt = (pos, rid = 'seat0001') => ({ rid, account: `acct-${rid}`, level: 5, sheet: null, shadow: { anchored: true, motor: { pos: [...pos], height: 1.8 } } });

/** The room a page diving at pit `[x, y]` joins: the abyss's id at its template's online size (scenes/world.js). */
function pageRoom([x, y]) {
  const found = onlineAbyssTemplate(x, y, rowsOf(files.maps));
  const clone = cloneDungeon(found.template, buildDungeonName(x, y));
  return { clone, key: roomKeyFor({ mode: 'dungeon', mapId: getAbyssMapId(x, y), size: dungeonRoomSize(dungeonLocationFor(clone, { online: true })) }) };
}

/** A build's pool over the layout as laid out, before the flood, as the page's build and the server's stand it. */
function laidPool(level, playerLevel) {
  const recs = collectDungeonEnemies(
    level.dungeon.blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.laidWaterLevel, originX: b.originX, originZ: b.originZ })),
    { ...dungeonPlace(level.location), dungeonType: level.location.mapTableData.dungeonType, playerLevel, alternate: false });
  standElite(recs, level.location, level.collider);
  return stoodAsPage(recs, level.location, playerLevel).filter((e) => standsAs(e.mobileType)).map((e) => ({ mobileType: e.mobileType, entity: { health: 1 }, dead: false, src: e }));
}

/** The page's own pass over its pool at pit `[x, y]` (oceanHolesAbyss.js onDungeonSet), through dungeonContext.js's views. */
function pagePass(pool, [x, y]) {
  const abyss = createOceanHolesAbyss({ roster: () => enemyRoster(), renameGps: () => {}, online: () => true });
  abyss.restoreSaveData({ PitMapX: x, PitMapY: y, Active: false });
  const view = (rec) => ({
    rec,
    get entity() { return rec.entity; },
    get dead() { return !!rec.dead; },
    get mobileType() { return rec.retypedTo ?? rec.mobileType; },
    get isClass() { return enemyEntityType(rec.retypedTo ?? rec.mobileType) === 'class'; },
    get loadID() { return rec.src?.loadID ?? 0; },
    get questSpawn() { return !!rec.src?.questSpawn; },
    demo: true,
    get abyssWasHumanoid() { return !!rec.abyssWasHumanoid; },
  });
  const d = {
    foes: () => enemyHierarchyOrder(pool, pool.length).filter((f) => !f.dead && f.entity).map(view),
    destroyFoe: (v) => { v.rec.abyssDestroyed = true; },
    replaceFoe: (v, type, { wasHumanoid = false } = {}) => { v.rec.retypedTo = type; v.rec.abyssWasHumanoid = !!v.rec.abyssWasHumanoid || wasHumanoid; },
  };
  for (const foe of d.foes()) abyss.processAbyssEnemy(d, foe, true);
  abyss.ensureAquaticEnemyQuota(d);
  return pool.map((f) => [f.retypedTo ?? f.mobileType, !!f.abyssDestroyed]);
}

async function stood(pit, playerLevel, kept = null) {
  const level = dungeonLevel(files, pageRoom(pit).key);
  const foes = new RoomFoes({ level, kept });
  await foes.stand(playerLevel);
  return { level, foes };
}

test('abyss: an abyss\'s id names its pit, in the Bay and past it, and no other id names one', () => {
  for (const [x, y] of PITS) {
    const id = getAbyssMapId(x, y);
    assert.ok(isAbyssMapId(id), `${x},${y}`);
    assert.deepEqual(abyssPitOfId(id), [x, y], `${x},${y} from ${id}`);
  }
  assert.equal(getAbyssMapId(392, 338) >>> 20, 0x600, 'a Bay pit\'s id is the mod\'s own');
  for (const none of [0, 1, 5000, 0x60000000 + 500000, 0x5fffffff, 0x80100005, 0xf0000001, -1, 1.5, 'x', null])
    assert.equal(abyssPitOfId(none), null, String(none));
});

test('abyss: online the template is the world\'s, the game\'s own rows walked with no quest asked', { skip: !files }, () => {
  const maps = files.maps;
  for (const [x, y] of PITS) {
    const found = onlineAbyssTemplate(x, y, rowsOf(maps));
    assert.ok(found, `${x},${y}`);
    assert.ok(isSuitableTemplate(found.template, isMainStoryDungeon), `${x},${y}: ${found.template.name}`);
    // the same walk as the mod's own with no site linked, over the regions' own rows
    const mod = tryFindTemplate(x, y, { regionCount: maps.regionCount, locationCount: (r) => maps.baseLocationCount(r), location: (r, i) => maps.getLocation(r, i) }, () => 0, isMainStoryDungeon);
    assert.equal(found.template.mapTableData.mapId, mod.template.mapTableData.mapId);
    assert.deepEqual(found.savePosition, mod.savePosition);
  }
  // a quest's site at the world's template would turn the mod's walk; online it is borrowed all the same
  const [x, y] = PITS[0];
  const world = onlineAbyssTemplate(x, y, rowsOf(maps)).template.mapTableData.mapId;
  const quest = tryFindTemplate(x, y, { regionCount: maps.regionCount, locationCount: (r) => maps.baseLocationCount(r), location: (r, i) => maps.getLocation(r, i) }, (id) => (id === world ? 1 : 0), isMainStoryDungeon);
  assert.notEqual(quest.template.mapTableData.mapId, world, 'the mod passes over a quest\'s site');
});

test('abyss: the relay\'s abyss ids are the world\'s, and its room at any size is the server\'s, never a block\'s', () => {
  assert.deepEqual(ABYSS_WORLD_STEPS, [ABYSS_WORLD_LANE, ABYSS_WORLD_LANE + WORLD_LANE_RUN], 'the world\'s abyss lane');
  assert.equal(ABYSS_BAY_LANE, getAbyssMapId(392, 338) >>> 20, 'the Bay\'s');
  const ids = [...PITS.map(([x, y]) => getAbyssMapId(x, y)), 0x60000000, 0x60000000 + 499999, 0x60000000 + 500000, 0x60000000 + 0x80000,
    0x7ff80000, 0x7fffffff, 0x80080000, 0x5ff80000, 0x5fffffff, 0x10000005, 211207, 1];
  let seed = 7;
  for (let k = 0; k < 4000; k++) ids.push(1 + ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) % 0xffffffff));
  for (const id of ids) assert.equal(isAbyssId(id), isAbyssMapId(id), `${id}: the relay's word is the world's`);
  for (const [x, y] of PITS) {
    const id = getAbyssMapId(x, y);
    assert.deepEqual([madeDungeonId(id), madeDungeonBorrowed(id), madeDungeonWhole(id)], [true, true, false], `${x},${y}`);
    for (const tag of ['', '.m', '.s']) assert.equal(gsDungeonRoom(`dungeon:m${id}${tag}`), true, `${x},${y}${tag}`);
    for (const tag of ['.c2', '.m.c2', '.s.c9']) assert.equal(gsDungeonRoom(`dungeon:m${id}${tag}`), false, `${x},${y}${tag}: no curated block`);
    assert.deepEqual([gsRunsLayout(REACH, `dungeon:m${id}`), gsRunsLayout({}, `dungeon:m${id}`)], [true, false]);
  }
  // a spawn's lane on the Bay is no abyss's, nor is a MAPS.BSA id past the abyss's Bay lane
  assert.equal(isAbyssId((SPAWN_BAY_LANE << 20) + 1234), false);
  assert.equal(isAbyssId(0x601 * 0x100000 + 1234), false);
});

test('abyss: the server\'s level is the page\'s room: its template laid out at the drawn size, renamed and flooded', { skip: !files, timeout: 300_000 }, () => {
  for (const [x, y] of PITS) {
    const { clone, key } = pageRoom([x, y]);
    const id = getAbyssMapId(x, y);
    const level = dungeonLevel(files, key);
    assert.ok(level, `${x},${y}: ${key}`);
    assert.deepEqual([level.location.name, level.location.mapTableData.mapId, level.abyss.id, level.abyss.pit], [clone.name, id, id, [x, y]]);
    assert.equal(madeDungeonOf(files, id).mapTableData.mapId, clone.mapTableData.mapId, 'laid out as its template');
    for (const tag of Object.values(TAGS)) if (`dungeon:m${id}${tag}` !== key) assert.equal(dungeonLevel(files, `dungeon:m${id}${tag}`), null, `${x},${y}: only the drawn size builds`);
    // the template's own room, dry, is the same layout: the abyss's blocks keep the water they were laid out at
    const dry = dungeonLevel(files, roomKeyFor({ mode: 'dungeon', mapId: clone.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(clone, { online: true })) }));
    assert.deepEqual(level.dungeon.blocks.map((b) => [b.originX, b.originZ, b.laidWaterLevel]), dry.dungeon.blocks.map((b) => [b.originX, b.originZ, b.layout.waterLevel]), `${x},${y}`);
    assert.equal(dry.abyss, undefined);
    // one flood over every block, at least 2.5 m over the start, its location's summary flooded with it
    const levels = new Set(level.dungeon.blocks.map((b) => b.layout.waterLevel));
    assert.equal(levels.size, 1, `${x},${y}`);
    const start = level.dungeon.startMarker;
    const surface = level.waterSurfaceYAt(start.x, start.z);
    assert.ok(surface >= start.y + 2.5, `${x},${y}: the start is under water`);
    // a metre over the tallest model: over every wall the server stands, give the level's rounding
    assert.ok(surface >= level.collider.bounds().max[1] + 1 - 0.02, `${x},${y}: ${surface} over the walls' ${level.collider.bounds().max[1]}`);
    assert.deepEqual(new Set((level.location.dungeon?.blocks ?? []).map((b) => b.waterLevel)), levels);
  }
});

test('abyss: the flood is the mod\'s level over the tallest model, and a dungeon with no start stays dry', () => {
  const block = () => ({ layout: { waterLevel: 10000 } });
  const built = { name: 'N', abyss: { id: 7 }, mapTableData: { mapId: 3 }, dungeon: { blocks: [{ waterLevel: 10000 }] } };
  const dungeon = { startMarker: { y: 4 }, blocks: [block(), block()] };
  const out = drownAbyss(built, dungeon, 40);
  const level = abyssWaterLevel(4, 40, 0);
  assert.deepEqual(dungeon.blocks.map((b) => [b.layout.waterLevel, b.laidWaterLevel]), [[level, 10000], [level, 10000]]);
  assert.deepEqual([out.mapTableData.mapId, out.dungeon.blocks[0].waterLevel, built.mapTableData.mapId], [7, level, 3]);
  assert.notEqual(abyssWaterLevel(4, 10, 0), level, 'the top moves the level');
  const dryBlocks = [block()];
  const dryOut = drownAbyss(built, { startMarker: null, blocks: dryBlocks }, 40);
  assert.deepEqual([dryOut.mapTableData.mapId, dryBlocks[0].layout.waterLevel, dryBlocks[0].laidWaterLevel], [7, 10000, undefined]);
});

test('abyss: the server stands its page\'s foes by index: each destroyed one, each of the deep\'s kinds, the quota kept', { skip: !files, timeout: 300_000 }, async () => {
  for (const [pit, playerLevel] of STOOD) {
    const { level, foes } = await stood(pit, playerLevel);
    const page = pagePass(laidPool(level, playerLevel), pit);
    assert.equal(foes.foes.length, page.length, `${pit}: the same pool`);
    assert.deepEqual(foes.foes.map((f) => [f.t, !!f.src.abyssGone]), page, `${pit}: the page's kinds and its destroyed`);
    // the pass changed something: the deep's kinds, and the template's flame foes gone
    const laid = laidPool(level, playerLevel);
    assert.ok(page.some(([t], i) => t !== laid[i].mobileType), `${pit}: some foe is the deep's`);
  }
});

test('abyss: the quota walks a block\'s fixed foes before its random ones, as its page\'s hierarchy does', () => {
  const records = () => [0, 1, 2, 3, 4, 5].map((k) => ({ mobileType: MOBILE_TYPES.Rat, loadID: 100 + k, blockIndex: 0, fixed: k >= 3 }));
  const server = drownFoes(records(), [392, 338]).map((e) => [e.mobileType, !!e.abyssGone]);
  assert.deepEqual(server, pagePass(records().map((e) => ({ mobileType: e.mobileType, entity: { health: 1 }, dead: false, src: e })), [392, 338]));
  // the third is random and the verdict leaves it: the quota takes the fixed ones after it first
  assert.equal(server[2][0], MOBILE_TYPES.Rat);
  assert.notEqual(server[3][0], MOBILE_TYPES.Rat);
});

test('abyss: a destroyed foe is dead from the first, with no body and no killer, never rises and is in no keep', { skip: !files, timeout: 300_000 }, async () => {
  const [pit, playerLevel] = STOOD[1];
  const { level, foes } = await stood(pit, playerLevel);
  const gone = foes.foes.filter((f) => f.src.abyssGone);
  assert.ok(gone.length > 0, 'the template has flame foes');
  for (const f of gone) {
    assert.ok(isFlameEnemy(f.t), `${f.i}`);
    assert.deepEqual([f.dead, f.entity.health, f.killedBy, foes._record(f, 1000, true).d, foes._record(f, 1000, true).h], [true, 0, null, 1, 0], `${f.i}`);
  }
  // a foe killed beside them rises at its hour; the destroyed never do, and no body is laid for them
  const slain = foes.foes.find((f) => !f.dead);
  foes._land(slain, seatAt(slain.ai.feet), slain.entity.maxHealth + 50, 1000);
  assert.equal(slain.dead, true);
  assert.equal(foes.loot.boxes.has(`corpse:${slain.i}`), true, 'the slain foe\'s body');
  for (const f of gone) assert.equal(foes.loot.boxes.has(`corpse:${f.i}`), false, `${f.i}: no body`);
  const kept = keepRoom(foes);
  assert.deepEqual(kept.dead.map(([i]) => i), [slain.i], 'the keep holds the slain foe alone');
  foes._respawn(1000 + foes.respawnMs + 1);
  await new Promise((r) => setTimeout(r, 200));
  assert.notEqual(foes.foes[slain.i], slain, 'the slain foe stood again');
  for (const f of gone) assert.equal(foes.foes[f.i], f, `${f.i}: never rises`);
  // a room built again from the keep: the slain foe still down, the destroyed down again
  const again = new RoomFoes({ level: dungeonLevel(files, level.roomKey), kept });
  await again.stand(1);
  assert.equal(again.foes[slain.i].dead, true);
  for (const f of gone) assert.deepEqual([again.foes[f.i].dead, again.foes[f.i].t, again.foes[f.i].killedMs], [true, f.t, -Infinity], `${f.i}`);
});

test('abyss: a rest\'s roll in the abyss is never a flame foe: one rolled is no foe, and some are the deep\'s', { skip: !files, timeout: 300_000 }, async () => {
  const [pit, playerLevel] = STOOD[1];
  const { foes } = await stood(pit, playerLevel);
  let seed = 11;
  foes.rolls = () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 0x100000000);
  const rolled = Array.from({ length: 400 }, () => foes.rest._species({ level: playerLevel }));
  assert.equal(rolled.some((t) => t != null && isFlameEnemy(t)), false, 'no flame foe stands');
  assert.ok(rolled.includes(null), 'a flame foe rolled is destroyed: no foe');
  assert.ok(rolled.some((t) => t != null && enemyRoster().includes(t)), 'and some are the deep\'s');
  assert.equal(foes.rest.abyssSpawns, 400, 'each numbered as a spawn');
});

test('abyss: a rest\'s spawn passes the same word: a flame foe never stands, and some others are the deep\'s', () => {
  const roster = enemyRoster();
  for (const t of [MOBILE_TYPES.FireAtronach, MOBILE_TYPES.FireDaedra]) for (let n = 1; n <= 20; n++) assert.equal(drownedSpawn(t, [392, 338], n, roster), null, `${t} #${n}`);
  const turned = [];
  for (let n = 1; n <= 60; n++) {
    const to = drownedSpawn(MOBILE_TYPES.Rat, [392, 338], n, roster);
    assert.ok(to === MOBILE_TYPES.Rat || roster.includes(to), `#${n}: ${to}`);
    if (to !== MOBILE_TYPES.Rat) turned.push(n);
  }
  assert.ok(turned.length > 0 && turned.length < 60, 'one spawn in three at most turns, by its number');
  // each by the page's own verdict on a spawn of that number
  const page = createOceanHolesAbyss({ roster: () => roster, renameGps: () => {}, online: () => true });
  page.restoreSaveData({ PitMapX: 392, PitMapY: 338, Active: false });
  for (let n = 1; n <= 60; n++) {
    const rec = { mobileType: MOBILE_TYPES.Rat, entity: { health: 1 }, src: { loadID: n } };
    const v = { rec, entity: rec.entity, dead: false, mobileType: rec.mobileType, isClass: false, loadID: n, questSpawn: false, demo: true };
    page.processAbyssEnemy({ destroyFoe: () => (rec.gone = true), replaceFoe: (_, type) => (rec.to = type) }, v, true);
    assert.equal(drownedSpawn(MOBILE_TYPES.Rat, [392, 338], n, roster), rec.to ?? MOBILE_TYPES.Rat, `#${n}`);
  }
});

test('abyss: every kind of the deep stands on the server, and the pass leaves a record the server would not build alone', () => {
  for (const t of enemyRoster()) assert.equal(standsAs(t), true, `${t}`);
  const records = [{ mobileType: 9999, loadID: 5, blockIndex: 0 }, { mobileType: MOBILE_TYPES.FireAtronach, loadID: 6, blockIndex: 0 }];
  drownFoes(records, [392, 338]);
  assert.deepEqual([records[0].mobileType, records[0].abyssGone, records[1].abyssGone], [9999, undefined, true]);
  // nor does such a record count to the quota: the foes the server stands take the page's quota alone
  const rats = () => [0, 1, 2].map((k) => ({ mobileType: MOBILE_TYPES.Rat, loadID: 100 + k, blockIndex: 0, fixed: false }));
  const mixed = [...Array.from({ length: 10 }, (_, k) => ({ mobileType: 9999, loadID: 200 + k, blockIndex: 0 })), ...rats()];
  drownFoes(mixed, [392, 338]);
  assert.deepEqual(mixed.slice(0, 10).map((e) => e.mobileType), Array(10).fill(9999));
  const page = pagePass(rats().map((e) => ({ mobileType: e.mobileType, entity: { health: 1 }, dead: false, src: e })), [392, 338]);
  assert.deepEqual(mixed.slice(10).map((e) => [e.mobileType, !!e.abyssGone]), page, 'the rats as the page leaves them');
});

test('abyss: a container\'s base takes the abyss\'s upgrade, the very list its page\'s listeners roll', { skip: !files, timeout: 300_000 }, async () => {
  const [pit, playerLevel] = STOOD[0];
  const { foes } = await stood(pit, playerLevel);
  for (const f of foes.foes.filter((x) => !x.dead).slice(0, 16)) foes._land(f, seatAt(f.ai.feet), f.entity.maxHealth + 50, 1000);
  const loot = foes.loot;
  /** The holder the room's roll reads, as the server's base reads it (loot.js _base). */
  const holderOf = (box) => {
    const foe = box.holder.foe;
    if (!foe) return { pile: box.holder.pile };
    const mark = loot.markOf(foe);
    const src = mark ? { ...foe.src, champion: mark.champion ?? undefined, eliteFoe: mark.elite } : foe.src;
    return { foe: { entity: foe.entity, mobileType: foe.t, src, eliteFoe: !!mark?.elite } };
  };
  // and the ground and the tables a page hands its own (roomLootHost.js)
  const pagePlace = { ...loot.place, ...pageLootGround(foes.level.location) };
  const roll = (box) => asOnlinePage(() => rollContainerBase(pagePlace, holderOf(box), box.base.name, box.base.terms));
  let bodies = 0, piles = 0, upgraded = 0;
  for (const box of loot.boxes.values()) {
    const base = loot._base(box);
    const off = ohLootUpgrades({ shouldUpgradeLoot: () => true }, () => null);
    let page;
    try {
      page = roll(box);
    } finally {
      off();
    }
    assert.equal(page.h, base.h, `${box.canon}: the page's own list`);
    if (roll(box).h !== base.h) upgraded++;
    if (box.holder.foe) bodies++;
    else piles++;
  }
  assert.ok(bodies >= 16 && piles > 0, `${bodies} bodies, ${piles} piles`);
  assert.ok(upgraded > 0, 'the upgrade changed some list');
  // the template's own room rolls the same containers plain
  const { clone } = pageRoom(pit);
  const dry = new RoomFoes({ level: dungeonLevel(files, roomKeyFor({ mode: 'dungeon', mapId: clone.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(clone, { online: true })) })) });
  await dry.stand(playerLevel);
  const box = [...dry.loot.boxes.values()].find((b) => b.holder.pile);
  const dryPage = { ...dry.loot.place, ...pageLootGround(dry.level.location) };
  assert.equal(dry.loot._base(box).h, asOnlinePage(() => rollContainerBase(dryPage, { pile: box.holder.pile }, box.base.name, box.base.terms)).h, 'a dry room\'s pile is plain');
});

test('abyss: the fires go out with any hearth\'s flame, a layout brazier\'s or a placed fire\'s, and stay where there is none', { skip: !files, timeout: 300_000 }, async () => {
  const fires = [[1, 2, 3]];
  const brazier = { layout: { flats: [{ archive: 210, record: 0 }] } };
  const bare = { layout: { flats: [{ archive: 211, record: 3 }] } };
  assert.deepEqual(abyssFires([brazier], fires, 0), [], 'a brazier is a light fixture');
  assert.deepEqual(abyssFires([bare], fires, 1), [], `a placed fire's flat ${DUNGEON_FIRE_FLAT.archive}/${DUNGEON_FIRE_FLAT.record} is one`);
  assert.equal(abyssFires([bare], fires, 0), fires, 'no hearth: the list as it was');
  // the real abyss: its template's own room has fires to rest by, the abyss has none
  const [pit] = STOOD[0];
  const { foes } = await stood(pit, 10);
  assert.deepEqual(foes.rest._fires(), [], 'no fire in the abyss');
  const { clone } = pageRoom(pit);
  const dry = new RoomFoes({ level: dungeonLevel(files, roomKeyFor({ mode: 'dungeon', mapId: clone.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(clone, { online: true })) })) });
  assert.ok(dry.rest._fires().length > 0, 'its template\'s room has fires');
  // the abyss takes them, not its water: an abyss its flood leaves dry, a template with no start, has none either
  dry.level.abyss = foes.level.abyss;
  dry.rest.fires = null;
  assert.deepEqual(dry.rest._fires(), [], 'no fire in a dry abyss');
});

// The server's dungeons stand the foes every online client stands. The mods the client installs at its boot, at the
// switches the online lane forces, are installed on the server too, so the layout's roster and a rest's roll read the
// client's tables and each foe is built from the client's rows and sized by the client's pictures.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { BALANCE_LINE } from '../../game-server/src/balanceLog.js';
import { installRoomMods, foeTexture, pngSize } from '../../game-server/src/mods.js';
import { onlineForcedModSetting } from '../../src/systems/online/onlineLane.js';
import { DEX_VENDOR } from '../../src/systems/enemyExpansion/dexInstall.js';
import { DEX_ART } from '../../src/systems/enemyExpansion/dexArt.js';
import { DEX_OWN_ART, DEX_REPAINTED_ART } from '../../src/systems/enemyExpansion/dexSprites.js';
import { MEANER_MONSTERS_VENDOR } from '../../src/characters/meanerMonsters.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { encounterTable, encounterTableChoices } from '../../src/characters/encounterTableDoor.js';
import { dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { companionCount } from '../../src/characters/foeCompanions.js';
import { isVendorArchive } from '../../src/systems/textureReplacement.js';
import { SPAWNER_ARMS } from '../../src/systems/encounters.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
/** Dungeons whose rosters at level 10 hold Daggerfall Enemy Expansion's own foes: a manor's ruins, a farmstead's, a hall's. */
const ROOMS = ['dungeon:m46548913', 'dungeon:m109479287', 'dungeon:m140942714'];
const LEVEL = 10;
const DERIVED = JSON.parse(readFileSync(new URL('../../vendor/daggerfall-enemy-expansion/derived.json', import.meta.url), 'utf8'));
const ROOT = new URL('../../', import.meta.url);

/**
 * The online client's collection of each room's layout, read in a process of its own: the page is online, and the
 * boot's own install runs with no switch handed in (scenes/shared.js), as the client's dungeon build then collects.
 * DFU's collection, before the install, comes back beside it.
 */
function clientCollections() {
  const script = `
    globalThis.location = { search: '?online' };
    const at = (p) => new URL(p, process.env.ROOT).href;
    const { installEnemyExpansion } = await import(at('src/systems/enemyExpansion/dexInstall.js'));
    const { collectDungeonEnemies, dungeonPlace } = await import(at('src/characters/dungeonEnemies.js'));
    const { ENEMY_BASICS, enemyEntityType } = await import(at('src/characters/enemy/enemyBasics.js'));
    const { loadGameFiles, dungeonLevel } = await import(at('game-server/src/levels.js'));
    const files = loadGameFiles(process.env.ARENA2_PATH);
    const levels = JSON.parse(process.env.ROOMS).map((key) => dungeonLevel(files, key));
    const { stoodAsPage } = await import(at('test/server/pageLayout.mjs'));
    const collect = (level) =>
      stoodAsPage(collectDungeonEnemies(
        level.dungeon.blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.layout.waterLevel, originX: b.originX, originZ: b.originZ })),
        { ...dungeonPlace(level.location), dungeonType: level.location.mapTableData.dungeonType, playerLevel: Number(process.env.LEVEL) },
      ), level.location, Number(process.env.LEVEL)).filter((e) => ENEMY_BASICS[e.mobileType]?.maleTexture && ['monster', 'class'].includes(enemyEntityType(e.mobileType)));
    const dfu = levels.map((level) => collect(level).map((e) => e.mobileType));
    const loaded = installEnemyExpansion();
    const online = levels.map((level) => collect(level).map((e) => [e.mobileType, e.x, e.z]));
    console.log(JSON.stringify({ loaded, dfu, online }));
  `;
  const env = { ...process.env, ROOT: ROOT.href, ROOMS: JSON.stringify(ROOMS), LEVEL: String(LEVEL) };
  return JSON.parse(execFileSync(process.execPath, ['--input-type=module', '-e', script], { env, encoding: 'utf8', maxBuffer: 1 << 24 }));
}

test('mods: the server installs Daggerfall Enemy Expansion at the switches the online lane forces, MUDEX beside it', () => {
  assert.equal(onlineForcedModSetting(DEX_VENDOR, 'Enabled', '?online'), true, 'the lane forces the expansion on');
  assert.equal(onlineForcedModSetting(MEANER_MONSTERS_VENDOR, 'Enabled', '?online'), true, 'and Meaner Monsters');
  assert.deepEqual(installRoomMods(), { loaded: true, mudex: true, enemies: 50 }, 'so both load, as on the client');
});

test('mods: each layout roster the server stands is the online client\'s collection, the expansion\'s foes among it and none skipped', { skip, timeout: 120_000 }, async () => {
  const client = clientCollections();
  assert.deepEqual([client.loaded.loaded, client.loaded.mudex], [true, true], 'the client\'s boot loads the expansion and MUDEX');
  for (const [n, key] of ROOMS.entries()) {
    const skipped = [];
    // the balance log's line of the roster is no skip
    const foes = new RoomFoes({ level: dungeonLevel(files, key), log: (line) => line.startsWith(BALANCE_LINE) || skipped.push(line) });
    await foes.stand(LEVEL);
    assert.deepEqual(skipped, [], `${key}: every foe stands`);
    assert.deepEqual(foes.foes.map((f) => [f.t, f.src.x, f.src.z]), client.online[n], `${key}: the client's roster, foe by foe`);
    assert.notDeepEqual(foes.foes.map((f) => f.t), client.dfu[n], `${key}: not DFU's own`);
    const theirs = foes.foes.filter((f) => f.t >= 256);
    assert.ok(theirs.length > 0, `${key}: the expansion's own foes stand`);
    assert.ok(theirs.every((f) => isVendorArchive(f.gender === 'female' ? ENEMY_BASICS[f.t].femaleTexture : ENEMY_BASICS[f.t].maleTexture)), `${key}: drawn from the port's own art`);
  }
});

/** Ruins of The Hold of Buckington as it is drawn online: a mine whose table is MUDEX's Animals. */
const HOLD_ROOM = 'dungeon:m78650843.m';
const HOLD_FOES = 46;

test('mods: a dungeon stands its layout\'s foes at every level, and a companion for each more of them as its packs grow', { skip, timeout: 120_000 }, async () => {
  for (const playerLevel of [1, 19, 20, 30]) {
    const foes = new RoomFoes({ level: dungeonLevel(files, HOLD_ROOM) });
    await foes.stand(playerLevel);
    assert.equal(foes.foes.length, HOLD_FOES + companionCount(HOLD_FOES, playerLevel), `level ${playerLevel}`);
  }
});

test('mods: a foe drawn from the port\'s own art is sized by its picture, as the client sizes it', { skip }, async () => {
  const level = dungeonLevel(files, ROOMS[0]);
  const foes = new RoomFoes({ level });
  const classic = (archive) => foes._texture(archive);
  for (const archive of [1500, 1511, 1603]) {
    const name = `${archive}_0-0`;
    let want;
    if (DERIVED[name]) {
      const [from, record, frame = 0] = DERIVED[name].from;
      const bitmap = classic(from).getDFBitmap(record, frame);
      want = { width: bitmap.width, height: bitmap.height };
    } else {
      const dir = DEX_ART[archive].from === 'repainted' ? DEX_REPAINTED_ART : DEX_OWN_ART;
      const { width, height } = pngSize(new Uint8Array(readFileSync(new URL(`public/${dir}${name}.png`, ROOT))));
      want = { width, height };
    }
    const tex = await foeTexture(archive, classic);
    assert.equal(tex.vendor, true, `${archive}: the stand-in the client draws`);
    assert.deepEqual(tex.getSize(0), want, `${archive}: its idle picture's own size (${DERIVED[name] ? 'rebuilt from a classic record' : 'a shipped picture'})`);
    assert.equal(tex.getFrameCount(0), DEX_ART[archive].frames[0], `${archive}: its frames, as the client animates them`);
  }
  assert.throws(() => pngSize(new Uint8Array(32)), /not a PNG/);
});

test('mods: a rest in a dungeon whose type has many of the expansion\'s tables rolls the one picked for that dungeon', { skip }, async () => {
  const level = dungeonLevel(files, ROOMS[0]);
  let s = 7;
  const rolls = () => (s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32;
  const foes = new RoomFoes({ level, rolls });
  await foes.stand(LEVEL);
  const dungeonType = level.location.mapTableData.dungeonType;
  const picked = encounterTable(dungeonType, dungeonPlace(level.location));
  const others = encounterTableChoices(dungeonType).filter((t) => t !== picked);
  assert.ok(others.length > 0, 'the type has other tables');
  for (const lv of [1, 10, 20]) {
    const rolled = new Set(Array.from({ length: 300 }, () => foes.rest._species({ level: lv })));
    assert.ok([...rolled].every((t) => picked.includes(t)), `level ${lv}: every roll is on the dungeon's own table (${[...rolled]})`);
  }
  const elsewhere = [...new Set(others.flat())].filter((t) => !picked.includes(t));
  assert.ok(elsewhere.length > 0, 'species only other tables give');
  const feet = [...foes.foes[0].ai.feet];
  const seat = { rid: 'seat0001', account: 'acct-1', level: LEVEL, shadow: { anchored: true, motor: { pos: [...feet] } } };
  for (const t of elsewhere) {
    const ask = { t, lo: SPAWNER_ARMS.dungeonRest.minDistance, hi: SPAWNER_ARMS.dungeonRest.maxDistance, v: false, f: [...feet], y: 0, s: null };
    assert.equal(foes.ask(seat, ask, 1000).refused, 'a species the table cannot give', `${t}: the client rolled this dungeon's table, so another's species is no honest ask`);
  }
});

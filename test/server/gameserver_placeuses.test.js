// A building's service that gives the pools at once, under GS_VITALS=all (src/net/gsPlaceUses.js, game-server/src/
// placeUses.js): a temple's free heal for its own and a tavern's drink. The page's own service runs, its vitals host
// names it in the report, and the server credits it where the room is that building and the record is owed it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { stockSheet } from '../../game-server/src/character.js';
import { placeGift, buildingTypeOf, buildingFactionOf, templeHeals, guildRecharges, STRONGEST_POUR } from '../../game-server/src/placeUses.js';
import { freeMagickaRecharge } from '../../src/systems/guild/guildServices.js';
import { GUILDS } from '../../src/systems/guild/guilds.js';
import { GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { SPECIAL_ABILITY } from '../../src/systems/rest/rest.js';
import { PACK_BLOCKS } from '../../game-server/src/packBlocks.js';
import { hasInteriorModels } from '../../src/world/interior/interiorLayout.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { readGsVit } from '../../src/net/gsWire.js';
import { GS_VIT_PLACES, placeUsed } from '../../src/net/gsPlaceUses.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { makeBuildingKey } from '../../src/systems/talk/talkTopics.js';
import { onPushEffects } from '../../src/systems/guild/guildServiceFlow.js';
import { templeOf, TEMPLE_DATA } from '../../src/systems/guild/guildVariants.js';
import { tavernDrink, tavernRefresh, DRINK_ALCOHOL } from '../../src/systems/survival/tavernMenu.js';
import { maxFatigue, FATIGUE_MULTIPLIER } from '../../src/systems/statMods.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { madeTown, madeBuilding, madeBuildingType } from '../../game-server/src/madeBuildings.js';
import { arenaPixels } from '../../src/world/arenaPlaces.js';
import { arenaPlaceId } from '../../src/world/arenaLocations.js';
import { countryPlaceId, countryOrdinal } from '../../src/world/tamrielCountry.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ROOT = new URL('../../', import.meta.url);
const files = skip ? null : loadGameFiles(ARENA2);

/** The buildings of `type` in the Bay's classic layouts, as room keys: a town pack's block is not read. */
function* buildingsOf(/** @type {number} */ type) {
  const maps = files.maps;
  for (let r = 0; r < maps.regionCount; r++) {
    const region = maps.getRegion(r);
    for (let i = 0; i < (region?.mapTable?.length ?? 0); i++) {
      const location = maps.getLocation(r, i);
      const grid = location?.exterior?.exteriorData;
      if (!grid) continue;
      for (let x = 0; x < grid.width; x++)
        for (let y = 0; y < grid.height; y++) {
          const name = files.blocks.checkName(maps.getRmbBlockName(location, x, y));
          if (PACK_BLOCKS.has(name.toUpperCase())) continue;
          const rmb = files.blocks.getBlockByName(name)?.rmbBlock;
          const list = rmb?.fldHeader?.buildingDataList ?? [];
          for (let record = 0; record < list.length; record++)
            if (list[record].buildingType === type && rmb.subRecords[record] && hasInteriorModels(rmb.subRecords[record])) yield `interior:m${region.mapTable[i].mapId >>> 0}.${makeBuildingKey(x, y, record)}`;
        }
    }
  }
}

/** @type {Map<number, string | null>} */
const built = new Map();
/** The first building of `type` this server builds walls for, as a room key: the world data may lay another block there. */
async function firstOf(/** @type {number} */ type) {
  if (built.has(type)) return built.get(type);
  let found = null;
  for (const key of buildingsOf(type)) if (buildingTypeOf(await interiorLevel(files, key, ROOT).catch(() => null)) === type) { found = key; break; }
  built.set(type, found);
  return found;
}

/** The first guild hall whose faction `of` takes that this server builds walls for, as a room key. */
async function hallOf(/** @type {(faction: number | null) => boolean} */ of) {
  for (const key of buildingsOf(BUILDING_TYPES.GuildHall)) {
    const level = await interiorLevel(files, key, ROOT).catch(() => null);
    if (buildingTypeOf(level) === BUILDING_TYPES.GuildHall && of(buildingFactionOf(level))) return key;
  }
  return null;
}

/** A room of building `key` counting one record's seat under all, and its page's vitals host beside it. */
async function served(/** @type {string} */ key, /** @type {any} */ sheet, from = 'record') {
  const level = await interiorLevel(files, key, ROOT, undefined, { foes: true });
  assert.ok(level, key);
  const room = new RoomFoes({ level, log: () => {}, vitals: 'all' });
  await room.stand(5);
  const seat = { account: 'acct-p', ci: 'r1', name: 'Pilgrim', rid: 'relay-p', sheet, sheetFrom: from, level: sheet.level, sent: /** @type {any[]} */ ([]), send(/** @type {any} */ f) { this.sent.push(f); }, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  room.vitals.join(seat, { vt: true, signed: sheet.level }, 0);
  const entity = { health: sheet.maxHealth, maxHealth: sheet.maxHealth, magicka: sheet.maxMagicka, maxMagicka: sheet.maxMagicka, fatigue: maxFatigue(sheet), stats: sheet.stats, items: [] };
  let clock = 1000;
  const line = { up: true };
  const up = /** @type {any[]} */ ([]);
  const host = createGsVitalsHost({ mode: 'interior' }, { live: () => line.up, send: (f) => up.push(f) > 0, entity, now: () => clock, timers: { setTimeout: () => 1, clearTimeout() {} } });
  host.welcome(true);
  /** What the page has to say at `t`, read by the server; the page applies each cut it is answered. */
  const report = (/** @type {number} */ t) => {
    clock = t;
    const before = up.length;
    host.pump(t);
    for (const f of up.slice(before)) room.vitals.report(seat, readGsVit(f), t);
    for (const f of seat.sent.splice(0)) if (f.t === 'vit') host.apply(f);
  };
  return { room, seat, entity, report, host, up, line };
}

const pilgrim = (/** @type {any} */ more = {}) => Object.assign(stockSheet(), { level: 5, maxHealth: 100, maxMagicka: 100, ...more });
/** A record holding Arkay's temple at the rank its free heal asks. */
const arkayOwn = () => pilgrim({ guildMemberships: { mortal: { 82: { guild: 'Temple:Arkay', rank: TEMPLE_DATA.Arkay.healing, factionId: 82 } }, vampire: {} } });

test('places: a temple heals its own whole, and a tavern pours its strongest drink, in their own buildings alone', { skip }, async () => {
  const temple = await firstOf(BUILDING_TYPES.Temple);
  const tavern = await firstOf(BUILDING_TYPES.Tavern);
  assert.ok(temple && tavern, `${temple} ${tavern}`);
  const at = async (key) => interiorLevel(files, key, ROOT, undefined, { foes: true });
  const [inTemple, inTavern] = [await at(temple), await at(tavern)];
  assert.deepEqual([buildingTypeOf(inTemple), buildingTypeOf(inTavern), buildingTypeOf({ dungeon: {} })], [BUILDING_TYPES.Temple, BUILDING_TYPES.Tavern, null]);
  assert.equal(templeHeals(arkayOwn()), true);
  assert.equal(templeHeals(pilgrim()), false, 'no temple held');
  assert.equal(templeHeals(pilgrim({ guildMemberships: { mortal: { 21: { guild: 'Temple:Akatosh', rank: TEMPLE_DATA.Akatosh.healing - 1 } }, vampire: {} } })), false, 'below its healing rank');
  assert.equal(templeHeals(pilgrim({ guildMemberships: { mortal: { 40: { guild: 'MagesGuild', rank: 9 } }, vampire: {} } })), false, 'no divine');
  assert.deepEqual(placeGift(inTemple, arkayOwn(), GS_VIT_PLACES.heal), { whole: true, m: 0, f: 0, minutes: 0 });
  assert.equal(placeGift(inTavern, arkayOwn(), GS_VIT_PLACES.heal), null, 'a heal is the temple’s');
  assert.equal(placeGift(inTemple, pilgrim(), GS_VIT_PLACES.heal), null);
  assert.equal(STRONGEST_POUR, Math.max(...Object.values(DRINK_ALCOHOL).flat()));
  assert.deepEqual(placeGift(inTavern, pilgrim(), GS_VIT_PLACES.drink), { whole: false, m: STRONGEST_POUR, f: STRONGEST_POUR * FATIGUE_MULTIPLIER, minutes: 15 });
  assert.equal(placeGift(inTemple, pilgrim(), GS_VIT_PLACES.drink), null, 'a drink is the tavern’s');
  assert.equal(placeGift(inTavern, pilgrim(), 99), null);
});

test('places: a member healed at her temple keeps it under all; unsaid, or said for one not owed it, it is cut', { skip }, async () => {
  const temple = await firstOf(BUILDING_TYPES.Temple);
  // the last: a rank only the page's own claim says, never the record's; at the first level, so its bank is small
  for (const [sheet, told, kept, from] of [[arkayOwn(), true, true], [arkayOwn(), false, false], [pilgrim(), true, false], [Object.assign(arkayOwn(), { level: 1 }), true, false, 'claim']]) {
    const { entity, report, seat, room } = await served(temple, sheet, from);
    report(1000);
    entity.health = 10;
    report(1250);
    // the priest's free heal, as the page's guild window opens it: a page that offers it to anyone is not believed
    if (told) assert.ok(onPushEffects(entity, templeOf('Arkay'), {}, null, 0, { freeHealing: true }).length >= 1);
    else entity.health = entity.maxHealth;
    assert.equal(entity.health, 100, 'the page healed her');
    report(1500);
    const counted = room.vitals.ledgers.get(seat.vitals.key).hp;
    if (kept) assert.deepEqual([entity.health, counted], [100, 100], 'nothing is taken back');
    else assert.ok(entity.health < 100 && counted < 100, `the rise is cut to ${entity.health}`);
  }
});

test('places: a drink at a tavern keeps its fatigue and magicka under all; one said in a temple is cut', { skip }, async () => {
  const tavern = await firstOf(BUILDING_TYPES.Tavern);
  const temple = await firstOf(BUILDING_TYPES.Temple);
  for (const key of [tavern, temple]) {
    const { entity, report } = await served(key, pilgrim());
    report(1000);
    entity.magicka = 0;
    entity.fatigue = 0;
    report(1250);
    // the strongest pour, as the tavern window gives it after its quarter hour
    const s = { thirst: 0, drunk: 0 };
    tavernRefresh(entity, tavernDrink(s, STRONGEST_POUR, { endurance: 100 }));
    assert.equal(entity.magicka, STRONGEST_POUR);
    report(1500);
    if (key === tavern) assert.deepEqual([entity.magicka, entity.fatigue], [STRONGEST_POUR, STRONGEST_POUR * FATIGUE_MULTIPLIER], 'the drink is kept');
    else assert.ok(entity.magicka < STRONGEST_POUR && entity.fatigue < STRONGEST_POUR * FATIGUE_MULTIPLIER, `in a temple it is cut to ${entity.magicka}, ${entity.fatigue}`);
  }
});

test('places: the page names a service only while the server counts its pools', { skip }, async () => {
  const temple = await firstOf(BUILDING_TYPES.Temple);
  const { up, report, line } = await served(temple, arkayOwn());
  report(1000);
  placeUsed(GS_VIT_PLACES.heal);
  placeUsed(99);
  report(1300);
  const mark = up.length;
  assert.deepEqual(up.at(-1).pl, [GS_VIT_PLACES.heal], JSON.stringify(up.at(-1)));
  assert.equal(readGsVit({ ...up.at(-1), pl: [99] }), null, 'a code no service has');
  line.up = false;
  placeUsed(GS_VIT_PLACES.heal);
  line.up = true;
  report(1700);
  assert.equal(up.slice(mark).some((f) => f.pl), false, 'one used while the server counted nothing is not said');
});

/** The first building of each type in the made towns `ids` past the Bay, read as the room's build reads it. */
function madeOf(/** @type {number[]} */ types, /** @type {number[]} */ ids) {
  const found = new Map();
  for (const id of ids) {
    const grid = madeTown(files, id)?.exterior?.exteriorData;
    for (let x = 0; grid && x < grid.width; x++)
      for (let y = 0; y < grid.height; y++)
        for (let r = 0; r < 32; r++) {
          const key = `interior:m${id}.${makeBuildingKey(x, y, r)}`;
          const t = madeBuildingType(files, key);
          if (types.includes(/** @type {number} */ (t)) && !found.has(t)) found.set(t, key);
        }
    if (types.every((t) => found.has(t))) break;
  }
  return types.map((t) => found.get(t) ?? null);
}

test('places: past the Bay a made town’s temple heals its own and its tavern pours, as its page stands the town', { skip, timeout: 300_000 }, async () => {
  assert.equal(await tamrielReady(files), true, 'the continent stands');
  const [temple, tavern, hall] = madeOf([BUILDING_TYPES.Temple, BUILDING_TYPES.Tavern, BUILDING_TYPES.GuildHall], (arenaPixels()?.stood ?? []).map(arenaPlaceId));
  // a guild hall's room carries its faction, as a Bay hall's block does
  const faction = madeBuilding(files, hall)?.factionId;
  assert.ok(Number.isInteger(faction) && buildingFactionOf(await interiorLevel(files, hall, ROOT)) === faction, `${hall} ${faction}`);
  // a country town's tavern, from the pixels round one its page rolls
  const near = [];
  for (let dx = -6; dx <= 6; dx++) for (let dy = -6; dy <= 6; dy++) near.push(countryPlaceId(countryOrdinal(328 + dx, -179 + dy)));
  const [inn] = madeOf([BUILDING_TYPES.Tavern], near);
  assert.ok(temple && tavern, `${temple} ${tavern}`);
  for (const [key, type] of [[temple, BUILDING_TYPES.Temple], [tavern, BUILDING_TYPES.Tavern]]) {
    const level = await interiorLevel(files, key, ROOT, undefined, { foes: true });
    assert.deepEqual([level?.field, level?.interior, buildingTypeOf(level), madeBuildingType(files, key)], [true, undefined, type, type], key);
  }
  assert.ok(inn, 'a country town’s tavern');
  assert.equal(madeBuildingType(files, `interior:m${countryPlaceId(123456)}.65792`), null, 'a town no page stands there');
  const [, id, raw] = /^interior:m(\d+)\.(\d+)$/.exec(temple) ?? [];
  assert.equal(madeBuildingType(files, `interior:m${id}.${0x10000000 + Number(raw)}`), null, 'nor a tag of no town pack');
  const healed = await served(temple, arkayOwn());
  healed.report(1000);
  healed.entity.health = 10;
  healed.report(1250);
  onPushEffects(healed.entity, templeOf('Arkay'), {}, null, 0, { freeHealing: true });
  healed.report(1500);
  assert.equal(healed.entity.health, 100, 'the heal is kept');
  const drunk = await served(tavern, pilgrim());
  drunk.report(1000);
  [drunk.entity.magicka, drunk.entity.fatigue] = [0, 0];
  drunk.report(1250);
  tavernRefresh(drunk.entity, tavernDrink({ thirst: 0, drunk: 0 }, STRONGEST_POUR, { endurance: 100 }));
  drunk.report(1500);
  assert.deepEqual([drunk.entity.magicka, drunk.entity.fatigue], [STRONGEST_POUR, STRONGEST_POUR * FATIGUE_MULTIPLIER], 'the drink is kept');
});

/** A Mages Guild member's record whose career cannot regenerate spell points (a Sorcerer's), or one that can. */
const magus = (/** @type {boolean} */ noRegen) => pilgrim({
  career: { ...stockSheet().career, abilityFlagsAndSpellPointsBitfield: 0x1000 | (noRegen ? SPECIAL_ABILITY.NoRegenSpellPoints : 0) },
  guildMemberships: { mortal: { 40: { guild: 'MagesGuild', rank: 0, factionId: 40 } }, vampire: {} },
});

test('places: a Mages Guild hall fills a Sorcerer member’s magicka under all; unsaid, elsewhere or for another career it is cut', { skip }, async () => {
  const mages = await hallOf((f) => f === GUILD_FACTION_IDS.MagesGuild);
  const other = await hallOf((f) => f !== GUILD_FACTION_IDS.MagesGuild);
  const temple = await firstOf(BUILDING_TYPES.Temple);
  assert.ok(mages && other && temple, `${mages} ${other} ${temple}`);
  const fighter = pilgrim({ career: magus(true).career, guildMemberships: { mortal: { 41: { guild: 'FightersGuild', rank: 5, factionId: 41 } }, vampire: {} } });
  assert.deepEqual([guildRecharges(magus(true)), guildRecharges(magus(false)), guildRecharges(pilgrim({ career: magus(true).career })), guildRecharges(fighter)], [true, false, false, false]);
  // the page's own rule reads the career's bit: a Sorcerer member is offered it, another career is not
  assert.deepEqual([freeMagickaRecharge(GUILDS.MagesGuild, { rank: 0 }, magus(true)), freeMagickaRecharge(GUILDS.MagesGuild, { rank: 0 }, magus(false))], [true, false]);
  for (const [key, sheet, told, kept] of [[mages, magus(true), true, true], [mages, magus(true), false, false], [temple, magus(true), true, false], [other, magus(true), true, false], [mages, magus(false), true, false]]) {
    const { entity, report } = await served(key, sheet);
    report(1000);
    entity.magicka = 0;
    report(1250);
    // the hall's window opens; a page that recharges what its own rule refuses is not believed
    if (told) onPushEffects(entity, GUILDS.MagesGuild, {}, null, 0, { freeMagickaRecharge: true });
    else entity.magicka = entity.maxMagicka;
    assert.equal(entity.magicka, sheet.maxMagicka, 'the page recharged it');
    report(1500);
    if (kept) assert.equal(entity.magicka, sheet.maxMagicka, 'nothing is taken back');
    else assert.ok(entity.magicka < sheet.maxMagicka, `cut to ${entity.magicka}`);
  }
});

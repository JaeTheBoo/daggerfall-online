// A capital's buildings and a town pack's layouts typed as their page stands them (game-server/src/madeBuildings.js),
// so a capital's temple, tavern and guild halls, and a pack's, give their services under GS_VITALS=all: a member healed
// at a capital's temple keeps it, a heal or a drink claimed in a building that gives none is cut, and a key whose tag
// names the packs its page laid is read under those packs, never under the classic block beneath them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { stockSheet } from '../../game-server/src/character.js';
import { buildingTypeOf, buildingFactionOf, STRONGEST_POUR } from '../../game-server/src/placeUses.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { madeTown, madeBuilding, madeBuildingType } from '../../game-server/src/madeBuildings.js';
import { CAPITALS, capitalPlaceId, capitalDims, capitalSliceOrdinal } from '../../src/world/tamrielCapitals.js';
import { fabricBuildingsIn } from '../../src/world/imperialFabricBuildings.js';
import { arenaPixels } from '../../src/world/arenaPlaces.js';
import { arenaPlaceId } from '../../src/world/arenaLocations.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { GUILDS } from '../../src/systems/guild/guilds.js';
import { SPECIAL_ABILITY } from '../../src/systems/rest/rest.js';
import { onPushEffects } from '../../src/systems/guild/guildServiceFlow.js';
import { templeOf, TEMPLE_DATA } from '../../src/systems/guild/guildVariants.js';
import { tavernDrink, tavernRefresh } from '../../src/systems/survival/tavernMenu.js';
import { maxFatigue } from '../../src/systems/statMods.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { readGsVit } from '../../src/net/gsWire.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ROOT = new URL('../../', import.meta.url);
const files = skip ? null : loadGameFiles(ARENA2);
const TAG = 0x1000000;
/** The types a town's list names by its buildings; a house, a ship or a stand of no type is left out. */
const NAMED = new Set([0, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);

/** Every key of town `id`'s blocks, as the page keys its buildings: (x, y, record) under `tag`. */
function* keysOf(/** @type {number} */ id, tag = 0) {
  const g = madeTown(files, id, tag)?.exterior?.exteriorData;
  if (!g) return;
  for (let x = 0; x < g.width; x++) for (let y = 0; y < g.height; y++) for (let r = 0; r < 40; r++) yield `interior:m${id}.${tag * TAG + ((x << 16) | (y << 8) | r)}`;
}
/** The first key of the capitals whose building is of `type` and whose faction `of` takes. */
function capitalOf(/** @type {number} */ type, of = (/** @type {any} */ _f) => true) {
  for (let k = 1; k < CAPITALS.length; k++) for (const key of keysOf(capitalPlaceId(k, 0))) {
    const b = madeBuilding(files, key);
    if (b?.type === type && of(b.factionId)) return key;
  }
  return null;
}

/** A room of building `key` counting one record's seat under all with no bank, and its page's vitals host beside it. */
async function served(/** @type {string} */ key, /** @type {any} */ sheet) {
  const level = await interiorLevel(files, key, ROOT, undefined, { foes: true });
  assert.ok(level, key);
  const room = new RoomFoes({ level, log: () => {}, vitals: 'all', bank: 'off' });
  await room.stand(5);
  const seat = { account: 'acct-p', ci: 'r1', name: 'Pilgrim', rid: 'relay-p', sheet, sheetFrom: 'record', level: sheet.level, sent: /** @type {any[]} */ ([]), send(/** @type {any} */ f) { this.sent.push(f); }, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  room.vitals.join(seat, { vt: true, signed: sheet.level }, 0);
  const entity = { health: sheet.maxHealth, maxHealth: sheet.maxHealth, magicka: sheet.maxMagicka, maxMagicka: sheet.maxMagicka, fatigue: maxFatigue(sheet), stats: sheet.stats, items: [] };
  let clock = 1000;
  const up = /** @type {any[]} */ ([]);
  const host = createGsVitalsHost({ mode: 'interior' }, { live: () => true, send: (f) => up.push(f) > 0, entity, now: () => clock, timers: { setTimeout: () => 1, clearTimeout() {} } });
  host.welcome(true);
  const report = (/** @type {number} */ t) => {
    clock = t;
    const before = up.length;
    host.pump(t);
    for (const f of up.slice(before)) room.vitals.report(seat, readGsVit(f), t);
    for (const f of seat.sent.splice(0)) if (f.t === 'vit') host.apply(f);
  };
  return { level, entity, report };
}
const pilgrim = (/** @type {any} */ more = {}) => Object.assign(stockSheet(), { level: 5, maxHealth: 100, maxMagicka: 100, ...more });
const arkayOwn = () => pilgrim({ guildMemberships: { mortal: { 82: { guild: 'Temple:Arkay', rank: TEMPLE_DATA.Arkay.healing, factionId: 82 } }, vampire: {} } });
const sorcerer = () => pilgrim({
  career: { ...stockSheet().career, abilityFlagsAndSpellPointsBitfield: 0x1000 | SPECIAL_ABILITY.NoRegenSpellPoints },
  guildMemberships: { mortal: { 40: { guild: 'MagesGuild', rank: 0, factionId: 40 } }, vampire: {} },
});
/** The page's temple heal after a fall to 10: answers the health its count left it. */
async function healed(/** @type {string} */ key) {
  const { entity, report } = await served(key, arkayOwn());
  report(1000);
  entity.health = 10;
  report(1250);
  onPushEffects(entity, templeOf('Arkay'), {}, null, 0, { freeHealing: true });
  report(1500);
  return entity.health;
}
/** The page's strongest pour after its pools ran dry: answers the magicka its count left it. */
async function poured(/** @type {string} */ key) {
  const { entity, report } = await served(key, pilgrim());
  report(1000);
  [entity.magicka, entity.fatigue] = [0, 0];
  report(1250);
  tavernRefresh(entity, tavernDrink({ thirst: 0, drunk: 0 }, STRONGEST_POUR, { endurance: 100 }));
  report(1500);
  return entity.magicka;
}

// the packs first: no room built before them has opened the door their tag asks
test('made packs: a key tagged with a pack is typed by that pack’s layout, its pour kept there and cut in the classic block beneath; an unknown tag is typed nowhere (mutants: the tag’s packs)', { skip, timeout: 600_000 }, async () => {
  await tamrielReady(files);
  let inn = null;
  for (const id of (arenaPixels()?.stood ?? []).map(arenaPlaceId)) {
    for (const key of keysOf(id, 1)) {
      const raw = Number(key.split('.')[1]);
      if (madeBuildingType(files, key) === BUILDING_TYPES.Tavern && madeBuildingType(files, `interior:m${id}.${raw - TAG}`) !== BUILDING_TYPES.Tavern) {
        inn = { id, raw: raw - TAG };
        break;
      }
    }
    if (inn) break;
  }
  assert.ok(inn, 'a village whose pack lays a tavern where the classic block has none');
  const at = (/** @type {number} */ tag) => `interior:m${inn.id}.${tag * TAG + inn.raw}`;
  // the villages' pack and both packs lay the same village; the cities' pack alone leaves it classic
  assert.deepEqual([at(1), at(3)].map((k) => madeBuildingType(files, k)), [BUILDING_TYPES.Tavern, BUILDING_TYPES.Tavern]);
  assert.equal(madeBuildingType(files, at(2)), madeBuildingType(files, at(0)));
  assert.equal(madeBuildingType(files, at(4)), null, 'a tag of no pack');
  assert.equal(buildingTypeOf(await interiorLevel(files, at(1), ROOT, undefined, { foes: true })), BUILDING_TYPES.Tavern);
  assert.equal(await poured(at(1)), STRONGEST_POUR, 'the pack’s tavern pours');
  assert.ok((await poured(at(0))) < STRONGEST_POUR, 'the classic block beneath it is no tavern');
  // a block read past its record count is no building
  const g = madeTown(files, inn.id).exterior.exteriorData;
  assert.equal(madeBuildingType(files, `interior:m${inn.id}.${((g.width - 1) << 16) | ((g.height - 1) << 8) | 255}`), null);
});

test('made capitals: each capital types the buildings its town lists, and the Imperial City’s fabric as its page’s census (mutants: the capital, the fabric)', { skip, timeout: 600_000 }, async () => {
  assert.equal(await tamrielReady(files), true, 'the continent stands');
  for (let k = 1; k < CAPITALS.length; k++) {
    const id = capitalPlaceId(k, 0);
    const keyed = new Map();
    const listed = new Map();
    for (const key of keysOf(id)) {
      const t = madeBuildingType(files, key);
      if (t != null && NAMED.has(t)) keyed.set(t, (keyed.get(t) ?? 0) + 1);
    }
    for (const b of madeTown(files, id).exterior.buildings) if (NAMED.has(b.buildingType)) listed.set(b.buildingType, (listed.get(b.buildingType) ?? 0) + 1);
    assert.ok(listed.size > 3, CAPITALS[k].key);
    assert.deepEqual([...keyed].sort((a, b) => a[0] - b[0]), [...listed].sort((a, b) => a[0] - b[0]), CAPITALS[k].key);
  }
  const ic = CAPITALS[0];
  const D = capitalDims(ic);
  let slices = 0;
  for (let s = 0; s < D.w * D.h && slices < 4; s++) {
    const census = fabricBuildingsIn(s);
    if (!census.length) continue;
    slices++;
    const id = capitalPlaceId(0, capitalSliceOrdinal(ic, s));
    for (const b of census) assert.deepEqual(madeBuilding(files, `interior:m${id}.${b.buildingKey}`), { type: b.type, factionId: b.factionId ?? null }, `${s} ${b.buildingKey}`);
  }
  assert.equal(slices, 4, 'the Imperial City’s slices hold its fabric');
});

test('made capitals: a member healed at a capital’s temple keeps it under all; claimed in its tavern it is cut; a tavern’s pour and a Mages hall’s recharge stand (mutants: the capital)', { skip, timeout: 600_000 }, async () => {
  await tamrielReady(files);
  const temple = capitalOf(BUILDING_TYPES.Temple);
  const tavern = capitalOf(BUILDING_TYPES.Tavern);
  const mages = capitalOf(BUILDING_TYPES.GuildHall, (f) => f === GUILD_FACTION_IDS.MagesGuild);
  assert.ok(temple && tavern && mages, `${temple} ${tavern} ${mages}`);
  assert.equal(buildingFactionOf(await interiorLevel(files, mages, ROOT)), GUILD_FACTION_IDS.MagesGuild);
  assert.equal(await healed(temple), 100, 'the temple’s heal is kept');
  assert.ok((await healed(tavern)) < 100, 'a heal is the temple’s');
  assert.equal(await poured(tavern), STRONGEST_POUR, 'the pour is kept');
  assert.ok((await poured(temple)) < STRONGEST_POUR, 'a pour is the tavern’s');
  const { entity, report } = await served(mages, sorcerer());
  report(1000);
  entity.magicka = 0;
  report(1250);
  onPushEffects(entity, GUILDS.MagesGuild, {}, null, 0, { freeMagickaRecharge: true });
  report(1500);
  assert.equal(entity.magicka, 100, 'the hall’s recharge is kept');
});

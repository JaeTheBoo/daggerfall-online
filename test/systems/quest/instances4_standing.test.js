// STANDING INSTANCES: online, every dungeon but the shared castles and the undercroft is an instance. A player alone
// stands in their own room, a party in its leader's, and a member joins the room the party already stands in. These
// pin the pure laws (systems/instancePlaces.js, net/instanceRoom.js), the door over the real ChoiceWindow and digests
// (scenes/instanceDoor.js), and the server's side: a drawn layout's instance at the reach its public room has.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { QuestMachine } from '../../../src/systems/quest/machine.js';
import { Place, SITE_TYPES } from '../../../src/systems/quest/place.js';
import { loadQuestTables } from '../../../src/systems/quest/tables.js';
import { isSharedDungeon, standingOwnerAccount, sharesParty, partyRoomAt } from '../../../src/systems/instancePlaces.js';
import { createInstanceDoor, INSTANCE_TEXT } from '../../../src/scenes/instanceDoor.js';
import {
  instanceRoomOf, instanceOf, instanceWord, standingEpochOf, instancePlaceOf, dungeonBaseWhole,
  relaySupportsLayoutInstances, LAYOUT_INSTANCE_RELAY_MIN, BAY_CASTLE_MAP_IDS,
  relaySupportsHallInstances, HALL_INSTANCE_RELAY_MIN,
} from '../../../src/net/instanceRoom.js';
import { RELAY_VERSION, wdunRoomKey, seaVaultMapId } from '../../../src/net/wire.js';
import { capitalOfCastleId, UNDERCROFT_ID } from '../../../src/net/madeDungeonIds.js';
import { onlineDungeonSize } from '../../../src/world/smallerDungeons.js';
import { PRIVATEERS_HOLD_MAP_ID } from '../../../src/world/dungeon/dungeonTextures.js';
import { gsRunsLayout, gsDrawnInstanceRoom } from '../../../server/src/gsDungeons.js';
{
  const dir = new URL('../../../vendor/dfu-quests/Tables/', import.meta.url);
  const sources = {};
  for (const f of readdirSync(dir)) if (f.endsWith('.txt')) sources[f.replace('.txt', '')] = readFileSync(new URL(f, dir), 'utf8').replace(/^﻿/, '');
  loadQuestTables(sources);
}
const hex = (s, bytes) => createHash('sha256').update(s).digest('hex').slice(0, bytes * 2);
const sym = (name) => ({ name, original: `_${name}_`, clone() { return sym(name); } });

/** A running quest of the real machine whose Place `crypt` names the dungeon `mapId`. */
function questAt(m, mapId) {
  const q = m.parseQuestForLists(['Quest: __STD', 'QRC:', 'Message:  1011', ' x', '', 'QBN:', 'variable _done_'], 0, { rolls: () => 0 });
  m.startQuestImmediate(q);
  const p = new Place(q);
  p.symbol = sym('crypt');
  p.siteDetails = { siteType: SITE_TYPES.Dungeon, mapId, buildingKey: 0, regionIndex: 3, locationName: 'Ruins', magicNumberIndex: 0, selectedMarker: { targetResources: null }, questSpawnMarkers: null, questItemMarkers: null };
  q.resources.set('crypt', p);
  return q;
}

const COPPERING_ID = 52646490;   // Ruins of The Hold of Coppering (Isle of Balfiera), named without its blocks: laid as it is
const COPPERING = { name: 'Ruins of The Hold of Coppering', mapTableData: { mapId: COPPERING_ID } };
const HOLD = { name: "Privateer's Hold", mapTableData: { mapId: PRIVATEERS_HOLD_MAP_ID } };
// a dungeon of thirteen blocks at an id the online world draws medium: its world's room is re-laid, its whole room apart
const MEDIUM_ID = (() => { for (let id = COPPERING_ID; ; id++) if (id !== PRIVATEERS_HOLD_MAP_ID && onlineDungeonSize({ mapTableData: { mapId: id } }) === 'medium') return id; })();
const BLOCKS = Array.from({ length: 13 }, (_, i) => ({ blockName: `${i < 9 ? 'N' : 'B'}${String(i).padStart(7, '0')}.RDB`, x: i, z: 0, isStartingBlock: i === 0 }));
const RELAID = { name: 'Ruins of The Hold of Coppering', hasDungeon: true, mapTableData: { mapId: MEDIUM_ID }, dungeon: { blocks: BLOCKS } };

const ME = hex('instance:account:acct-alice', 8), ANN = hex('instance:account:acct-ann1', 8), CY = hex('instance:account:acct-cyd3', 8);
const STRANGER = '1111111111111111';
const standingOf = (owner) => hex(`instance:epoch:${owner}:standing`, 4);
const room = (owner, epoch = standingOf(owner)) => ({ owner, epoch });
const ann = { acct: 'acct-ann1', name: 'Ann', online: true, p: { in: 0 } };

/** The door over fake deps, at a relay that keys an instance at the world's layout and of a Cyrodiil hall unless
 *  `layoutOk` or `hallOk` says not. */
function door({ online = true, instanceOk = true, layoutOk = true, hallOk = true, wild = false, questIn = null, members = [], leader = null, overlay = true } = {}) {
  const m = new QuestMachine();
  const q = questIn ? questAt(m, questIn) : null;
  const shown = [], said = [];
  const d = createInstanceDoor({
    online: () => online, instanceOk: () => instanceOk, layoutOk: () => layoutOk, hallOk: () => hallOk, wild: () => wild,
    account: () => 'acct-alice', character: () => 'char_alice', leader: () => leader, members: () => members,
    questMachine: () => m, openOverlay: (win, onClosed) => { if (!overlay) return false; shown.push({ win, onClosed }); return true; }, say: (l) => said.push(l),
  });
  return { d, q, shown, said };
}
/** Let the door's own awaits (the digests) run until `cond`. */
const until = async (cond, ms = 5000) => { const end = Date.now() + ms; while (!cond() && Date.now() < end) await new Promise((r) => setTimeout(r, 2)); };

test('STANDING the shared places: the crown castles (the Bay\'s three and every capital\'s) and the undercroft are one room for everyone; every other dungeon, the Hold among them, is not', () => {
  for (const id of BAY_CASTLE_MAP_IDS) assert.equal(isSharedDungeon(id), true, `Bay castle ${id}`);
  const firstCastle = 833 * 0x100000 + 0x80000;
  assert.equal(capitalOfCastleId(firstCastle), 0, 'the capitals\' castle lane');
  for (let k = 0; k < 7; k++) assert.equal(isSharedDungeon(firstCastle + k), true, `capital castle ${k}`);
  assert.equal(isSharedDungeon(firstCastle + 7), false, 'no eighth castle');
  assert.equal(isSharedDungeon(UNDERCROFT_ID), true, 'the undercroft');
  for (const id of [PRIVATEERS_HOLD_MAP_ID, COPPERING_ID, MEDIUM_ID, 0, -1, NaN, null, '6634853']) assert.equal(isSharedDungeon(id), false, String(id));
  assert.equal(isSharedDungeon(-BAY_CASTLE_MAP_IDS[0] >>> 0), false, 'read unsigned, never a castle by sign');
});

test('STANDING the room\'s owner: me alone, the party\'s leader while another account shares my party', () => {
  assert.equal(standingOwnerAccount({ me: 'a', leader: null, members: [] }), 'a');
  assert.equal(standingOwnerAccount({ me: 'a', leader: 'b', members: [{ acct: 'b' }] }), 'b');
  assert.equal(standingOwnerAccount({ me: 'a', leader: 'a', members: [{ acct: 'b' }] }), 'a', 'the leader keys their own');
  assert.equal(standingOwnerAccount({ me: 'a', leader: 'b', members: [] }), 'a', 'a leader with no member is no party');
  assert.equal(standingOwnerAccount({ me: 'a', leader: 'b', members: [{ acct: 'a' }] }), 'a', 'a list of me alone is no party');
  assert.equal(standingOwnerAccount({ me: 'a', leader: null, members: [{ acct: 'b' }] }), 'a', 'no leader known: mine');
  assert.equal(standingOwnerAccount({ me: null, leader: null, members: null }), null);
  assert.deepEqual([sharesParty({ me: 'a', members: [{ acct: 'b' }] }), sharesParty({ me: 'a', members: [{ acct: 'a' }, { name: 'x' }] })], [true, false]);
});

test('STANDING one epoch an owner: eight hex of SHA-256, salted apart from the Hold\'s and a quest\'s; the place and layout are the key\'s', async () => {
  assert.equal(await standingEpochOf(ME), standingOf(ME));
  assert.notEqual(await standingEpochOf(ME), await standingEpochOf(ANN));
  for (const bad of ['ABCDEF0123456789', 'x', null, 7]) assert.equal(await standingEpochOf(bad), null, String(bad));
  const at = (base) => instanceRoomOf(base, room(ME));
  assert.equal(new Set([at('dungeon:m52646490'), at('dungeon:m52646490.m'), at('dungeon:m187853213')]).size, 3, 'one owner: a room a place and layout');
});

test('STANDING a room\'s place and layout: the tags stripped to the dungeon whole; a building its own place; whole means no tag', () => {
  assert.equal(instancePlaceOf('dungeon:m52646490'), 'dungeon:m52646490');
  assert.equal(instancePlaceOf('dungeon:m52646490.m'), 'dungeon:m52646490');
  assert.equal(instancePlaceOf('dungeon:m52646490.s.c2'), 'dungeon:m52646490');
  assert.equal(instancePlaceOf('dungeon:m52646490.c2'), 'dungeon:m52646490');
  assert.equal(instancePlaceOf('interior:m206728581.131590'), 'interior:m206728581.131590');
  for (const bad of ['dungeon:m52646490.x', 'dungeon:m0', 'world:6,9', null, 7]) assert.equal(instancePlaceOf(bad), null, String(bad));
  assert.deepEqual(['dungeon:m5', 'dungeon:m5.m', 'dungeon:m5.s.c2', 'dungeon:m5.c1', 'interior:m5.1', null].map(dungeonBaseWhole), [true, false, false, false, false, false]);
});

test('STANDING offered only where the relay keys an instance at the world\'s layout - world369 and later', () => {
  assert.equal(LAYOUT_INSTANCE_RELAY_MIN, 369);
  assert.deepEqual(['world368', 'world369', 'world1000', 'world369x', undefined, 369].map(relaySupportsLayoutInstances), [false, true, true, false, false, false]);
  assert.ok(relaySupportsLayoutInstances(RELAY_VERSION), 'this relay is one');
});

test('STANDING the party\'s room: the leader\'s first, then the others\' in seat order, then the room I last stood in; only at this place, only an owner of the party, only a member online; a layout asked for is kept to', () => {
  const place = 'dungeon:m52646490';
  const owners = { 'acct-ann1': ANN, 'acct-cyd3': CY, 'acct-dee4': hex('instance:account:acct-dee4', 8) };
  const ownerOf = (a) => owners[a] ?? null;
  const at = (base, r) => instanceRoomOf(base, r);
  const cy = { acct: 'acct-cyd3', name: 'Cy', online: true, p: { in: 1, ins: at(place, room(CY, '01234567')) } };
  const annIn = { ...ann, p: { in: 1, ins: at(`${place}.m`, room(ANN)) } };
  const base = { members: [cy, annIn], place, ownerOf, mine: ME };
  assert.deepEqual(partyRoomAt({ ...base, leader: 'acct-ann1' }), { ...room(ANN), base: `${place}.m`, whole: false }, 'the leader first, wherever it is listed');
  assert.deepEqual(partyRoomAt({ ...base, leader: 'acct-zed9' }), { ...room(CY, '01234567'), base: place, whole: true }, 'then seat order');
  assert.deepEqual(partyRoomAt({ ...base, leader: 'acct-ann1', whole: true }), { ...room(CY, '01234567'), base: place, whole: true }, 'a layout asked for');
  assert.equal(partyRoomAt({ ...base, members: [cy], whole: false }), null);
  const stranger = { acct: 'acct-dee4', name: 'Dee', online: true, p: { in: 1, ins: at(place, room(STRANGER)) } };
  assert.equal(partyRoomAt({ ...base, members: [stranger] }), null, 'a room no member of the party owns: the relay would refuse it');
  const mineRoom = { acct: 'acct-dee4', name: 'Dee', online: true, p: { in: 1, ins: at(place, room(ME)) } };
  assert.deepEqual(partyRoomAt({ ...base, members: [mineRoom] }), { ...room(ME), base: place, whole: true }, 'a member in my own room');
  assert.equal(partyRoomAt({ ...base, members: [{ ...cy, online: false }] }), null, 'a member offline stands nowhere');
  assert.equal(partyRoomAt({ ...base, members: [{ ...cy, p: { in: 1, ins: at('dungeon:m12345', room(CY)) } }] }), null, 'another place');
  const stood = instanceOf(at(`${place}.m`, room(CY)));
  assert.deepEqual(partyRoomAt({ ...base, members: [{ ...cy, p: { in: 0 } }], stood }), { ...room(CY), base: `${place}.m`, whole: false }, 'the room I last stood in, no pose naming it');
  assert.equal(partyRoomAt({ ...base, members: [], stood }), null, 'its owner gone from the party');
  assert.equal(partyRoomAt({ ...base, place: null }), null);
});

test('STANDING every way in, never asked: alone my own room at the world\'s layout, the dungeon whole where my quest needs it; the quest mints no room of its own', async () => {
  const solo = door();
  const site = solo.d.dungeonSite(COPPERING);
  assert.equal(site.shared, false);
  assert.deepEqual(await solo.d.entryFor(site), { instance: room(ME), whole: false });
  assert.deepEqual(await solo.d.choose(site), { instance: room(ME), whole: false });
  assert.equal(solo.shown.length, 0, 'no popup');
  const quest = door({ questIn: COPPERING_ID });
  assert.deepEqual(await quest.d.entryFor(quest.d.dungeonSite(COPPERING)), { instance: room(ME), whole: true });
  assert.deepEqual(await quest.d.choose(quest.d.dungeonSite(COPPERING)), { instance: room(ME), whole: true });
  assert.equal(quest.q.instanceEpoch, null, 'the quest\'s own epoch is the old rule\'s');
});

test('STANDING in a party: the leader\'s room, entered first by whoever comes; the room the party already stands in before it; never a stranger\'s', async () => {
  const site = (d) => d.dungeonSite(COPPERING);
  const led = door({ members: [ann], leader: 'acct-ann1' });
  assert.deepEqual(await led.d.entryFor(site(led.d)), { instance: room(ANN), whole: false }, 'the leader\'s, though the leader is not inside');
  const leading = door({ members: [ann], leader: 'acct-alice' });
  assert.deepEqual(await leading.d.entryFor(site(leading.d)), { instance: room(ME), whole: false }, 'I lead: mine');
  const base = 'dungeon:m52646490';
  const inOld = { ...ann, p: { in: 1, ins: instanceRoomOf(base, room(ANN, '89abcdef')) } };
  const joined = door({ members: [inOld], leader: 'acct-ann1' });
  assert.deepEqual(await joined.d.choose(site(joined.d)), { instance: room(ANN, '89abcdef'), whole: true }, 'the room the party stands in');
  assert.equal(joined.shown.length, 0);
  const cy = { acct: 'acct-cyd3', name: 'Cy', online: true, p: { in: 1, ins: instanceRoomOf(base, room(CY)) } };
  const both = door({ members: [cy, { ...ann, p: { in: 1, ins: instanceRoomOf(base, room(ANN)) } }], leader: 'acct-ann1' });
  assert.deepEqual((await both.d.entryFor(site(both.d))).instance, room(ANN), 'parted: the leader\'s room wins');
  const dee = { acct: 'acct-dee4', name: 'Dee', online: true, p: { in: 1, ins: instanceRoomOf(base, room(STRANGER)) } };
  const strange = door({ members: [dee, ann], leader: 'acct-ann1' });
  assert.deepEqual((await strange.d.entryFor(site(strange.d))).instance, room(ANN), 'a room none of us owns is passed by');
});

test('STANDING what was recorded: a staff landing where it landed; my own room kept; a partner\'s while the partner is in my party; else my standing room, laid as it was', async () => {
  const site = (d) => d.dungeonSite(COPPERING);
  const solo = door();
  assert.deepEqual(await solo.d.entryFor(site(solo.d), { ins: instanceWord(room(ME)), whole: false }), { instance: room(ME), whole: false });
  assert.deepEqual(await solo.d.entryFor(site(solo.d), { ins: null, whole: true }), { instance: room(ME), whole: true }, 'a public room\'s record: my room, whole as it was');
  assert.deepEqual(await solo.d.entryFor(site(solo.d), { ins: instanceWord(room(STRANGER)), whole: false }), { instance: room(ME), whole: false }, 'a room I may not stand in');
  assert.deepEqual(await solo.d.entryFor(site(solo.d), { ins: instanceWord(room(ANN, '89abcdef')), whole: true }), { instance: room(ME), whole: true }, 'a former partner\'s');
  assert.deepEqual(await solo.d.entryFor(site(solo.d), { ins: instanceWord(room(STRANGER)), whole: false, staff: true }), { instance: room(STRANGER), whole: false }, 'a staff landing');
  const party = door({ members: [ann], leader: 'acct-ann1' });
  assert.deepEqual(await party.d.entryFor(site(party.d), { ins: instanceWord(room(ANN, '89abcdef')), whole: true }), { instance: room(ANN, '89abcdef'), whole: true }, 'a partner\'s while in my party');
  assert.deepEqual(await party.d.entryFor(site(party.d), { ins: instanceWord(room(ME)), whole: false }), { instance: room(ME), whole: false }, 'my own room, saved before the party: where the save was taken');
});

test('STANDING the Hold: alone my character\'s own room, so a new character starts fresh; in a party the leader\'s; the new game\'s start takes the same rule', async () => {
  const holdRoom = room(ME, hex('instance:epoch:char_alice:hold', 4));
  const solo = door();
  const site = solo.d.dungeonSite(HOLD);
  assert.deepEqual(await solo.d.startEntry(site), { instance: holdRoom, whole: false });
  assert.deepEqual(await solo.d.entryFor(site), { instance: holdRoom, whole: false });
  assert.deepEqual(await solo.d.choose(site), { instance: holdRoom, whole: false });
  assert.equal(solo.shown.length, 0, 'no popup at the Hold');
  assert.deepEqual(await solo.d.entryFor(site, { ins: instanceWord(holdRoom), whole: false }), { instance: holdRoom, whole: false }, 'a save in it comes back to it');
  const party = door({ members: [ann], leader: 'acct-ann1' });
  assert.deepEqual(await party.d.startEntry(party.d.dungeonSite(HOLD)), { instance: room(ANN), whole: false });
  for (const old of [door({ layoutOk: false }), door({ online: false })]) assert.equal(await old.d.startEntry(old.d.dungeonSite(HOLD)), null, 'the Hold\'s public room');
});

test('STANDING the old rule stands at the shared castles and the undercroft, at an older relay, offline and in the wild', async () => {
  for (const id of [BAY_CASTLE_MAP_IDS[0], 833 * 0x100000 + 0x80000, UNDERCROFT_ID]) {
    const at = door({ members: [ann], leader: 'acct-ann1' });
    const site = at.d.dungeonSite({ name: 'Castle', mapTableData: { mapId: id } });
    assert.equal(site.shared, true, String(id));
    assert.deepEqual(await at.d.entryFor(site), { instance: null, whole: false }, `${id}: the public room`);
    assert.deepEqual(await at.d.choose(site), { instance: null, whole: false });
    assert.equal(await at.d.startEntry(site), null);
  }
  for (const old of [door({ layoutOk: false }), door({ online: false }), door({ wild: true })]) {
    assert.deepEqual(await old.d.entryFor(old.d.dungeonSite(COPPERING)), { instance: null, whole: false });
  }
  const oldQuest = door({ layoutOk: false, questIn: COPPERING_ID });
  const oldEntry = await oldQuest.d.entryFor(oldQuest.d.dungeonSite(COPPERING));
  assert.deepEqual([oldEntry.instance.owner, oldEntry.instance.epoch], [ME, oldQuest.q.instanceEpoch], 'an older relay: the quest\'s own room');
});

test('STANDING the one popup: my quest needs the dungeon whole and my party stands only in its smaller layout - join them, or open the full dungeon under the same owner, or leave', async () => {
  const smaller = { ...ann, p: { in: 1, ins: instanceRoomOf(`dungeon:m${MEDIUM_ID}.m`, room(ANN)) } };
  const ask = () => {
    const t = door({ questIn: MEDIUM_ID, members: [smaller], leader: 'acct-ann1' });
    const site = t.d.dungeonSite(RELAID);
    assert.equal(site.relaid, true);
    return { ...t, pending: t.d.choose(site) };
  };
  const one = ask();
  await until(() => one.shown.length === 1);
  const { win } = one.shown[0];
  assert.deepEqual(win.lines, [RELAID.name, INSTANCE_TEXT.splitLine()]);
  assert.deepEqual(win.options.map((o) => [o.code, o.label]), [['Digit1', `1 - ${INSTANCE_TEXT.party()}`], ['Digit2', `2 - ${INSTANCE_TEXT.questFull()}`], ['Escape', `Esc - ${INSTANCE_TEXT.leave()}`]]);
  win.input('Digit1');
  assert.deepEqual(await one.pending, { instance: room(ANN), whole: false }, 'the party\'s room');
  const two = ask();
  await until(() => two.shown.length === 1);
  two.shown[0].win.input('Digit2');
  assert.deepEqual(await two.pending, { instance: room(ANN), whole: true }, 'the full dungeon, the leader\'s, so the party can follow');
  const three = ask();
  await until(() => three.shown.length === 1);
  three.shown[0].win.input('Escape');
  assert.equal(await three.pending, null, 'Leave');
  // every other way in never asks: the quest's layout, the party's whole room if it stands in one
  const quiet = door({ questIn: MEDIUM_ID, members: [smaller], leader: 'acct-ann1' });
  assert.deepEqual(await quiet.d.entryFor(quiet.d.dungeonSite(RELAID)), { instance: room(ANN), whole: true });
  const whole = { ...ann, p: { in: 1, ins: instanceRoomOf(`dungeon:m${MEDIUM_ID}`, room(ANN, '89abcdef')) } };
  const together = door({ questIn: MEDIUM_ID, members: [whole], leader: 'acct-ann1' });
  assert.deepEqual(await together.d.choose(together.d.dungeonSite(RELAID)), { instance: room(ANN, '89abcdef'), whole: true }, 'the party already in the full dungeon');
  assert.equal(together.shown.length, 0);
  const noQuest = door({ members: [smaller], leader: 'acct-ann1' });
  assert.deepEqual(await noQuest.d.choose(noQuest.d.dungeonSite(RELAID)), { instance: room(ANN), whole: false }, 'no quest: with the party');
  assert.equal(noQuest.shown.length, 0);
  const shut = door({ questIn: MEDIUM_ID, members: [smaller], leader: 'acct-ann1', overlay: false });
  assert.equal(await shut.d.choose(shut.d.dungeonSite(RELAID)), null, 'no window went up: nothing entered');
});

test('STANDING a dungeon the world never re-lays has one layout: a record of its world\'s room still finds the party in its whole one', async () => {
  const inWhole = { ...ann, p: { in: 1, ins: instanceRoomOf('dungeon:m52646490', room(ANN, '89abcdef')) } };
  const t = door({ members: [inWhole], leader: 'acct-ann1' });
  assert.deepEqual(await t.d.entryFor(t.d.dungeonSite(COPPERING), { ins: null, whole: false }), { instance: room(ANN, '89abcdef'), whole: true });
});

test('STANDING the quest\'s line in a smaller room names the full dungeon, once a build', () => {
  const t = door({ questIn: MEDIUM_ID });
  assert.equal(t.d.questElsewhere(RELAID), true);
  assert.equal(t.d.questElsewhere(RELAID), false, 'once a build');
  assert.deepEqual(t.said, [INSTANCE_TEXT.questInFull()]);
  const old = door({ questIn: MEDIUM_ID, layoutOk: false });
  old.d.questElsewhere(RELAID);
  assert.deepEqual(old.said, [INSTANCE_TEXT.questHere()], 'the old rule\'s line at an older relay');
});

test('STANDING the hosts, by source: the door hears the relay\'s word for the world\'s layout and the party\'s leader; the welcome sets that word; the new game\'s start asks the door', () => {
  const read = (f) => readFileSync(new URL(`../../../${f}`, import.meta.url), 'utf8');
  const world = read('src/scenes/world.js');
  const wiring = world.slice(world.indexOf('createInstanceDoor({'), world.indexOf('createInstanceDoor({') + 1500);
  assert.match(wiring, /layoutOk: \(\) => !!\(online\?\.layoutInstanceOk \|\| chatLinks\?\.get\('world'\)\?\.layoutInstanceOk\)/);
  assert.match(wiring, /leader: \(\) => social\?\.party\?\.leader \?\? null/);
  assert.match(wiring, /members: \(\) => social\?\.others\(\) \?\? \[\]/, 'the OTHER members, as the laws read them');
  assert.match(read('src/net/online.js'), /if \(primary\) this\.layoutInstanceOk = relaySupportsLayoutInstances\(relayV\);/);
  assert.match(read('src/scenes/worldModes.js'), /holdOpen && recorded === undefined \? await host\.instanceDoor\?\.startEntry\?\.\(/);
});

// one of Cyrodiil's elite halls as the tiers' host stands it: a clone on the halls' own lane of map ids, past the Bay
const HALL = { name: 'Elite Ruins of The Hold of Coppering (210,99)', mapTableData: { mapId: Number(wdunRoomKey('210,99').slice('dungeon:m'.length)) } };
const SEA_VAULT = { name: 'Vault of the Deep', mapTableData: { mapId: seaVaultMapId(723, 240) } };

test('STANDING Cyrodiil\'s elite halls: my own room alone and the leader\'s in a party, as at every dungeon, where the relay admits a hall\'s instance (world383 and later); at an older relay the shared hall; a sea vault never (mutants: the hall shut at every relay; open at an older one; the relay\'s word never heard)', async () => {
  assert.equal(HALL_INSTANCE_RELAY_MIN, 383);
  assert.deepEqual(['world382', 'world383', 'world1000', 'world383x', undefined, 383].map(relaySupportsHallInstances), [false, true, true, false, false, false]);
  assert.ok(relaySupportsHallInstances(RELAY_VERSION), 'this relay is one');
  const solo = door();
  const site = solo.d.dungeonSite(HALL);
  assert.equal(site.shared, false, 'no hall is a shared place');
  assert.deepEqual(await solo.d.choose(site), { instance: room(ME), whole: false }, 'alone: my own hall');
  assert.equal(solo.shown.length, 0, 'no popup');
  assert.deepEqual(await solo.d.entryFor(site, { ins: instanceWord(room(ME)), whole: false }), { instance: room(ME), whole: false }, 'a save inside comes back to it');
  const led = door({ members: [ann], leader: 'acct-ann1' });
  assert.deepEqual(await led.d.choose(led.d.dungeonSite(HALL)), { instance: room(ANN), whole: false }, 'in a party: the leader\'s');
  const old = door({ hallOk: false });
  assert.deepEqual(await old.d.choose(old.d.dungeonSite(HALL)), { instance: null, whole: false }, 'an older relay refuses a hall\'s instance: the shared hall');
  assert.deepEqual(await old.d.choose(old.d.dungeonSite(COPPERING)), { instance: room(ME), whole: false }, 'every other dungeon is still mine');
  const sea = door();
  assert.equal((await sea.d.choose(sea.d.dungeonSite(SEA_VAULT))).instance, null, 'the open sea\'s vault keeps none');
  const read = (f) => readFileSync(new URL(`../../../${f}`, import.meta.url), 'utf8');
  const world = read('src/scenes/world.js');
  const wiring = world.slice(world.indexOf('createInstanceDoor({'), world.indexOf('createInstanceDoor({') + 1500);
  assert.match(wiring, /hallOk: \(\) => !!\(online\?\.hallInstanceOk \|\| chatLinks\?\.get\('world'\)\?\.hallInstanceOk\)/);
  assert.match(read('src/net/online.js'), /if \(primary\) this\.hallInstanceOk = relaySupportsHallInstances\(relayV\);/);
});

test('STANDING the game server runs a drawn layout\'s instance at the reach its public room has; a whole one where the reach holds dungeons', () => {
  const on = { GAME_SERVER_FOES: 'wss://gs.example' };
  const inst = (base) => instanceRoomOf(base, room(ME));
  const drawn = inst(`dungeon:m${MEDIUM_ID}.m`);
  assert.deepEqual([gsDrawnInstanceRoom(drawn), gsRunsLayout(on, drawn), gsRunsLayout({ ...on, GS_REACH: 'bay' }, drawn)], [true, true, true]);
  assert.equal(gsRunsLayout({}, drawn), false, 'no game server');
  const wrongSize = inst(`dungeon:m${MEDIUM_ID}.s`);
  assert.deepEqual([gsDrawnInstanceRoom(wrongSize), gsRunsLayout({ ...on, GS_REACH: 'all' }, wrongSize)], [false, false], 'a layout the world does not draw');
  const whole = inst(`dungeon:m${MEDIUM_ID}`);
  assert.deepEqual([gsDrawnInstanceRoom(whole), gsRunsLayout(on, whole), gsRunsLayout({ ...on, GS_REACH: 'dungeons' }, whole)], [false, false, true]);
  for (const bad of ['', null, `dungeon:m${MEDIUM_ID}.m`, `interior:m9.2.i${ME}.${standingOf(ME)}`]) assert.equal(gsDrawnInstanceRoom(bad), false, String(bad));
});

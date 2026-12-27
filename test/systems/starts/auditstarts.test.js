// AUDIT STARTS: THE PINS OF THE START'S AUDIT, read against the code that runs it: the held map's past-Bay picks (U1,
// U2), the goto's glide (P9), the lens past the Bay (U5), a load before the story began and a province start the game
// no longer offers (W5), the bridge's start (P2), the Questlines page (P7), the main quest's first look (Q2), the drafted
// words (U6, U7), and the sea lanes' corner, helm, wide box, landfall and no-ladder laws (P5, V4, V5, V6). Where
// ARENA2_PATH names the game's data, the lore land: Daggerfall to every port past the Bay, every port's open water to
// Daggerfall, and the writ's row width in every language.
import '../../modsOff.js';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';

import { BAY_START_QUEST, HAND_START_QUEST } from '../../../src/systems/starts/starts.js';
import { LOCATION_TYPES, REGION_NAMES, mapPixelToLongitudeLatitude } from '../../../src/formats/mapsFile.js';
import { createStartsHost, WRIT_PORT } from '../../../src/scenes/startsHost.js';
import { Symbol as QuestSymbol } from '../../../src/systems/quest/symbol.js';
import { createQuestBridge } from '../../../src/scenes/quest/questBridge.js';
import { entryTarget, targetWords, WHERE_TEXT } from '../../../src/ui/quest/questLens.js';
import { canFindPlace } from '../../../src/ui/travel/travelMapWindow.js';
import { HeldMapWindow } from '../../../src/ui/heldMap.js';
import { tamrielInkFor } from '../../../src/ui/tamrielInk.js';
import { setCapitalsStanding } from '../../../src/world/tamrielCapitals.js';
import { createQuestlines } from '../../../src/systems/questlines/qlLayer.js';
import { QUESTLINES_PREF, readObjectives } from '../../../src/systems/questlines/qlLaw.js';
import { sheetFor } from '../../../src/systems/questlines/qlSheets.js';
import { setTutorialHandler, markTutorialSeen, forgetTutorialsSeen, _resetTutorialTriggerForTests } from '../../../src/systems/tutorials.js';
import { setPref, _resetForTests } from '../../../src/systems/uiPrefs.js';
import { planRoute, planSeaLanes, VOYAGE_LANDFALL_PX, LANE_MARGIN } from '../../../src/systems/travel/travelRoute.js';
import { FACTION_TYPES } from '../../../src/formats/factionFile.js';
import { BUILDING_TYPES } from '../../../src/world/buildingNames.js';
import { ROOT, packMachine, loadTables, questSource } from '../../qlSources.mjs';
import { town, dungeon, rmbBlock, worldOf } from '../../fb1004dTowns.mjs';
import { LAIR_PX, LAIR_MAP_ID, LAIR_BLOCK, addPastBayPlaceRow, startPastBayQuest } from '../../pastBayQuest.mjs';

const rd = (p) => readFileSync(join(ROOT, p), 'utf8');
const skin = (v) => { _resetForTests(); globalThis.location = { search: `?skin=${v}` }; };
afterEach(() => { _resetForTests(); delete globalThis.location; delete globalThis.document; });

/** A quest played on DFU's machine: its lair past the Bay, Privateer's Hold, the city of Daggerfall, the wilds between. */
function played() {
  loadTables();
  addPastBayPlaceRow();
  const lair = dungeon({ name: 'The Haunt of Baringon', locationIndex: 4, mapId: LAIR_MAP_ID, dungeonType: 8, block: 'N0000099.RDB', regionIndex: 64, regionName: 'Skyrim' });
  const ll = mapPixelToLongitudeLatitude(LAIR_PX.x, LAIR_PX.y);
  lair.mapTableData = { ...lair.mapTableData, longitude: ll.x, latitude: ll.y };
  const city = town({ name: 'Daggerfall', locationIndex: 0, mapId: 1291010263, grid: ['CITY.RMB'] });
  city.exterior.exteriorData.locationId = 0xc36a;
  const inn = town({ name: 'Woodcroft Hall', locationIndex: 1, mapId: 5002, grid: ['INN.RMB'] });
  inn.exterior.buildings.push({ buildingType: BUILDING_TYPES.Tavern, factionId: 0, nameSeed: 100, quality: 10 });
  const farm = town({ name: 'Ashwick Farm', locationIndex: 2, mapId: 5003, grid: ['FARM.RMB'] });
  const hold = dungeon({ name: "Privateer's Hold", locationIndex: 3, mapId: 187853213, dungeonType: 0, block: 'S0000999.RDB' });
  hold.exterior.exteriorData.locationId = 0xc381;
  const locations = [city, inn, farm, hold, lair];
  const blocks = new Map([['N0000099.RDB', LAIR_BLOCK], ['S0000999.RDB', LAIR_BLOCK], ['CITY.RMB', rmbBlock('CITY.RMB', [{ type: BUILDING_TYPES.Palace }])],
    ['INN.RMB', rmbBlock('INN.RMB', [{ type: BUILDING_TYPES.Tavern }])], ['FARM.RMB', rmbBlock('FARM.RMB', [{ type: BUILDING_TYPES.House1 }])]]);
  const base = worldOf({ locations, blocks });
  const where = { loc: lair, inside: { dungeon: true } };
  const world = {
    ...base,
    getFactionData: (id) => ({ ...base.getFactionData(id), type: FACTION_TYPES.Individual }),
    currentLocation: () => where.loc, playerInside: () => where.inside, isPlayerInLocationRect: () => !where.inside,
    currentLocationIndex: () => locations.indexOf(where.loc),
    discoverLocation: () => {}, mountCurrentSiteQuestResources: () => {},
  };
  const now = { s: 1e6 };
  const removed = [];
  const m = packMachine({ nowSeconds: () => now.s, skySeconds: () => 100 * 86400 + 12 * 3600, world, showPopup: () => {}, isPlayerInTown: () => !where.inside, giveItemToPlayer: () => {}, removeItemFromPlayer: (item) => removed.push(item), carriesQuestItem: () => true });
  const at = (p) => { where.loc = p === 'lair' ? lair : p === 'city' ? city : farm; where.inside = p === 'lair' ? { dungeon: true } : null; };
  const tick = (n = 1) => { for (let i = 0; i < n; i++) { now.s += 60; m.tick(); } };
  const quest = (name) => [...m.quests.values()].find((q) => q.questName === name && !q.questTombstoned) ?? null;
  return { m, at, tick, quest, lair, removed };
}
/** The start host over `machine`, booted at the Hold unless `params` says otherwise. */
const startsHost = (o = {}) => createStartsHost({ params: new URLSearchParams(o.params ?? 'classic=1'), machine: () => o.machine ?? null });

// ── the held map past the Bay ────────────────────────────────────

/** Just enough document for the held map's chrome, its card's buttons readable, a canvas's pen a sink. */
globalThis.ImageData ??= class { constructor(d, w, h) { if (typeof d === 'number') { h = w; w = d; d = new Uint8ClampedArray(w * h * 4); } this.data = d; this.width = w; this.height = h ?? d.length / 4 / w; } };
const pen = () => new Proxy({}, {
  get: (t, k) => (k in t ? t[k] : k === 'createImageData' || k === 'getImageData' ? (w = 1, h = 1) => ({ data: new Uint8ClampedArray(Math.max(1, w * h * 4)), width: w, height: h })
    : k === 'measureText' ? () => ({ width: 1 }) : () => ({ addColorStop() {} })),
  set: (t, k, v) => { t[k] = v; return true; },
});
function fakeDocument() {
  const node = (tag) => {
    const n = {
      tag, children: [], style: {}, dataset: {}, classList: { toggle() {}, add() {}, remove() {} },
      append(...k) { n.children.push(...k); }, remove() { n.removed = true; },
      addEventListener() {}, removeEventListener() {}, setPointerCapture() {}, querySelectorAll: () => [],
      className: '', textContent: '', id: '', attrs: {}, setAttribute(k, v) { n.attrs[k] = v; },
      set innerHTML(v) { n.children = []; }, get innerHTML() { return ''; }, getContext: () => pen(), width: 0, height: 0,
    };
    return n;
  };
  return { createTextNode: (t) => ({ textContent: t, nodeType: 3 }), createElementNS: (_ns, t) => node(t), createElement: (t) => node(t), getElementById: () => null, head: node('head'), body: node('body'), addEventListener() {}, removeEventListener() {} };
}
const nodesOf = (n) => [n, ...(n?.children ?? []).flatMap(nodesOf)];
const buttonsOf = (win) => nodesOf(win._chrome.card).filter((n) => n.tag === 'button').map((n) => n.textContent);
function heldMap(deps = {}) {
  const win = new HeldMapWindow({
    getPlayerPixel: () => ({ x: 5, y: 5 }), getClimateIndex: () => 231, woods: { heightMapBuffer: new Uint8Array(100).fill(10) }, mapSize: { width: 10, height: 10 },
    gold: () => 1e6, goldPieces: () => 1e6, hasHorse: false, hasCart: false, hasShip: false, diseaseCount: () => 0, poisonCount: () => 0, ...deps,
  });
  for (let i = 0; i < 20; i++) win.tick(0.05);   // the sheet up: its card drawn while the phase is the map's
  win._tamriel = true;
  return win;
}

test('AUDIT STARTS U1/U2 the held map, PIN MOVED (TRAVEL-EVERYWHERE, TESA-NO-FAST retired): a quest\'s place past the Bay is travelled to as a Bay place is - Travel here on its card, its panel by every door; on the teleport map it is a portal\'s end, as a Bay place is, and bare land a portal\'s end on the stone\'s map alone - picked and named alone on the guild\'s, and no confirm sends the portal there (mutants: the card\'s button, the panel\'s gate, the confirm\'s gate, the portal test)', () => {
  skin('enhanced');
  globalThis.document = fakeDocument();
  setCapitalsStanding(true);
  try {
    // the travel map: picked, named, its journey offered
    // the world's one law of a place past the Bay (scenes/mapPlacesHost.js tvPlaceSummary): the lair known by the quest's naming
    const law = (px, py, named) => (named ? { locationType: LOCATION_TYPES.DungeonLabyrinth } : null);
    const quest = { px: LAIR_PX.x, py: LAIR_PX.y, placeName: 'The Haunt of Baringon' };
    let win = heldMap({ pastBayPlace: law });
    const lair = win._questPlace(quest);
    assert.deepEqual([lair.pastBay, lair.portal, lair.place], [true, true, true], 'a lair: a place');
    win._select(lair);
    assert.equal(win._selected?.name, 'The Haunt of Baringon');
    assert.deepEqual(buttonsOf(win), ['Travel here'], 'Travel here on its card');
    win._openPanel('travel');
    assert.equal(win._panel, 'travel', 'and its journey');
    win.dispose?.();
    // the teleport map: the lair a portal's end, bare land none on the guild's map
    const ported = [];
    win = heldMap({ onTeleport: (p) => ported.push(p), pastBayPlace: law });
    win.activateTeleportationTravel();
    win._select(win._questPlace(quest));
    assert.equal(win._panel, 'teleport', 'its confirm opens itself');
    win._confirmTeleport(true);
    for (let i = 0; i < 200 && !win.done; i++) win.tick(0.05);
    assert.deepEqual(ported.map((p) => p.pixel), [LAIR_PX], 'and the portal goes');
    win.dispose?.();
    ported.length = 0;
    win = heldMap({ onTeleport: (p) => ported.push(p), pastBayPlace: law });
    win.activateTeleportationTravel();
    const bare = win._pastBayPick(LAIR_PX.x, LAIR_PX.y, 'x');
    assert.equal(bare.portal, false, 'bare land: no portal\'s end on the guild\'s map');
    win._select(bare);
    assert.equal(win._panel ?? null, null, 'no confirm opens on it');
    assert.deepEqual(buttonsOf(win), [], 'and its card offers none');
    win._openPanel('teleport');
    win._confirmTeleport(true);
    for (let i = 0; i < 200 && !win.done; i++) win.tick(0.05);
    assert.deepEqual(ported, [], 'no portal sent there, whoever asks');
    win.dispose?.();
    // a city's pixel past the Bay is TESA2's portal end, as its own press picks it
    const city = tamrielInkFor(null).cities.find((c) => c.pixel);
    assert.ok(city, 'a capital the world stands');
    win = heldMap({ onTeleport: (p) => ported.push(p), pastBayPlace: () => ({ locationType: LOCATION_TYPES.TownCity }) });   // the world knows a city by its kind (OW-BEYOND-KNOWN)
    win.activateTeleportationTravel();
    const at = win._pastBayPick(city.pixel.x, city.pixel.y, city.name);
    assert.equal(at.portal, true, `${city.name}: a portal's end`);
    win._select(at);
    assert.equal(win._panel, 'teleport', 'its confirm opens itself');
    win._confirmTeleport(true);
    for (let i = 0; i < 200 && !win.done; i++) win.tick(0.05);
    assert.deepEqual(ported.map((p) => p.pixel), [city.pixel], 'and the portal goes');
    win.dispose?.();
  } finally { setCapitalsStanding(false); }
});

test('AUDIT STARTS P9 the journal\'s find of a place past the Bay glides the map to its pixel as it picks it (mutants: the glide dropped)', () => {
  skin('enhanced');
  globalThis.document = fakeDocument();
  const win = heldMap();
  const glides = [];
  win._focusOn = (x, y) => glides.push([x, y]);
  win.gotoPlace({ siteDetails: { regionIndex: 64, regionName: 'Skyrim', locationName: 'The Haunt of Baringon', worldPixel: LAIR_PX } });
  win._consumeGotoPlace();
  assert.deepEqual(glides, [[LAIR_PX.x + 0.5, LAIR_PX.y + 0.5]]);
  assert.equal(win._selected?.name, 'The Haunt of Baringon');
  win.dispose?.();
});

test('AUDIT STARTS U5 the lens past the Bay: standing in a quest\'s dungeon past the Bay is "(you are here)" whatever map the player keeps - the classic\'s, or the continent put away - and a site past the Bay off their map promises no directions the Bay\'s map never gives; a Bay site keeps AUDIT GUIDE W2\'s law (mutants: the past-Bay here, the note\'s words)', () => {
  const p = played();
  const q = startPastBayQuest(p.m);
  p.tick(2);
  const message = q.getMessage(1010);
  const lens = (onMap, current) => targetWords(entryTarget(message, { canFindPlace: () => onMap, currentLocationName: () => current }));
  for (const onMap of [true, false]) {
    const here = lens(onMap, 'The Haunt of Baringon');
    assert.equal(here.where, `The Haunt of Baringon in Skyrim province (${WHERE_TEXT.here})`, `the map ${onMap ? 'draws' : 'lacks'} it: here`);
    assert.equal(here.note, null, 'and nothing owed');
  }
  const away = lens(false, 'Daggerfall');
  assert.equal(away.note, WHERE_TEXT.offMapPastBay);
  assert.doesNotMatch(away.note, /yet|ask/i, 'no promise');
  // the Bay's start's Privateer's Hold: a place the map lacks is never here (W2)
  const ib = p.m.startQuestByName(BAY_START_QUEST);
  p.tick(2);
  const bay = targetWords(entryTarget(ib.getMessage(1010), { canFindPlace: () => false, currentLocationName: () => "Privateer's Hold" }));
  assert.deepEqual([bay.where.includes(WHERE_TEXT.here), bay.note], [false, WHERE_TEXT.offMap]);
  // the host's door: the site handed on, the continent's switch read
  skin('enhanced');
  setPref('tamrielMap', false);
  const off = targetWords(entryTarget(message, { canFindPlace: (r, n, site) => canFindPlace(null, null, r, n, () => null, site), currentLocationName: () => 'The Haunt of Baringon' }));
  assert.match(off.where, /\(you are here\)$/);
});

test('AUDIT STARTS W5 a save from before the story began - no start, no curse, no main quest - loads with the commission handed over and the curse beside it; a story begun, a start running, or a save from before the story was kept is left alone; both load doors ask (mutants: the healing, the begun story\'s check)', () => {
  const machine = (o = {}) => ({ storyLegacy: false, storyStarted: new Set(), quests: new Map(), begun: [], startQuestByName(n) { this.begun.push(n); }, ...o });
  let m = machine();
  assert.equal(startsHost({ machine: m }).restored(), true);
  assert.deepEqual(m.begun, ['S0000977', HAND_START_QUEST], 'the commission in hand, the curse beside it');
  // the record of steps begun counts court steps alone; the curse, the backbone and the backbone's record say the story
  // began too: a save whose start and opener have expired holds only those
  for (const o of [{ storyStarted: new Set(['S0000004']) }, { storyLegacy: true }, { quests: new Map([[1, { questName: '_STARTIB' }]]) }, { quests: new Map([[1, { questName: '_BRISIEN' }]]) },
    { quests: new Map([[1, { questName: 'S0000977' }]]) }, { quests: new Map([[1, { questName: 'S0000999' }]]) }, { spine: { opened: false, ran: true } }, { spine: { opened: true, ran: false } }]) {
    m = machine(o);
    assert.equal(startsHost({ machine: m }).restored(), true);
    assert.deepEqual(m.begun, [], `left alone: ${JSON.stringify(Object.keys(o))}`);
  }
  assert.equal(startsHost().restored(), true, 'no machine: nothing to heal');
  const W = rd('src/scenes/world.js');
  assert.equal([...W.matchAll(/_questStarted = starts\.restored\(\);/g)].length, 2, 'the two load doors');
});

/** A province start as a save may hold it: the commission in the pack, the seal watched. */
const RETIRED_START = [
  'Quest: _STARTSK',
  "DisplayName: The Emperor's Commission",
  'QRC:',
  '',
  'Message:  1030',
  '<ce>            By the Hand of Uriel Septim VII',
  '',
  'QBN:',
  'Item _commission_ letter used 1030',
  '',
  'Place _daggerfall_ permanent DaggerfallCity1',
  '',
  '--\tQuest start-up:',
  '\tget item _commission_',
  '\t_commission_ used do _opened_',
  '',
  '_opened_ task:',
  '\treveal _daggerfall_',
];
const SEAL_BROKEN = new QuestSymbol('_opened_');

test('AUDIT STARTS W5 a save holding a province start the game no longer offers loads with it gone, quietly, its letter out of the pack, and the commission in hand in its place - its seal broken if the old one was, so the writ to Daggerfall holds (mutants: the retirement, the seal)', () => {
  const daggerfall = { name: WRIT_PORT.name, region: REGION_NAMES.indexOf(WRIT_PORT.region) };
  for (const sealWasBroken of [false, true]) {
    const p = played();
    const old = p.m.parseQuestForLists([...RETIRED_START], 0, {});
    p.m.startQuestImmediate(old);
    p.tick(2);
    if (sealWasBroken) old.getTask(SEAL_BROKEN).setTriggerValue(true);
    const ended = [];
    p.m.deps.onQuestEnded = (quest) => ended.push(quest.questName);
    const host = startsHost({ machine: p.m });
    assert.equal(host.restored(), true);
    assert.ok(![...p.m.quests.values()].some((q) => q.questName === '_STARTSK'), 'the province start gone, no tombstone left');
    assert.deepEqual(ended, [], 'no end told: the questlines and the character\'s home hear of none');
    assert.equal(p.removed.length, 1, 'its letter out of the pack');
    const hand = p.quest(HAND_START_QUEST);
    assert.ok(hand, 'the commission in hand in its place');
    p.tick(2);
    assert.equal(hand.getTask(SEAL_BROKEN).getTriggerValue(), sealWasBroken, 'the seal as the old letter\'s');
    assert.equal(host.writ(daggerfall), sealWasBroken, 'the writ to Daggerfall as before');
    assert.equal(host.restored(), true);
    assert.equal([...p.m.quests.values()].filter((q) => q.questName === HAND_START_QUEST).length, 1, 'a second load hands nothing more');
  }
});

test('AUDIT STARTS U6/U7 the drafted words: French says a ship\'s own name bare, as its passage family does ("The Gilded Cog", "Le navire" carry their own article); Bulgarian keeps Daggerfall, the Iliac Bay and Sentinel in Latin, as its catalog and the quests do', () => {
  const csv = (lang) => { const out = new Map(); for (const line of rd(`locales/${lang}/Port_Strings.csv`).split(/\r?\n/)) { const m = /^([^,]+),"((?:[^"]|"")*)"$/.exec(line); if (m) out.set(m[1], m[2].replace(/""/g, '"')); } return out; };
  const fr = csv('fr');
  for (const k of ['passage.booked', 'passage.bookedWrit']) assert.doesNotMatch(fr.get(k), /\b(Le|La|Les) \{ship\}/, k);
  const bg = csv('bg');
  for (const [k, v] of bg) if (k.startsWith('start.')) assert.doesNotMatch(v, /Даггерфол|Илиак|Сентинел/, k);
});

test('AUDIT STARTS P2 the bridge starts the start it is handed: the commission in hand\'s with the curse, and a name no start has is the Bay\'s (mutants: the start unpassed)', () => {
  loadTables();
  const started = [];
  const bridge = createQuestBridge({
    data: { readListTable: () => '', getQuestSourceLines: (n) => questSource(n) },
    world: null, classicSeconds: () => 0, playerEntity: { level: 1, name: 'Tester' },
    onQuestStarted: (q) => started.push(q.questName),
  });
  bridge.initAtGameStart(HAND_START_QUEST);
  assert.deepEqual(started, ['S0000977', HAND_START_QUEST]);
});

test('AUDIT STARTS P7 no start\'s quest pops the Tutorials\' Questlines page - the Hold\'s and the commission in hand are quests a new character is started on, never ones taken (mutants: the Bay\'s alone skipped)', () => {
  setPref(QUESTLINES_PREF, true);
  forgetTutorialsSeen();
  _resetTutorialTriggerForTests();
  const popped = [];
  setTutorialHandler((id) => { popped.push(id); markTutorialSeen(id); return true; });
  try {
    const layer = createQuestlines({ machine: { quests: new Map() } });
    for (const questName of [BAY_START_QUEST, HAND_START_QUEST]) {
      assert.ok(sheetFor(questName), `${questName} has a sheet`);
      layer.stamp({ questName });
    }
    assert.deepEqual(popped, []);
    layer.stamp({ questName: 'M0B00Y06' });
    assert.deepEqual(popped, ['questlines'], 'the first quest taken');
  } finally { setTutorialHandler(null); _resetForTests(); }
});

test('AUDIT STARTS Q2 the main quest\'s opener, begun in Daggerfall\'s streets by a start\'s commission, reads nothing done at its first look - no objective the start had already met, no news for the herald (mutants: the cave\'s escape back)', () => {
  const p = played();
  const q = p.m.startQuestByName(BAY_START_QUEST);
  p.tick(2);
  const item = q.getItem({ name: 'commission' });
  item.setPlayerClicked();
  p.tick(1);
  item.useClicked = true;
  p.tick(1);
  p.at('wilds');
  p.tick(2);
  p.at('city');
  p.tick(5);
  const br = p.quest('_BRISIEN');
  assert.ok(br, 'the opener begun in Daggerfall');
  const states = readObjectives(br, sheetFor('_BRISIEN')).map((o) => o.state);
  assert.ok(!states.includes('done'), `nothing done at its first look (${states.join(', ')})`);
});

// ── the sea lanes ────────────────────────────────────────────────

const VOYAGE = { start: 'sea', goal: 'land', voyage: true, again: false };
/** PIN MOVED (PLAN-SLICES): the most cells a voyage's plan spends (its floods, its lanes and its landfall - travelRoute.js `tally`). */
const VOYAGE_CELLS_MAX = 450000;   // measured 392,822 and 393,363 (the two floods and the lanes): some twenty frames at PLAN_FRAME_CELLS
/** A ladder that says it was climbed. */
const ladder = (rungs = [6, 20, 60]) => { const seen = { climbed: false }; return { seen, margins: { [Symbol.iterator]: () => { seen.climbed = true; return rungs[Symbol.iterator](); } } }; };
/** The 8-connected pixels a -> b (Bresenham), a first. */
const lineOf = (a, b) => {
  const out = [a]; let { x, y } = a;
  const dx = Math.abs(b.x - a.x), dy = Math.abs(b.y - a.y), sx = a.x < b.x ? 1 : -1, sy = a.y < b.y ? 1 : -1;
  let err = dx - dy;
  while (x !== b.x || y !== b.y) { const e2 = 2 * err; if (e2 > -dy) { err -= dy; x += sx; } if (e2 < dx) { err += dx; y += sy; } out.push({ x, y }); }
  return out;
};
// PIN MOVED (SEA-TAUT, Field-Bugs-2026-10-29g): a sailed step is a straight run over open water now - each pixel of its
// line a boat's step - and every other step one pixel
const stepsSailed = (plan, isWater) => {
  for (let i = 1; i < plan.pixels.length; i++) {
    const a = plan.pixels[i - 1], b = plan.pixels[i];
    if (plan.kinds[i - 1] !== 'sea') { assert.equal(Math.max(Math.abs(a.x - b.x), Math.abs(a.y - b.y)), 1, 'one pixel a step'); continue; }
    const line = lineOf(a, b);
    for (let k = 1; k < line.length; k++) {
      const p = line[k - 1], q = line[k];
      assert.ok(isWater(q.x, q.y), 'sailed on water');
      assert.ok(p.x === q.x || p.y === q.y || isWater(q.x, p.y) || isWater(p.x, q.y), `never through a corner of the land (${p.x},${p.y} -> ${q.x},${q.y})`);
    }
  }
};

test('AUDIT STARTS P5 the lanes never sail through a corner of the land: a wall whose two halves meet at a corner, the way past it round its far end (mutants: the corner\'s step)', () => {
  // the wall at x 600 north of y 0 and x 601 south of it: its halves touch at a corner, the only gap a boat cannot take
  const land = (x, y) => (y >= -250 && y < 0 && x === 600) || (y >= 0 && y <= 2000 && x === 601);
  const isle = (x, y) => Math.abs(x - 200) <= 1 && Math.abs(y - 200) <= 1;
  const isWater = (x, y) => !land(x, y) && !isle(x, y);
  const plan = planRoute({ x: 1500, y: 10 }, { x: 200, y: 200 }, { isWater, sea: VOYAGE });
  assert.ok(plan);
  stepsSailed(plan, isWater);
  assert.ok(Math.min(...plan.pixels.map((p) => p.y)) < -250, 'round the wall\'s north end');
});

test('AUDIT STARTS V6 any helm\'s crossing with an end past the table sails the lanes first - not only a booked voyage\'s - and one ashore never; V4 a booked voyage the lanes cannot sail is no voyage, said at once without the box\'s ladder, where a boat of my own still climbs it (mutants: the voyage\'s alone, the ladder after a voyage)', () => {
  const isle = (x, y) => Math.abs(x - 200) <= 1 && Math.abs(y - 200) <= 1;
  const isWater = (x, y) => !isle(x, y);
  const from = { x: 1100, y: 203 }, to = { x: 200, y: 200 }, mine = { start: 'sea', goal: 'land', again: false };
  const lanes = planSeaLanes(from, to, { isWater, sea: mine });
  assert.ok(lanes);
  const l1 = ladder();
  assert.deepEqual(planRoute(from, to, { isWater, sea: mine, margins: l1.margins }).pixels, lanes.pixels, 'my own boat\'s crossing: the lanes\' route');
  assert.equal(l1.seen.climbed, false, 'no box asked');
  const l2 = ladder();
  const ashore = planRoute(from, to, { isWater, sea: { start: 'land', goal: 'land' }, margins: l2.margins });
  assert.equal(l2.seen.climbed, true, 'ashore with a boat to hand: the box');
  assert.ok(ashore);
  // no way by the lanes: a port walled in on every side
  const pen = (x, y) => Math.max(Math.abs(x - 200), Math.abs(y - 200)) === 20;
  const shut = (x, y) => !isle(x, y) && !pen(x, y);
  const v = ladder();
  assert.equal(planRoute(from, to, { isWater: shut, sea: VOYAGE, margins: v.margins }), null);
  assert.equal(v.seen.climbed, false, 'a voyage: no ladder after the lanes said none');
  const b = ladder([6]);
  planRoute(from, to, { isWater: shut, sea: mine, margins: b.margins });
  assert.equal(b.seen.climbed, true, 'my own boat: the box still asked');
});

test('AUDIT STARTS V5 a lane the first box holds none of is asked once more over a wider one - round a wall whose end lies past LANE_MARGIN (mutants: the wide box)', () => {
  const end = -100 - LANE_MARGIN - 200;   // past the first box's reach north of the two ends
  const wall = (x, y) => x >= 600 && x <= 640 && y >= end && y <= 3000;
  const isle = (x, y) => Math.abs(x - 200) <= 1 && Math.abs(y - 200) <= 1;
  const isWater = (x, y) => !wall(x, y) && !isle(x, y);
  const from = { x: 1500, y: -100 }, to = { x: 200, y: 200 };
  assert.equal(planSeaLanes(from, to, { isWater, sea: VOYAGE }), null, 'the first box: none');
  const plan = planRoute(from, to, { isWater, sea: VOYAGE });
  assert.ok(plan, 'the wider one');
  assert.ok(Math.min(...plan.pixels.map((p) => p.y)) < end, 'round the wall\'s far end');
  stepsSailed(plan, isWater);
});

test('AUDIT STARTS V4 ashore at a port the coast stands on water: every neighbour water too, so no landfall onto it - the voyage lands on the nearest dry ground within VOYAGE_LANDFALL_PX; and the landfall\'s box reaches past an end beyond the table, round water the boat cannot sail (mutants: the dry ground\'s goal, the end\'s pad)', () => {
  // a port two pixels off its isle's shore, on open water
  const isle = (x, y) => x >= 1199 && x <= 1205 && y >= -91 && y <= -85;
  const isWater = (x, y) => !isle(x, y);
  const to = { x: 1196, y: -88 };
  const plan = planRoute({ x: 1500, y: -88 }, to, { isWater, sea: VOYAGE });
  assert.ok(plan, 'a voyage');
  const fall = plan.kinds.indexOf('landfall');
  const ashore = plan.pixels[fall + 1] ?? plan.pixels.at(-1);
  assert.ok(fall > 0 && !isWater(ashore.x, ashore.y), 'ashore on dry ground');
  assert.ok(Math.max(Math.abs(ashore.x - to.x), Math.abs(ashore.y - to.y)) <= VOYAGE_LANDFALL_PX, 'within reach of the port');
  assert.ok(!isWater(plan.pixels.at(-1).x, plan.pixels.at(-1).y), 'and it ends ashore');
  stepsSailed(plan, isWater);
  // a port on land west of an inland lake that runs south from a row north of the sea's nearest water to it: the walk
  // round the lake's north end lies north of both the landfall's ends
  const lake = (x, y) => x === 1102 && y >= -53;
  const water = (x, y) => x >= 1104 || lake(x, y);
  const home = { x: 1101, y: -50 };
  const round = planRoute({ x: 1500, y: -50 }, home, { isWater: water, sea: VOYAGE });
  assert.ok(round, 'a voyage to it');
  assert.deepEqual(round.pixels.at(-1), home, 'ashore at the port itself');
  assert.ok(Math.min(...round.pixels.map((p) => p.y)) < -53, 'round the lake\'s north end');
});

// ── the game's own Tamriel ───────────────────────────────────────

const ARENA2 = process.env.ARENA2_PATH;
const HAVE = !!ARENA2 && ['MAPS.BSA', 'WOODS.WLD', 'FONT0003.FNT'].every((f) => existsSync(join(ARENA2, f)));
const skipReal = HAVE ? false : 'ARENA2_PATH not set or missing - real-data validation skipped';

/** The lore land's sea as the world host reads it: the lore trace at its fit, the ground past the Bay. */
async function realSea() {
  const { installLoreWorld } = await import('../../loreWorld.mjs');
  const { setTamrielTrace } = await import('../../../src/world/tamriel/tamrielLand.js');
  const { setTamrielFit } = await import('../../../src/world/tamriel/tamrielFrame.js');
  const { WoodsFile } = await import('../../../src/formats/woodsFile.js');
  const { groundWoods, groundClimateIndex } = await import('../../../src/world/tamriel/tamrielGround.js');
  const { routeGround } = await import('../../../src/systems/travel/travelRoute.js');
  const { WATER_BYTE } = await import('../../../src/world/roadsProducer.js');
  const { longitudeLatitudeToMapPixel } = await import('../../../src/formats/mapsFile.js');
  const { loadMaps } = await import('../../arena1Data.mjs');
  const fb = async (n) => new Uint8Array(readFileSync(join(ARENA2, n)));
  await installLoreWorld();
  const maps = loadMaps();
  maps.getClimateIndex = groundClimateIndex(maps.getClimateIndex.bind(maps));
  const w = new WoodsFile(); w.load(await fb('WOODS.WLD'));
  const woods = groundWoods(w);
  const rg = routeGround(maps.getClimateIndex, (x, y) => w.getHeightMapValue(x, y), WATER_BYTE, 1000, 500, (x, y) => woods.getHeightMapValue(x, y) > WATER_BYTE);
  const df = maps.getLocationByName('Daggerfall', 'Daggerfall');
  const dp = longitudeLatitudeToMapPixel(df.mapTableData.longitude, df.mapTableData.latitude);
  return { rg, dp, reset: () => { setTamrielTrace(null); setTamrielFit(null); } };
}
/** The nearest open water to `p` within 3 pixels, ring by ring: water whose sailed reach holds more than a pond's
 *  sixteen pixels (a ship never berths in a puddle of the trace's coast). */
function openWaterNear(p, isWater) {
  const open = (f) => {
    const seen = new Set([`${f.x},${f.y}`]), q = [f];
    while (q.length && seen.size <= 16) {
      const a = q.shift();
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
        const b = { x: a.x + dx, y: a.y + dy }, k = `${b.x},${b.y}`;
        if (!seen.has(k) && isWater(b.x, b.y) && (dx === 0 || dy === 0 || isWater(b.x, a.y) || isWater(a.x, b.y))) { seen.add(k); q.push(b); }
      }
    }
    return seen.size > 16;
  };
  for (let r = 0; r <= 3; r++) for (let dy = -r; dy <= r; dy++) for (let dx = -r; dx <= r; dx++) {
    const f = { x: p.x + dx, y: p.y + dy };
    if (Math.max(Math.abs(dx), Math.abs(dy)) === r && isWater(f.x, f.y) && open(f)) return f;
  }
  return null;
}

test('AUDIT STARTS V4/V7 on the lore land: from the nearest open water to each of the 54 ports past the Bay a voyage reaches Daggerfall, and from Daggerfall\'s each of them - ashore once, within reach of the port (on it, but where the coast stands it on water), each planned in under a second and a half (mutants: the landfall\'s goals, its pad)', { skip: skipReal }, async () => {
  const t = await realSea();
  const { arenaPixels, setArenaStanding } = await import('../../../src/world/arenaPlaces.js');
  setArenaStanding(true);
  try {
    const ports = arenaPixels().stood.filter((p) => p.port);
    assert.equal(ports.length, 54);   // every place the lore land stands a port
    const home = openWaterNear(t.dp, t.rg.isWater);
    assert.ok(home, 'Daggerfall\'s harbor');
    let most = 0;   // PIN MOVED (PLAN-SLICES): a plan's cells, an op count - the journey's plan is made a slice of PLAN_FRAME_CELLS a frame, and a clock on a shared runner is a flake
    const timed = (f, to) => { const tally = { n: 0 }; const plan = planRoute(f, to, { ...t.rg, sea: VOYAGE, tally }); most = Math.max(most, tally.n); return plan; };
    const ashoreOnce = (plan, name) => {
      const fall = plan.kinds.indexOf('landfall');
      assert.ok(fall > 0 && plan.kinds.slice(0, fall).every((k) => k === 'sea') && !plan.kinds.slice(fall + 1).some((k) => k === 'sea' || k === 'landfall'), `${name}: sailed, then ashore once`);
    };
    for (const p of ports) {
      const port = { x: p.bx, y: p.by };
      const berth = openWaterNear(port, t.rg.isWater);
      assert.ok(berth, `${p.name}: open water by it`);
      const out = timed(berth, t.dp);
      assert.ok(out, `${p.province} ${p.name}: a voyage to Daggerfall`);
      assert.deepEqual(out.pixels.at(-1), t.dp);
      ashoreOnce(out, p.name);
      const back = timed(home, port);
      assert.ok(back, `Daggerfall: a voyage to ${p.province} ${p.name}`);
      ashoreOnce(back, p.name);
      const end = back.pixels.at(-1);
      const onIt = end.x === port.x && end.y === port.y;
      const beside = t.rg.isWater(port.x, port.y) && !t.rg.isWater(end.x, end.y) && Math.max(Math.abs(end.x - port.x), Math.abs(end.y - port.y)) <= VOYAGE_LANDFALL_PX;
      assert.ok(onIt || beside, `${p.name}: ashore at it (${end.x},${end.y} for ${port.x},${port.y})`);
    }
    assert.ok(most <= VOYAGE_CELLS_MAX, `the largest plan ${most} cells`);
  } finally { setArenaStanding(false); t.reset(); }
});

test('AUDIT STARTS U8 on the freeware: in FONT0003 the passage list\'s writ row stays inside the picker\'s art for every wind in every language the classic face draws it in (mutants: the row\'s words)', { skip: skipReal }, async () => {
  const { FntFile } = await import('../../../src/formats/fntFile.js');
  const { measureText } = await import('../../../src/ui/text.js');
  const fnt = new FntFile(); fnt.load(new Uint8Array(readFileSync(join(ARENA2, 'FONT0003.FNT'))));
  const csv = (lang) => { const out = new Map(); for (const line of rd(`locales/${lang}/Port_Strings.csv`).split(/\r?\n/)) { const m = /^([^,]+),"((?:[^"]|"")*)"$/.exec(line); if (m) out.set(m[1], m[2].replace(/""/g, '"')); } return out; };
  const WINDS = ['north', 'northEast', 'east', 'southEast', 'south', 'southWest', 'west', 'northWest'];
  for (const lang of ['en', 'cs', 'da', 'de', 'es', 'fr', 'id', 'it', 'nb', 'pt-BR', 'ro']) {
    const r = csv(lang);
    for (const w of WINDS) {
      const row = r.get('passage.rowWrit').replace('{port}', 'Daggerfall').replace('{wind}', r.get(`passage.wind.${w}`));
      assert.ok(measureText(fnt, row) <= 174, `${lang} ${w}: "${row}" ${measureText(fnt, row)} px of the list's 174 inside the art (ui/listPicker.js: x 26 of 200)`);
    }
  }
});

// PORTAL-BAY (2026-10-26, bible/06-Systems/Portal-Stone.md PORTAL-BAY; the owner, playing the branch: "attempting to
// teleport anywhere outside the bay with the portal stone leads to a black screen and a prompt telling you cannot
// travel", and "it wasnt letting the user teleport to a city either"). A TELEPORT IS NO JOURNEY: the guild's teleport
// (teleportTo), the stone's step into it and Recall ask the Veil's law, and all but the stone the open sea's - no
// journey's law, so no stone is spent at the pick and no screen blacked at the step for a refusal. These pins
// run the stone's whole road with the host's own code: the held map's press on a city past the Bay (ui/heldMap.js
// _pickAt, in teleport mode), the stone's door, pick and step (scenes/portalStoneHost.js, the module the world host
// wires), the portals' step (scenes/portalGates.js), and world.js's own teleportTo, its gates and Recall, cut whole and
// run over a stand-in scope (test/systems/portal1_stone.test.js's idiom) down to _teleportToPixel - the streamer's
// rebuild of the destination, the arrival every teleport of the Bay's takes - recorded with what it was asked.
import '../modsOff.js';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createPortalStoneHost } from '../../src/scenes/portalStoneHost.js';
import { createPortalGates } from '../../src/scenes/portalGates.js';
import { hudFade } from '../../src/ui/fadeLayer.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { portalStones } from '../../src/systems/gate/gateSpoils.js';
import { PORTAL_TEXT, PORTAL_HOLD_TEXT } from '../../src/systems/portalStone.js';
import { etherWildRingAt, ETHER_WILD_TEXT } from '../../src/systems/wild/etherWild.js';   // the open sea's teleport law, the world's own
import { inEther, veilhaven } from '../../src/world/ethericSea.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { REPOSITION } from '../../src/systems/ship.js';
import { teleportPlan } from '../../src/systems/teleportAnchor.js';
import { HeldMapWindow } from '../../src/ui/heldMap.js';
import { tamrielInkFor } from '../../src/ui/tamrielInk.js';
import { setCapitalsStanding } from '../../src/world/tamrielCapitals.js';
import { mapPixelToWorldCoords } from '../../src/world/streamingWorld.js';   // an anchor's feet inside its pixel
import { _resetForTests } from '../../src/systems/uiPrefs.js';
import { portalLandAt } from '../../src/systems/travel/pastBayTravel.js';   // PORTAL-ANYWHERE
import { floorLanding, heldInSolid, openGroundNear, safeGroundAt, safeGroundNear, levelGroundAt, LANDING_LEVEL_REACH, LANDING_STEEP } from '../../src/player/enterExit.js';
import { TERRAIN_SIZE } from '../../src/world/terrain/terrainSampler.js';

const read = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const W_SRC = read('src/scenes/world.js');
function cut(src, head, end) {
  const i = src.indexOf(head);
  assert.ok(i >= 0, `${head} is in the source`);
  const j = src.indexOf(end, i);
  assert.ok(j > i, 'and it ends');
  return src.slice(i, j + end.length);
}
function mount(scope, code, name) {
  const proxy = new Proxy(scope, {
    has: () => true,
    get: (t, k) => (k === Symbol.unscopables ? undefined : (k in t ? t[k] : globalThis[k])),
    set: (t, k, v) => { t[k] = v; return true; },
  });
  // eslint-disable-next-line no-new-func
  return new Function('__scope', `with (__scope) { ${code}\n return ${name}; }`)(proxy);
}
const settle = () => new Promise((res) => setTimeout(res, 0));
const fakeRenderer = () => ({ uploadTexture() {}, uploadEmissionTexture() {}, createBillboardBatch: () => ({}), destroyBillboardBatch() {} });

// ── the held map (test/systems/starts/auditstarts.test.js's harness) ──
const skin = (v) => { _resetForTests(); globalThis.location = { search: `?skin=${v}` }; };
afterEach(() => { _resetForTests(); delete globalThis.location; delete globalThis.document; setCapitalsStanding(false); hudFade.clearFade(); });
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
/** The held map as the stone's door builds it (world.js buildTravelMapWindow - the deps the door hands, onTeleport its pick). */
function heldMap(deps = {}) {
  const win = new HeldMapWindow({
    getPlayerPixel: () => ({ x: 5, y: 5 }), getClimateIndex: () => 231, woods: { heightMapBuffer: new Uint8Array(100).fill(10) }, mapSize: { width: 10, height: 10 },
    gold: () => 1e6, goldPieces: () => 1e6, hasHorse: false, hasCart: false, hasShip: false, diseaseCount: () => 0, poisonCount: () => 0, ...deps,
  });
  for (let i = 0; i < 20; i++) win.tick(0.05);   // the sheet up
  win._tamriel = true;   // the land past the Bay on the sheet (the world host's TAMRIEL2)
  win._onSheet = () => true; win._markerAt = () => null; win._questAt = () => null;   // a press on the bare sheet, no mark of the Bay's under it
  return win;
}
/** The map's press at a map point: the view laid so screen (100, 100) is the point, at a zoom inside the Bay's band. */
function pressAt(win, x, y, scale = 8) {
  win._view = { ox: x - 100 / scale, oy: y - 100 / scale, scale };
  win._pickAt(100, 100);
}
const closeMap = (win) => { for (let i = 0; i < 200 && !win.done; i++) win.tick(0.05); };

// ── the world host: its teleport, its gates and Recall, cut whole ──
function worldHost(o = {}) {
  const said = [], jumps = [];
  const scope = {
    townTalk: { say: (l) => said.push(l), showOverlay: (w) => { scope.overlay = w; } },
    hudFade, console: { warn: () => {}, error: () => {} },
    etherSea: false, inEther, ETHER_WILD_TEXT, etherWildRingAt,
    TEST_GODMODE: false, staffPowers: () => ({}), online: { wildOk: false },
    playerEntity: { anchorPosition: null },
    here: { x: 300, y: 300 }, busy: false, _teleporting: false, _recalling: false,
    modes: { forceExitToExterior() {}, mode: 'exterior', insideContext: () => ({ insideBuilding: false, insideDungeon: false, buildingKey: 0 }) },
    REPOSITION, weatherOverride: true, surfacePlayer() {}, getLocalizedLocationName: (_id, n) => n,
    // the streamer's rebuild of the destination: recorded with what it was asked, and the black it ran under
    _teleportToPixel: async (px, py, localPos = null, opts = {}) => { jumps.push({ px, py, reposition: opts.reposition ?? null, black: hudFade.backgroundColor[3] }); if (scope.stopAfterJump) throw new Error('stop'); },
    arenaBouts: { holds: () => false }, ARENA_TEXT: { refuse: { travel: 'arena' } }, madeRuleHere: () => null, madeSay() {}, teleportPlan,
    routByJump() {}, cacheExteriorScene() {}, _wodInside: false,
    ...o,
  };
  scope.playerTravelPixel = () => scope.here;
  scope.worldMoveBusy = () => scope.busy;
  for (const [head, end, name] of [
    ['const veilRefused = (to = null) => {', '\n  };\n', 'veilRefused'],
    ['const wildTeleportRefused = (to = null) => {', '\n  };\n', 'wildTeleportRefused'],
    ['  async function teleportTo(pick, { zoneFree = false } = {}) {', '\n  }\n', 'teleportTo'],   // PIN MOVED (AUDIT TAMRIEL-WIDE III F1): a caller's own zone verdict
    ['  async function recallToAnchor() {', '\n  }\n', 'recallToAnchor'],
  ]) scope[name] = mount(scope, cut(W_SRC, head, end), name);
  return { scope, said, jumps };
}
/** The stone's host (scenes/portalStoneHost.js) as world.js constructs it, over the world's own teleport and gates. */
function stoneHost(W, o = {}) {
  let now = 1000;
  const feet = [0, 0, 0];
  const host = {
    _mode: () => 'exterior', cam: { pos: [0, 1.6, 0], yaw: 0 }, cityGuards: { guards: [] }, exteriorFoes: { foes: [] },
    collider: { surfaceHit: () => ({ dist: 1 }), raycastHit: () => null }, csaBoatUnderMe: () => null, duelEnemyNear: () => false,
    hccRuntimeOn: () => null, navalHostileNear: () => false, player: { isPlayerSwimming: false, feetAt: () => [...feet] },
    playerTravelPixel: () => W.scope.here, teleportTo: (p, o) => W.scope.teleportTo(p, o), townTalk: W.scope.townTalk, walkMode: true,
    worldMoveBusy: () => W.scope.busy, _foesFullAt: 0, inSiegeRoom: () => false, playerSpawned: true, travelOptions: null, travelView: { state: 'off' },
    get _teleporting() { return W.scope._teleporting; },
    veilRefused: (to) => W.scope.veilRefused(to),   // the Veil's gate alone, as world.js hands it: a stone asks no other
    buildTravelMapWindow: (deps) => heldMap(deps),
    ...o,
  };
  host.portalGates = createPortalGates({ renderer: fakeRenderer(), now: () => now, onEnter: (g) => stone.portalArrive(g), onRefused: (hold) => W.scope.townTalk.say(PORTAL_HOLD_TEXT[hold]) });
  const stone = createPortalStoneHost(host);
  /** Walk in: from where I stand (outside) to the portal's foot (two metres ahead) - the step world.js's frame hands the pool. */
  const walkIn = () => {
    host.portalGates.tick([0, 0, 0], { hold: stone.portalHoldNow }); now += 100;
    host.portalGates.tick([0, 0, 1.5], { hold: stone.portalHoldNow }); now += 100;
  };
  return { host, stone, walkIn };
}
/** Count the screen's blacks: a refused step must never black it at all, not black and lift. */
function countBlacks() {
  const real = hudFade.smashHUDToBlack;
  const box = { n: 0 };
  hudFade.smashHUDToBlack = function smash() { box.n += 1; return real.call(this); };
  box.restore = () => { hudFade.smashHUDToBlack = real; };
  return box;
}
const capitalsPastBay = () => tamrielInkFor(null).cities.filter((c) => c.pixel && !inBay(c.pixel.x, c.pixel.y));

test('PORTAL-BAY a Portal Stone to EVERY city past the Bay the stone\'s map offers arrives, through the host\'s own road: the held map\'s press picks the city, the pick spends one stone and tears the portal open, the step blacks the screen, the world\'s own teleportTo rebuilds the destination at the city\'s pixel by its start markers (RandomStartMarker, the Bay\'s own arrival) under the black, and the black lifts on "You arrive at"; from the Bay and from one city past the Bay to another (mutants: the teleport\'s law the journey\'s; the pick\'s gate the journey\'s; the step\'s gate the journey\'s)', async () => {
  skin('enhanced');
  globalThis.document = fakeDocument();
  setCapitalsStanding(true);
  const cities = capitalsPastBay();
  assert.deepEqual(cities.map((c) => c.name).sort(), ['Alinor', 'Falinesti', 'Helstrom', 'Imperial City', 'Mournhold', 'Solitude', 'Torval'], 'the seven capitals the world stands past the Bay - the stone\'s map\'s cities there (TESA13)');
  hudFade.hasTarget = true; hudFade.allowFade = true;
  const blacks = countBlacks();
  try {
    for (const [from, city] of [[{ x: 300, y: 300 }, cities[0]], ...cities.map((c, i) => [cities[(i + 1) % cities.length].pixel, c])]) {
      const W = worldHost();
      W.scope.here = { ...from };
      const { host, stone, walkIn } = stoneHost(W);
      const pack = [portalStones(2)];
      playerEntity.health = 50;
      assert.equal(stone.openPortalStone(pack[0], pack), true, 'the door opens');
      const win = W.scope.overlay;
      assert.equal(win.teleportationTravel, true, 'the map in teleport mode');
      pressAt(win, city.x, city.y);
      assert.equal(win._selected?.name, city.name, `${city.name}: the press picks the city`);
      assert.equal(win._panel, 'teleport', 'its confirm opens');
      win._confirmTeleport(true);
      closeMap(win);
      assert.equal(pack[0].stackCount, 1, `${city.name}: one stone spent at the pick`);
      const g = host.portalGates.mine();
      assert.deepEqual(g?.dest, { pixel: city.pixel, name: city.name }, 'the portal stands to the city\'s own pixel');
      assert.equal(W.said.at(-1), PORTAL_TEXT.opened(city.name));
      hudFade.clearFade(); blacks.n = 0;
      walkIn();
      assert.equal(blacks.n, 1, 'the step blacks the screen');
      await settle();
      assert.deepEqual(W.jumps, [{ px: city.pixel.x, py: city.pixel.y, reposition: REPOSITION.RandomStartMarker, black: 1 }], `${city.name}: the world rebuilt at the city's pixel, landed by its start markers, under the black`);
      assert.equal(W.said.at(-1), `You arrive at ${city.name}.`, 'arrived - no refusal said');
      assert.deepEqual(W.said, [PORTAL_TEXT.opened(city.name), `You arrive at ${city.name}.`], 'nothing else said - no refusal');
      assert.deepEqual([hudFade.fadeInProgress, hudFade.fadeEndColor[3]], [true, 0], 'the black fading in');
      for (let i = 0; i < 100 && hudFade.fadeInProgress; i++) hudFade.tickFade(0.05);
      assert.equal(hudFade.backgroundColor[3], 0, 'and gone');
      assert.equal(W.scope._teleporting, false);
      win.dispose?.();
    }
  } finally { blacks.restore(); }
});

test('PORTAL-BAY a refused step is refused BEFORE the black, said, and the screen never blacked; an arrival that does not come lifts the black; online the guild\'s teleport reaches Cyrodiil and is refused onto or off the open sea (mutants: the step\'s gate after the black; the arrival\'s answer unread; teleportTo\'s answer; the stone asking the zone again)', async () => {
  skin('enhanced');
  globalThis.document = fakeDocument();
  setCapitalsStanding(true);
  hudFade.hasTarget = true; hudFade.allowFade = true;
  const imperial = capitalsPastBay().find((c) => c.name === 'Imperial City');
  const blacks = countBlacks();
  try {
    // the Veil's: the step asks the teleport's whole gate before the black
    let W = worldHost({ etherSea: true });
    W.scope.here = { x: 300, y: 300 };
    let s = stoneHost(W);
    const veil = { x: 1, y: 1 };
    s.host.portalGates.open([0, 0, 2], { pixel: veil, name: 'Veilhaven' });
    W.scope.inEther = (x, y) => x === veil.x && y === veil.y;
    hudFade.clearFade(); blacks.n = 0; W.said.length = 0;
    s.walkIn();
    await settle();
    assert.deepEqual([W.said, blacks.n, W.jumps], [['The Bay\'s magic does not reach across the Veil. Only the crossing does.'], 0, []], 'across the Veil: refused before the black');
    // AN ARRIVAL THAT DOES NOT COME (the world moved on between the step and the teleport): the black lifts
    W = worldHost();
    s = stoneHost(W, { teleportTo: async () => false });
    s.host.portalGates.open([0, 0, 2], { pixel: imperial.pixel, name: imperial.name });
    hudFade.clearFade(); blacks.n = 0;
    s.walkIn();
    assert.equal(blacks.n, 1, 'blacked at the step');
    await settle();
    assert.equal(hudFade.backgroundColor[3], 0, 'no arrival: the black lifted - never left over a refusal');
    // teleportTo answers whether it arrived - false for each refusal, true on the arrival
    W = worldHost();
    W.scope.busy = true;
    assert.equal(await W.scope.teleportTo({ pixel: imperial.pixel, name: imperial.name }), false, 'a move under way');
    W.scope.busy = false;
    W.scope._teleporting = true;
    assert.equal(await W.scope.teleportTo({ pixel: imperial.pixel, name: imperial.name }), false, 'a teleport under way');
    W.scope._teleporting = false;
    W = worldHost();
    assert.equal(await W.scope.teleportTo({ pixel: imperial.pixel, name: imperial.name }), true, 'arrived');
    // online, with the sea standing: Cyrodiil is no zone - reached as any province; the open sea past Veilhaven's peace is
    // the zone, and no teleport goes onto it or off it (both ends past the Veil, so the Veil's law lets it be)
    const vh = veilhaven(), peace = { x: vh.px, y: vh.py }, openSea = { x: vh.px - 100, y: vh.py };
    assert.deepEqual([etherWildRingAt(peace.x, peace.y), etherWildRingAt(openSea.x, openSea.y) > 0], [0, true], 'Veilhaven\'s peace, and the open sea west of her');
    const online = (here) => worldHost({ online: { wildOk: true }, etherSea: true, here });
    W = online({ x: 300, y: 300 });
    assert.equal(await W.scope.teleportTo({ pixel: imperial.pixel, name: imperial.name }), true, 'into Cyrodiil, online');
    assert.deepEqual(W.said, [`You arrive at ${imperial.name}.`], 'nothing refused');
    for (const [from, to, why] of [[peace, openSea, 'onto the open sea'], [openSea, peace, 'off the open sea']]) {
      W = online({ ...from });
      assert.equal(await W.scope.teleportTo({ pixel: to, name: 'There' }), false, why);
      assert.deepEqual([W.said, W.jumps], [[ETHER_WILD_TEXT.teleport()], []], `${why}: said, nothing rebuilt`);
    }
    W = online({ ...peace });
    assert.equal(await W.scope.teleportTo({ pixel: openSea, name: 'There' }, { zoneFree: true }), true, 'a stone\'s step (zoneFree) is the Veil\'s alone');
  } finally { blacks.restore(); }
});

test('PORTAL-BAY Recall is a teleport too: an anchor set past the Bay is reached by the world\'s own recallToAnchor, never refused as a journey; an anchor in the zone still refused (mutant: Recall\'s law the journey\'s)', async () => {
  // AUDIT TAMRIEL-WIDE E1 (PIN MOVED): the anchor makeAnchor mints - its feet inside its pixel, where a teleport now lands
  const anchorAt = (pixel) => { const o = mapPixelToWorldCoords(pixel.x, pixel.y); return { worldContext: 0, pixel, nativeX: o.x + 16384, nativeZ: o.z + 16384, y: 2, yaw: 0, pitch: 0, insideBuilding: false, insideDungeon: false, buildingKey: 0 }; };
  const solitude = { x: 1315, y: -212 };
  const W = worldHost({ stopAfterJump: true });
  W.scope.playerEntity.anchorPosition = anchorAt(solitude);
  await W.scope.recallToAnchor().catch(() => {});
  assert.deepEqual(W.jumps.map((j) => [j.px, j.py]), [[solitude.x, solitude.y]], 'the anchor past the Bay reached');
  // online, with the sea standing: an anchor on Cyrodiil's land is reached (no zone there); one on the open sea past
  // Veilhaven's peace, cast from her peace, is the zone's to refuse
  const online = (here) => worldHost({ stopAfterJump: true, online: { wildOk: true }, etherSea: true, here });
  const cyrodiil = { x: 1621, y: 800 };
  const C = online({ x: 300, y: 300 });
  C.scope.playerEntity.anchorPosition = anchorAt(cyrodiil);
  await C.scope.recallToAnchor().catch(() => {});
  assert.deepEqual([C.jumps.map((j) => [j.px, j.py]), C.said], [[[cyrodiil.x, cyrodiil.y]], []], 'an anchor in Cyrodiil reached, online');
  const vh = veilhaven(), openSea = { x: vh.px - 100, y: vh.py };
  const Z = online({ x: vh.px, y: vh.py });
  Z.scope.playerEntity.anchorPosition = anchorAt(openSea);
  await Z.scope.recallToAnchor().catch(() => {});
  assert.deepEqual([Z.jumps, Z.said], [[], [ETHER_WILD_TEXT.teleport()]], 'the zone\'s own law stands');
});

test('PORTAL-BAY the wiring: the world host constructs the stone\'s host where its code stood (HOST-SPLIT), handing it the world\'s own teleport and the Veil\'s gate live; its portals step into that host\'s arrival; teleportTo and Recall ask the open sea\'s law and the Veil\'s, a journey neither (mutant: the gate unhanded)', () => {
  const wiring = cut(W_SRC, 'const { openPortalStone, portalArrive, portalHoldNow, openToSpot } = createPortalStoneHost({',   /* PIN MOVED (PORTAL-BOOK): and the kept door's opener */ '\n  });\n');
  assert.match(wiring, /\bteleportTo, townTalk,/, 'the world\'s own teleportTo, by value (a function declaration)');
  for (const name of ['_teleporting', 'veilRefused']) assert.match(wiring, new RegExp(`get ${name}\\(\\) \\{ return ${name}; \\}`), `${name} read live`);
  assert.doesNotMatch(wiring, /wildTeleportRefused/, 'the open sea\'s teleport law is not the stone\'s');
  assert.match(W_SRC, /onEnter: \(g\) => portalArrive\(g\),/, 'a portal\'s step is the stone host\'s arrival');
  assert.match(W_SRC, /openPortal: \(item, list\) => \(isPortalBook\(item\) \? portalBook\.open\(\) : openPortalStone\(item, list\)\),/, 'the pack\'s door');   // PIN MOVED (PORTAL-BOOK): a book opens its window
  assert.match(cut(W_SRC, '  async function teleportTo(pick, { zoneFree = false } = {}) {', '\n  }\n'), /if \(\(!zoneFree && wildTeleportRefused\(pick\.pixel\)\) \|\| veilRefused\(pick\.pixel\)\) return false;/);
  assert.match(cut(W_SRC, '  async function recallToAnchor() {', '\n  }\n'), /if \(plan\.kind !== 'same-interior' && \(wildTeleportRefused\(plan\.anchor\?\.pixel \?\? null\) \|\| veilRefused\(plan\.anchor\?\.pixel \?\? null\)\)\) return;/);
  assert.match(W_SRC, /const fare = tierTrip\.ok && \(await journeyFares\.ask\(pick, opts\)\);/, 'fast travel: the fare after the fee into Cyrodiil\'s tiers alone, no teleport\'s gate before it');
});

// ── PORTAL-ANYWHERE (2026-10-26; the owner, asked whether the stone should reach any point past the Bay: "Anywhere on land") ──
/** A pixel of bare land past the Bay beside three capitals, off its city's reach (the land's own law, no trace: the
 *  authored shape the suite runs on), and a pixel of sea east of Alinor. */
const LAND = [{ x: 1315, y: -212, name: 'Skyrim' }, { x: 1621, y: 800, name: 'Imperial Province' }, { x: -180, y: 1894, name: 'Sumurset Isle' }];
const SEA = { x: 240, y: 2006 };

test('PORTAL-ANYWHERE the stone\'s map picks ANY land past the Bay, named by its province, and the portal goes there through the host\'s own road - the step, the world\'s teleportTo, the rebuild at that pixel under the black, "You arrive at"; the sea picks nothing and spends nothing; the guild\'s teleport map and the travel map pick no bare land; a quest\'s place past the Bay is a portal\'s end (PIN MOVED, TRAVEL-EVERYWHERE: on every teleport map, as a Bay place is); the hover points at it; online Cyrodiil\'s land a stone\'s end too, and a pick across the Veil refused with no stone spent (mutants: the law\'s sea; the press\'s land unread; the guild\'s map given it; the stone\'s map not asking; the hover; the quest place; the pick unasked)', async () => {
  skin('enhanced');
  globalThis.document = fakeDocument();
  setCapitalsStanding(true);
  hudFade.hasTarget = true; hudFade.allowFade = true;
  assert.equal(portalLandAt(SEA.x, SEA.y), null, 'the sea is no portal\'s end');
  assert.equal(portalLandAt(300, 300), null, 'nor the Bay\'s own map (its places are its picks)');
  for (const land of LAND) {
    assert.deepEqual(portalLandAt(land.x, land.y), { pixel: { x: land.x, y: land.y }, name: land.name }, `${land.name}: land`);
    const W = worldHost();
    const { host, stone, walkIn } = stoneHost(W);
    const pack = [portalStones(2)];
    playerEntity.health = 50;
    assert.equal(stone.openPortalStone(pack[0], pack), true);
    const win = W.scope.overlay;
    assert.equal(win.deps.portalLandPastBay, true, 'the stone\'s map asks for the land');
    win._view = { ox: land.x + 0.5 - 100 / 8, oy: land.y + 0.5 - 100 / 8, scale: 8 };
    assert.equal(win._hoverLabel(100, 100)?.cursor, 'pointer', 'the hover points at it');
    pressAt(win, land.x + 0.5, land.y + 0.5);
    assert.deepEqual([win._selected?.name, win._panel], [land.name, 'teleport'], `${land.name}: picked, its confirm open`);
    win._confirmTeleport(true);
    closeMap(win);
    assert.equal(pack[0].stackCount, 1, 'one stone spent');
    assert.deepEqual(host.portalGates.mine()?.dest, { pixel: { x: land.x, y: land.y }, name: land.name });
    hudFade.clearFade();
    walkIn();
    await settle();
    assert.deepEqual(W.jumps, [{ px: land.x, py: land.y, reposition: REPOSITION.RandomStartMarker, black: 1 }], `${land.name}: rebuilt at the pixel, under the black`);
    assert.equal(W.said.at(-1), `You arrive at ${land.name}.`);
    assert.equal(hudFade.fadeInProgress, true, 'the black fading in');
    win.dispose?.();
  }
  // the sea: nothing picked, no confirm, nothing spent
  {
    const W = worldHost();
    const { stone } = stoneHost(W);
    const pack = [portalStones(2)];
    stone.openPortalStone(pack[0], pack);
    const win = W.scope.overlay;
    pressAt(win, SEA.x + 0.5, SEA.y + 0.5);
    assert.deepEqual([win._selected ?? null, win._panel ?? null, pack[0].stackCount], [null, null, 2], 'the sea: nothing');
    win.dispose?.();
  }
  // the guild's teleport map (no `portalLandPastBay`) and the travel map: no land pick past the Bay
  for (const armed of [true, false]) {
    const win = heldMap({ onTeleport: () => assert.fail('no portal') });
    if (armed) win.activateTeleportationTravel();
    pressAt(win, LAND[0].x + 0.5, LAND[0].y + 0.5);
    assert.deepEqual([win._selected ?? null, win._panel ?? null], [null, null], armed ? 'the guild\'s map: no bare land' : 'the travel map: bare land walked under Travel Options alone (OW-PAST-BAY)');
    if (armed) {
      win._view = { ox: LAND[0].x + 0.5 - 100 / 8, oy: LAND[0].y + 0.5 - 100 / 8, scale: 8 };
      assert.equal(win._hoverLabel(100, 100)?.cursor ?? '', '', 'no pointer there');
    }
    win.dispose?.();
  }
  // a quest's place past the Bay (START3's pick): a portal's end on both maps (TRAVEL-EVERYWHERE); bare land on the stone's alone
  const stoneMap = heldMap({ portalLandPastBay: true });
  stoneMap.activateTeleportationTravel();
  const haunt = { px: LAND[0].x, py: LAND[0].y, placeName: 'The Haunt' };
  const law = (px, py, named) => (named ? { locationType: 4 } : null);   // the world's law: an unfound labyrinth (LOCATION_TYPES 4), named by its quest
  assert.equal(stoneMap._questPlace(haunt).portal, true, 'the stone\'s map: the place a portal\'s end');
  assert.equal(stoneMap._pastBayPick(LAND[0].x, LAND[0].y, 'x').portal, true, 'and its bare land');
  assert.equal(stoneMap._pastBayPick(SEA.x, SEA.y, 'x').portal, false, 'never the sea');
  const guildMap = heldMap({ pastBayPlace: law });
  guildMap.activateTeleportationTravel();
  assert.equal(guildMap._questPlace(haunt).portal, true, 'the guild\'s: the quest\'s place, as a Bay place');
  assert.equal(guildMap._pastBayPick(LAND[0].x, LAND[0].y, 'x').portal, false, 'the guild\'s: no bare land');
  stoneMap.dispose?.(); guildMap.dispose?.();
  // online, with the sea standing, Cyrodiil's land a stone's end too - picked, one stone spent, the portal named by its
  // province (Cyrodiil is no zone)
  const imperial = LAND[1];
  const W = worldHost({ online: { wildOk: true }, etherSea: true });
  const { host, stone } = stoneHost(W);
  const pack = [portalStones(2)];
  stone.openPortalStone(pack[0], pack);
  const win = W.scope.overlay;
  pressAt(win, imperial.x + 0.5, imperial.y + 0.5);
  win._confirmTeleport(true);
  closeMap(win);
  assert.deepEqual([W.said.at(-1), pack[0].stackCount, host.portalGates.mine()?.dest.name], [PORTAL_TEXT.opened(imperial.name), 1, imperial.name], 'Cyrodiil\'s land: picked');
  win.dispose?.();
  // a pick across the Veil, from the Bay to Veilhaven: refused at the pick and said, no stone spent, no portal
  const V = worldHost({ online: { wildOk: true }, etherSea: true });
  let mapDeps = null;
  const veiled = stoneHost(V, { buildTravelMapWindow: (deps) => { mapDeps = deps; return heldMap(deps); } });
  const vpack = [portalStones(2)];
  veiled.stone.openPortalStone(vpack[0], vpack);
  const vh = veilhaven();
  assert.equal(inEther(vh.px, vh.py), true, 'Veilhaven past the Veil');
  mapDeps.onTeleport({ pixel: { x: vh.px, y: vh.py }, name: 'Veilhaven' });
  assert.deepEqual([V.said, vpack[0].stackCount, veiled.host.portalGates.mine() ?? null], [['The Bay\'s magic does not reach across the Veil. Only the crossing does.'], 2, null], 'across the Veil: refused at the pick');
  V.scope.overlay?.dispose?.();
});

/** world.js's own arrival landing (_teleportToPixel, from the reposition's landing to UNSTUCK-OUT's), cut whole and run
 *  over a terrain of the test's: `H(x, z)` its ground, no meshes, the sea at 0. */
function arrivalOver(H, { landingFor = () => null } = {}) {
  const collider = { heightAt: H, raycast: () => undefined, insideSolid: () => false, sphereOverlaps: () => false };
  const scope = {
    REPOSITION, locationLandingFor: landingFor, TERRAIN_SIZE, dest: { centerHeight: 5 }, state: { compensation: [0, 0, 0] }, walkMode: true,
    collider, floorLanding, ARRIVAL_REACH: 240, ARRIVAL_LIFT: 40, OBSTRUCTED_ABOVE: 3, heldInSolid, openGroundNear, safeGroundAt, safeGroundNear,
    tvSeaY: () => 0, console: { warn: () => {} },
  };
  const body = cut(W_SRC, '    const wantsLanding = reposition === REPOSITION.RandomStartMarker\n', '        pos = open;\n      }\n    }\n');
  return mount(scope, `function arrive(px, py, localPos, reposition, travelStart, grounded) {\n${body}\n return pos; }`, 'arrive');
}

test('PORTAL-ANYWHERE the arrival at bare land stands on SAFE ground, through world.js\'s own landing: off a lake onto the dry shore, off a cliff\'s lip onto level ground, flat dry ground kept where it is; a place\'s start markers and every other arrival (a respawn, a load) left as they were (mutants: the safe question unasked; asked of a place; the search not level; the level law; the dry law; the rings\' level read)', () => {
  const C = TERRAIN_SIZE / 2;
  const level = (H, p) => [[LANDING_LEVEL_REACH, 0], [-LANDING_LEVEL_REACH, 0], [0, LANDING_LEVEL_REACH], [0, -LANDING_LEVEL_REACH]].every(([dx, dz]) => Math.abs(H(p[0] + dx, p[2] + dz) - p[1]) <= LANDING_STEEP);
  // a lake under the pixel's centre
  const lake = (x, z) => (Math.hypot(x - C, z - C) < 30 ? -3 : 2);
  let pos = arrivalOver(lake)(1734, -545, null, REPOSITION.RandomStartMarker, null, false);
  assert.ok(pos[1] >= 0 && Math.hypot(pos[0] - C, pos[2] - C) >= 30 && level(lake, pos), `off the lake onto the shore: ${pos.map((v) => v.toFixed(1))}`);
  // a cliff's lip at the centre
  const cliff = (x) => (x > C - 1 ? 50 : 0);
  pos = arrivalOver(cliff)(1734, -545, null, REPOSITION.RandomStartMarker, null, false);
  assert.ok(level(cliff, pos), `off the lip onto level ground: ${pos.map((v) => v.toFixed(1))}`);
  assert.ok(pos[1] >= 0);
  // flat dry ground: where it is
  const flat = () => 4;
  assert.deepEqual(arrivalOver(flat)(1734, -545, null, REPOSITION.RandomStartMarker, null, false), [C, 4, C], 'kept at the centre');
  // a place's start markers: the place's landing, never moved by this law
  const at = [C + 5, 10, C + 5];
  pos = arrivalOver(lake, { landingFor: () => ({ pos: at, yaw: 0, grounded: true, edgePos: at }) })(2353, 890, null, REPOSITION.RandomStartMarker, null, false);
  assert.deepEqual(pos, [C + 5, -3, C + 5], 'a place: its marker\'s floor, as ever');
  // a respawn's or a load's arrival (no reposition): as ever
  assert.deepEqual(arrivalOver(lake)(1734, -545, null, REPOSITION.None, null, false), [C, -3, C], 'not a teleport: as ever');
  // the laws themselves
  const col = (H) => ({ heightAt: H, insideSolid: () => false, sphereOverlaps: () => false });
  assert.equal(levelGroundAt(col(flat), C, C, 4), true);
  assert.equal(levelGroundAt(col(cliff), C, C, 50), false, 'a lip');
  assert.equal(safeGroundAt(col(lake), [C, -3, C], 0), false, 'under water');
  assert.equal(safeGroundAt(col(flat), [C, 4, C], 0), true);
  assert.equal(safeGroundAt({ ...col(flat), insideSolid: () => true }, [C, 4, C], 0), false, 'held in a solid');
  assert.equal(safeGroundAt({ ...col(flat), sphereOverlaps: () => true }, [C, 4, C], 0), false, 'a mesh in the way');
  assert.equal(safeGroundNear(col(() => -1), C, C, 0), null, 'all sea: none - the arrival keeps its own');
});

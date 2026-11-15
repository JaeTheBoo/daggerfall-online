// The life skills' tools in first person (src/combat/toolForge.js, src/combat/toolArt.js; tools/sprite-forge/fptools.py)
// and the Fishing Rod that is fishing's tool online in the Fishing-Net's place.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { readPng } from '../../tools/pngIO.mjs';
import {
  TOOL_FORGE, toolFrameFile, toolForgeFiles, toolFrameAt, rodHand, basketHand, clipFrame, playToolClip, toolClipHand,
  TOOL_CLIP_FPS, ROD_HAUL_FPS, sickleHandFrame, knifeHandFrame, castPoint, floatOf, FLOAT, toolTableFile, toolTableFiles,
  GATHER_REACH, plantsCut, REAP_CUT, ARMOURED_TOOLS,
} from '../../src/combat/toolForge.js';
import { onto, strikeOnto, markOnScreen, lookPoint, TOOL_REACH, BITE, BITE_HOLD } from '../../src/combat/toolAim.js';
import { faceDeg, onBody, onGround, markAt, SPOTS_ACROSS } from '../../src/scenes/gatherMarks.js';
import { createPlantCut } from '../../src/scenes/plantCut.js';
import { createTreeShake, shakeAt, SHAKE } from '../../src/scenes/treeShake.js';
import { BASKET_REACH_S, BASKET_SPOTS, createHerbAct } from '../../src/systems/herbAct.js';
import { createMineAct } from '../../src/systems/mineAct.js';
import { GATHER_ART_ARCHIVE, GATHER_ART } from '../../src/systems/gatherDebrisArt.js';
import { rockContact } from '../../src/scenes/mineHost.js';

/** The points a rock's face was once marked with, degrees from its centre: any five do for laying marks on a rock. */
import { createTraceAct } from '../../src/systems/traceAct.js';
import { MELEE_HIT_SHARE } from '../../src/characters/weaponStates.js';
import { treeTrunkRadius, TRUNK_R, CHIPS } from '../../src/scenes/treeHost.js';
import { plantsOf, reapMark, patchFlats, REAP_AT } from '../../src/scenes/herbHost.js';
import { viewPoint, tipOnCanvas, lineCells, lineSag } from '../../src/combat/fishLine.js';
import { createToolHands, standInHand, forgesTool } from '../../src/combat/toolArt.js';
import { WEAPON_FILE, weaponTypeForItem, frameToColor32 } from '../../src/combat/fpsWeapon.js';
import { FLY_S, createFishAct } from '../../src/systems/fishAct.js';
import { SICKLE_HAND } from '../../src/scenes/herbHost.js';
import { KNIFE_HAND } from '../../src/scenes/huntHost.js';
import { PICK_HAND, pickHandFrame } from '../../src/scenes/mineHost.js';
import { AXE_HAND, axeHandFrame } from '../../src/scenes/treeHost.js';
import { fishingToolIn } from '../../src/scenes/fishHost.js';
import { FISHING_ROD } from '../../src/net/professionLaw.js';
import { recipeById } from '../../src/net/recipeLaw.js';
import { rodCustomItemsForGroup, knifeCustomItemsForGroup } from '../../src/systems/professions/profTemplates.js';
import { foragingCustomItemsForGroup, lootTemplate, PROFESSION_TOOL_HOW } from '../../src/systems/foraging/foragingInstall.js';
import { FORAGING_GROUP, FT } from '../../src/systems/foraging/foragingLaw.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { _resetModSettings, setModSetting } from '../../src/systems/modSettings.js';
import { RUN_SETS } from '../../src/combat/runForge.js';
import { fistRecordLook } from '../../src/combat/fistArmour.js';
import { snapForgeFrame } from '../../src/combat/forgeFrames.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';

function online(fn) {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  globalThis.location = { search: '?online=1' };
  try { return fn(); } finally { if (had) Object.defineProperty(globalThis, 'location', had); else delete globalThis.location; }
}

test('TOOLS1: every tool\'s frames are served, each state\'s frames one canvas, its table standing it on the 320 x 200 screen with a working point a frame', () => {
  assert.deepEqual(Object.keys(TOOL_FORGE), ['woodaxe', 'pickaxe', 'knife', 'sickle', 'spade', 'basket', 'rod', 'gather']);
  assert.equal(toolForgeFiles().length, 2 * 6 + 2 * 6 + 6 + 5 + 18 + 5);
  assert.deepEqual(toolTableFiles().length, 8);
  assert.equal(toolTableFile('rod'), 'art/tools/rod/frames.json');
  assert.equal(existsSync('public/art/tools/rod/tips.json'), false, 'the rod\'s tip is its working point');
  for (const [tool, states] of Object.entries(TOOL_FORGE)) {
    const table = JSON.parse(readFileSync(`public/${toolTableFile(tool)}`, 'utf8'));
    for (const [state, n] of Object.entries(states)) {
      const { rect, points } = table[state];
      assert.equal(points.length, n, `${tool} ${state}: a point a frame`);
      for (const [u, v, d] of points) assert.ok(Number.isFinite(u) && Number.isFinite(v) && d > 0, `${tool} ${state}: ${u},${v},${d}`);
      // drawn TOOL_REACH past each edge: the canvas may run that far off the screen, never farther
      assert.ok(rect[0] >= -TOOL_REACH && rect[1] >= -TOOL_REACH && rect[0] + rect[2] <= 320 + TOOL_REACH && rect[1] + rect[3] <= 200 + TOOL_REACH, `${tool} ${state}: ${rect}`);
      const sizes = Array.from({ length: n }, (_, k) => {
        const f = `public/${toolFrameFile(tool, state, k)}`;
        assert.ok(existsSync(f), f);
        const { width, height } = readPng(readFileSync(f));
        return `${width}x${height}`;
      });
      assert.equal(new Set(sizes).size, 1, `${tool} ${state}: one canvas for its frames`);
      assert.equal(sizes[0], `${rect[2]}x${rect[3]}`, `${tool} ${state}: the table's canvas`);
    }
  }
});

test('TOOLS2: the acts\' hands name their tools, in states their frames have; a borrowed weapon\'s stays the stand-in', () => {
  assert.deepEqual([SICKLE_HAND, KNIFE_HAND, PICK_HAND, AXE_HAND].map((h) => [h.tool, h.templateIndex]), [['sickle', 114], ['knife', 113], ['pickaxe', 126], ['woodaxe', 128]]);
  for (const swing of [0, 0.3, 0.7, 1]) {
    const p = pickHandFrame(swing), a = axeHandFrame(swing);
    assert.ok(p.frame < TOOL_FORGE.pickaxe[p.state], `pick ${swing}`);
    assert.ok(a.frame < TOOL_FORGE.woodaxe[a.state], `axe ${swing}`);
  }
  assert.equal(toolFrameAt('rod', 'Wind', 1), 3, 'the last frame at the end');
  assert.equal(toolFrameAt('rod', 'Wind', -1), 0);
});

test('TOOLS3: the rod follows the fishing act - drawn back with the wind, snapped forward as the line flies, nodding as it waits, snatched at the tug, bowed on the haul', () => {
  const sf = (h) => ({ tool: h.tool, state: h.state, frame: h.frame });
  assert.deepEqual(sf(rodHand({ phase: 'wind', wind: 0 })), { tool: 'rod', state: 'Wind', frame: 0 });
  assert.deepEqual(sf(rodHand({ phase: 'wind', wind: 1 })), { tool: 'rod', state: 'Wind', frame: 3 });
  assert.deepEqual(rodHand({ phase: 'wind', wind: 1 }).line, { hang: true, at: null, sunk: 0 }, 'the float dangles under the tip');
  assert.deepEqual([0, 0.3, 0.59].map((t) => rodHand({ phase: 'fly', t }).frame), [0, 2, 3]);
  assert.ok(FLY_S > 0.59);
  assert.deepEqual([0, 0.5, 1.0].map((done) => rodHand({ phase: 'wait', waitS: 10, waitLeft: 10 - done }).frame), [0, 0, 1]);
  assert.deepEqual([1, 0.5, 0].map((left) => rodHand({ phase: 'tug', tugS: 1, tugLeft: left }).frame), [0, 1, 2]);
  assert.deepEqual([0, 1, 2, 3, 4].map((k) => rodHand({ phase: 'haul', buck: k / ROD_HAUL_FPS }).frame), [0, 1, 2, 3, 0]);
  // the buck runs on the act's own clock, quicker as the line strains: its frames only ever step forward, one at a time
  const fight = createFishAct({ rng: () => 0.2, fight: 0.8 });
  fight.tick(0.1, { held: true });
  fight.tick(0.05, { held: false });
  for (let i = 0; i < 4000 && fight.state.phase !== 'tug'; i++) fight.tick(0.05, {});
  fight.tick(0.02, { attack: true });
  let frame = rodHand(fight.state).frame;
  for (let i = 0; i < 300 && !fight.state.done; i++) {
    fight.tick(1 / 60, { held: true, view: { yaw: fight.state.castYaw + 40, pitch: 0 } });   // off the fish: the strain climbs
    const next = rodHand(fight.state).frame;
    assert.ok(next === frame || next === (frame + 1) % TOOL_FORGE.rod.Haul, `the rod bucks on, never back (${frame} -> ${next})`);
    frame = next;
  }
  assert.deepEqual(rodHand(null), { tool: 'rod', state: 'Idle', frame: 0, line: null });
});

test('TOOLS4: the free hand reaches for each find where it lies and lays it in the Basket, which takes it; the Spade\'s dig plays once and is gone', () => {
  const rest = { tool: 'basket', state: 'Idle', frame: 0 };
  assert.deepEqual(basketHand({ reach: 0, reachSpot: -1 }), rest);
  assert.deepEqual(basketHand(undefined), rest);
  const spotAt = (i) => [i, 0, 5];
  const at = (t) => basketHand({ reach: BASKET_REACH_S - t, reachSpot: 3 }, spotAt);
  assert.deepEqual(at(0.001).free, { tool: 'gather', state: 'Reach', frame: 0, target: { at: [3, 0, 5] }, sink: 0 }, 'in from under the screen, for the find');
  const reach = GATHER_REACH.reduce((s, [, t]) => s + t, 0);
  assert.ok(reach < BASKET_REACH_S, 'the hand lays the find in before the reach is out');
  let t = 0;
  for (const [frame, s] of GATHER_REACH) {
    const h = at(t + s / 2);
    assert.equal(h.free.frame, frame);
    assert.equal(h.state, 'Idle', 'the Basket waits for the find');
    if (frame === 4) assert.deepEqual([h.free.home, h.free.target], [true, undefined], 'carried to the Basket\'s mouth');
    t += s;
  }
  const laid = at(reach + 0.5 / TOOL_CLIP_FPS);
  assert.deepEqual([laid.state, laid.frame, laid.free.home], ['Take', 0, true], 'the Basket takes it as the hand lets go');
  assert.ok(laid.free.sink > 0 && laid.free.sink < 1, 'and the hand sinks away');
  assert.equal(at(BASKET_REACH_S - 0.001).free.sink > 0.95, true);
  // a Master's quicker take: the hand sinks all the way by the act's own end, never cut off part-way
  const master = createHerbAct({ kind: 'basket', master: true, rng: () => 0 }).state.takeS;
  assert.ok(master < BASKET_REACH_S);
  const atMaster = (t) => basketHand({ reach: master - t, reachSpot: 3, takeS: master }, spotAt);
  assert.ok(atMaster(master - 0.001).free.sink > 0.95, `sunk at the end of a Master's reach: ${atMaster(master - 0.001).free.sink}`);
  assert.ok(atMaster(reach + 0.01).free.sink < atMaster(master - 0.05).free.sink, 'sinking as it goes');
  // the act's clock: a find taken sets the reach, past the act's end for the last find
  const act = createHerbAct({ kind: 'basket', rng: () => 0 });
  const places = BASKET_SPOTS.map((_, i) => [i, 0, 5]);
  const spot = act.state.lying[0];
  act.tick(0.01, { held: false, attack: true, contact: { look: places[spot], places } });
  assert.deepEqual([act.state.finds, act.state.reachSpot, act.swing], [1, spot, 1], 'the reach for the find the look was on');
  for (let i = 0; i < 8; i++) act.tick(BASKET_REACH_S / 4, {});
  assert.equal(act.swing, 0);
  assert.equal(clipFrame('spade', 'Dig', -0.1), null);
  playToolClip('spade', 'Dig', 100);
  assert.deepEqual(toolClipHand(100.05), { tool: 'spade', state: 'Dig', frame: 0 });
  assert.deepEqual(toolClipHand(100 + 4.5 / TOOL_CLIP_FPS), { tool: 'spade', state: 'Dig', frame: 4 });
  assert.equal(toolClipHand(100 + 5 / TOOL_CLIP_FPS), null);
  assert.equal(toolClipHand(100.05), null, 'once');
});

test('TOOLS5: the tool hands draw nothing until a tool\'s frames are in, then its frame where its table stands it at its own size, a left hand\'s mirrored but a one-way swing', async () => {
  const drawn = [];
  const renderer = { uploadTexture: (_k, key) => key, drawScreenQuad: (tex, rect, uv) => drawn.push([tex, rect, uv]) };
  const pal = { get: () => ({ r: 9, g: 9, b: 9 }), getRed: () => 9, getGreen: () => 9, getBlue: () => 9 };
  const asked = [];
  const pic = (w, h) => ({ width: w, height: h, data: new Uint8Array(w * h * 4).fill(200) });
  const hands = createToolHands({
    renderer, palette: () => pal, root: 'http://x/',
    fetch: async (u) => {
      asked.push(u);
      const table = { Idle: { rect: [280, 150, 40, 50], points: [[290, 160, 1]] }, StrikeDown: { rect: [280, 150, 40, 50], points: [[300, 160, 1], [290, 170, 1], [280, 180, 1], [270, 190, 1], [260, 199, 1]] },
        StrikeDownRight: { rect: [-20, 60, 40, 50], points: [[0, 70, 1], [10, 80, 1], [20, 90, 1], [30, 100, 1], [40, 110, 1]] } };
      return { ok: true, arrayBuffer: async () => new ArrayBuffer(1), json: async () => table };
    },
    decode: () => pic(40, 50),
  });
  const canvas = { width: 640, height: 400 };
  assert.equal(hands.draw(canvas, { tool: 'pickaxe', state: 'StrikeDown', frame: 2 }, { flipHorizontal: false, offsetHeight: 0 }), false, 'not in yet');
  await new Promise((r) => setTimeout(r, 10));
  assert.equal(asked.length, 7, 'every frame of the tool asked at once, and its table');
  assert.equal(hands.draw(canvas, { tool: 'pickaxe', state: 'StrikeDown', frame: 2 }, { flipHorizontal: false, offsetHeight: 0 }), true);
  assert.deepEqual(drawn.at(-1), ['tool:pickaxe:StrikeDown:2', { x: 560, y: 300, w: 80, h: 100 }, undefined]);
  hands.draw(canvas, { tool: 'pickaxe', state: 'Idle', frame: 0 }, { flipHorizontal: true, offsetHeight: 10 });
  assert.deepEqual(drawn.at(-1), ['tool:pickaxe:Idle:0', { x: 0, y: 290, w: 80, h: 100 }, { u0: 1, v0: 0, u1: 0, v1: 1 }]);
  hands.draw(canvas, { tool: 'woodaxe', state: 'StrikeDownRight', frame: 0 }, { flipHorizontal: true, offsetHeight: 0 });
  await new Promise((r) => setTimeout(r, 10));
  hands.draw(canvas, { tool: 'woodaxe', state: 'StrikeDownRight', frame: 0 }, { flipHorizontal: true, offsetHeight: 0 });
  assert.equal(drawn.at(-1)[2], undefined, 'a one-way swing is never mirrored');
  assert.equal(hands.draw(canvas, { tool: 'net' }), false, 'no such tool');
  assert.equal(hands.draw(canvas, null), false);
});

test('TOOLS5b: the forge\'s tools only with its art on, and a tool Daggerfall drew as a weapon is that weapon as the game drew it wherever that weapon\'s frames are the player\'s own or a mod\'s (mutants: the switch unread; the forge over the player\'s battle axe; the Sickle\'s reap asked of the tanto)', async () => {
  const asked = [];
  const renderer = { uploadTexture: (_k, key) => key, drawScreenQuad: () => {} };
  const off = createToolHands({ renderer, palette: () => ({}), root: 'http://x/', forge: false, fetch: async (u) => { asked.push(u); return { ok: false }; } });
  assert.equal(off.draw({ width: 320, height: 200 }, { tool: 'pickaxe', state: 'Idle', frame: 0 }), false, 'the forge\'s art off: nothing drawn');
  assert.equal(off.forges(AXE_HAND), false);
  await new Promise((r) => setTimeout(r, 0));
  assert.deepEqual(asked, [], 'and nothing asked for');
  // whose the stand-in weapon's frames are: the battle axe's, of the Wood-Axe
  const axeFile = WEAPON_FILE[weaponTypeForItem(AXE_HAND)];
  const own = (file) => file === axeFile;
  assert.equal(forgesTool(AXE_HAND, { forge: true, own }), false, 'the player\'s battle axe: the Wood-Axe is it');
  assert.equal(forgesTool(PICK_HAND, { forge: true, own }), true, 'the Pick-Axe the forge\'s still');
  assert.equal(forgesTool({ tool: 'basket', state: 'Idle', frame: 0 }, { forge: true, own: () => true }), true, 'a tool no weapon stands in for');
  assert.equal(forgesTool(AXE_HAND, { forge: false, own: () => false }), false);
  // the stand-in as the game drew it: the axes swing, the Sickle and the Knife held at rest; nothing for the Basket
  assert.deepEqual(standInHand({ ...AXE_HAND, ...axeHandFrame(0.5) }), { ...AXE_HAND, ...axeHandFrame(0.5) });
  assert.deepEqual(standInHand({ ...PICK_HAND, ...pickHandFrame(0.5) }), { ...PICK_HAND, ...pickHandFrame(0.5) });
  assert.deepEqual(standInHand({ ...SICKLE_HAND, state: 'Reap', frame: 3 }), { ...SICKLE_HAND, state: 'Idle', frame: 0 });
  assert.deepEqual(standInHand({ ...KNIFE_HAND, state: 'Cut', frame: 2 }), { ...KNIFE_HAND, state: 'Idle', frame: 0 });
  assert.deepEqual(standInHand(SICKLE_HAND), { ...SICKLE_HAND, state: 'Idle', frame: 0 });
  assert.equal(standInHand({ tool: 'basket', state: 'Take', frame: 1 }), null);
  assert.equal(standInHand(null), null);
});

test('TOOLS6: the Fishing Rod - 604, on the Staff\'s picture; online on the shelves and in the loot in the net\'s place, woven at the loom of a bolt and a plank; a net already owned still casts', () => {
  assert.deepEqual([FISHING_ROD.templateIndex, FISHING_ROD.name, FISHING_ROD.hitPoints, [...FISHING_ROD.icon]], [604, 'Fishing Rod', 50, [207, 7]]);
  const row = templateByIndex(604);
  assert.deepEqual([row?.name, row?.worldTextureArchive, row?.worldTextureRecord, row?.stackable], ['Fishing Rod', 207, 7, false]);
  assert.deepEqual(rodCustomItemsForGroup('UselessItems2'), [], 'offline: none');
  _resetModSettings();
  setModSetting('foraging', 'Enabled', false);
  try {
    online(() => {
      assert.deepEqual([rodCustomItemsForGroup('UselessItems2'), knifeCustomItemsForGroup('UselessItems2')], [[604], [603]]);
      assert.equal(foragingCustomItemsForGroup(FORAGING_GROUP).includes(FT.FishingNet), false, 'online the net is off the shelves');
      assert.deepEqual([lootTemplate(FT.FishingNet), lootTemplate(FT.Sickle)], [604, FT.Sickle]);
      assert.match(PROFESSION_TOOL_HOW[604]('E'), /\(or use the Fishing Rod\)\.$/);
    });
  } finally { _resetModSettings(); }
  assert.equal(lootTemplate(FT.FishingNet), FT.FishingNet, 'offline Foraging\'s own net');
  const rod = { templateIndex: 604, currentCondition: 3 }, net = { templateIndex: FT.FishingNet, currentCondition: 3 };
  assert.equal(fishingToolIn({ items: [net, rod] }), rod, 'the rod first');
  assert.equal(fishingToolIn({ items: [net] }), net, 'a net bought before the rod still casts');
  assert.equal(fishingToolIn({ items: [{ ...rod, currentCondition: 0 }] }), null, 'a broken rod casts nothing');
  const r = recipeById('fishingrod:linen');
  assert.deepEqual([r.templateIndex, r.kind, r.profession, r.inputs.map((i) => `${i.n} ${i.key}`)], [604, 'tool', 'outfitting', ['1 cloth:linen', '1 plank:pine']]);
});

test('TOOLS7: the Sickle reaps each plant of its patch in turn and the knife cuts through the trace - at rest till each begins', () => {
  assert.deepEqual([0, 0.01, 0.5, 0.99, 1].map((p) => sickleHandFrame(p)), [{ state: 'Idle', frame: 0, plant: -1 }, { state: 'Reap', frame: 0, plant: 0 },
    { state: 'Reap', frame: 2, plant: 0 }, { state: 'Reap', frame: 4, plant: 0 }, { state: 'Reap', frame: 4, plant: 0 }]);
  assert.deepEqual([0.01, 0.19, 0.21, 0.5, 0.99].map((p) => sickleHandFrame(p, 5)).map((f) => [f.plant, f.frame]), [[0, 0], [0, 4], [1, 0], [2, 2], [4, 4]]);
  assert.deepEqual([0, 0.1, 0.2 * REAP_CUT + 0.001, 0.3, 0.2 + 0.2 * REAP_CUT + 0.001, 1].map((p) => plantsCut(p, 5)), [0, 0, 1, 1, 2, 5], 'a plant goes as its stems are drawn back');
  assert.deepEqual([0, 0.3, 1].map((p) => knifeHandFrame(p)), [{ state: 'Idle', frame: 0 }, { state: 'Cut', frame: 1 }, { state: 'Cut', frame: 4 }]);
  assert.deepEqual(knifeHandFrame(0, true), { state: 'Cut', frame: 0 }, 'the cut begun at the first point');
  assert.deepEqual([TOOL_FORGE.sickle.Reap, TOOL_FORGE.knife.Cut], [5, 5]);
});

test('TOOLS8: the float lands where the cast falls, on the water, and rides the act - flying out, bobbing, snatched under at the tug, drawn in under the water on the haul', () => {
  const eye = { pos: [10, 5, 20], dir: [0, -0.3, 2] };
  const cast = castPoint(eye, 8, () => 2.5);
  assert.deepEqual(cast.at, [10, 2.5, 28], 'eight metres along the look\'s bearing, at the water\'s height');
  assert.deepEqual(castPoint(eye, 8, () => null).at[1], 5 - 1.7, 'no water read: a man\'s height under the eye');
  assert.deepEqual(floatOf({ phase: 'wind' }, null, 0), { hang: true, at: null, sunk: 0 });
  assert.equal(floatOf({ phase: 'wait', done: true }, cast, 0), null, 'an act done draws none');
  const fly = (t) => floatOf({ phase: 'fly', t }, cast, 0).at;
  assert.deepEqual(fly(0), cast.from);
  assert.ok(fly(FLY_S / 2)[1] > (cast.from[1] + cast.at[1]) / 2 + FLOAT.arc * 0.9, 'it arcs up over the throw');
  assert.deepEqual(fly(FLY_S).map((v) => +v.toFixed(6)), cast.at);
  const bob = [0, 0.4, 0.8, 1.2].map((now) => floatOf({ phase: 'wait' }, cast, now).at[1]);
  assert.ok(Math.max(...bob) - Math.min(...bob) > FLOAT.bob, 'it bobs as it waits');
  const tug = floatOf({ phase: 'tug' }, cast, 0);
  assert.deepEqual([tug.at[1], tug.sunk], [2.5 - FLOAT.dip, 0.75], 'snatched under at the tug');
  const h0 = floatOf({ phase: 'haul', fighting: true, lineM: 8, fishDeg: 0 }, cast, 0), h1 = floatOf({ phase: 'haul', fighting: true, lineM: 2, fishDeg: 0 }, cast, 0);
  assert.ok(h1.at[2] < h0.at[2] && h0.sunk === 1, 'drawn in under the water as it tires');
  assert.deepEqual(h0.at.map((v) => +v.toFixed(6)), [10, 2.5, 28], 'out where the cast fell while it is fresh');
  const left = floatOf({ phase: 'haul', fighting: true, lineM: 8, fishDeg: -20 }, cast, 0).at, right = floatOf({ phase: 'haul', fighting: true, lineM: 8, fishDeg: 20 }, cast, 0).at;
  assert.ok(left[0] < 10 && right[0] > 10 && Math.abs(left[0] - right[0]) > FLOAT.fight, 'it runs across the water, either way of the cast');
  const reeled = floatOf({ phase: 'haul', fighting: false, lineM: 3, fishDeg: 0 }, cast, 0);
  assert.deepEqual([reeled.sunk, reeled.splash], [0.6, true], 'a fish reeled in breaks the surface');
  const nibbled = floatOf({ phase: 'wait', nibble: 1 }, cast, 0);
  assert.ok(nibbled.at[1] < 2.5 - FLOAT.bob && nibbled.sunk > 0.5, 'a nibble dips the float');
});

test('TOOLS9: the line ties to the rod\'s tip in the frame and runs to the float seen through the world\'s lens, in whole texels', () => {
  const canvas = { width: 640, height: 400 };
  assert.deepEqual(tipOnCanvas([300, 150], canvas), { x: 600, y: 300 });
  assert.deepEqual(tipOnCanvas([300, 150], canvas, { flip: true, offsetHeight: 10 }), { x: 40, y: 290 });
  const cam = { pos: [0, 0, 0], yaw: 0, pitch: 0 };
  const lens = { fov: Math.PI / 2 };
  const ahead = viewPoint([0, 0, 5], cam, canvas, lens);
  assert.deepEqual([ahead.x, ahead.y, ahead.depth], [320, 200, 5], 'straight ahead: the strip\'s middle');
  assert.ok(viewPoint([1, 0, 5], cam, canvas, lens).x > 320, 'at yaw 0, +x lands screen-right');
  assert.ok(viewPoint([0, 1, 5], cam, canvas, lens).y < 200, '+y lands up');
  assert.equal(viewPoint([0, 0, -5], cam, canvas, lens), null, 'behind the eye: none');
  const turned = viewPoint([5, 0, 0], { ...cam, yaw: Math.PI / 2 }, canvas, lens);
  assert.deepEqual([Math.round(turned.x), Math.round(turned.y)], [320, 200], 'turned to face it: the middle again');
  const cells = lineCells({ x: 0, y: 0 }, { x: 40, y: 0 }, 0, 2, 2);
  assert.deepEqual([cells.length, cells[0], cells.at(-1)], [21, [0, 0], [40, 0]], 'a texel a step, none twice');
  assert.ok(lineCells({ x: 0, y: 0 }, { x: 40, y: 0 }, 12, 2, 2).some(([, y]) => y >= 10), 'slack sags');
  assert.deepEqual([lineSag({ hang: true }), lineSag({ sunk: 0.2 }), lineSag({ sunk: 0.75 }), lineSag({ sunk: 1 })], [0, 6, 1, 0]);
});

test('TOOLS10: a tool is moved onto its mark, no farther than the forge drew past the screen; a strike meets a trunk at its side, a thick one earlier in the swing', () => {
  assert.deepEqual(onto([100, 100], { x: 130, y: 90 }), { x: 30, y: -10 });
  assert.deepEqual(onto([100, 100], { x: 400, y: -200 }), { x: TOOL_REACH, y: -TOOL_REACH }, 'clamped');
  const swing = [[50, 100], [100, 120], [150, 140], [200, 160], [250, 180]];   // left to right, down a little
  const thin = strikeOnto(swing, { x: 200, y: 160, r: 4 }, MELEE_HIT_SHARE);
  const thick = strikeOnto(swing, { x: 200, y: 160, r: 60 }, MELEE_HIT_SHARE);
  assert.ok(thick.contact < thin.contact, `a thick trunk meets the edge earlier (${thick.contact} < ${thin.contact})`);
  assert.equal(thin.frame, thin.contact, 'at the blow, the frame that meets it');
  const side = 200 - 60 * (1 - BITE) * Math.cos(Math.atan2(20, 50));
  assert.ok(Math.abs(swing[thick.contact][0] + thick.shift.x - side) < 0.5, 'the edge stops at the trunk\'s near side, bitten in');
  assert.equal(strikeOnto(swing, { x: 200, y: 160, r: 4 }, MELEE_HIT_SHARE + BITE_HOLD / 2).frame, thin.contact, 'held in the wood');
  assert.equal(strikeOnto(swing, { x: 200, y: 160, r: 4 }, 0.95).frame, thin.contact - 1, 'then pulled free');
  assert.ok(strikeOnto(swing, { x: 200, y: 160, r: 4 }, 0).frame < thin.contact, 'swung in before it');
  const canvas = { width: 640, height: 400 };
  const view = { cam: { pos: [0, 0, 0], yaw: 0, pitch: 0 }, fov: Math.PI / 2 };
  const m = markOnScreen({ at: [0, 0, 5], r: 0.5 }, view, canvas);
  assert.deepEqual([m.x, m.y], [160, 100], 'straight ahead: the screen\'s middle, in its texels');
  assert.ok(Math.abs(m.r - 10) < 1e-9, 'half a metre at five metres, through a right-angled lens');
  assert.deepEqual(markOnScreen({ at: [0, 0, 5] }, view, canvas, { offsetHeight: 20 }).y, 110, 'lifted with the frames');
  assert.equal(markOnScreen({ at: [0, 0, 5] }, view, canvas, { flip: true }).x, 160);
  assert.equal(markOnScreen({ at: [1, 0, 5] }, view, canvas, { flip: true }).x < 160, true, 'a left hand\'s mirrored');
  assert.deepEqual(markOnScreen({ look: true }, view, canvas), { x: 160, y: 100, r: 0, ry: 0 }, 'the crosshair');
  assert.deepEqual(lookPoint({ pos: [1, 2, 3], yaw: 0, pitch: 0 }), [1, 2, 5]);
  assert.equal(markOnScreen({ at: [0, 0, -5] }, view, canvas), null, 'behind the eye');
  assert.equal(markOnScreen(null, view, canvas), null);
});

test('TOOLS11: the hand draws a strike onto its trunk and a free hand onto its find, and over the Basket lays it in its mouth', async () => {
  const drawn = [];
  const renderer = { uploadTexture: (_k, key) => key, drawScreenQuad: (tex, rect) => drawn.push([tex, rect]) };
  const pal = { get: () => ({ r: 9, g: 9, b: 9 }), getRed: () => 9, getGreen: () => 9, getBlue: () => 9 };
  const tables = {
    woodaxe: { Idle: { rect: [250, 90, 50, 100], points: [[250, 150, 1]] }, StrikeDownRight: { rect: [-40, 60, 300, 200], points: [[50, 100, 1], [100, 120, 1], [150, 140, 1], [200, 160, 1], [250, 180, 1]] } },
    basket: { Idle: { rect: [210, 120, 100, 100], points: [[260, 180, 1]] }, Take: { rect: [210, 120, 100, 100], points: [[260, 175, 1], [260, 170, 1], [260, 172, 1], [260, 177, 1]] } },
    gather: { Reach: { rect: [-50, 90, 330, 170], points: [[40, 230, 0.7], [110, 170, 0.7], [160, 120, 0.6], [160, 130, 0.6], [240, 180, 0.5]] } },
  };
  const hands = createToolHands({
    renderer, palette: () => pal, root: 'http://x/',
    fetch: async (u) => ({ ok: true, arrayBuffer: async () => new ArrayBuffer(1), json: async () => tables[u.split('/').at(-2)] }),
    decode: () => ({ width: 8, height: 8, data: new Uint8Array(256).fill(200) }),
  });
  const canvas = { width: 640, height: 400 };
  const view = { cam: { pos: [0, 0, 0], yaw: 0, pitch: 0 }, fov: Math.PI / 2 };
  const o = { flipHorizontal: false, offsetHeight: 0, view };
  hands.draw(canvas, { tool: 'woodaxe' }, o);
  hands.draw(canvas, { tool: 'basket' }, o);
  hands.draw(canvas, { tool: 'gather', state: 'Reach' }, o);
  await new Promise((r) => setTimeout(r, 10));
  // a trunk ahead, a little right: the swing's contact frame drawn at the blow, its edge on the trunk's side
  hands.draw(canvas, { tool: 'woodaxe', state: 'StrikeDownRight', frame: 0, swing: 1 - MELEE_HIT_SHARE, target: { at: [0.5, 0, 5], r: 0.2 } }, o);
  const [tex, quad] = drawn.at(-1);
  const k = Number(tex.split(':').at(-1));
  const edge = tables.woodaxe.StrikeDownRight.points[k];
  const mark = markOnScreen({ at: [0.5, 0, 5], r: 0.2 }, view, canvas);
  assert.ok(Math.abs(edge[0] + quad.x / 2 + 40 - mark.x) <= mark.r, `the edge lands on the trunk (${edge[0] + quad.x / 2 + 40} vs ${mark.x})`);
  assert.ok(Math.abs(edge[1] + quad.y / 2 - 60 - mark.y) < 1e-9, 'at the cut\'s height');
  // the free hand over a find, then onto the Basket's mouth
  const before = drawn.length;
  hands.draw(canvas, { tool: 'basket', state: 'Idle', frame: 0, free: { tool: 'gather', state: 'Reach', frame: 2, target: { at: [-0.5, -0.5, 4] } } }, o);
  assert.equal(drawn.length, before + 2, 'the Basket, then the hand over it');
  const find = markOnScreen({ at: [-0.5, -0.5, 4] }, view, canvas);
  const palm = tables.gather.Reach.points[2];
  assert.deepEqual([palm[0] + drawn.at(-1)[1].x / 2 + 50, palm[1] + drawn.at(-1)[1].y / 2 - 90].map((v) => +v.toFixed(6)), [find.x, find.y].map((v) => +v.toFixed(6)), 'its palm on the find');
  hands.draw(canvas, { tool: 'basket', state: 'Idle', frame: 0, free: { tool: 'gather', state: 'Reach', frame: 4, home: true, sink: 0 } }, o);
  const p4 = tables.gather.Reach.points[4];
  assert.deepEqual([p4[0] + drawn.at(-1)[1].x / 2 + 50, p4[1] + drawn.at(-1)[1].y / 2 - 90], [260, 180], 'its palm over the Basket\'s mouth');
  hands.draw(canvas, { tool: 'gather', state: 'Reach', frame: 3, target: { at: [-0.5, -0.5, 4] }, onto: 2 }, o);
  assert.deepEqual([palm[0] + drawn.at(-1)[1].x / 2 + 50, palm[1] + drawn.at(-1)[1].y / 2 - 90].map((v) => +v.toFixed(6)), [find.x, find.y].map((v) => +v.toFixed(6)), 'a hand seated by one frame moves from there');
  hands.draw(canvas, { tool: 'basket', state: 'Idle', frame: 0, free: { tool: 'gather', state: 'Reach', frame: 4, home: true, sink: 1 } }, o);
  assert.equal(p4[1] + drawn.at(-1)[1].y / 2 - 90, 180 + TOOL_REACH, 'sunk out of sight');
});

test('TOOLS12: an act\'s marks lie on its node in the world - the line on the body, the finds on the ground - and the pick lands where the look meets the rock', () => {
  const eye = [0, 1.7, 0], c = [0, 0.5, 3];
  assert.deepEqual(faceDeg(eye, c, c), [0, 0]);
  const mark = markAt(c, [0.4, 0.3, 0]);
  assert.deepEqual(mark, [0.4, 0.8, 3], 'a mark is its offset from the node now');
  assert.notDeepEqual(faceDeg(eye, mark, c), faceDeg([0.5, 1.7, 0.5], mark, c), 'and is seen where it lies from anywhere else');
  // the pick lands where the look meets the rock: at its heart, off it to its side, and past it
  const size = { w: 1.6, h: 1.3 };
  const toHeart = [c[0] - eye[0], c[1] - eye[1], c[2] - eye[2]];
  const heart = rockContact(eye, toHeart, c, size);
  assert.ok(heart.on && heart.off < 0.01, 'at its heart');
  assert.ok(Math.abs(heart.point[2] - 2.75) < 0.3, 'the point on the rock\'s face');
  const side = rockContact(eye, [toHeart[0] + 0.5, toHeart[1], toHeart[2]], c, size);
  assert.ok(side.on && side.off > 5, 'on the rock, off its heart');
  assert.equal(rockContact(eye, [toHeart[0] + 3, toHeart[1], toHeart[2]], c, size).on, false, 'past it: the air');
  const act = createMineAct({ tier: 1 });
  act.tick(0.01, { attack: true, contact: heart });
  assert.deepEqual([act.state.last, act.state.at?.length], ['glint', 3], 'struck in the crack where it was aimed');
  // the knife's line along the body's top
  const body = [0, 0.2, 1.5];
  const trace = createTraceAct({ tier: 1, rng: () => 0.5 });
  const line = onBody(eye, body, trace.state.line);
  for (const o of line) assert.ok(Math.abs(o[1]) < 1e-9, 'on the body\'s top');
  trace.tick(0.01, { points: [[1, 1], [2, 2]] });
  assert.equal(trace.state.points, trace.state.line, 'a line of another length is not this one');
  // the finds across the patch's ground, left to right and the panel's top the far side
  const spots = onGround(eye, c, 0.3);
  assert.equal(spots.length, BASKET_SPOTS.length);
  for (const o of spots) assert.equal(o[1], -0.3, 'on the ground');
  assert.ok(spots[0][0] < spots[2][0] && Math.abs(spots[2][0] - spots[0][0]) <= SPOTS_ACROSS, 'left to right as the eye stood');
  assert.ok(spots[1][2] > spots[3][2], 'the panel\'s top the far side');
  const herb = createHerbAct({ kind: 'basket' });
  herb.tick(0.01, { aim: { yaw: 1, pitch: 2 }, points: spots.map((o) => faceDeg(eye, markAt(c, o), c)) });
  assert.equal(herb.state.points.length, 5, 'the Basket\'s glint drawn where its spot lies');
  const steady = createHerbAct({ kind: 'steady', plants: 5 });
  steady.tick(0.01, { held: false, points: spots.map(() => [0, 0]) });
  assert.equal(steady.state.points.length, 5, 'the reticle\'s marks, kept for it alone');
});

test('TOOLS13: the Sickle takes a patch\'s plants nearest first and cuts each down as it is reaped; a let-go act stands them again', () => {
  const patch = { local: [10, 2, 10], slot: 1 };
  const c = [10, 2.3, 10];
  const plants = plantsOf(patch, [10, 3.7, 7], c);
  assert.equal(plants.length, 5);
  assert.deepEqual(plants.map((p) => p[1]), [-0.3, -0.3, -0.3, -0.3, -0.3], 'at the patch\'s ground');
  const flats = patchFlats(patch);
  for (const [dx, , dz, i] of plants) assert.deepEqual([10 + dx, 10 + dz], [flats[i][0], flats[i][2]]);
  const d = plants.map(([dx, , dz]) => Math.hypot(dx, 10 + dz - 7));
  assert.deepEqual(d, [...d].sort((a, b) => a - b), 'the nearest first');
  const a = { world: c, marks: plants, plantSize: { w: 1, h: 2 } };
  const m = reapMark(a, 0);
  assert.deepEqual([+m.at[1].toFixed(6), m.r], [+(2 + 2 * REAP_AT.up).toFixed(6), REAP_AT.across], 'up its stems, as wide as they are');
  assert.equal(reapMark(a, 9), null);
  const moved = [];
  const cut = createPlantCut({ renderer: { moveBillboardBatch: (b, centers) => moved.push(centers) } });
  const batch = {};
  cut.hold('h', batch, flats, { w: 1, h: 2 });
  assert.deepEqual([moved.length, cut.has('h'), cut.size('h')], [0, false, { w: 1, h: 2 }], 'whole until one is reaped');
  assert.equal(cut.to('h', plants.map((p) => p[3]), 2), true);
  const first = plants[0][3], second = plants[1][3];
  assert.deepEqual([moved.at(-1)[first][1], moved.at(-1)[second][1]], [2 - 3, 2 - 3], 'under the ground by their height and a metre');
  assert.equal(moved.at(-1).filter((p) => p[1] === 2).length, 3, 'the rest standing');
  assert.equal(cut.to('h', plants.map((p) => p[3]), 2), false, 'nothing new');
  cut.hold('h', {}, flats, { w: 1, h: 2 });
  assert.equal(moved.at(-1).filter((p) => p[1] === 2).length, 3, 'a batch stood again stands it cut');
  cut.undo('h');
  assert.equal(moved.at(-1).every((p) => p[1] === 2), true, 'let go: whole again');
  cut.forget([batch]);
  cut.clear();
  assert.equal(cut.has('h'), false);
});

test('TOOLS14: a struck tree shudders away from the one who struck it and settles; its trunk is as thick as the tree is tall, and its chips are the woodland\'s logs', () => {
  assert.equal(shakeAt(0), 0);
  assert.ok(shakeAt(0.25 / SHAKE.hz) > SHAKE.lean * 0.5, 'away first');
  assert.ok(shakeAt(0.75 / SHAKE.hz) < 0, 'then back');
  assert.equal(shakeAt(SHAKE.s), 0, 'settled');
  const sent = [];
  const shake = createTreeShake({ setShake: (v) => sent.push(v && [...v]) });
  shake.start([10, 0, 10], [10, 1.7, 7]);
  shake.frame(0.25 / SHAKE.hz);
  const [x, z, lx, lz] = sent.at(-1);
  assert.deepEqual([x, z], [10, 10]);
  assert.ok(lx > 0 && lz > 0 && lx > lz, 'across the striker\'s view to its right, and a little away');
  shake.frame(SHAKE.s);
  assert.deepEqual([sent.at(-1), shake.on], [null, false]);
  // its pixel's place kept: the world's origin moves under a shudder, and the shudder stays on its tree
  const entry0 = {};
  shake.start([10, 0, 10], [10, 1.7, 7], { entry: entry0, local: [10, 0, 10] });
  shake.frame(0.05, (e) => (e === entry0 ? [-800, 0, 0] : null));
  assert.deepEqual(sent.at(-1).slice(0, 2), [-790, 10], 'its root where its pixel stands now');
  shake.frame(SHAKE.s);
  const group = { size: { w: 4, h: 10 } };
  const entry = { forest: { groups: new Map([['g', group]]) } };
  assert.equal(treeTrunkRadius({ flat: { group: 'g', i: 0 } }, entry), 10 * TRUNK_R.share);
  assert.equal(treeTrunkRadius({ flat: { group: 'g', i: 0 } }, { forest: { groups: new Map([['g', { size: { w: 1, h: 2 } }]]) } }), TRUNK_R.min);
  assert.ok(treeTrunkRadius({ flat: { jungle: 0, js: 1 } }) > 0.5, 'a banyan\'s is thick');
  assert.equal(treeTrunkRadius({ flat: null }), 0.25);
  assert.deepEqual([CHIPS.archive, CHIPS.record], [GATHER_ART_ARCHIVE, GATHER_ART.chip], 'chips of fresh wood, the gathering\'s own picture');
});

// ---- the gathering hand in the gauntlets worn (tools/sprite-forge/fptools.py --armour)

test('TOOLS-SETS: the gathering hand is drawn in every set the fists wear, on the bare hand\'s one canvas', () => {
  assert.deepEqual(ARMOURED_TOOLS, ['gather'], 'the one tool that is a hand');
  const table = JSON.parse(readFileSync(`public/${toolTableFile('gather')}`, 'utf8'));
  for (const set of RUN_SETS) {
    for (const [state, n] of Object.entries(TOOL_FORGE.gather)) {
      for (let k = 0; k < n; k++) {
        const f = `public/${toolFrameFile('gather', state, k, set)}`;
        const { width, height, data } = readPng(readFileSync(f));
        assert.deepEqual([width, height], table[state].rect.slice(2), `${f}: the table's canvas`);
        let drawn = 0;
        for (let i = 3; i < data.length; i += 4) drawn += data[i] ? 1 : 0;
        assert.ok(drawn > 500, `${f}: the hand drawn (${drawn})`);
      }
    }
  }
  assert.deepEqual(toolForgeFiles('Iron'), Array.from({ length: TOOL_FORGE.gather.Reach }, (_, k) => toolFrameFile('gather', 'Reach', k, 'Iron')));
});

/** The tool hands over the build's frames and tables; `missing` paths fail; each upload kept with its picture. */
function gatherRig(missing = () => false) {
  const rgbAt = (i) => (i < 64 ? [i * 3, i * 2, i] : [i, i, i]);
  const pal = { getRed: (i) => rgbAt(i)[0], getGreen: (i) => rgbAt(i)[1], getBlue: (i) => rgbAt(i)[2], get: (i) => ({ r: rgbAt(i)[0], g: rgbAt(i)[1], b: rgbAt(i)[2] }) };
  const drawn = [], uploads = new Map();
  const renderer = { uploadTexture: (_k, key, c32) => (uploads.set(key, c32), key), drawScreenQuad: (tex) => drawn.push(tex) };
  const hands = createToolHands({
    renderer, palette: () => pal, root: 'http://x/', forge: true,
    fetch: async (u) => {
      const path = u.replace('http://x/', '');
      if (missing(path)) return { ok: false, status: 404 };
      return { ok: true, arrayBuffer: async () => new TextEncoder().encode(path).buffer, json: async () => JSON.parse(readFileSync(`public/${path}`, 'utf8')) };
    },
    decode: (bytes) => readPng(readFileSync(`public/${new TextDecoder().decode(bytes)}`)),
  });
  return { hands, drawn, uploads, pal };
}

test('TOOLS-SETS: the free hand in gauntlets wears the set\'s frames, dyed by them; a set that will not load leaves the bare hand, every frame', async () => {
  const iron = { hand: 'Iron', foot: null, handMaterial: ARMOR_MATERIAL.Iron, footMaterial: null };
  const dye = fistRecordLook(iron, 0).dye;
  const canvas = { width: 640, height: 400 };
  const basket = (armour) => [canvas, { tool: 'basket', state: 'Idle', frame: 0, free: { tool: 'gather', state: 'Reach', frame: 2 } }, { flipHorizontal: false, offsetHeight: 0, armour }];
  /** Draw until the hand's frames are in (each a real picture decoded and snapped), then once more. */
  const settled = async (rig, armour, want) => {
    for (let i = 0; i < 200 && !rig.drawn.includes(want); i++) {
      rig.hands.draw(...basket(armour));
      await new Promise((r) => setTimeout(r, 10));
    }
    rig.hands.draw(...basket(armour));
  };
  const { hands, drawn, uploads, pal } = gatherRig();
  await settled({ hands, drawn }, iron, `tool:gather:Iron:${dye}:Reach:2`);
  assert.deepEqual(drawn.slice(-2), ['tool:basket:Idle:0', `tool:gather:Iron:${dye}:Reach:2`], 'the Basket as ever, the hand in iron');
  const file = `public/${toolFrameFile('gather', 'Reach', 2, 'Iron')}`;
  const want = frameToColor32(snapForgeFrame(readPng(readFileSync(file)), pal), pal, dye);
  assert.deepEqual(uploads.get(`tool:gather:Iron:${dye}:Reach:2`).colors, want.colors, 'dyed as the fists\' gauntlets');
  const gap = gatherRig((path) => path === toolFrameFile('gather', 'Reach', 4, 'Iron'));
  const warn = console.warn;
  console.warn = () => {};
  try {
    await settled(gap, iron, 'tool:gather:Reach:2');
  } finally {
    console.warn = warn;
  }
  assert.equal(gap.drawn.at(-1), 'tool:gather:Reach:2', 'one of the set\'s frames missing: the bare hand');
  assert.ok(!gap.drawn.some((k) => k.includes(':Iron:')), 'never the set\'s');
  const bare = gatherRig();
  await settled(bare, null, 'tool:gather:Reach:2');
  assert.equal(bare.drawn.at(-1), 'tool:gather:Reach:2', 'no gauntlets: the bare hand');
});

// The life skills' tools in first person (src/combat/toolForge.js, src/combat/toolArt.js; tools/sprite-forge/fptools.py)
// and the Fishing Rod that is fishing's tool online in the Fishing-Net's place.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { readPng } from '../../tools/pngIO.mjs';
import {
  TOOL_FORGE, toolFrameFile, toolForgeFiles, toolFrameAt, rodHand, basketHand, clipFrame, playToolClip, toolClipHand,
  TOOL_CLIP_FPS, ROD_HAUL_FPS, sickleHandFrame, knifeHandFrame, castPoint, floatOf, FLOAT,
} from '../../src/combat/toolForge.js';
import { viewPoint, tipOnCanvas, lineCells, lineSag } from '../../src/combat/fishLine.js';
import { createToolHands } from '../../src/combat/toolArt.js';
import { FLY_S } from '../../src/systems/fishAct.js';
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

function online(fn) {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  globalThis.location = { search: '?online=1' };
  try { return fn(); } finally { if (had) Object.defineProperty(globalThis, 'location', had); else delete globalThis.location; }
}

test('TOOLS1: every tool\'s frames are served, each state\'s frames one canvas, anchored in the 320 x 200 screen', () => {
  assert.deepEqual(Object.keys(TOOL_FORGE), ['woodaxe', 'pickaxe', 'knife', 'sickle', 'spade', 'basket', 'rod']);
  assert.equal(toolForgeFiles().length, 2 * 6 + 2 * 6 + 6 + 5 + 18);
  assert.ok(existsSync('public/art/tools/rod/tips.json'), 'the rod\'s tips');
  const tips = JSON.parse(readFileSync('public/art/tools/rod/tips.json', 'utf8'));
  for (const [state, n] of Object.entries(TOOL_FORGE.rod)) assert.equal(tips[state]?.length, n, `a tip a ${state} frame`);
  for (const [tool, states] of Object.entries(TOOL_FORGE)) {
    for (const [state, n] of Object.entries(states)) {
      const sizes = Array.from({ length: n }, (_, k) => {
        const f = `public/${toolFrameFile(tool, state, k)}`;
        assert.ok(existsSync(f), f);
        const { width, height } = readPng(readFileSync(f));
        return `${width}x${height}`;
      });
      assert.equal(new Set(sizes).size, 1, `${tool} ${state}: one canvas for its frames`);
      const [w, h] = sizes[0].split('x').map(Number);
      assert.ok(w > 0 && w <= 320 && h > 0 && h <= 200, `${tool} ${state}: ${sizes[0]}`);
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
  assert.deepEqual([0, 1, 2, 3, 4].map((k) => rodHand({ phase: 'haul', haulS: k / ROD_HAUL_FPS }).frame), [0, 1, 2, 3, 0]);
  assert.deepEqual(rodHand(null), { tool: 'rod', state: 'Idle', frame: 0, line: null });
});

test('TOOLS4: the Basket takes each find in once, and the Spade\'s dig plays once and is gone', () => {
  const st = { finds: 0 };
  assert.deepEqual(basketHand(st, 10), { tool: 'basket', state: 'Idle', frame: 0 });
  st.finds = 1;
  assert.deepEqual(basketHand(st, 11), { tool: 'basket', state: 'Take', frame: 0 });
  assert.deepEqual(basketHand(st, 11 + 2.5 / TOOL_CLIP_FPS), { tool: 'basket', state: 'Take', frame: 2 });
  assert.deepEqual(basketHand(st, 12), { tool: 'basket', state: 'Idle', frame: 0 }, 'the take run out');
  assert.deepEqual(basketHand(undefined, 12), { tool: 'basket', state: 'Idle', frame: 0 });
  assert.equal(clipFrame('spade', 'Dig', -0.1), null);
  playToolClip('spade', 'Dig', 100);
  assert.deepEqual(toolClipHand(100.05), { tool: 'spade', state: 'Dig', frame: 0 });
  assert.deepEqual(toolClipHand(100 + 4.5 / TOOL_CLIP_FPS), { tool: 'spade', state: 'Dig', frame: 4 });
  assert.equal(toolClipHand(100 + 5 / TOOL_CLIP_FPS), null);
  assert.equal(toolClipHand(100.05), null, 'once');
});

test('TOOLS5: the tool hands draw nothing until a tool\'s frames are in, then its frame at the screen\'s bottom right at its own size, a left hand\'s mirrored but a one-way swing', async () => {
  const drawn = [];
  const renderer = { uploadTexture: (_k, key) => key, drawScreenQuad: (tex, rect, uv) => drawn.push([tex, rect, uv]) };
  const pal = { get: () => ({ r: 9, g: 9, b: 9 }), getRed: () => 9, getGreen: () => 9, getBlue: () => 9 };
  const asked = [];
  const pic = (w, h) => ({ width: w, height: h, data: new Uint8Array(w * h * 4).fill(200) });
  const hands = createToolHands({
    renderer, palette: () => pal, root: 'http://x/',
    fetch: async (u) => { asked.push(u); return { ok: true, arrayBuffer: async () => new ArrayBuffer(1) }; },
    decode: () => pic(40, 50),
  });
  const canvas = { width: 640, height: 400 };
  assert.equal(hands.draw(canvas, { tool: 'pickaxe', state: 'StrikeDown', frame: 2 }, { flipHorizontal: false, offsetHeight: 0 }), false, 'not in yet');
  await new Promise((r) => setTimeout(r, 10));
  assert.equal(asked.length, 6, 'every frame of the tool asked at once');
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

test('TOOLS6: the Fishing Rod - 604, on DFU\'s Staff\'s picture; online on the shelves and in the loot in the net\'s place, woven at the loom of a bolt and a plank; a net already owned still casts', () => {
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

test('TOOLS7: the Sickle reaps and the knife cuts through their acts - at rest till each begins, then a frame for its progress', () => {
  assert.deepEqual([0, 0.01, 0.5, 0.99, 1].map((p) => sickleHandFrame(p)), [{ state: 'Idle', frame: 0 }, { state: 'Reap', frame: 0 },
    { state: 'Reap', frame: 2 }, { state: 'Reap', frame: 4 }, { state: 'Reap', frame: 4 }]);
  assert.deepEqual([0, 0.3, 1].map((p) => knifeHandFrame(p)), [{ state: 'Idle', frame: 0 }, { state: 'Cut', frame: 1 }, { state: 'Cut', frame: 4 }]);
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
  const h0 = floatOf({ phase: 'haul', fill: 0, weight: 0.5 }, cast, 0), h1 = floatOf({ phase: 'haul', fill: 1, weight: 0.5 }, cast, 0);
  assert.ok(h1.at[2] < h0.at[2] && h0.sunk === 1, 'drawn in under the water');
  const left = floatOf({ phase: 'haul', fill: 0.5, weight: 0 }, cast, 0).at, right = floatOf({ phase: 'haul', fill: 0.5, weight: 1 }, cast, 0).at;
  assert.ok(Math.abs(left[0] - right[0]) > FLOAT.fight, 'the fish pulls it from side to side');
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

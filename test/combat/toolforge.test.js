// The life skills' tools in first person (src/combat/toolForge.js, src/combat/toolArt.js; tools/sprite-forge/fptools.py)
// and the Fishing Rod that is fishing's tool online in the Fishing-Net's place.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { readPng } from '../../tools/pngIO.mjs';
import {
  TOOL_FORGE, toolFrameFile, toolForgeFiles, toolFrameAt, rodHand, basketHand, clipFrame, playToolClip, toolClipHand,
  TOOL_CLIP_FPS, ROD_HAUL_FPS,
} from '../../src/combat/toolForge.js';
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
  assert.equal(toolForgeFiles().length, 2 * 6 + 2 + 6 + 5 + 18);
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
  assert.deepEqual(rodHand({ phase: 'wind', wind: 0 }), { tool: 'rod', state: 'Wind', frame: 0 });
  assert.deepEqual(rodHand({ phase: 'wind', wind: 1 }), { tool: 'rod', state: 'Wind', frame: 3 });
  assert.deepEqual([0, 0.3, 0.59].map((t) => rodHand({ phase: 'fly', t }).frame), [0, 2, 3]);
  assert.ok(FLY_S > 0.59);
  assert.deepEqual([0, 0.5, 1.0].map((done) => rodHand({ phase: 'wait', waitS: 10, waitLeft: 10 - done }).frame), [0, 0, 1]);
  assert.deepEqual([1, 0.5, 0].map((left) => rodHand({ phase: 'tug', tugS: 1, tugLeft: left }).frame), [0, 1, 2]);
  assert.deepEqual([0, 1, 2, 3, 4].map((k) => rodHand({ phase: 'haul', haulS: k / ROD_HAUL_FPS }).frame), [0, 1, 2, 3, 0]);
  assert.deepEqual(rodHand(null), { tool: 'rod', state: 'Idle', frame: 0 });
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

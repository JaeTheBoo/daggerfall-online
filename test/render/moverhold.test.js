// A lamp whose movers did not change keeps the faces it drew (render/shadowPass.js _moversSame). Under Steady shadows
// every lamp with a mover in reach copied its cache over its live faces and drew its movers again, every frame - the
// player's card standing still, a townsman idling where he stands - and a still mover draws the very texels it found.
//
// THE PICTURE IS THE ORACLE. A twin renderer is fed the same story with the hold off (SHADOW_TUNING.moverHold false:
// every due redraw drawn), and every live face of every lamp must hold, frame after frame, what the twin's holds. Each
// layer's contents are modelled from the GL calls (perfface.test.js's model): a clear empties a layer, the copy draw
// sets a live layer to its cache layer, a depth draw adds itself - named by its program, its vertex array, its range,
// its picture and every uniform its program holds, the face's matrix among them. The story stands the card and a
// townsman still, turns the camera, animates and walks him, nudges a lamp by less than the still epsilon, and turns the
// retro mip maps off and on; a gib and a crate stand by a third lamp, movers no memo can name.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { Renderer, WORLD_FRAME } from '../../src/render/renderer.js';
import { EL_LANE } from '../../src/render/enhancedLighting.js';
import { SHADOW_TUNING } from '../../src/render/shadowPass.js';
import { setValue, getBool, getInt } from '../../src/systems/settings/settings.js';
import { retroFrameConfig } from '../../src/systems/retroMode.js';

const I = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
const at = (x, y, z) => new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, y, z, 1]);
const GL = { TEXTURE0: 33984, TEXTURE_2D: 3553, TEXTURE_2D_ARRAY: 35866, TRIANGLES: 4, LESS: 513, ALWAYS: 519, DEPTH_BUFFER_BIT: 256, COLOR_BUFFER_BIT: 16384, READ_FRAMEBUFFER: 36008, DRAW_FRAMEBUFFER: 36009, FRAMEBUFFER: 36160 };

function recordingGl() {
  const calls = [];
  let ids = 0;
  const gl = new Proxy({}, {
    get(_, key) {
      if (key in GL) return GL[key];
      if (key === 'getProgramParameter' || key === 'getShaderParameter') return () => true;
      if (key === 'getUniformLocation') return (_p, name) => name;
      if (key === 'getAttribLocation') return () => 0;
      if (key === 'createShader' || key === 'createProgram' || key === 'createBuffer' || key === 'createVertexArray'
        || key === 'createTexture' || key === 'createFramebuffer' || key === 'createRenderbuffer') return () => ({ id: ++ids });
      if (key === 'getParameter') return () => new Float32Array(4);
      if (typeof key === 'string' && key.toUpperCase() === key) return 1;
      return (...args) => { calls.push([key, ...args.map((arg) => (ArrayBuffer.isView(arg) ? Array.from(arg) : arg))]); };
    },
  });
  return { calls, canvas: { getContext: () => gl, clientWidth: 320, clientHeight: 200, width: 320, height: 200 } };
}

/** The depth layers' contents from the calls ('L<n>' live, 'C<n>' cache: a Set of draw names), and each live layer's
 *  work this frame (draws and copies). */
function model(sp) {
  const content = new Map(), uniforms = new Map();
  let prog = null, fbo = null, vao = null, layer = null, unit = GL.TEXTURE0, picture = null;
  const role = (p) => Object.keys(sp.programs).find((key) => sp.programs[key]?.p === p) ?? 'other';
  return {
    content,
    feed(calls) {
      const names = new Map();
      sp.pointFbos.forEach((fb, i) => names.set(fb, `L${i}`));
      (sp.cacheFbos ?? []).forEach((fb, i) => names.set(fb, `C${i}`));
      const work = new Map();
      const note = (what) => { if (fbo?.[0] !== 'L') return; const w = work.get(fbo) ?? { draws: 0, copies: 0 }; w[what]++; work.set(fbo, w); };
      for (const [key, ...args] of calls) {
        if (key === 'useProgram') prog = args[0];
        else if (key === 'bindFramebuffer' && args[0] === GL.FRAMEBUFFER) fbo = names.get(args[1]) ?? null;
        else if (key === 'bindVertexArray') vao = args[0];
        else if (key === 'activeTexture') unit = args[0];
        else if (key === 'bindTexture' && args[0] === GL.TEXTURE_2D && unit === GL.TEXTURE0) picture = args[1];
        else if (key === 'uniform1i' && args[0] === 'uLayer') layer = args[1];
        else if (key.startsWith('uniform') && prog) {
          if (!uniforms.has(prog)) uniforms.set(prog, new Map());
          uniforms.get(prog).set(args[0], JSON.stringify(args.slice(1)));
        } else if (key === 'clear' && fbo) content.set(fbo, new Set());
        else if (key === 'drawArrays' && prog === sp.programs.copy.p && fbo) { content.set(fbo, new Set(content.get(`C${layer}`) ?? [])); note('copies'); }
        else if ((key === 'drawElements' || key === 'drawArrays') && fbo) {
          const held = [...(uniforms.get(prog) ?? new Map())].map(([name, value]) => `${name}=${value}`).sort().join(' ');
          const sampled = ['bb', 'meshCutout', 'meshGlass', 'bodyCut', 'charCut'].includes(role(prog)) ? picture?.id : '-';   // a depth draw that reads no picture is blind to the one bound
          const name = `${role(prog)} ${vao?.id} ${args.join(',')} ${sampled} ${held}`;
          if (!content.has(fbo)) content.set(fbo, new Set());
          content.get(fbo).add(name);
          note('draws');
        }
      }
      return work;
    },
  };
}

/** One renderer of the story: a room, three lamps, the player's card, a townsman, a gib and a crate. */
function world() {
  const { calls, canvas } = recordingGl();
  const r = new Renderer(canvas);
  r.setLightingLane(EL_LANE);
  for (const key of ['1_1', '201_1', '201_2', '202_1']) r.textures.set(key, { id: `t${key}` });
  r.setLighting(new Float32Array([0.12, 0.12, 0.12]), 0);
  const walls = { vao: { id: 'vao-room' }, buffers: [], bounds: new Float32Array([0, 2, 0, 40]), subMeshes: [{ textureArchive: 1, textureRecord: 1, startIndex: 0, primitiveCount: 2 }] };
  const crate = { vao: { id: 'vao-crate' }, buffers: [], bounds: new Float32Array([0, 0.5, 0, 0.6]), subMeshes: [{ textureArchive: 1, textureRecord: 1, startIndex: 0, primitiveCount: 2 }] };
  const card = { archive: 201, record: 1, vao: { id: 'vao-card' }, indexCount: 6, size: { w: 0.8, h: 1.8 }, origin: [0, 0, 0], bounds: new Float32Array([0, 0.9, 0, 1]), selfCard: true };
  const man = { archive: 201, record: 1, vao: { id: 'vao-man' }, indexCount: 6, size: { w: 0.8, h: 1.8 }, origin: [2, 0, 1], bounds: new Float32Array([0, 0.9, 0, 1]) };
  const gib = { archive: 202, record: 1, vao: { id: 'vao-gib' }, indexCount: 6, size: { w: 0.6, h: 0.6 }, origin: null, bounds: new Float32Array([-30, 0.3, 0, 0.5]), _dyn: true };
  const post = { vao: { id: 'vao-post' }, buffers: [], bounds: new Float32Array([0, 1, 0, 0.3]), subMeshes: [{ textureArchive: 1, textureRecord: 1, startIndex: 0, primitiveCount: 2 }] };
  return { r, sp: r.shadows, calls, m: model(r.shadows), walls, crate, card, man, gib, post };
}

test('a lamp whose movers did not change keeps the faces it drew, and every face of every lamp holds every frame what the redraw would have drawn - a still card and townsman held, the camera turned, the townsman animated and walking, a lamp nudged under the still epsilon, the retro mip maps switched (the base: the card\'s lamps redrawn every frame)', () => {
  const was = { override: SHADOW_TUNING.override, hold: SHADOW_TUNING.moverHold, mode: getInt('Video', 'RetroRenderingMode', 0, 2), mips: getBool('Video', 'UseMipMapsInRetroMode') };
  SHADOW_TUNING.override = true;   // Steady shadows, the default: every lamp with a mover redraws every frame
  try {
    const subject = world(), twin = world();
    const lights = new Float32Array([1, 2.5, 0, 12, -1, 2.5, 0, 12, 30, 2.5, 0, 12, -30, 2.5, 0, 12]);   // the crate's lamp and the gib's, past every face of the card's two
    const colors = new Float32Array(12).fill(1);
    const up = new Float32Array([0, 1, 0]), camRight = new Float32Array([1, 0, 0]);
    let crateX = 30.5, frames = 0, checked = 0, postOn = false;
    const slotOf = (sp, light) => [...sp.shadowIndex].indexOf(light);
    const work = (w, sp, light) => {
      const k = slotOf(sp, light);
      let draws = 0, copies = 0;
      for (let face = 0; face < 6; face++) { const v = w.get(`L${k * 6 + face}`); if (v) { draws += v.draws; copies += v.copies; } }
      return { draws, copies };
    };
    const step = (one, hold, change) => {
      SHADOW_TUNING.moverHold = hold;
      one.r.setPointLights(lights, colors);
      one.calls.length = 0;
      one.r.beginFrame(I, I, new Float32Array([0.45, 0.8, 0.35]), WORLD_FRAME);   // the maps, from the last frame's records
      const w = one.m.feed(one.calls);
      change(one);   // what this frame draws - its maps' casters on the next
      one.r.drawMesh(one.walls, I, null);
      one.r.drawMesh(one.crate, at(crateX, 0, 1), null);
      if (postOn) one.r.drawMesh(one.post, at(0.5, 0, -2), null);
      one.r.drawBillboards([one.card], camRight, up);
      one.r.drawBillboards([one.man, one.gib], new Float32Array([1, 0, 0]), up);
      one.r.drawScreenQuad({ id: 'ui' }, { x: 0, y: 0, w: 10, h: 10 });
      return w;
    };
    /** A frame of both: its maps drawn from what the last one drew, `change` made to what this one draws. Every live
     *  layer of the subject holds what the twin's holds; answers both renderers' work on the three lamps. */
    const frame = (label, change = () => {}) => {
      const mine = step(subject, true, change), theirs = step(twin, false, change);
      crateX += 0.01;   // the crate never stops: a solid, which no memo names; the gib's corners are its own to rewrite
      frames++;
      assert.deepEqual([...subject.sp.shadowIndex], [...twin.sp.shadowIndex], `${label}: the same lamps in the same slots`);
      assert.deepEqual([...subject.sp.pointParams], [...twin.sp.pointParams], `${label}: read from the same places`);
      for (let n = 0; n < 72; n++) {
        const got = [...(subject.m.content.get(`L${n}`) ?? [])].sort(), want = [...(twin.m.content.get(`L${n}`) ?? [])].sort();
        assert.deepEqual(got, want, `${label}: live layer ${n} holds what the redraw would have drawn`);
        if (want.length) checked++;
      }
      const lampWork = [0, 1, 2, 3].map((light) => work(mine, subject.sp, light)), twinWork = [0, 1, 2, 3].map((light) => work(theirs, twin.sp, light));
      if (frames > 2) for (const light of [2, 3]) assert.ok(lampWork[light].draws > 0 && twinWork[light].draws > 0, `${label}: lamp ${light} (the crate's, the still gib's) redraws every frame, in both`);
      return { lampWork, twinWork };
    };
    const held = (label, w) => {
      for (const light of [0, 1]) {
        assert.deepEqual(w.lampWork[light], { draws: 0, copies: 0 }, `${label}: the card's lamp ${light} keeps its faces (the base: redrawn)`);
        assert.ok(w.twinWork[light].draws > 0, `${label}: where the redraw draws the card again`);
      }
    };
    const redrawn = (label, w, lamps = [0, 1]) => { for (const light of lamps) assert.ok(w.lampWork[light].draws > 0, `${label}: lamp ${light} redraws`); };
    const turnTo = (angle) => (one) => { if (one === subject) { camRight[0] = Math.cos(angle); camRight[2] = Math.sin(angle); } };
    for (let f = 0; f < 3; f++) frame(`settle ${f}`);
    // the townsman's look changes where he stands - an idler, a mover for good - and the caches let him go
    frame('the townsman idles', (one) => { one.man.record = 2; });
    frame('and idles back', (one) => { one.man.record = 1; });
    frame('his picture back');
    for (let f = 0; f < 8; f++) held(`still ${f}`, frame(`still ${f}`));
    // the camera turns: the card casts as it is drawn, so each frame it is another card
    frame('the camera turns', turnTo(0.1));
    for (let f = 1; f <= 3; f++) redrawn(`the camera turning ${f}`, frame(`the camera turning ${f}`, f < 3 ? turnTo(0.1 * (f + 1)) : undefined));
    for (let f = 0; f < 4; f++) held(`still again ${f}`, frame(`still again ${f}`));
    frame('the townsman animates', (one) => { one.man.record = 2; });
    redrawn('his new frame drawn', frame('his new frame drawn'));
    for (let f = 0; f < 4; f++) held(`on his new frame ${f}`, frame(`on his new frame ${f}`));
    frame('the townsman sets off', (one) => { one.man.origin = [2, 0, 1.05]; });
    for (let f = 1; f <= 3; f++) redrawn(`the townsman walks ${f}`, frame(`the townsman walks ${f}`, f < 3 ? (one) => { one.man.origin = [2, 0, 1 + 0.05 * (f + 1)]; } : undefined));
    for (let f = 0; f < 4; f++) held(`he stops ${f}`, frame(`he stops ${f}`));
    // a lamp moved by less than the still epsilon: no change to its cache, but its faces are drawn from where it is
    lights[0] += 5e-4;
    redrawn('a lamp nudged', frame('a lamp nudged'), [0]);
    for (let f = 0; f < 3; f++) held(`after the nudge ${f}`, frame(`after the nudge ${f}`));
    // the retro mip maps off: a flat's cut reads its picture through the chain the renderer applied this frame
    setValue('Video', 'RetroRenderingMode', 1); setValue('Video', 'UseMipMapsInRetroMode', false);
    assert.equal(retroFrameConfig()?.mipmaps, false, 'retro mode on, without its mip maps');
    redrawn('the mip maps off', frame('the mip maps off'));
    for (let f = 0; f < 3; f++) held(`under retro ${f}`, frame(`under retro ${f}`));
    setValue('Video', 'RetroRenderingMode', 0);
    redrawn('the mip maps on again', frame('the mip maps on again'));
    held('and held again', frame('and held again'));
    // a still post set down by the card: the caches rebuilt round it - and the faces with them, never held over the old
    frame('a post set down', () => { postOn = true; });
    redrawn('the caches rebuilt for it', frame('the caches rebuilt for it'));
    for (let f = 0; f < 3; f++) held(`beside the post ${f}`, frame(`beside the post ${f}`));
    // the townsman goes in: the memo ends sooner, every value it keeps the same
    frame('the townsman goes in', (one) => { one.man.conceal = true; });
    redrawn('his shadow taken off', frame('his shadow taken off'));
    for (let f = 0; f < 3; f++) held(`the card alone ${f}`, frame(`the card alone ${f}`));
    assert.ok(checked >= 15 * frames, `every lamp's faces compared, every frame (${checked} over ${frames} frames)`);
  } finally {
    SHADOW_TUNING.override = was.override; SHADOW_TUNING.moverHold = was.hold;
    setValue('Video', 'RetroRenderingMode', was.mode); setValue('Video', 'UseMipMapsInRetroMode', was.mips);
  }
});

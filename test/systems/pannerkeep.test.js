// A positional one-shot - another player's step, a blow, a cast - was born with a new panner, and a new HRTF panner
// builds its kernels: a third of a millisecond a sound in a crowd. A one-shot's panner is let go with its chain at its
// end, as before, and then kept for the next one-shot, which sets every value a source reads of it. These hold that
// a kept panner is taken again with the new sound's own place and distance law, that one still sounding or still
// moved with the ear is never taken, that another context's is never taken, and that no more are kept than the cap.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { AudioEngine, PANNERS_KEPT, PANNING_MODEL, REAL_VOICES } from '../../src/systems/audio.js';

/** An engine on a fake context that keeps what it makes; `at(t)` moves its clock. */
function stage() {
  const made = { sources: [], panners: [] };
  let now = 0;
  const param = (v = 0) => ({ value: v, setValueAtTime(x) { this.value = x; }, linearRampToValueAtTime() {}, cancelScheduledValues() {} });
  const node = (o = {}) => ({ connect(n) { this.to = n; this.gone = false; return n; }, disconnect() { this.gone = true; this.to = null; }, ...o });
  const context = () => {
    const ctx = {
      state: 'running', destination: node(), listener: { setPosition() {}, setOrientation() {} }, get currentTime() { return now; },
      createBufferSource() { const src = node({ context: ctx, playbackRate: param(1), start() {}, stop() {} }); made.sources.push(src); return src; },
      createGain() { return node({ gain: param(1), context: ctx }); },
      createPanner() { const p = node({ context: ctx, positionX: param(), positionY: param(), positionZ: param() }); made.panners.push(p); return p; },
      createBuffer(ch, len, rate) { const d = new Float32Array(len); return { numberOfChannels: ch, length: len, sampleRate: rate, duration: len / rate, getChannelData: () => d }; },
    };
    return ctx;
  };
  const e = new AudioEngine();
  e.ctx = context(); e.enabled = true;
  e.registerSamples('step', new Float32Array(2205), 22050);   // a tenth of a second
  e.setListener([0, 0, 0], [0, 0, -1]);
  const panOf = (src) => src.to.to;
  return { e, made, context, panOf, at: (t) => { now = t; }, end: (src) => src.onended() };
}

test('a one-shot\'s panner is let go at its end and taken by the next one-shot, with that sound\'s own place and distance law', () => {
  const { e, made, panOf, end } = stage();
  e.play3d('step', [3, 0, 4], 1, { refDistance: 2, maxDistance: 60, distanceModel: 'linear' });
  e.play3d('step', [1, 0, 0], 1);
  assert.equal(made.panners.length, 2, 'two sounding at once: a panner each');
  const [first, second] = made.sources, pan = panOf(first);
  end(first);
  assert.ok(first.gone && first.to === null && pan.gone, 'its chain let go, the panner with it');
  e.play3d('step', [-7, 2, 5], 0.5, { refDistance: 9, maxDistance: 300, distanceModel: 'inverse' });
  assert.equal(made.panners.length, 2, 'no panner made: the one let go is taken');
  const third = made.sources[2];
  assert.equal(panOf(third), pan);
  assert.notEqual(panOf(third), panOf(second), 'never one still sounding');
  assert.equal(pan.gone, false, 'wired into the bus again');
  const fresh = stage();
  fresh.e.play3d('step', [-7, 2, 5], 0.5, { refDistance: 9, maxDistance: 300, distanceModel: 'inverse' });
  const want = fresh.panOf(fresh.made.sources[0]);
  const read = (p) => [p.panningModel, p.distanceModel, p.refDistance, p.maxDistance, p.rolloffFactor, p.positionX.value, p.positionY.value, p.positionZ.value];
  assert.deepEqual(read(pan), read(want), 'every value a source reads of it is the new sound\'s, as a new panner\'s would be');
  assert.equal(pan.panningModel, PANNING_MODEL);
  // the voice a scene can take back is kept the same way
  end(second); end(third);
  const h = e.play3dVoice('step', [0, 0, 2], 1);
  assert.ok(h);
  assert.equal(made.panners.length, 2, 'play3dVoice takes a kept one too');
});

test('a far shot\'s panner is not kept while the ear still moves it; another context\'s is never taken; no more are kept than the cap', () => {
  const { e, made, context, at, end } = stage();
  e.play3d('step', [0, 0, 50], 1, { far: true });
  end(made.sources[0]);   // cut short (a steal's stop): its clip has not run out, so the listener still places its panner
  e.play3d('step', [1, 0, 0], 1);
  assert.equal(made.panners.length, 2, 'the far shot\'s panner is not handed to another sound');
  // a crowd's burst: every real voice sounding, then all ended - each panner kept, none over the cap
  at(1);
  for (let i = 0; i < REAL_VOICES + 30; i++) e.play3d('step', [i % 7, 0, 1], 1);
  for (const s of made.sources) if (s.onended) end(s);
  assert.ok(e._panFree.length > 0 && e._panFree.length <= PANNERS_KEPT, `kept ${e._panFree.length}, at most ${PANNERS_KEPT}`);
  assert.equal(new Set(e._panFree).size, e._panFree.length, 'each kept once');
  const before = made.panners.length;
  e.play3d('step', [1, 0, 0], 1);
  assert.equal(made.panners.length, before, 'and taken again');
  // the page's context made anew: what the old one's kept is not this one's to wire
  e.ctx = context();
  e.setListener([0, 0, 0], [0, 0, -1]);
  e.play3d('step', [1, 0, 0], 1);
  assert.equal(made.panners.length, before + 1, 'a new context makes its own');
  assert.equal(made.panners.at(-1).context, e.ctx);
  // a sound of the context before, ending after the page's context was made anew, is not kept for the new one
  const ctxB = context();
  e.play3d('step', [2, 0, 0], 1);
  const old = made.sources.at(-1), oldPan = old.to.to;
  e.ctx = ctxB;
  e.setListener([0, 0, 0], [0, 0, -1]);
  old.onended();
  e.play3d('step', [1, 0, 0], 1);
  assert.notEqual(made.sources.at(-1).to.to, oldPan, 'a panner of the context before is not taken');
  assert.equal(made.sources.at(-1).to.to.context, ctxB);
});

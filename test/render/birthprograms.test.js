// The renderer's constructor reads the link of each of its first programs at once, and on a cold shader cache that
// held the page's thread for their compile before anything was drawn. render/birthPrograms.js starts them on the
// canvas's context before the renderer is made and waits by asking. These hold that its list is the constructor's own,
// that the wait reads no link and ends when the driver says done, that the constructor then compiles none of its own,
// and that the page's entry takes this door before it makes the renderer.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { stateGl, E } from '../retroGl.mjs';
import { Renderer, birthPrograms, CONTEXT_ATTRIBUTES } from '../../src/render/renderer.js';
import { birthProgramsBuilt, BIRTH_WAIT_MS } from '../../src/render/birthPrograms.js';

const COMPLETION_STATUS_KHR = 0x91B1;
const keyOf = ([vs, fs]) => `${vs}\0${fs}`;
const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
/** stateGl's context, every link and every LINK_STATUS read recorded; `ext` false: a browser that cannot say. */
function recordingGl({ complete = () => true, ext = true, lost = () => false } = {}) {
  const { canvas, gl: inner } = stateGl();
  const linked = [], read = [], asked = [];
  const gl = new Proxy(inner, {
    get(target, key) {
      if (key === 'getExtension') return (name) => (name === 'KHR_parallel_shader_compile' ? (ext ? { COMPLETION_STATUS_KHR } : null) : target.getExtension(name));
      if (key === 'isContextLost') return () => lost();
      if (key === 'linkProgram') return (p) => { linked.push(p); return target.linkProgram(p); };
      if (key === 'getProgramParameter') {
        return (p, name) => {
          if (name === COMPLETION_STATUS_KHR) return complete(p);
          if (name === E.LINK_STATUS) read.push(p);
          return target.getProgramParameter(p, name);
        };
      }
      return target[key];
    },
  });
  canvas.getContext = (id, attributes) => { asked.push([id, attributes]); return gl; };
  const pair = (p) => keyOf([p.shaders[0]?.src, p.shaders[1]?.src]);
  return { canvas, gl, linked, read, asked, pair };
}
const tick = () => new Promise((res) => setImmediate(res));

test('the list is the constructor\'s own: every program it reads at its birth, and written as it starts them', () => {
  const rec = recordingGl();
  new Renderer(rec.canvas);
  const read = new Set(rec.read.map(rec.pair));
  const listed = birthPrograms().map(keyOf);
  assert.equal(new Set(listed).size, listed.length, 'each once');
  assert.deepEqual([...read].sort(), [...listed].sort(), 'the links a new renderer reads are the list, and no other');
  const text = src('src/render/renderer.js');
  const start = /if \(parallelCompile\(gl\)\) startPrograms\(gl, (\[[^\n]*\])\);\n\s+this\._classicSet = this\._buildWorldSet\(CLASSIC_SET\);/.exec(text);
  assert.ok(start, 'the constructor starts its programs before it builds the first');
  assert.ok(text.includes(`export const birthPrograms = () => ${start[1]};`), 'the list is that start\'s, to the letter');
  // and the context it is started on is the one the constructor asks for
  assert.ok(text.includes('const gl = canvas.getContext(\'webgl2\', { antialias: false, powerPreference: \'high-performance\' });'));
  assert.deepEqual({ ...CONTEXT_ATTRIBUTES }, { antialias: false, powerPreference: 'high-performance' });
  assert.ok(Object.isFrozen(CONTEXT_ATTRIBUTES));
});

test('the wait starts the list once, reads no link while the driver compiles, ends when it says done, and the renderer then compiles none of its own', async () => {
  let done = false;
  const rec = recordingGl({ complete: () => done });
  const turns = [];
  let answer = null;
  const going = birthProgramsBuilt(rec.canvas, () => new Promise((res) => turns.push(res))).then((a) => { answer = a; });
  for (let i = 0; i < 5; i++) { await tick(); turns.shift()?.(); }
  assert.equal(answer, null, 'still waiting');
  assert.deepEqual(rec.asked[0], ['webgl2', CONTEXT_ATTRIBUTES], 'the constructor\'s own ask of the canvas');
  assert.deepEqual(rec.linked.map(rec.pair), birthPrograms().map(keyOf), 'the list, started in its order, each once');
  assert.equal(rec.read.length, 0, 'not one link read: the page\'s thread is never held');
  done = true;
  for (let i = 0; i < 4 && answer === null; i++) { turns.shift()?.(); await tick(); }
  await going;
  assert.equal(answer, true);
  const linked = rec.linked.length;
  const r = new Renderer(rec.canvas);
  assert.equal(r.gl, rec.gl, 'the renderer on the same context');
  assert.equal(rec.linked.length, linked, 'the constructor compiled nothing: it took each program started');
  assert.equal(rec.read.length, birthPrograms().length, 'and read each link, made');
});

test('programs done at the first ask take no turn; where it cannot ask or has no context it starts nothing; a stuck driver and a lost context end the wait', async () => {
  const ready = recordingGl();
  let turns = 0;
  assert.equal(await birthProgramsBuilt(ready.canvas, async () => { turns++; }), true);
  assert.equal(turns, 0);
  const plain = recordingGl({ ext: false });
  assert.equal(await birthProgramsBuilt(plain.canvas, async () => { turns++; }), false, 'no way to ask');
  assert.equal(plain.linked.length, 0, 'nothing started: a link queued ahead would hold the constructor\'s first read');
  assert.equal(await birthProgramsBuilt({ getContext: () => null }, async () => { turns++; }), false, 'no context: the constructor says so itself');
  assert.equal(turns, 0);
  const stuck = recordingGl({ complete: () => false });
  let now = 500, asked = 0;
  assert.equal(await birthProgramsBuilt(stuck.canvas, async () => { asked++; now += BIRTH_WAIT_MS / 4; }, () => now), true);
  assert.equal(asked, 4, 'four turns of a quarter of the wait, and no more');
  assert.ok(BIRTH_WAIT_MS >= 10_000 && BIRTH_WAIT_MS <= 60_000);
  let gone = false, lostTurns = 0;
  const lost = recordingGl({ complete: () => false, lost: () => gone });
  await birthProgramsBuilt(lost.canvas, async () => { lostTurns++; gone = true; });
  assert.equal(lostTurns, 1, 'one turn, then the context was gone');
});

test('the page\'s entry takes this door behind an import of its own, after the shell\'s count and before it makes the renderer', () => {
  const main = src('src/main.js');
  const door = main.indexOf('await import(\'./render/birthPrograms.js\').then((m) => m.birthProgramsBuilt(canvas)).catch(() => {});');
  assert.ok(door > 0, 'awaited, and a fault in it never stops the boot');
  assert.ok(main.indexOf('gpuTrailOn(canvas') < door && door < main.indexOf('const renderer = new Renderer(canvas);'));
  assert.ok(!/^import [^\n]*birthPrograms/m.test(main), 'never on the entry\'s static reach');
});

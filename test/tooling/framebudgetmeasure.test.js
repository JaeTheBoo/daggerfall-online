import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { measureFunction, compare, functionRange } from '../../tools/frameBudget.mjs';

const SRC = `export function other() { return 1; }
export function boot() {
  function frame(dt) {
    let a = 0, b = 1, c = 2;
    for (let i = 0; i < dt; i++) { a += b * c; b -= a; c += i; }
    return a + b + c;
  }
  return frame;
}
`;

test('measures the frame function inside a host and flags an over-ceiling frame', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'framebudget-'));
  try {
    const file = join(dir, 'fixture.js');
    writeFileSync(file, SRC);
    const m = await measureFunction(file, 'frame');
    assert.ok(m.bytes > 0 && m.bytes < 1000, `bytes ${m.bytes}`);
    assert.ok(m.regs > 0, `regs ${m.regs}`);
    const under = compare('fixture', m, { bytes: m.bytes, registers: m.regs });
    assert.deepEqual(under.map((r) => r[3]), [false, false]);
    const over = compare('fixture', m, { bytes: m.bytes - 1, registers: m.regs - 1 });
    assert.deepEqual(over.map((r) => r[3]), [true, true]);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('refuses a file without exactly one frame function', () => {
  assert.throws(() => functionRange('export function a() {}', 'frame'), /expected 1/);
});

// A checkout of the whole history fetches commits and trees only (filter: blob:none). The repository's old files are
// far larger than a hosted runner's free disk, and a full clone of them fails the job before its first step runs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

const WORKFLOWS = new URL('../../.github/workflows/', import.meta.url);

/** The `with:` keys around a line: the neighbouring lines at its indentation, comments skipped. */
function withBlockAround(lines, index) {
  const indent = /^ */.exec(lines[index])[0].length;
  const sameBlock = (line) => line.trim().startsWith('#') || (/^ */.exec(line)[0].length === indent && line.trim() !== '');
  let first = index;
  while (first > 0 && sameBlock(lines[first - 1])) first--;
  let last = index;
  while (last < lines.length - 1 && sameBlock(lines[last + 1])) last++;
  return lines.slice(first, last + 1);
}

test('every whole-history checkout skips the old files - a full clone fills the runner\'s disk', () => {
  const fullHistoryCheckouts = [];
  for (const file of readdirSync(WORKFLOWS).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(new URL(file, WORKFLOWS), 'utf8').split('\n');
    lines.forEach((line, index) => {
      if (!/^\s*fetch-depth: 0\b/.test(line)) return;
      fullHistoryCheckouts.push(file);
      const block = withBlockAround(lines, index);
      assert.ok(block.some((key) => /^\s*filter: blob:none\b/.test(key)), `${file}:${index + 1} fetches the whole history with every old file`);
    });
  }
  for (const file of ['deploy.yml', 'release-desktop.yml', 'release-notes.yml']) {
    assert.ok(fullHistoryCheckouts.includes(file), `${file} no longer reads the whole history - is this test still looking?`);
  }
});

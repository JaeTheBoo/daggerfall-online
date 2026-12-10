// The boot-order guard of tools/hostMove.mjs: a group's names exist from where it stood, so code before that line
// must not read one. Each fixture is a host and a group; the tool runs as the CLI in a scratch directory.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, existsSync, rmSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { pathToFileURL, fileURLToPath } from 'node:url';

const TOOL = fileURLToPath(new URL('../../tools/hostMove.mjs', import.meta.url));

const HOSTS = {
  // a group function is called at boot above the group: hoisted before the move, unset after it
  plain: `export async function host() {
  const log = [];
  log.push(grpEarly());
  const x = 1;
  function grpEarly() { return 'early'; }
  const grpMark = 'm';
  log.push(x, grpMark);
  return log;
}
`,
  // a hoisted function that stays reads a group name, and boot above the group calls it
  hoistedCaller: `export async function host() {
  const log = [];
  log.push(caller());
  function caller() { return grpNaval(); }
  const grpTag = 'n';
  function grpNaval() { return 'naval' + grpTag; }
  return log;
}
`,
  // the one read sits in a const arrow declared after boot's last await before the group
  ruleOk: `export async function host() {
  const log = [];
  await null;
  const caller = () => grpNaval();
  log.push('mid');
  const grpTag = 'n';
  function grpNaval() { return 'naval' + grpTag; }
  log.push(caller());
  return log;
}
`,
  // the reader is a hoisted function that a callback made before boot's await names
  ruleHoisted: `export async function host() {
  const log = [];
  const later = Promise.resolve().then(() => log.push(caller()));
  await null;
  function caller() { return grpNaval(); }
  const grpTag = 'n';
  function grpNaval() { return 'naval' + grpTag; }
  await later;
  return log;
}
`,
  // a callback made before boot's await names the group function itself: it may run while boot waits
  wait: `export async function host() {
  const log = [];
  const later = Promise.resolve().then(() => log.push(grpNaval()));
  await null;
  const grpTag = 'n';
  function grpNaval() { return 'naval' + grpTag; }
  await later;
  return log;
}
`,
  // as ruleOk, but code before the group reaches the arrow through an object
  ruleReach: `export async function host() {
  const log = [];
  await null;
  const caller = () => grpNaval();
  const relay = { go: caller };
  log.push(relay.go());
  const grpTag = 'n';
  function grpNaval() { return 'naval' + grpTag; }
  return log;
}
`,
  // the read sits in a callback inside an object, made after boot's last await: nothing made yet can run at a wait
  lateCallback: `export async function host() {
  const log = [];
  await null;
  const hooks = { go: () => grpNaval() };
  const grpTag = 'n';
  function grpNaval() { return 'naval' + grpTag; }
  log.push(hooks.go());
  return log;
}
`,
  // as ruleOk, but the arrow is declared before boot's await
  ruleAwait: `export async function host() {
  const log = [];
  const caller = () => grpNaval();
  await null;
  const grpTag = 'n';
  function grpNaval() { return 'naval' + grpTag; }
  log.push(caller());
  return log;
}
`,
};
const GROUPS = {
  plain: 'grpEarly,grpMark',
  hoistedCaller: 'grpTag,grpNaval',
  ruleOk: 'grpTag,grpNaval',
  ruleHoisted: 'grpTag,grpNaval',
  wait: 'grpTag,grpNaval',
  ruleReach: 'grpTag,grpNaval',
  lateCallback: 'grpTag,grpNaval',
  ruleAwait: 'grpTag,grpNaval',
};

const setup = (id) => {
  const dir = mkdtempSync(join(tmpdir(), 'bootorder-'));
  writeFileSync(join(dir, `${id}.js`), HOSTS[id]);
  return dir;
};
const move = (dir, id, ...extra) => {
  const r = spawnSync(
    process.execPath,
    [TOOL, `${id}.js`, '--group', GROUPS[id], '--to', `${id}Mod.js`, '--name', 'createG', '--fn', 'host', ...extra],
    { cwd: dir, encoding: 'utf8' },
  );
  return { code: r.status, out: `${r.stdout}${r.stderr}` };
};
const untouched = (dir, id) => !existsSync(join(dir, `${id}Mod.js`)) && readFileSync(join(dir, `${id}.js`), 'utf8') === HOSTS[id];
const bye = (dir) => rmSync(dir, { recursive: true, force: true });

/** The refusal cases: [id, the refusal's text, the rule's reason]. */
const REFUSED = [
  ['plain', /boot-order: grpEarly is reached at boot from line 3, before the group is constructed at line 5/, /grpEarly is named at line 3 at boot, outside any function/],
  ['hoistedCaller', /boot-order: grpNaval is reached at boot from line 3 through caller, before the group is constructed at line 5/, /caller, which names grpNaval at line 4, is a hoisted function/],
  ['ruleHoisted', /boot-order: grpNaval may run while boot waits at line 4, before the group is constructed at line 6; named at line 5 through caller from the statement at line 3/, /caller, which names grpNaval at line 5, is a hoisted function/],
  ['wait', /boot-order: grpNaval may run while boot waits at line 4, before the group is constructed at line 5; named at line 3 in the statement at line 3/, /grpNaval is named at line 3 in a function no const or let binds/],
  ['ruleReach', /boot-order: grpNaval is reached at boot from line 6 through relay -> caller, before the group is constructed at line 7/, /caller is named at line 5 at boot before the group is constructed at line 7/],
  ['ruleAwait', /boot-order: grpNaval may run while boot waits at line 4/, /caller \(line 3\) is declared before boot's await at line 4/],
];

for (const [id, text, why] of REFUSED) {
  test(`HOST-SPLIT BOOT ORDER ${id}: the move is refused with its reason and writes nothing (mutant: the guard off)`, () => {
    const dir = setup(id);
    try {
      const r = move(dir, id);
      assert.equal(r.code, 1, r.out);
      assert.match(r.out, /^REFUSED:/m);
      assert.match(r.out, text);
      assert.match(r.out, why);
      assert.doesNotMatch(r.out, /ACCEPTED/);
      assert.ok(untouched(dir, id), 'a refused move writes nothing');
    } finally {
      bye(dir);
    }
  });
}

test('HOST-SPLIT BOOT ORDER THE RULE: accepts a name read only in a late const arrow with its reason, and the moved host behaves as before. Mutant: refuses it or accepts every refusal', async () => {
  const dir = setup('ruleOk');
  mkdirSync(join(dir, 'tools/mutants'), { recursive: true }); // a written move retargets records beside the cwd
  mkdirSync(join(dir, 'bible'));
  try {
    const before = await (await import(`${pathToFileURL(join(dir, 'ruleOk.js')).href}?a`)).host();
    const r = move(dir, 'ruleOk', '--write');
    assert.equal(r.code, 0, r.out);
    assert.match(
      r.out,
      /ACCEPTED \(by the boot-order rule\):\n {4}grpNaval: read only inside caller \(const, line 4\), declared after boot's last await before the group \(line 3\)/,
    );
    assert.ok(existsSync(join(dir, 'ruleOkMod.js')));
    const after = await (await import(`${pathToFileURL(join(dir, 'ruleOk.js')).href}?b`)).host();
    assert.deepEqual(after, before);
  } finally {
    bye(dir);
  }
});

test('HOST-SPLIT BOOT ORDER LATE CALLBACK: accepts a read in a callback created after boot\'s last await by position, with its reason (mutant ignores position)', () => {
  const dir = setup('lateCallback');
  try {
    const r = move(dir, 'lateCallback');
    assert.equal(r.code, 0, r.out);
    assert.match(r.out, /ACCEPTED \(by the boot-order rule\):\n {4}grpNaval: named only in code made after boot's last await before the group \(line 3\)/);
  } finally {
    bye(dir);
  }
});

test('HOST-SPLIT BOOT ORDER --accept: accepts and records named refusals, still refuses unnamed ones, and errors on unmatched names (mutant: --accept accepts everything)', () => {
  const dir = setup('plain');
  try {
    const ok = move(dir, 'plain', '--accept', 'grpEarly');
    assert.equal(ok.code, 0, ok.out);
    assert.match(ok.out, /ACCEPTED \(by --accept\):\n {4}boot-order: grpEarly is reached at boot from line 3/);
    assert.ok(untouched(dir, 'plain'), 'without --write nothing is written');
    const wrong = move(dir, 'plain', '--accept', 'grpMark');
    assert.equal(wrong.code, 1, wrong.out);
    assert.match(wrong.out, /--accept grpMark: no boot-order refusal names it/);
    assert.match(wrong.out, /boot-order: grpEarly is reached at boot/);
    assert.equal(readdirSync(dir).length, 1);
  } finally {
    bye(dir);
  }
});

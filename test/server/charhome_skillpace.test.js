// The page's own skills measured at its home (server/src/homeSkillPace.js) where `ownMode` says `skills:measure`.
// Over the real vault and account service, with the home's object state and socket faked: a checkpoint's practice
// rise is logged with what a pace would hold back, and the page's uses stand as it sent them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SKILLS } from '../../src/systems/skills.js';
import { SKILL_PACE_MS, SKILL_PACE_BANK } from '../../src/net/realm/skillPace.js';
import { standHome, skew } from '../homeHarness.mjs';

const LONG_BLADE = SKILLS.LongBlade;

/** The `skills:` lines `fn` logs. @param {() => Promise<unknown>} fn */
async function skillLines(fn) {
  const lines = [];
  const log = console.log;
  console.log = (...words) => {
    const line = words.join(' ');
    if (line.startsWith('skills:')) lines.push(line);
    else log(...words);
  };
  try {
    await fn();
  } finally {
    console.log = log;
  }
  return lines;
}

/** A save as the page sends it: its practice, and LongBlade's uses as it tallied them. @param {any} H @param {number} n */
const practised = (H, n) => ({ ...H.kept(), practice: { [LONG_BLADE]: n }, skillUses: Object.assign(Array(35).fill(0), { [LONG_BLADE]: n }) });

test('skill measure: a checkpoint\'s rise is logged with what a pace would hold back, and the page\'s uses stand', async () => {
  const H = await standHome('log');
  H.env.OWN_MODE = 'skills:measure';
  const lines = await skillLines(async () => {
    await H.checkpoint(practised(H, 0));
    // a minute of swings at the pair's floor, and the bank
    skew.ms += 60_000;
    const minute = Math.floor(60_000 / SKILL_PACE_MS[LONG_BLADE]) + SKILL_PACE_BANK;
    await H.checkpoint(practised(H, minute));
    // and four hundred more in the next ten seconds
    skew.ms += 10_000;
    const save = await H.checkpoint(practised(H, minute + 400));
    assert.equal(save.skillUses[LONG_BLADE], minute + 400, 'the page\'s word stands');
  });
  assert.equal(lines.length, 2, lines.join('\n'));
  assert.match(lines[0], /^skills: r[0-9a-f]+ measure rose LongBlade \d+ in 60 s$/);
  assert.match(lines[1], /^skills: r[0-9a-f]+ measure rose LongBlade 400 in 10 s; a pace holds back LongBlade 3\d\d$/);
  assert.ok(H.home.held.heldClock.sp, 'the measure rides the held clock');
});

test('skill measure: under any other setting the home measures nothing and keeps no record of it', async () => {
  const H = await standHome('log');
  const lines = await skillLines(async () => {
    await H.checkpoint(practised(H, 0));
    skew.ms += 1_000;
    await H.checkpoint(practised(H, 5_000));
  });
  assert.deepEqual(lines, []);
  assert.equal(H.home.held.heldClock.sp, undefined);
});

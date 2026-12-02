// The settings read at start that the staff page changes (server-account/src/restartSettings.js), held to the servers'
// own law: each value the page offers is one its server reads as itself, every value the server takes is offered, the
// unset words name the server's own default, and each number the words name is the server's. The game server stops its
// start on a value it cannot read, so an offer that drifted from its law would take the game server down.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { generateKeyPairSync } from 'node:crypto';
import { RESTART_SETTINGS, restartValueRefusal } from '../../server-account/src/restartSettings.js';
import { foeSpellsFromEnv, heldSwingsFromEnv, declaredFromEnv, riseFromEnv, bankFromEnv } from '../../game-server/src/gameServer.js';
import { FOE_SPELL_MODES } from '../../game-server/src/seatMagic.js';
import { HELD_SWING_MODES, DECLARED_MODES, STAND_FAR_LAWS, standFarFromEnv } from '../../game-server/src/ledFoes.js';
import { RISE_MODES, BANK_MODES } from '../../game-server/src/seatVitals.js';
import { SPAWN_GRANT_MODES, spawnGrantsFromEnv } from '../../game-server/src/spawnGrant.js';
import { PLACE_LAWS, placeLawFromEnv } from '../../game-server/src/placeCause.js';
import { CELL_PACE_LAWS, cellPaceFromEnv } from '../../game-server/src/cellPace.js';
import { MEMORY_MODES, memoryFromEnv } from '../../game-server/src/roomMemory.js';
import { EVENT_ASK_LAWS, eventAskLawOf } from '../../game-server/src/eventAsks.js';
import { AHEAD_FLAG_M, AHEAD_MOST_M, aheadFromEnv } from '../../game-server/src/shadow.js';
import { LED_STAND_M } from '../../src/net/ledStandLaw.js';
import { unprovedKeptOf } from '../../src/net/realm/handOverLaw.js';
import { marksSwitchOf } from '../../src/net/marksLaw.js';
import { boardSwitchOf } from '../../src/net/boardLaw.js';
import { profSwitchOf } from '../../src/net/professionLaw.js';
import { chaptersSwitchOf } from '../../src/net/npcChapterLaw.js';
import { aurumSwitchOf } from '../../src/net/aurumLaw.js';
import { firmSwitchOf } from '../../server-account/src/firmament.js';
import { qlSwitchOf } from '../../server-account/src/questlines.js';
import { festivalSwitchOf } from '../../server-account/src/festival.js';
import { passSwitchOf } from '../../server-account/src/battlePass.js';
import { townsOpen } from '../../server-account/src/townEcon.js';
import { customsOpenOf } from '../../server-account/src/realm.js';
import { aiDailyMax, MOD_AI_DAILY_DEFAULT, AI_REPORT_SHARE } from '../../server-account/src/modAi.js';
import { claudeOn, claudeDailyMax, claudeQuietMin, CLAUDE_DAILY_DEFAULT, CLAUDE_QUIET_MIN_DEFAULT, SWEEP_S, QUIET_SWEEP_S } from '../../server-account/src/claudeStaff.js';
import { AdmitGate, ADMIT_RATE, ADMIT_BURST } from '../../server-account/src/admit.js';
import { CENSUS_QUIET_HOURS } from '../../server-account/src/staffCensus.js';

const settingNamed = (/** @type {string} */ name) => {
  const setting = RESTART_SETTINGS.find((each) => each.name === name);
  assert.ok(setting, `${name} is on the page`);
  return setting;
};
const sorted = (/** @type {readonly string[]} */ list) => [...list].sort();

/** A key the game server reads a spawn grant by, so its reader answers log and on as themselves. */
const spawnKey = generateKeyPairSync('ed25519').publicKey.export({ format: 'jwk' }).x;

/** Each game server setting: its law's values, and the game server's own reader of its env line. */
const GAME_SERVER_LAWS = [
  { name: 'GS_FOE_SPELLS', law: FOE_SPELL_MODES, read: foeSpellsFromEnv },
  { name: 'GS_HELD_SWINGS', law: HELD_SWING_MODES, read: heldSwingsFromEnv },
  { name: 'GS_RISE', law: RISE_MODES, read: riseFromEnv },
  { name: 'GS_GRANTS', law: SPAWN_GRANT_MODES, read: (/** @type {string} */ value) => spawnGrantsFromEnv(value, spawnKey).mode },
  { name: 'GS_DECLARED', law: DECLARED_MODES, read: declaredFromEnv },
  { name: 'GS_STAND_FAR', law: STAND_FAR_LAWS, read: standFarFromEnv },
  { name: 'GS_PLACES', law: PLACE_LAWS, read: placeLawFromEnv },
  { name: 'GS_CELL_PACE', law: CELL_PACE_LAWS, read: cellPaceFromEnv },
  { name: 'GS_MEMORY', law: MEMORY_MODES, read: memoryFromEnv },
  { name: 'GS_EVENT_ASKS', law: EVENT_ASK_LAWS, read: eventAskLawOf },
  { name: 'GS_VIT_BANK', law: BANK_MODES, read: bankFromEnv },
];

test("each game server setting offers its law's values, each read as itself, restarts the game server alone, and names its default unset", () => {
  for (const { name, law, read } of GAME_SERVER_LAWS) {
    const setting = settingNamed(name);
    assert.deepEqual(sorted(setting.choices ?? []), sorted(law), `${name}: the values the game server takes`);
    for (const choice of setting.choices ?? []) assert.equal(read(choice), choice, `${name} ${choice}`);
    assert.equal(setting.unset, `The same as ${read('')}.`, `${name}: its default`);
    assert.deepEqual([setting.files, setting.units], [['gs.env'], ['gs']], name);
  }
});

test("GS_AHEAD_M takes the game server's own bounds, and nothing the game server would refuse at its start", () => {
  const setting = settingNamed('GS_AHEAD_M');
  assert.equal(setting.values, `a number of metres from ${AHEAD_FLAG_M} to ${AHEAD_MOST_M}, such as 1.5.`);
  assert.equal(setting.unset, `The same as ${aheadFromEnv('')}.`);
  for (const metres of ['0.5', '1', '1.5', '2.25', '3']) {
    assert.equal(restartValueRefusal('GS_AHEAD_M', metres), null, metres);
    assert.equal(aheadFromEnv(metres), Number(metres), `${metres}: the game server reads it`);
  }
  for (const refused of ['0', '0.49', '3.01', '4', '1e0', '0x1', '1.', '.5', '1.255', ' 1']) assert.notEqual(restartValueRefusal('GS_AHEAD_M', refused), null, refused);
});

test("GS_STAND_FAR names the stand's own reach", () => {
  assert.match(settingNamed('GS_STAND_FAR').words, new RegExp(`more than ${LED_STAND_M} metres`));
});

test("UNPROVED is the relay's: keep keeps, refuse and unset do not", () => {
  const setting = settingNamed('UNPROVED');
  assert.deepEqual([setting.files, setting.units], [['relay.env'], ['relay']]);
  assert.deepEqual(setting.choices, ['refuse', 'keep']);
  assert.deepEqual(['keep', 'refuse', undefined].map((value) => unprovedKeptOf({ UNPROVED: value })), [true, false, false]);
});

/** Each feature the account service opens by a switch, and its own reader. */
const FEATURE_SWITCHES = [
  ['MARKS_OPEN', marksSwitchOf],
  ['BOARD_OPEN', boardSwitchOf],
  ['PROFESSIONS_OPEN', profSwitchOf],
  ['CHAPTERS_OPEN', chaptersSwitchOf],
  ['FIRMAMENT_OPEN', firmSwitchOf],
  ['QUESTLINES_OPEN', qlSwitchOf],
  ['FESTIVAL_OPEN', festivalSwitchOf],
  ['PASS_OPEN', passSwitchOf],
  ['AURUM_OPEN', aurumSwitchOf],
];

test("each feature switch offers off, dev and on, each read as itself by the feature's own reader, and is the account service's alone", () => {
  for (const [name, read] of FEATURE_SWITCHES) {
    const setting = settingNamed(name);
    assert.deepEqual(setting.choices, ['off', 'dev', 'on'], name);
    for (const choice of setting.choices ?? []) assert.equal(read(choice), choice, `${name} ${choice}`);
    assert.equal(read(undefined), 'off', `${name}: unset is off`);
    assert.equal(setting.unset, "What the deploy's config says, else off.", name);
    assert.deepEqual([setting.files, setting.units], [['account.env'], ['accounts']], name);
  }
  assert.deepEqual(settingNamed('TOWNS_OPEN').choices, ['on', 'off']);
  assert.deepEqual(['on', 'off', undefined].map((value) => townsOpen({ TOWNS_OPEN: value })), [true, false, true], 'unset is on');
  assert.deepEqual(settingNamed('REALM_CUSTOMS').choices, ['open', 'closed']);
  assert.deepEqual(['open', 'closed', undefined].map((value) => customsOpenOf({ REALM_CUSTOMS: value })), [true, false, false], 'unset is closed');
  assert.deepEqual(settingNamed('CLAUDE_STAFF').choices, ['on', 'off']);
  assert.deepEqual(['on', 'off'].map((value) => claudeOn({ CLAUDE_STAFF: value, ANTHROPIC_API_KEY: 'a key' })), [true, false]);
});

test("the account service's numbers: what the page takes is what its reader reads, and the words name its defaults", () => {
  const admitOf = (/** @type {Record<string, string>} */ env) => new AdmitGate(null, env);
  const NUMBERS = [
    { name: 'MOD_AI_DAILY_MAX', read: (/** @type {string} */ value) => aiDailyMax({ MOD_AI_DAILY_MAX: value }), least: 0 },
    { name: 'CLAUDE_STAFF_DAILY_MAX', read: (/** @type {string} */ value) => claudeDailyMax({ CLAUDE_STAFF_DAILY_MAX: value }), least: 0 },
    { name: 'CLAUDE_STAFF_QUIET_MIN', read: (/** @type {string} */ value) => claudeQuietMin({ CLAUDE_STAFF_QUIET_MIN: value }), least: 0 },
    { name: 'ADMIT_RATE', read: (/** @type {string} */ value) => admitOf({ ADMIT_RATE: value }).rate, least: 1 },
    { name: 'ADMIT_BURST', read: (/** @type {string} */ value) => admitOf({ ADMIT_BURST: value }).burst, least: 1 },
  ];
  for (const { name, read, least } of NUMBERS) {
    for (const value of [String(least), '7', '1500']) {
      assert.equal(restartValueRefusal(name, value), null, `${name} ${value}`);
      assert.equal(read(value), Number(value), `${name} ${value}: read as itself`);
    }
    for (const refused of [String(least - 1), '1.5', '-1', 'many', '1e3']) assert.notEqual(restartValueRefusal(name, refused), null, `${name} ${refused}`);
    assert.equal(settingNamed(name).values, `a whole number from ${least}, such as ${settingNamed(name).options[0].value}.`, name);
  }
  assert.equal(settingNamed('MOD_AI_DAILY_MAX').unset, `What the deploy's config says, else ${MOD_AI_DAILY_DEFAULT.toLocaleString('en-US')} a day.`);
  assert.equal(AI_REPORT_SHARE, 0.25, 'public chat stops at three quarters of the calls');
  assert.equal(settingNamed('CLAUDE_STAFF_DAILY_MAX').unset, `What the deploy's config says, else ${CLAUDE_DAILY_DEFAULT} a day.`);
  assert.equal(settingNamed('CLAUDE_STAFF_QUIET_MIN').unset, `What the deploy's config says, else ${CLAUDE_QUIET_MIN_DEFAULT}.`);
  assert.deepEqual([SWEEP_S, QUIET_SWEEP_S], [15 * 60, 2 * 3600], 'every fifteen minutes, and every two hours when quiet');
  assert.equal(settingNamed('ADMIT_RATE').unset, `${ADMIT_RATE} a second.`);
  assert.equal(settingNamed('ADMIT_BURST').unset, `${ADMIT_BURST} at once.`);
});

test('the census backfill names its own quiet hours', () => {
  const first = CENSUS_QUIET_HOURS[0];
  const last = CENSUS_QUIET_HOURS.at(-1) ?? first;
  const hour = (/** @type {number} */ h) => `${String(h).padStart(2, '0')}:00`;
  assert.match(settingNamed('CENSUS_BACKFILL').options[0].words, new RegExp(`between ${hour(first)} and ${hour(last + 1)} UTC`));
});

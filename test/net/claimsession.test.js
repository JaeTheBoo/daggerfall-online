// The claims mode a page's session is judged under (src/net/realm/claimSession.js): the mode its boot heard, never
// harder, and the end of a session the setting moved away from.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  claimsBootOf,
  claimsBooted,
  claimsOfSession,
  claimsStale,
  claimsNoted,
  claimsSessionEnd,
  CLAIMS_GRACE_MS,
  CLAIMS_CHECKPOINT_ROOM_MS,
} from '../../src/net/realm/claimSession.js';
import { REALM_IDLE_CHECKPOINT_MS } from '../../src/systems/realmSaves.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';

const MODES = /** @type {const} */ (['off', 'log', 'on']);
const boot = (/** @type {any} */ m) => ({ m });

test('claim session: a page is judged by the mode it booted under, never harder than the setting, and never `on` unless both say so', () => {
  /** [boot, setting, judged] for every pair */
  const table = [
    ['off', 'off', 'off'],
    ['off', 'log', 'off'],
    ['off', 'on', 'off'],
    ['log', 'off', 'log'],
    ['log', 'log', 'log'],
    ['log', 'on', 'log'],
    ['on', 'off', 'log'],
    ['on', 'log', 'log'],
    ['on', 'on', 'on'],
  ];
  for (const [bootMode, relayMode, judged] of table)
    assert.equal(claimsOfSession(boot(bootMode), /** @type {any} */ (relayMode)), judged, `${bootMode} under ${relayMode}`);
  // a session whose boot the home never heard keeps the setting, but is never cut under `on`
  assert.equal(claimsOfSession(null, 'off'), 'off');
  assert.equal(claimsOfSession(undefined, 'log'), 'log');
  assert.equal(claimsOfSession(boot(null), 'on'), 'log');
});

test('claim session: a page must reload when the setting moves from its boot, except stepping down from `on` to `log`', () => {
  for (const bootMode of MODES)
    for (const relayMode of MODES) {
      const steppedDown = bootMode === 'on' && relayMode === 'log';
      assert.equal(claimsStale(boot(bootMode), relayMode), bootMode !== relayMode && !steppedDown, `${bootMode} under ${relayMode}`);
    }
  assert.equal(claimsStale(null, 'log'), false, 'a session with no boot on record plays on under log');
  assert.equal(claimsStale(null, 'on'), true, 'and reloads under on');
});

test('claim session: the grace starts once, when the setting first moves, and a move back clears it', () => {
  const start = 1_000_000;
  const fresh = claimsBooted('off');
  assert.deepEqual(fresh, { m: 'off' });
  assert.equal(claimsNoted(fresh, 'off', start), fresh, 'nothing moved: the same record');
  const moved = claimsNoted(fresh, 'on', start);
  assert.deepEqual(moved, { m: 'off', ss: start });
  assert.equal(claimsNoted(moved, 'on', start + 60_000), moved, 'seen again later: the grace does not start again');
  assert.deepEqual(claimsNoted(moved, 'off', start + 60_000), { m: 'off' }, 'the setting came back');
  assert.deepEqual(claimsNoted(undefined, 'on', start), { m: null, ss: start }, 'no boot on record');
  assert.deepEqual(claimsNoted(boot('on'), 'log', start), { m: 'on' }, 'stepping down is no move');
});

test('claim session: a stale session plays through the grace, ends at its next kept checkpoint, then plays nothing more', () => {
  const since = 5_000_000;
  const stale = { m: /** @type {const} */ ('off'), ss: since };
  assert.equal(claimsSessionEnd(boot('off'), since + 10 * CLAIMS_GRACE_MS), 'play', 'not stale');
  assert.equal(claimsSessionEnd(stale, since), 'play');
  assert.equal(claimsSessionEnd(stale, since + CLAIMS_GRACE_MS - 1), 'play');
  assert.equal(claimsSessionEnd(stale, since + CLAIMS_GRACE_MS), 'checkpoint');
  assert.equal(claimsSessionEnd(stale, since + CLAIMS_GRACE_MS + CLAIMS_CHECKPOINT_ROOM_MS - 1), 'checkpoint');
  assert.equal(claimsSessionEnd(stale, since + CLAIMS_GRACE_MS + CLAIMS_CHECKPOINT_ROOM_MS), 'now');
});

test('claim session: an honest page always sends a checkpoint inside the room the grace leaves it', () => {
  assert.ok(CLAIMS_CHECKPOINT_ROOM_MS > REALM_IDLE_CHECKPOINT_MS, 'an idle page checkpoints before its session is cut');
});

test('claim session: the boot record rides the held clock, and one the home cannot read is dropped, never the clock', () => {
  assert.deepEqual(claimsBootOf({ m: 'log', ss: 42 }), { m: 'log', ss: 42 });
  assert.deepEqual(claimsBootOf({ m: null }), { m: null });
  assert.deepEqual(claimsBootOf({ m: 'on', ss: -1 }), { m: 'on' }, 'a bad moment is dropped');
  for (const bad of [null, [], 'on', { m: 'yes' }, {}]) assert.equal(claimsBootOf(bad), null, JSON.stringify(bad));
  assert.deepEqual(heldOf({ ...newHeld(), cm: { m: 'off', ss: 7 } })?.cm, { m: 'off', ss: 7 });
  const unreadable = heldOf({ ...newHeld(), cm: { m: 'maybe' } });
  assert.ok(unreadable, 'the clock stays readable');
  assert.equal(unreadable.cm, undefined);
});

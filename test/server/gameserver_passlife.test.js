// A pass's life (src/net/gsPass.js GS_PASS_TTL_S) against the page's asks for the next one (src/scenes/gsPassAsk.js):
// a player who stays in one room for hours always holds a pass that stands, so a socket it opens again there (a
// dropped line, a restarted server) is let into the fight at its hello. The relay answers one ask a socket in
// GS_PASS_ASK_MS, and this one drops every other ask, as a busy relay might.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { importGsPassKey, sealGsPass, gsPassExpiry, GS_PASS_TTL_S, GS_PASS_RENEW_S, GS_PASS_ASK_MS } from '../../src/net/gsPass.js';
import { createGsPassAsk, PASS_ASK_MAX_MS } from '../../src/scenes/gsPassAsk.js';

test('pass life: a page in one room for eight hours, its relay dropping every other ask, never holds a pass that has run out', async () => {
  assert.ok(GS_PASS_TTL_S > GS_PASS_RENEW_S, 'a pass is not asked for again as soon as it is sealed');
  const key = await importGsPassKey('b5'.repeat(32));
  const start = 1_800_000_000;
  let nowS = start;
  const seal = () => sealGsPass(key, { s: 'acct-one', ci: null, room: 'dungeon:m123', id: 'relay0001', e: nowS + GS_PASS_TTL_S });
  let pass = await seal();
  let asks = 0;
  let owed = false;
  let lastAnswer = -Infinity;
  const ask = createGsPassAsk({
    ask: () => {
      asks++;
      // the relay answers one ask a socket in its wait, and this one drops every other ask
      if (asks % 2 === 0 && nowS * 1000 - lastAnswer >= GS_PASS_ASK_MS) owed = true;
      return true;
    },
    now: () => nowS * 1000,
    nowS: () => nowS,
  });
  ask.heard(true);
  let least = Infinity;
  for (; nowS < start + 8 * 3600; nowS++) {
    ask.pump(pass);
    if (owed) {
      owed = false;
      lastAnswer = nowS * 1000;
      pass = await seal();
      // the page sends it up in an id frame, and the server names the seat by it
      ask.heard(true);
    }
    least = Math.min(least, /** @type {number} */ (gsPassExpiry(pass)) - nowS);
  }
  assert.ok(least > 0, `the pass always stood: at its nearest it had ${least} s to run`);
  assert.ok(least > PASS_ASK_MAX_MS / 1000, 'with room for the longest wait between two asks');
  assert.ok(asks < 40, `and the relay was seldom asked (${asks})`);
});

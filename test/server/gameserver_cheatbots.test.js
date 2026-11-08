// The cheat bots against a game server in this process, run as the beta runs it: every cheat gets the server's own
// answer (a refusal, a log line, a flag and a fix, or a closed socket) and the honest bot beside them gets none. Then
// every line the server wrote about the bots reads back through the journal digest.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { runLocal } from '../../tools/gsCheatBots.mjs';
import { SCENARIOS } from '../../tools/lib/gsCheatScenarios.mjs';
import { digestOf, flagged, readGsLine } from '../../tools/lib/gsJournal.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

test('cheat bots: every cheat gets the server answer, the honest bot nothing, and the digest reads every line', { skip, timeout: 120_000 }, async () => {
  const { run, lines, rows } = await runLocal({ arena2: ARENA2, seconds: 8, quick: true });
  assert.equal(rows.length, SCENARIOS.length, 'every scenario ran');
  for (const r of rows) assert.ok(r.pass, `${r.id}: expected ${r.expect}, saw ${r.seen}`);
  const honest = rows.find((r) => r.id === 'honest');
  assert.match(honest.seen, /nothing refused, flagged, cut or past the count$/);

  const seatLines = lines.filter((line) => run.bots.some((b) => line.includes(b.name)));
  assert.ok(seatLines.length >= SCENARIOS.length, 'the server wrote about the bots');
  const unread = seatLines.filter((line) => readGsLine(line).kind === 'unread');
  assert.deepEqual(unread, [], 'every line the server wrote about a seat has its pattern');
  const digest = digestOf(lines);
  const name = run.bots.find((b) => b.id === 'honest').name;
  const mine = digest.characters.find((t) => t.name === name);
  assert.ok(mine?.bot, 'a GsBot name is listed among the bots');
  assert.equal(flagged(mine), false, 'the honest bot is clean in the digest');
  assert.ok(mine.other.blowsLanded > 0 && mine.other.casts > 0, 'and its blows and casts are counted');
  const god = digest.characters.find((t) => t.name === run.bots.find((b) => b.id === 'god').name);
  assert.ok(god.health.rises > 0, "the god bot's rises past the count are in the digest");
});

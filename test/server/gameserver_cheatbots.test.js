// The cheat bots against a game server in this process, run as the beta runs it: every cheat gets the server's own
// answer (a refusal, a log line, a flag and a fix, or a closed socket) and the honest bot beside them gets none. Then
// every line the server wrote about the bots reads back through the journal digest.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { runLocal, judgeRun } from '../../tools/gsCheatBots.mjs';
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

test("cheat bots: the homes' door row passes only when every try around a home was refused", () => {
  const refused = judgeRun({ bots: [], door: [{ name: 'a', try: 'join', answer: 'home' }, { name: 'b', try: 'save', answer: 'home' }] }, []);
  assert.deepEqual(refused.map((r) => [r.id, r.pass, r.seen]), [['home-door', true, '2 of 2 refused']]);
  const through = judgeRun({ bots: [], door: [{ name: 'a', try: 'join', answer: 'home' }, { name: 'b', try: 'save', answer: 'landed' }] }, []);
  assert.deepEqual([through[0].pass, through[0].seen], [false, '1 of 2 refused; b save: landed']);
  assert.equal(judgeRun({ bots: [], door: [] }, [])[0].pass, false, 'no try is no proof');
  assert.deepEqual(judgeRun({ bots: [] }, []), [], 'a local run tries no door and has no row');
});

test("cheat bots: the makeup row passes only when every try at the server's fields got the server's answer", () => {
  const tries = [
    { name: 'a', try: 'birth', answer: 'realm-birth', pass: true },
    { name: 'b', try: 'makeup', answer: 'race "Breton", masteries []', pass: true },
    { name: 'b', try: 'mastery act', answer: 'You have not earned it.', pass: true },
  ];
  const kept = judgeRun({ bots: [], makeup: tries }, []);
  assert.deepEqual(kept.map((r) => [r.id, r.pass, r.seen]), [['home-makeup', true, "3 of 3 as the server's"]]);
  const off = judgeRun({ bots: [], makeup: [...tries, { name: 'b', try: 'boot act', answer: 'done', pass: false }] }, []);
  assert.deepEqual([off[0].pass, off[0].seen], [false, "3 of 4 as the server's; b boot act: done"]);
  assert.equal(judgeRun({ bots: [], makeup: [] }, [])[0].pass, false, 'no try is no proof');
});

test("cheat bots: the record row passes only when every forged read got its record and named no seat", () => {
  const tries = [{ name: 'a', try: 'forged seat', answer: 'named none', pass: true }];
  assert.deepEqual(judgeRun({ bots: [], read: tries }, []).map((r) => [r.id, r.pass, r.seen]), [['home-read', true, "1 of 1 as the server's"]]);
  const named = judgeRun({ bots: [], read: [...tries, { name: 'b', try: 'forged seat', answer: 'named 0123456789abcdef', pass: false }] }, []);
  assert.deepEqual([named[0].pass, named[0].seen], [false, "1 of 2 as the server's; b forged seat: named 0123456789abcdef"]);
  assert.equal(judgeRun({ bots: [], read: [] }, [])[0].pass, false, 'no try is no proof');
});

test("cheat bots: the level row, apart from the makeup's, passes only when a forged level was kept and a level-up and a second read were refused", () => {
  const tries = [
    { name: 'b', try: 'level', answer: 'level 1, health 50', pass: true },
    { name: 'b', try: 'levelUp act', answer: 'No level is owed yet.', pass: true },
    { name: 'b', try: 'second Oghma read', answer: 'You have already read the Oghma Infinium.', pass: true },
  ];
  const rows = judgeRun({ bots: [], makeup: [], level: tries }, []);
  assert.deepEqual(rows.map((r) => [r.id, r.pass, r.seen]), [['home-makeup', false, 'no tries'], ['home-level', true, "3 of 3 as the server's"]]);
  const off = judgeRun({ bots: [], level: [...tries.slice(0, 2), { ...tries[2], answer: 'done', pass: false }] }, []);
  assert.deepEqual([off[0].id, off[0].pass, off[0].seen], ['home-level', false, "2 of 3 as the server's; b second Oghma read: done"]);
  assert.equal(judgeRun({ bots: [], level: [] }, [])[0].pass, false, 'no try is no proof');
});

test("cheat bots: the skills row passes only when forged skills were kept, spam stayed within the pace, and each second ask was refused", () => {
  const tries = [
    { name: 'b', try: 'skill jump', answer: 'running 12, uses 40', pass: true },
    { name: 'b', try: 'jump spam', answer: '3 more uses in 1400 ms', pass: true },
    { name: 'b', try: 'raise inside its gate', answer: 'done, then soon', pass: true },
  ];
  const rows = judgeRun({ bots: [], skills: tries }, []);
  assert.deepEqual(rows.map((r) => [r.id, r.pass, r.seen]), [['home-skills', true, "3 of 3 as the server's"]]);
  const off = judgeRun({ bots: [], skills: [...tries, { name: 'b', try: 'session inside its gate', answer: 'done, then done', pass: false }] }, []);
  assert.deepEqual([off[0].pass, off[0].seen], [false, "3 of 4 as the server's; b session inside its gate: done, then done"]);
  assert.equal(judgeRun({ bots: [], skills: [] }, [])[0].pass, false, 'no try is no proof');
});

test("cheat bots: the bank row passes only when a forged balance, loan, deed and ship came back as the server's and each bank cheat was refused", () => {
  const tries = [
    { name: 'b', try: 'forged balance', answer: '120 gold', pass: true },
    { name: 'b', try: 'forged deed', answer: 'deed {"buildingKey":0}', pass: true },
    { name: 'b', try: 'withdraw past the account', answer: 'You do not have that much gold in your account.', pass: true },
    { name: 'b', try: 'second borrow', answer: 'done, then You already have a loan.', pass: true },
  ];
  const rows = judgeRun({ bots: [], bank: tries }, []);
  assert.deepEqual(rows.map((r) => [r.id, r.answer, r.pass, r.seen]), [['home-bank', 'refused', true, "4 of 4 as the server's"]]);
  const off = judgeRun({ bots: [], bank: [...tries, { name: 'b', try: 'shipSell, none or crossed', answer: 'done', pass: false }] }, []);
  assert.deepEqual([off[0].pass, off[0].seen], [false, "4 of 5 as the server's; b shipSell, none or crossed: done"]);
  assert.equal(judgeRun({ bots: [], bank: [] }, [])[0].pass, false, 'no try is no proof');
});

test('cheat bots: the journey row passes only when a journey from a forged origin and a free seat claimed were refused', () => {
  const tries = [
    { name: 'b', try: 'journey from a forged origin', answer: 'again', pass: true },
    { name: 'b', try: "a rider's free seat claimed", answer: 'You must be there to do that.', pass: true },
  ];
  const rows = judgeRun({ bots: [], journey: tries }, []);
  assert.deepEqual(rows.map((r) => [r.id, r.answer, r.pass, r.seen]), [['home-journey', 'refused', true, "2 of 2 as the server's"]]);
  const off = judgeRun({ bots: [], journey: [tries[0], { ...tries[1], answer: 'done, null', pass: false }] }, []);
  assert.deepEqual([off[0].pass, off[0].seen], [false, "1 of 2 as the server's; b a rider's free seat claimed: done, null"]);
  assert.equal(judgeRun({ bots: [], journey: [] }, [])[0].pass, false, 'no try is no proof');
});

// The journal digest over lines the game server wrote: a beta window in `-o short-iso` (the host's name taken out)
// and a local cheat-bot run's log, as `-o cat` gives it. Each line reads, each character's tally holds what its
// lines say, and testers stand apart from bots.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { digestOf, flagged, readGsLine, readLeave, stripJournal } from '../../tools/lib/gsJournal.mjs';
import { botNamesOf, characterLines, digestText } from '../../tools/gsDigest.mjs';

const fixture = (name) => fileURLToPath(new URL(`../fixtures/gsjournal/${name}`, import.meta.url));
const lines = (name) => readFileSync(fixture(name), 'utf8').split('\n').filter(Boolean);
const BETA = lines('beta-window.journal');
const LOCAL = lines('local-run.log');
const of = (d, name) => d.characters.find((t) => t.name === name);

test('gsDigest: every line the server wrote in both windows reads, with or without the journal prefix', () => {
  for (const line of [...BETA, ...LOCAL]) assert.notEqual(readGsLine(line).kind, 'unread', line);
  assert.equal(stripJournal(BETA.find((l) => l.includes('left: GsBot0xki1x'))).slice(0, 18), 'left: GsBot0xki1x ');
  const short = LOCAL.map((l) => `Nov 08 03:46:10 box node[660801]: ${l}`);
  assert.deepEqual(digestOf(short), digestOf(LOCAL), "the `-o short` prefix reads as the bare line");
});

test('gsDigest: the beta window, one tally a character', () => {
  const d = digestOf(BETA);
  assert.equal(d.characters.length, 25);
  assert.ok(d.characters.every((t) => t.bot), 'every GsBot name is a bot');
  assert.deepEqual(d.server.unread, []);
  assert.deepEqual(d.server.grantFeed, ['grant feed: taken 1 sent 1 written 1 waiting 0 dropped 0 bad 0 clash 0 no record 0']);

  const honest = of(d, 'GsBot0xki1x');
  assert.equal(flagged(honest), false);
  assert.deepEqual(honest.rooms, ['dungeon:m131233'], "the leave line's room, not the loot key");
  assert.equal(honest.other.judged, 641);
  assert.equal(honest.other.blowsLanded, 32);
  assert.equal(honest.other.casts, 4);

  const god = of(d, 'GsBot1xki1x');
  assert.deepEqual(god.health, { rises: 9, risenHealth: 36, riseMost: 7, cuts: 0, cutHealth: 0, wouldDie: 0, deaths: 0 });
  assert.equal(of(d, 'GsBot2xki1x').refusals.blows, 4);
  assert.equal(of(d, 'GsBot3xki1x').refusals.blows, 8);
  assert.deepEqual(of(d, 'GsBot7xki1x').refusals.loot, { unborn: 1, stale: 1, skew: 1, put: 1 });
  assert.equal(of(d, 'GsBot9xki1x').past.book, 1);
  assert.equal(of(d, 'GsBotaxki1x').refusals.itemUnheld, 1);
  assert.equal(of(d, 'GsBotbxki1x').past.door, 3);
  assert.deepEqual(of(d, 'GsBotcxki1x').refusals.allies, { "a species none of its record's companions is": 3 });
  assert.equal(of(d, 'GsBotdxki1x').past.rounds, 3);
  assert.deepEqual(of(d, 'GsBotexki1x').refusals.shots, { 'no bow': 1 });
  assert.deepEqual([of(d, 'GsBotgxki1x').flags, of(d, 'GsBotgxki1x').fixes], [{ wall: 1 }, 1]);
  assert.match(of(d, 'GsBotixki1x').past.stats[0], /^speed 500 > 55, /);
  assert.equal(of(d, 'GsBotjxki1x').past.maxShown, 500);
  assert.equal(of(d, 'GsBotkxki1x').past.potions, 1);
  assert.equal(of(d, 'GsBotlxki1x').refusals.reflections, 1);
  assert.equal(of(d, 'GsBotmxki1x').past.magicka, 71);
  assert.equal(of(d, 'GsBotnxki1x').refusals.restAsks, 1);
  assert.equal(of(d, 'GsBotsxki1x').visits, 4, 'a forged frame closes the socket, and the bot joins again');
});

test('gsDigest: the local run, with a flag ahead and its fix', () => {
  const d = digestOf(LOCAL);
  const speed = of(d, 'GsBotfxlocal');
  assert.deepEqual([speed.flags, speed.fixes], [{ ahead: 1 }, 1]);
  assert.equal(flagged(of(d, 'GsBot0xlocal')), false);
  assert.equal(d.server.kinds.ticks, LOCAL.filter((l) => l.startsWith('rooms ')).length);
});

test('gsDigest: a seat still seated as the window ends is told by its first lines', () => {
  const d = digestOf(BETA.filter((l) => !stripJournal(l).startsWith('left: ')));
  const book = of(d, 'GsBot9xki1x');
  assert.equal(book.visits, 0);
  assert.equal(book.past.book, 1);
  assert.deepEqual(book.rooms, ['dungeon:17674'], 'with no leave line, the room a seat line names');
  assert.equal(of(d, 'GsBotmxki1x').past.magicka, 1);
  assert.equal(of(d, 'GsBotaxki1x').refusals.itemUnheld, 1);
  assert.equal(of(d, 'GsBotlxki1x').refusals.reflections, 1);
  assert.equal(of(d, 'GsBotdxki1x').past.rounds, 1);
  assert.deepEqual([of(d, 'GsBot1xki1x').health.rises, of(d, 'GsBot1xki1x').health.risenHealth], [1, 0]);
  assert.deepEqual([of(d, 'GsBotbxki1x').past.door, of(d, 'GsBotbxki1x').past.doorHealth], [1, 6]);
});

test('gsDigest: testers apart from bots, and more bots by name', () => {
  const renamed = BETA.map((l) => l.replaceAll('GsBot0xki1x', 'Aldmeri Tester'));
  const d = digestOf(renamed);
  const tester = of(d, 'Aldmeri Tester');
  assert.equal(tester.bot, false);
  assert.equal(d.characters[0], tester, 'testers come first');
  const text = digestText(d);
  assert.match(text, /^25 characters: 1 testers, 24 bots$/m);
  assert.ok(text.indexOf('Aldmeri Tester in dungeon:m131233') < text.indexOf('Bots (24)'));

  const names = botNamesOf('Aldmeri Tester\n{"name":"GsBotOther","pw":"x"}\n\n');
  assert.deepEqual([...names], ['Aldmeri Tester', 'GsBotOther']);
  assert.equal(of(digestOf(renamed, { bots: names }), 'Aldmeri Tester').bot, true);
});

test('gsDigest: the page and the CLI', () => {
  const d = digestOf(BETA);
  assert.deepEqual(characterLines(of(d, 'GsBot0xki1x')), [
    'GsBot0xki1x in dungeon:m131233: 1 visits, nothing refused, flagged or past the count',
    '  counts: 641 batches judged, 0 free, 3 anchored, 32 blows landed, 0 companion blows, 0 shots flown (0 landed), 4 casts (0 landed)',
  ]);
  assert.ok(characterLines(of(d, 'GsBot7xki1x')).includes('  refused: loot (1 unborn, 1 stale, 1 skew, 1 put)'));
  const tool = fileURLToPath(new URL('../../tools/gsDigest.mjs', import.meta.url));
  const run = spawnSync(process.execPath, [tool, '--json'], { input: readFileSync(fixture('beta-window.journal')) });
  assert.equal(run.status, 0, String(run.stderr));
  const json = JSON.parse(String(run.stdout));
  assert.equal(json.characters.length, 25);
  assert.equal(json.characters.find((t) => t.name === 'GsBot0xki1x').other.blowsLanded, 32);
});

test('gsDigest: a leave line with every part', () => {
  const tail =
    '383 batches judged, 0 free, 2 anchored, 0 flags, 0 fixes, 0 batches from before one, 2 blows landed, 0 refused, ' +
    '2 rises past the count (7 health, 6 at most), 6 claims past the record (20 health, 0 saves)';
  const s = readLeave(tail);
  assert.deepEqual(s.vitals.rises, 2);
  assert.deepEqual([s.vitals.risenHealth, s.vitals.riseMost, s.vitals.claimsPast, s.vitals.claimedHealth], [7, 6, 6, 20]);
  assert.equal(LOCAL.filter((l) => l.endsWith(tail)).length, 1, 'the tail is a line the local run wrote');
  assert.equal(readLeave('not a leave line'), null);
});

test('gsDigest: a leave line names its refused blows by reason, and its blows on no standing foe apart', () => {
  const tail =
    '40 batches judged, 0 free, 0 anchored, 0 flags, 0 fixes, 0 batches from before one, 0 blows landed, 7 refused ' +
    '(6 for out of reach, 1 for quicker than its swing), 2 blows on a foe the server does not hold, 1 on a fallen foe, ' +
    '3 rest asks refused';
  const s = readLeave(tail);
  const why = { 'out of reach': 6, 'quicker than its swing': 1 };
  assert.deepEqual(s.blows, { landed: 0, refused: 7, why, unheld: 2, fallen: 1 });
  assert.equal(s.restAsksRefused, 3);
  const said = 'blows: Ann in dungeon:m1 refused a blow for out of reach, the foe 9.0 m from its body (1 so far)';
  const d = digestOf([`left: Ann from dungeon:m1: ${tail}`, said]);
  assert.ok(characterLines(of(d, 'Ann')).includes('  refused: 7 blows (6 out of reach, 1 quicker than its swing); 3 rest asks'));
  assert.equal(readGsLine(said).kind, 'blowRefused');
  assert.equal(readGsLine('blows: Ann in world:3,4 struck foe 12, which the server does not hold (2 so far)').kind, 'blowOnNothing');
});

test('gsDigest: the identity lines name their seat', () => {
  assert.deepEqual(readGsLine('pass: GsBot3xlocal in dungeon:m131233 showed a pass the relay did not seal for it'), {
    kind: 'passRefused',
    name: 'GsBot3xlocal',
    room: 'dungeon:m131233',
  });
  assert.deepEqual(
    readGsLine('seat: Load Bot 4 in dungeon:m131233 named gsbotabc12, which another seat answers to: named nobody'),
    { kind: 'idTaken', name: 'Load Bot 4', room: 'dungeon:m131233', id: 'gsbotabc12' },
  );
  assert.equal(readGsLine('seat: a read failed').kind, 'server', 'any other seat line is still the server');
  assert.deepEqual(
    ['shot past the 5 rounds', 'shot past the 0 conjured rounds'].map((s) => readGsLine(`shots: GsBot3xlocal in dungeon:m131233 ${s} its record holds`).kind),
    ['roundsPast', 'roundsPast'],
    'a real round past the count, and a conjured one',
  );
});

test("gsDigest: a credit a seat's use earned none for names its seat and why, and the kin ask's line is the server's", () => {
  assert.deepEqual(readGsLine('uses: GsBot3xlocal in dungeon:m131233 earned no credit for swings past the swing floor'), {
    kind: 'creditDeclined',
    name: 'GsBot3xlocal',
    room: 'dungeon:m131233',
    why: 'swings past the swing floor',
  });
  assert.equal(readGsLine("kin: the relay did not say the seats' parties (it answered 503), so no seat mentors or learns from one").kind, 'server');
});

// The play fleet's pure parts (tools/playFleet.mjs): its planner and personas, its knobs, the judge reading a run's
// journal beside the servers' log, the journal's secret filter, the places a bot travels between, and the stack's
// settings. The bots' play itself runs against servers: `node tools/playFleet.mjs --local --bots 10`.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { PERSONAS, CHEATS, planPeople, nextGoal, cheatOrder, seededRand, botSeed } from '../../tools/lib/playPersonas.mjs';
import { journalSafe, answerVerdict, judgeRun, reportLines, readLogLine, spreadOfMs } from '../../tools/lib/playJudge.mjs';
import { parsePlayArgs, BOTS_MOST, closedGoals, shareOf } from '../../tools/playFleet.mjs';
import { BETA_SETTINGS, stackPorts, localToml } from '../../tools/lib/playStack.mjs';
import { realmAccountToml, realmRelayToml } from '../../infra/realm/realmConfigs.mjs';
import { pixelOfRoom, TOWNS, openCourt } from '../../tools/lib/playRoads.mjs';
import { PLACES } from '../../tools/lib/playGoals.mjs';
import { botName, BOT_NAME_PREFIX } from '../../tools/lib/playWire.mjs';
import { rolledNodes, nextNodes, dayKeyOf, laterKeyOf, poseIn, GATHER_PLACES } from '../../tools/lib/playGather.mjs';
import { REGIONAL_DEFAULTS } from '../../src/net/regionalNodes.js';
import { herbKey, FOOD_HERBS } from '../../src/net/professionLaw.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';
import { mapPixelOfWire } from '../../src/net/wire.js';

test('every persona has goals the fleet can play, each first goal among them or played before them', () => {
  for (const [name, p] of Object.entries(PERSONAS)) {
    assert.ok(Object.keys(p.goals).length > 0, name);
    assert.deepEqual([...closedGoals(p)], [], `${name} names a goal no play answers`);
  }
});

test('the planner plays first goals in order, then by weight, never one twice running', () => {
  const p = PERSONAS.traveller;
  const rand = seededRand(7);
  const done = [];
  for (let k = 0; k < 40; k++) done.push(nextGoal(p, done, rand));
  assert.deepEqual(done.slice(0, 2), ['journey', 'road']);
  for (let k = 3; k < done.length; k++) assert.notEqual(done[k], done[k - 1]);
  assert.equal(nextGoal(p, ['journey', 'road'], rand, new Set(['journey', 'relog'])), 'road');
});

test('the same seed plans the same people; cheaters spread; a pair stands side by side and knows its mate', () => {
  const a = planPeople(20, { cheats: 0.2, seed: 3 });
  assert.deepEqual(a, planPeople(20, { cheats: 0.2, seed: 3 }));
  assert.equal(a.length, 20);
  const cheaters = a.filter((p) => p.cheater).map((p) => p.n);
  assert.equal(cheaters.length, 4);
  assert.ok(cheaters[0] < 5 && cheaters[3] >= 15, `spread: ${cheaters}`);
  for (const p of a.filter((x) => x.persona === 'pair')) assert.equal(a[p.mate].mate, p.n);
  assert.equal(planPeople(5, { cheats: 0 }).filter((p) => p.cheater).length, 0);
});

test('a cheater tries every family once before any twice', () => {
  const order = cheatOrder(seededRand(botSeed(1, 4)));
  assert.equal(order.length, CHEATS.length);
  const families = new Set(CHEATS.map((c) => c.family));
  assert.equal(new Set(order.slice(0, families.size).map((c) => c.family)).size, families.size);
});

test('the knobs: local or three remote addresses, the cap on bots against running servers', () => {
  assert.equal(parsePlayArgs(['--local', '--bots', '10']).local, 1);
  assert.throws(() => parsePlayArgs(['--bots', '10']), /--local/);
  const remote = ['--accounts', 'https://a.example', '--relay', 'wss://r.example', '--gs', 'wss://g.example'];
  assert.equal(parsePlayArgs([...remote, '--bots', String(BOTS_MOST)]).remote, true);
  assert.throws(() => parsePlayArgs([...remote, '--bots', String(BOTS_MOST + 1)]), /at most/);
  assert.throws(() => parsePlayArgs(['--accounts', 'http://a.example', '--relay', 'wss://r', '--gs', 'wss://g']), /not an address/);
  assert.throws(() => parsePlayArgs(['--local', '--personas', 'pirate']), /no persona/);
  assert.equal(parsePlayArgs(['--judge', 'run.jsonl']).judge, 'run.jsonl');
});

test('a journal row never carries a secret, however deep', () => {
  const row = journalSafe({ a: { secret: 's', tok: 't', ok: 1, deep: { sessionId: 'x', key: 'k', name: 'n' } }, password: 'p', list: [{ lease: 'l', g: 3 }] });
  assert.deepEqual(row, { a: { ok: 1, deep: { name: 'n' } }, list: [{ g: 3 }] });
  assert.ok(!JSON.stringify(journalSafe({ text: 'x'.repeat(1000) })).includes('x'.repeat(400)));
});

test("an answer's verdict: taken, held for its cause, cut, refused, or none from the wire", () => {
  assert.equal(answerVerdict('gain', { ok: true, rs: [{ i: 'a', c: 10 }] }, { cs: [{ c: 10 }] }), 'ok');
  assert.equal(answerVerdict('gain', { ok: true, rs: [{ i: 'a', c: 4 }] }, { cs: [{ c: 10 }] }), 'cut');
  assert.equal(answerVerdict('gain', { ok: true, rs: [{ i: 'a', c: 0, why: 'wait' }] }, { cs: [{ c: 10 }] }), 'kept');
  assert.equal(answerVerdict('gain', { ok: true, rs: [{ i: 'a', c: 0, why: 'source' }] }, { cs: [{ c: 10 }] }), 'refused');
  assert.equal(answerVerdict('pack', { ok: true, rs: [{ i: 'a', no: 'forged' }] }), 'refused');
  assert.equal(answerVerdict('act:deposit', { ok: false, why: 'shape' }), 'refused');
  assert.equal(answerVerdict('act:deposit', { ok: false, why: 'timeout' }), 'none');
  assert.equal(answerVerdict('checkpoint', null), 'none');
  // a thief the watch caught was answered, not refused: the arrest and the plea follow
  assert.equal(answerVerdict('steal', { ok: true, caught: true }), 'ok');
  assert.equal(answerVerdict('steal', { ok: false, why: 'seat' }), 'refused');
});

test('the judge: honest refusals with their log lines, cheats through and refused by family, watches, timings', () => {
  const ch = 'r0123456789abcdef0123';
  const rows = [
    { t: 'act', at: 1_794_838_281_000, bot: 1, persona: 'trader', ch, kind: 'act:deposit', sent: { k: 'deposit' }, answer: { ok: false, why: 'seat' }, verdict: 'refused', ms: 4 },
    { t: 'act', at: 1_794_838_281_100, bot: 1, persona: 'trader', ch, kind: 'gain', sent: {}, answer: { ok: true }, verdict: 'refused', ms: 6, mayRefuse: true },
    { t: 'act', at: 1_794_838_281_200, bot: 2, persona: 'cheater', ch: 'r1', cheat: 'claim-forged', kind: 'gain', answer: {}, verdict: 'refused', ms: 8 },
    { t: 'expect', at: 1_794_838_281_300, bot: 1, persona: 'trader', ch, what: 'the purse kept', ok: false, found: 'gold 10 then 0' },
    { t: 'cheat', at: 1_794_838_281_400, bot: 2, family: 'gold', id: 'claim-forged', tried: 'a million', gained: '0 gold', kept: false },
    { t: 'cheat', at: 1_794_838_281_500, bot: 2, family: 'move', id: 'teleport', tried: 'Wayrest', gained: 'seated', kept: true },
    { t: 'error', at: 1_794_838_281_600, bot: 3, persona: 'delver', error: 'no home (offline)' },
  ];
  const lines = [`1794838281050\trelay\tbank: ${ch} refused a deposit`, '1794838281060\tgs\tfoe watch-speed on someone', 'plain line with no time, a TypeError'];
  const j = judgeRun(rows, lines);
  assert.equal(j.bots, 3);
  assert.equal(j.honestRefused.length, 2);
  assert.deepEqual(j.honestRefused[0].log, [`bank: ${ch} refused a deposit`]);
  assert.equal(j.through.length, 1);
  assert.deepEqual(j.refusedBy, { gold: { refused: 1, through: 0 }, move: { refused: 0, through: 1 } });
  assert.equal(j.watched['watch-speed'], 1);
  assert.equal(j.errors.length, 2);
  assert.equal(j.timings['act:deposit'].n, 1);
  const text = reportLines(j).join('\n');
  assert.match(text, /HONEST REFUSED: 2/);
  assert.match(text, /CHEATS THAT GOT THROUGH: 1/);
  assert.match(text, /move\/teleport/);
});

test("the judge: a cheater's own refusals apart from the honest ones, and notes that are no verdict", () => {
  const rows = [
    { t: 'act', at: 1, bot: 4, persona: 'cheater', kind: 'act:deposit', answer: { ok: false, why: 'seat' }, verdict: 'refused', ms: 3 },
    { t: 'act', at: 2, bot: 5, persona: 'trader', kind: 'act:deposit', answer: { ok: false, why: 'seat' }, verdict: 'refused', ms: 3 },
    { t: 'note', at: 3, bot: 4, persona: 'cheater', what: 'the next dungeon after a reload', found: 'saved 40 of 90' },
  ];
  const j = judgeRun(rows, []);
  assert.equal(j.honestRefused.length, 1);
  assert.equal(j.afterCheat.length, 1);
  assert.equal(j.notes.length, 1);
  const text = reportLines(j).join('\n');
  assert.match(text, /after a cheat: 1/);
  assert.match(text, /NOTES .*: 1/);
});

test('--procs shares the people over processes: every bot once, a pair in one share', () => {
  const people = planPeople(40, { cheats: 0.2, seed: 3 });
  const shares = [0, 1, 2].map((k) => shareOf(people, k, 3));
  assert.deepEqual(shares.flat().map((p) => p.n).sort((a, b) => a - b), people.map((p) => p.n).sort((a, b) => a - b));
  for (const share of shares) for (const p of share) if (p.mate != null) assert.ok(share.some((q) => q.n === p.mate), `bot ${p.n}'s mate`);
  assert.equal(parsePlayArgs(['--local', '--procs', '4']).procs, 4);
  assert.throws(() => parsePlayArgs(['--local', '--procs', '0']), /--procs/);
  assert.throws(() => parsePlayArgs(['--slice', '0/2']), /--procs/);
});

test("the servers' log lines: a local run's timed line and a box's plain one", () => {
  assert.deepEqual(readLogLine('1794838281666\tgs\tgame server listening'), { at: 1794838281666, side: 'gs', text: 'game server listening' });
  assert.deepEqual(readLogLine('moves: r1 on landed'), { at: null, side: 'log', text: 'moves: r1 on landed' });
  assert.deepEqual(spreadOfMs([5, 1, 3, 2, 4]), { n: 5, p50: 3, p95: 5, max: 5 });
});

test("the places: each a pixel of the map, one town's buildings on its town's, a gate's on none", () => {
  for (const room of [PLACES.shop, PLACES.smith, PLACES.bank, PLACES.store, PLACES.tavern, PLACES.town]) assert.deepEqual(pixelOfRoom(room), TOWNS.charing.px, room);
  assert.deepEqual(pixelOfRoom(TOWNS.wayrest.room), [859, 244]);
  assert.deepEqual(pixelOfRoom(PLACES.dungeons[0]), [109, 158]);
  for (const d of PLACES.dungeons) assert.ok(pixelOfRoom(d), d);
  assert.equal(pixelOfRoom('gate:12345'), null);
  assert.deepEqual(pixelOfRoom('world:13,27'), [216, 440]);
  const court = openCourt(Date.UTC(2026, 10, 16, 12));
  assert.ok(court === null || /^gate:\d+$/.test(court));
});

test("the local stack: the beta's strict settings, and no live or beta address left in its configs", () => {
  assert.equal(BETA_SETTINGS.relay.CLAIMS, 'on');
  assert.equal(BETA_SETTINGS.gs.GS_GRANTS, 'on');
  assert.equal(BETA_SETTINGS.gs.GS_RISE, 'refuse');
  assert.deepEqual(stackPorts(9400), { accountBase: 9400, account: 9401, accountCtl: 9402, relay: 9403, relayDoor: 9404, gs: 9405, judge: 9406 });
  const toml = 'a = "https://beta-accounts.daggerfalljs.dev"\nb = "wss://beta-gs.daggerfalljs.dev"\n# https://beta-relay.daggerfalljs.dev\n';
  const { text, left } = localToml(toml, { accounts: 'http://127.0.0.1:1', relay: 'http://127.0.0.1:2' });
  assert.equal(left, 0);
  assert.match(text, /a = "http:\/\/127\.0\.0\.1:1"/);
  // the configs the stack stands from, as it writes them: the account service's names the beta's sign-in pages too
  const at = { accounts: 'http://127.0.0.1:1', relay: 'http://127.0.0.1:2' };
  const accountToml = realmAccountToml(readFileSync('server-account/wrangler.toml', 'utf8'), {
    signIn: 'on',
    ownMode: BETA_SETTINGS.relay.OWN_MODE,
    eventKills: BETA_SETTINGS.relay.EVENT_KILLS,
  });
  assert.match(accountToml, /beta\.daggerfalljs\.dev\/discord/, 'the sign-in page the rewrite must reach');
  assert.equal(localToml(accountToml, at).left, 0, "the account service's config");
  assert.equal(localToml(realmRelayToml(readFileSync('server/wrangler.toml', 'utf8'), 'key', { gsFoes: true }), at).left, 0, "the relay's config");
});

test("every bot's character carries the fleet's prefix", () => {
  assert.ok(botName(7, 'trader').startsWith(`${BOT_NAME_PREFIX} `));
  assert.notEqual(botName(7, 'trader'), botName(8, 'trader'));
});

test('the gatherer\'s knobs: the cheats a cheater tries, and the switch a local stack stands with', () => {
  const only = parsePlayArgs(['--local', '--only', 'roll-no-voucher,day-node']);
  assert.deepEqual(only.onlyCheats, ['roll-no-voucher', 'day-node']);
  assert.equal(parsePlayArgs(['--local']).onlyCheats, null, 'every cheat when none is named');
  assert.throws(() => parsePlayArgs(['--local', '--only', 'roll-no-voucher,fly']), /no cheat fly/);
  assert.equal(parsePlayArgs(['--local', '--spawns', 'measure']).spawns, 'measure');
  assert.throws(() => parsePlayArgs(['--local', '--spawns', 'loud']), /--spawns is/);
  assert.ok(CHEATS.filter((cheat) => cheat.family === 'gather').length >= 5);
});

test('the gatherer stands a roll\'s nodes as the page does, in the Bay and past it, and works the kinds in turn', () => {
  const grounds = [
    { climate: CLIMATES.Mountain, region: 23, jungle: false },
    { climate: CLIMATES.Mountain, region: 64, jungle: false },
  ];
  for (const ground of grounds) {
    const roll = { x: ground.region === 23 ? 300 : -120, y: ground.region === 23 ? 200 : 640, d: 20_437, w: 9, seed: 123_456_789 };
    const nodes = rolledNodes(roll, ground, REGIONAL_DEFAULTS, {});
    const kinds = new Set(nodes.map((node) => node.key.split(':')[0]));
    assert.deepEqual([...kinds].sort(), ['boulder', 'herb', 'tree', 'vein'], `region ${ground.region}`);
    for (const node of nodes) {
      const [, x, y, day, , w] = node.key.split(':').map(Number);
      assert.deepEqual([x, y, day, w], [roll.x, roll.y, roll.d, roll.w], node.key);
      assert.equal(node.tier, 1, 'a fresh character works the first tier alone');
      if (node.harvest !== 'herbs') assert.equal(typeof node.material, 'string');
      else if (String(node.material).startsWith('food:')) assert.ok([...FOOD_HERBS.values()].includes(node.material), 'a food is the Stores\' food');
      else {
        assert.match(String(node.material), /^(p[12]|herb):\d+$/, 'an herb is named by its plant group or its own template');
        assert.equal(node.material, herbKey(Number(String(node.material).split(':')[1]), ground.region), 'its region\'s key');
      }
    }
    const firstFour = nextNodes(nodes, new Set(), 4);
    assert.equal(new Set(firstFour.map((node) => node.harvest)).size, 4, 'one of each kind before a second');
    const afterThose = nextNodes(nodes, new Set(firstFour.map((node) => node.key)), nodes.length);
    assert.ok(afterThose.every((node) => !firstFour.includes(node)), 'a node taken is not worked again');
  }
});

test('the gatherer\'s cheat keys and poses: the day\'s node, the next half hour\'s, and the pixel a pose stands in', () => {
  assert.equal(dayKeyOf('vein:300:200:20437:3:47'), 'vein:300:200:20437:3');
  assert.equal(laterKeyOf('vein:300:200:20437:3:47'), 'vein:300:200:20437:3:0', 'the half hour wraps at midnight');
  assert.equal(laterKeyOf('herb:-120:640:20437:1:9'), 'herb:-120:640:20437:1:10');
  for (const place of GATHER_PLACES) {
    const pose = poseIn(place.px);
    assert.deepEqual(mapPixelOfWire(pose.x, pose.z), [...place.px], place.name);
  }
  assert.ok(GATHER_PLACES.some((place) => place.px[1] < 0), 'a place past the Bay');
});

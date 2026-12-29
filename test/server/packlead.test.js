// The level a dungeon's packs grow by on the game server (game-server/src/packLead.js): the ask of the relay it seals
// (src/net/gsLeadLaw.js), the relay's door and the hub's word (server/src/gsLead.js), and what a room does with it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { leadAskerOf, roomPackLevel } from '../../game-server/src/packLead.js';
import { gsLeadDoor, partyLevels } from '../../server/src/gsLead.js';
import { setHarderEnemiesBook } from '../../src/net/harderEnemiesSwitch.js';
import {
  GS_LEAD_MAX_BYTES,
  GS_LEAD_PATH,
  GS_LEAD_SIG_HEADER,
  openGsLead,
  sealGsLead,
} from '../../src/net/gsLeadLaw.js';
import { importGsPassKey } from '../../src/net/gsPass.js';
import { sealGsKin } from '../../src/net/gsKinLaw.js';
import { GATE_INTERNAL_PARTY } from '../../src/net/wire.js';
import { leaderPackLevel } from '../../src/systems/packGrowth.js';

const SECRET = 'ab'.repeat(32);
const NOW = 1_800_000_000_000;
const PLAIN = { regionIndex: 17, mapTableData: { mapId: 5000, dungeonType: 0 } };

/** The relay's env, whose hub answers `levels` for any account it is asked for, or fails for none. */
function relayEnv(levels) {
  const asked = [];
  const fetchHub = async (request) => {
    assert.equal(new URL(request.url).pathname, GATE_INTERNAL_PARTY);
    asked.push((await request.json()).lead);
    return levels ? new Response(JSON.stringify(levels)) : new Response('{"error":"down"}', { status: 503 });
  };
  return {
    asked,
    env: { GS_PASS_KEY: SECRET, ROOMS: { idFromName: (name) => name, get: () => ({ fetch: fetchHub }) } },
  };
}
/** The game server's asker over the relay's own door. */
const askerOver = (env, log = () => {}) =>
  leadAskerOf({
    url: 'https://relay.test',
    secret: SECRET,
    log,
    fetch: (url, init) => gsLeadDoor(new Request(url, init), env),
  });

test('an ask sealed under the key opens, and a changed one, a stale one or an ask of another kind opens none', async () => {
  const key = await importGsPassKey(SECRET);
  const { body, sig } = await sealGsLead(key, 'acct-ann', NOW);
  assert.equal((await openGsLead(key, body, sig, NOW + 1000))?.s, 'acct-ann');
  assert.equal(
    await openGsLead(key, new TextEncoder().encode(new TextDecoder().decode(body).replace('ann', 'ben')), sig, NOW),
    null,
  );
  assert.equal(await openGsLead(key, body, sig, NOW + 60_001), null);
  assert.equal(await openGsLead(await importGsPassKey('cd'.repeat(32)), body, sig, NOW), null);
  const kin = await sealGsKin(key, [], NOW);
  assert.equal(await openGsLead(key, kin.body, kin.sig, NOW), null);
  assert.equal(
    await openGsLead(key, body, (await sealGsKin(key, [], NOW)).sig, NOW),
    null,
    'the seal covers what kind of ask it is',
  );
});

test("the game server hears the leader's level from the relay, and the group's while the leader mentors it", async () => {
  const { env, asked } = relayEnv({ lead: 34, rest: [31, 40] });
  assert.equal(await (await askerOver(env))('acct-ann'), 34);
  assert.deepEqual(asked, ['acct-ann']);
  assert.equal(
    await (
      await askerOver(relayEnv({ lead: 34, rest: [12] }).env)
    )('acct-ann'),
    leaderPackLevel(34, [12]),
    "a mentor's world",
  );
  assert.ok(Number(leaderPackLevel(34, [12])) < 20);
  assert.equal(await (await askerOver(relayEnv({ lead: null, rest: [] }).env))('acct-ann'), null, 'one in no party');
  assert.equal(await leadAskerOf({ url: null, secret: SECRET }), null);
});

test("a relay that does not answer is said once, and the first player's own level stands", async () => {
  const lines = [];
  const askLead = await askerOver(relayEnv(null).env, (line) => lines.push(line));
  assert.equal(await askLead('acct-ann'), null);
  assert.equal(await askLead('acct-ann'), null);
  assert.equal(lines.length, 1);
  assert.equal(await roomPackLevel({ location: PLAIN, kept: null, account: 'acct-ann', level: 22, askLead }), 22);
});

test("the relay's door takes only a sealed ask", async () => {
  const { env, asked } = relayEnv({ lead: 34, rest: [] });
  const post = (body, headers = {}, over = {}) =>
    gsLeadDoor(new Request(`https://relay.test${GS_LEAD_PATH}`, { method: 'POST', body, headers, ...over }), env);
  assert.equal((await gsLeadDoor(new Request(`https://relay.test${GS_LEAD_PATH}`), env)).status, 405);
  assert.equal((await post('{}')).status, 403);
  assert.equal((await post('x'.repeat(GS_LEAD_MAX_BYTES + 1))).status, 413);
  const { body, sig } = await sealGsLead(await importGsPassKey(SECRET), 'acct-ann', Date.now());
  assert.equal(
    (
      await gsLeadDoor(
        new Request(`https://relay.test${GS_LEAD_PATH}`, {
          method: 'POST',
          body,
          headers: { [GS_LEAD_SIG_HEADER]: sig },
        }),
        { ...env, GS_PASS_KEY: undefined },
      )
    ).status,
    404,
  );
  assert.deepEqual(asked, [], 'and none of these reached the hub');
  assert.equal((await post(body, { [GS_LEAD_SIG_HEADER]: sig })).status, 200);
});

test("the hub says the levels its party's members are online with, the leader's apart", async () => {
  const member = (acct, cl, online = true) => ({ acct, online, p: { cl } });
  const hub = (party, members) => ({
    _acct: async () => ({}),
    _myParty: async () => [party],
    _accts: async () => new Map(),
    _partyView: () => ({ members }),
  });
  const party = { leader: 'b', members: ['a', 'b', 'c', 'd'] };
  const members = [member('a', 12), member('b', 34), member('c', 20, false), member('d', undefined)];
  assert.deepEqual(await partyLevels(hub(party, members), 'a'), { lead: 34, rest: [12] });
  assert.deepEqual(
    await partyLevels(hub({ ...party, leader: 'c' }, members), 'a'),
    { lead: null, rest: [12, 34] },
    'a leader who is away says none',
  );
  assert.deepEqual(await partyLevels(hub(null, []), 'a'), { lead: null, rest: [] });
});

test('a room built again keeps its packs, one from before packs grew has none, and a place of its own difficulty none', async () => {
  const askLead = async () => 34;
  const levelOf = (over) =>
    roomPackLevel({ location: PLAIN, kept: null, account: 'acct-ann', level: 12, askLead, ...over });
  assert.equal(await levelOf({}), 34);
  assert.equal(await levelOf({ account: null }), 12);
  assert.equal(await levelOf({ kept: { pack: 21 } }), 21);
  assert.equal(await levelOf({ kept: {} }), 0);
  assert.equal(await levelOf({ location: { ...PLAIN, elite: true } }), 0);
  setHarderEnemiesBook({ harderEnemiesOpen: () => false });
  try {
    assert.equal(await levelOf({}), 0, 'and none while the switch is off');
  } finally {
    setHarderEnemiesBook(null);
  }
});

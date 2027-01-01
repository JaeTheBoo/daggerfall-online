// The enchanting station's disenchant as its page presses it (src/scenes/disenchantHost.js): the pieces out of the pack
// once and back where they were on a refusal, the refused ones named and the rest asked for again, one fee payment a
// request and paid before the hold, and nothing of one character's moved for another.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { accountRefusalText } from '../../src/net/accountClient.js';
import { createProfBook } from '../../src/net/profBook.js';
import { createDisenchant } from '../../src/scenes/disenchantHost.js';
import { pressAnswer } from '../disenchantStation.mjs';

const HALL_FEE = 50;
const GOLD = 1000;
const HALL = Object.freeze({ kind: 'shop', fee: HALL_FEE });
const RECORD = Object.freeze({ id: 'record-A', lease: 'lease-A', seq: 1 });
const noWait = async () => {};
const turn = () => new Promise((resolve) => setImmediate(resolve));

/** Pieces of a pack by their ids. @param {...string} names */
const piecesOf = (...names) => names.map((provenance) => ({ provenance }));
const namesIn = (pack) => pack.map(({ provenance }) => provenance);

/** The service's refusal of a request, naming each piece that cannot go: `[id, error, why]`. */
const refusedFor = (...refused) => ({
  ok: false,
  error: refused[0][1],
  refused: refused.map(([provenance, error, why]) => ({ provenance, error, ...(why ? { why } : {}) })),
});
const gaveFor = (provenances) => ({ ok: true, data: { essence: 2 * provenances.length, xp: 10 * provenances.length } });

/** A storage of its own for a book. */
const memoryStorage = () => {
  const kept = new Map();
  return { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, String(value)) };
};

/**
 * The host over a pack, with a real book. `answers` are the service's, one a request, and the last answers the rest too;
 * each may be a function of the pieces asked. `home` says whether a home takes the fees: its fee is refused inside the
 * hold, as a home answers no act while its lease is lent. `seen` is what happened, in order.
 */
function stand(
  names,
  { answers = [gaveFor], at = HALL, isRealm = true, home = true, purse = GOLD, payRefusal = null } = {},
) {
  const playerEntity = { items: piecesOf(...names), goldPieces: purse };
  const seen = { asked: [], fees: [], checkpoints: 0, saves: 0, refreshes: 0, transacts: 0, packs: [] };
  const who = { name: 'A' };
  let isHeld = false;
  const door = {
    account: () => 'account',
    disenchant: async (_character, provenances, requestId, realm, station) => {
      seen.asked.push({ provenances: [...provenances], requestId, realm, station });
      seen.packs.push(namesIn(playerEntity.items));
      const answer = answers[Math.min(seen.asked.length, answers.length) - 1];
      return typeof answer === 'function' ? answer(provenances) : answer;
    },
  };
  const book = createProfBook({ door, storage: memoryStorage(), character: () => who.name, sleep: noWait });
  book.refresh = async () => {
    seen.refreshes += 1;
    return { ok: true };
  };
  const session = {
    async transact(call) {
      seen.transacts += 1;
      isHeld = true;
      try {
        return await call(RECORD);
      } finally {
        isHeld = false;
      }
    },
  };
  const fees = {
    press: (_station, fee, _told, pieces) => ({
      home,
      pay: async () => {
        seen.fees.push([fee, pieces, isHeld ? 'inside the hold' : 'before the hold']);
        if (!home) return { ok: true, st: null };
        return payRefusal ? { ok: false, text: payRefusal } : { ok: true, st: { v: `voucher-${seen.fees.length}` } };
      },
    }),
  };
  const disenchant = createDisenchant({
    playerEntity,
    book,
    fees,
    session: isRealm ? session : null,
    stationHere: () => at,
    whoPlays: () => who.name,
    checkpoint: () => {
      seen.checkpoints += 1;
    },
    changed: () => {
      seen.saves += 1;
    },
  });
  return { disenchant, playerEntity, seen, who };
}

test('every chosen piece goes in one request with one fee payment for them all, made before the hold (mutants: a request a piece; the fee asked inside the hold; the pieces still in the pack as the service is asked)', async () => {
  const { disenchant, playerEntity, seen } = stand(['a', 'keep', 'b', 'c']);
  const answer = await disenchant(['a', 'b', 'c']);
  const gave = { essence: 6, xp: 30 };
  assert.deepEqual(answer, pressAnswer(['a', 'b', 'c'], { gave, paid: 3 * HALL_FEE }));
  assert.deepEqual(seen.fees, [[HALL_FEE, 3, 'before the hold']]);
  assert.equal(seen.asked.length, 1);
  assert.deepEqual(seen.asked[0].provenances, ['a', 'b', 'c']);
  assert.deepEqual([seen.asked[0].realm, seen.asked[0].station], [RECORD, { v: 'voucher-1' }]);
  assert.deepEqual(seen.packs, [['keep']], 'out of the pack before the service hears of them');
  assert.deepEqual(namesIn(playerEntity.items), ['keep']);
  assert.equal(playerEntity.goldPieces, GOLD, 'the home took the fee, not the page');
  assert.equal(seen.saves, 1);
});

test('a refused piece goes back where it was and the rest are asked for again without it, under a new fee (mutants: put back at the end; the refused piece asked for again)', async () => {
  const names = ['a', 'keep', 'b', 'c', 'd'];
  const { disenchant, playerEntity, seen } = stand(names, {
    answers: [refusedFor(['b', 'prof-piece-busy'], ['d', 'prof-piece-gone']), gaveFor],
  });
  const answer = await disenchant(['a', 'b', 'c', 'd']);
  assert.deepEqual(
    seen.asked.map(({ provenances }) => provenances),
    [
      ['a', 'b', 'c', 'd'],
      ['a', 'c'],
    ],
  );
  assert.notEqual(seen.asked[0].requestId, seen.asked[1].requestId, 'another request, not the refused one again');
  assert.deepEqual(
    seen.fees.map(([fee, pieces]) => [fee, pieces]),
    [
      [HALL_FEE, 4],
      [HALL_FEE, 2],
    ],
  );
  assert.deepEqual(namesIn(playerEntity.items), ['keep', 'b', 'd'], 'each in its own place');
  assert.deepEqual(answer, {
    ...pressAnswer(['a', 'c'], { gave: { essence: 4, xp: 20 }, paid: 2 * HALL_FEE }),
    refused: [
      { provenance: 'b', text: accountRefusalText('prof-piece-busy') },
      { provenance: 'd', text: accountRefusalText('prof-piece-gone') },
    ],
  });
});

test('every piece refused: each says why, nothing is asked again, nothing is paid and the pack is as it was', async () => {
  const names = ['a', 'keep', 'b'];
  const { disenchant, playerEntity, seen } = stand(names, {
    answers: [refusedFor(['a', 'prof-piece-busy'], ['b', 'prof-piece-busy'])],
  });
  const answer = await disenchant(['a', 'b']);
  assert.equal(seen.asked.length, 1);
  assert.deepEqual(namesIn(playerEntity.items), names);
  assert.deepEqual([answer.gone, answer.paid, answer.gave, answer.text], [[], 0, null, null]);
  assert.deepEqual(
    answer.refused.map(({ provenance }) => provenance),
    ['a', 'b'],
  );
  assert.equal(seen.saves, 0);
});

test('a refusal that names no piece stops the press with the pack as it was', async () => {
  const names = ['a', 'b'];
  const { disenchant, playerEntity, seen } = stand(names, { answers: [{ ok: false, error: 'voucher-used' }] });
  const answer = await disenchant(names);
  assert.deepEqual(answer, pressAnswer([], { text: accountRefusalText('voucher-used') }));
  assert.equal(seen.asked.length, 1);
  assert.deepEqual(namesIn(playerEntity.items), names);
});

for (const [who, home, purseLeft] of [
  ['a home took the fee of the lost press', true, GOLD],
  ['the page pays the station itself', false, GOLD - 2 * HALL_FEE],
])
  test(`a piece an earlier press took leaves the pack too, and the rest are taken apart: ${who} (mutants: its fee never paid; paid twice)`, async () => {
    const { disenchant, playerEntity, seen } = stand(['a', 'b', 'keep'], {
      home,
      answers: [refusedFor(['a', 'prof-no-piece', 'disenchanted']), gaveFor],
    });
    const answer = await disenchant(['a', 'b']);
    assert.deepEqual([answer.gone, answer.already, answer.refused], [['b'], ['a'], []]);
    assert.deepEqual(namesIn(playerEntity.items), ['keep']);
    assert.equal(playerEntity.goldPieces, purseLeft);
    assert.equal(answer.paid, home ? HALL_FEE : 2 * HALL_FEE);
    assert.equal(seen.refreshes, 1, 'the Stores read again: the answer that moved them was lost');
  });

test('a piece the pack no longer holds is refused before its fee is paid, and the rest go (mutants: a fee paid for it)', async () => {
  const { disenchant, seen } = stand(['a', 'b']);
  const answer = await disenchant(['a', 'sold', 'b']);
  assert.deepEqual(seen.fees, [[HALL_FEE, 2, 'before the hold']]);
  assert.deepEqual(seen.asked[0].provenances, ['a', 'b']);
  assert.deepEqual(answer.refused, [{ provenance: 'sold', text: accountRefusalText('prof-piece-gone') }]);
  assert.deepEqual(answer.gone, ['a', 'b']);
});

test('a fee the home refuses is said, and the pieces, the record and the service are left alone', async () => {
  const payRefusal = 'You do not have enough gold for the fee.';
  const { disenchant, playerEntity, seen } = stand(['a', 'b'], { payRefusal });
  assert.deepEqual(await disenchant(['a', 'b']), pressAnswer([], { text: payRefusal }));
  assert.deepEqual([seen.transacts, seen.checkpoints, seen.asked], [0, 0, []]);
  assert.deepEqual(namesIn(playerEntity.items), ['a', 'b']);
});

test('a purse short of the whole fee and a player who left the station are refused before anything is asked', async () => {
  const short = stand(['a', 'b'], { purse: 2 * HALL_FEE - 1 });
  assert.equal((await short.disenchant(['a', 'b'])).text, 'The enchanter asks 100 gold for them. You carry 99.');
  assert.deepEqual([short.seen.fees, short.seen.asked], [[], []]);
  const away = stand(['a'], { at: null });
  assert.equal((await away.disenchant(['a'])).text, 'You are not at an enchanting station.');
  assert.deepEqual([away.seen.fees, away.seen.asked], [[], []]);
});

test("a station that asks nothing still has its room's word asked for, and nothing is paid", async () => {
  const { disenchant, seen } = stand(['a', 'b'], { at: { kind: 'home', fee: 0 } });
  const answer = await disenchant(['a', 'b']);
  assert.deepEqual(seen.fees, [[0, 2, 'before the hold']]);
  assert.deepEqual([answer.gone, answer.paid], [['a', 'b'], 0]);
});

test('an offline character pays at the answer, and a refused request takes nothing', async () => {
  const offline = { isRealm: false, home: false };
  const made = stand(['a', 'keep', 'b'], offline);
  const answer = await made.disenchant(['a', 'b']);
  assert.deepEqual([answer.gone, answer.paid], [['a', 'b'], 2 * HALL_FEE]);
  assert.equal(made.playerEntity.goldPieces, GOLD - 2 * HALL_FEE);
  assert.deepEqual(namesIn(made.playerEntity.items), ['keep']);
  assert.deepEqual([made.seen.transacts, made.seen.asked[0].realm], [0, null]);

  const refused = stand(['a', 'b'], {
    ...offline,
    answers: [refusedFor(['a', 'prof-piece-busy'], ['b', 'prof-piece-busy'])],
  });
  assert.deepEqual((await refused.disenchant(['a', 'b'])).gone, []);
  assert.deepEqual([refused.playerEntity.goldPieces, namesIn(refused.playerEntity.items)], [GOLD, ['a', 'b']]);
});

test('a lost answer whose work landed takes the pieces and reads the Stores again, with nothing said of what they gave', async () => {
  const { disenchant, playerEntity, seen } = stand(['a', 'b'], {
    answers: [
      { ok: false, error: 'offline' },
      { ok: false, error: 'seq', seq: RECORD.seq + 1 },
    ],
  });
  const answer = await disenchant(['a', 'b']);
  assert.deepEqual([answer.gone, answer.gave, answer.text], [['a', 'b'], null, null]);
  assert.equal(seen.asked[0].requestId, seen.asked[1].requestId, 'asked again as the same work');
  assert.equal(seen.fees.length, 1, 'and paid once');
  assert.deepEqual(playerEntity.items, []);
  assert.equal(seen.refreshes, 1);
});

for (const [how, settled] of [
  ['refused', { ok: false, error: 'prof-piece-busy' }],
  ['made', { ok: true, data: { essence: 4, xp: 20, realm: { seq: 2 } } }],
])
  test(`a press ${how} after another character took over moves nothing of the new one's (mutants: a piece put into their pack; their purse charged)`, async () => {
    let settle;
    const pending = new Promise((resolve) => {
      settle = resolve;
    });
    const { disenchant, playerEntity, seen, who } = stand(['a', 'b'], { home: false, answers: [() => pending] });
    const first = playerEntity.items;
    const press = disenchant(['a', 'b']);
    while (!seen.asked.length) await turn();
    assert.deepEqual(first, [], 'out of the pack as the service is asked');
    const second = piecesOf('theirs');
    who.name = 'B';
    playerEntity.items = second;
    settle(settled);
    const answer = await press;
    assert.match(answer.text, /^Your character changed while disenchanting\./);
    assert.deepEqual(namesIn(second), ['theirs']);
    assert.deepEqual(namesIn(first), how === 'refused' ? ['a', 'b'] : [], 'their own list alone is settled');
    assert.equal(playerEntity.goldPieces, GOLD);
    assert.equal(seen.checkpoints, 1, 'the next character is not saved for them');
    assert.equal(seen.saves, 0);
  });

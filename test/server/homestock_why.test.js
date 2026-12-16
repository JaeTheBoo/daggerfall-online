// @ts-check
// The home's way to the stock says why a roll went unanswered (server/src/homeStock.js askStockWhy), and the home
// logs those rolls a line a minute at most (unansweredTally): a page asks again twice a second while it waits.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { askStock, askStockWhy, unansweredTally, STOCK_UNANSWERED_LOG_MS } from '../../server/src/homeStock.js';

const JUDGE_KEY = 'k'.repeat(32);

/**
 * A realm whose game server answers each stock ask with `answer`: a Response, or a throw.
 * @param {() => Response} answer
 */
const realmAnswering = (answer) => ({ GS_JUDGE_KEY: JUDGE_KEY, JUDGE: { fetch: async () => answer() } });

/** An error named as the runtime names a fetch's own, as AbortSignal.timeout's is. @param {string} name */
const namedError = (name) => Object.assign(new Error(name), { name });

test('home stock: an answer is passed on, and every way to have none is named', async () => {
  const asked = { seat: 'interior:m1.2', asks: [] };
  const lists = { ok: true, lists: [[]] };
  assert.deepEqual(await askStockWhy(realmAnswering(() => Response.json(lists)), asked), { answer: lists, why: null });
  assert.deepEqual(await askStock(realmAnswering(() => Response.json(lists)), asked), lists, 'askStock is the answer alone');
  const cases = [
    [{}, 'no judge'],
    [realmAnswering(() => Response.json({ ok: false, why: 'shape' }, { status: 400 })), 'refused shape'],
    [realmAnswering(() => new Response('<html>', { status: 502 })), 'unreadable'],
    [
      realmAnswering(() => {
        throw namedError('TimeoutError');
      }),
      'timeout',
    ],
    [
      realmAnswering(() => {
        throw new TypeError('fetch failed');
      }),
      'unreachable',
    ],
  ];
  for (const [env, why] of cases) assert.deepEqual(await askStockWhy(env, asked), { answer: null, why }, String(why));
});

test('home stock: the first unanswered roll is logged at once, the rest of the minute counted into the next line', () => {
  const tally = unansweredTally();
  const start = 1_000_000;
  assert.equal(tally.noted(start), 1);
  assert.equal(tally.noted(start + 500), 0);
  assert.equal(tally.noted(start + STOCK_UNANSWERED_LOG_MS - 1), 0);
  assert.equal(tally.noted(start + STOCK_UNANSWERED_LOG_MS), 3, 'the two held back and this one');
  assert.equal(tally.noted(start + STOCK_UNANSWERED_LOG_MS + 1), 0);
});

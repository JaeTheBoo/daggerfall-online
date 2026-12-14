// @ts-check
// How the account service asks the game server's judge a question that carries no save: through the JUDGE binding,
// with the judge's key, waiting a bounded time. Every ask answers the judge's JSON, or null when no judge is bound,
// it does not answer in time, or its answer is not JSON. The asker reads the answer with its own law.
import { JUDGE_KEY_HEADER, JUDGE_PATH } from '../../src/net/realm/actKinds.js';

/**
 * Whether this service can ask the judge: the JUDGE binding and the judge's key are both set.
 * @param {any} env
 */
export const judgeBound = (env) =>
  typeof env?.JUDGE?.fetch === 'function' && typeof env?.GS_JUDGE_KEY === 'string' && env.GS_JUDGE_KEY.length > 0;

/**
 * The judge's answer to `question`, or null when no judge is bound, it does not answer in `waitMs`, it answers an
 * error status or its answer is not JSON.
 * @param {any} env
 * @param {object} question
 * @param {number} waitMs
 * @returns {Promise<unknown>}
 */
export async function askJudge(env, question, waitMs) {
  if (!judgeBound(env)) return null;
  try {
    const request = new Request(`https://judge${JUDGE_PATH}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
      body: JSON.stringify(question),
      signal: AbortSignal.timeout(waitMs),
    });
    const response = await env.JUDGE.fetch(request);
    return response.ok ? await response.json().catch(() => null) : null;
  } catch {
    return null;
  }
}

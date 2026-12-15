// @ts-check
// The worker's side of jobClient.js: each job message runs its kind's handler and is answered by id, its answer's
// buffers moved where the handler names them; a handler that throws is answered `failed`, and the page makes that
// job itself. State messages run their handler and are not answered. Pure: a worker has no DOM.

/**
 * An answer whose buffers are moved to the page, not copied.
 * @template T
 * @param {T} answer
 * @param {Transferable[]} transfer the buffers inside `answer` the worker will not read again
 * @returns {{ answer: T, transfer: Transferable[], isMovedAnswer: true }}
 */
export function movedAnswer(answer, transfer) {
  return { answer, transfer, isMovedAnswer: true };
}

/**
 * Serve jobs on `scope` (the worker's global): `jobs[kind](input)` answers a job (a value, a movedAnswer, or a
 * promise of either); `states[kind](input)` takes a state message.
 * @param {{ jobs?: Record<string, (input: any) => any>, states?: Record<string, (input: any) => void>,
 *   scope?: { onmessage: any, postMessage: Function } }} handlers
 * @returns {(e: { data: any }) => Promise<void>} the message handler, also installed on `scope`
 */
export function serveJobs({ jobs = {}, states = {}, scope = /** @type {any} */ (globalThis) }) {
  const onMessage = async (/** @type {{ data: any }} */ e) => {
    const message = e.data;
    if (message?.type === 'state') {
      states[message.kind]?.(message.input);
      return;
    }
    if (message?.type !== 'job') return;
    const handler = jobs[message.kind];
    try {
      if (!handler) throw new Error(`no handler for ${message.kind}`);
      const result = await handler(message.input);
      if (result?.isMovedAnswer) scope.postMessage({ type: 'answer', id: message.id, answer: result.answer }, result.transfer);
      else scope.postMessage({ type: 'answer', id: message.id, answer: result });
    } catch (error) {
      scope.postMessage({ type: 'failed', id: message.id, reason: String(/** @type {any} */ (error)?.message ?? error) });
    }
  };
  scope.onmessage = onMessage;
  return onMessage;
}

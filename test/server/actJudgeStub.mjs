// A judge's thread for the door's tests (game-server/src/actPool.js): it loads nothing and answers each act with what
// its body says. `wait` holds the answer that many ms, `hang` never answers, and the set names the act's kind.
import { parentPort } from 'node:worker_threads';

parentPort.on('message', ({ n, bytes }) => {
  const m = JSON.parse(new TextDecoder().decode(bytes));
  if (m.hang) for (;;);
  setTimeout(() => parentPort.postMessage({ n, status: 200, body: { ok: true, set: { heard: m.k ?? null } }, k: m.k ?? '?', id: '-' }), m.wait ?? 0);
});
parentPort.postMessage({ ready: true });

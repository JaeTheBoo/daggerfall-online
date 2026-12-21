// One of the judge's threads (actPool.js). It loads the rules and the game's magic files once, says it is ready, and
// then answers each act it is handed (actVerdict.js judgeBody), and holds what the main thread posts to every thread
// (judgePost). Its console is shut before anything loads: a restore writes lines about the save it reads, and a save's
// contents are never logged.
import { parentPort, workerData } from 'node:worker_threads';

const quiet = () => {};
for (const name of ['log', 'info', 'warn', 'error', 'debug', 'trace']) console[name] = quiet;
const { judgeSetup, judgeBody, judgePost } = await import('./actVerdict.js');
const ctx = await judgeSetup({ arena2: workerData?.arena2 ?? null });
parentPort.on('message', (m) => {
  // what the main thread tells every thread (actPool.js post) is held here, and answered with nothing
  if (typeof m?.post === 'string') return void judgePost(m.post, m.value);
  // the day's roll the main thread read for a delve vault's room rides beside the body, never in it
  const { n, bytes, dayRoll } = m;
  const a = judgeBody(bytes, dayRoll ? { ...ctx, dayRoll } : ctx);
  try {
    parentPort.postMessage({ n, ...a });
  } catch (e) {
    // An answer that cannot cross to the main thread fails its act alone, not the thread.
    parentPort.postMessage({ n, status: 500, body: { ok: false, why: 'error' }, k: a.k, id: a.id, note: e?.name ?? 'Error' });
  }
});
parentPort.postMessage({ ready: true });

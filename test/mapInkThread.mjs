// The held map's worker script on a thread of node's, for the tests: the page's own Worker shape over worker_threads,
// each thread with its own copy of every module. node has no OffscreenCanvas, so a canvas there is a recording one, and
// a tile's picture is the list of what was drawn on it.
import { Worker, isMainThread, parentPort } from 'node:worker_threads';
import { recordingCanvas } from './drawCalls.mjs';

if (!isMainThread) {
  globalThis.OffscreenCanvas = class {
    constructor(width, height) {
      return Object.assign(recordingCanvas(width, height), {
        transferToImageBitmap() {
          return { calls: this.calls.splice(0) };
        },
      });
    }
  };
  const { serveJobs } = await import('../src/systems/threads/jobServer.js');
  const { MAP_INK_JOBS, MAP_INK_STATES } = await import('../src/ui/ink/mapInkWorker.js');
  const scope = {
    onmessage: null,
    // a recorded picture is copied; only real buffers move
    postMessage: (message, transfer = []) =>
      parentPort.postMessage(
        message,
        transfer.filter((item) => item instanceof ArrayBuffer),
      ),
  };
  serveJobs({ jobs: MAP_INK_JOBS, states: MAP_INK_STATES, scope });
  parentPort.on('message', (data) => scope.onmessage({ data }));
}

/** The thread behind a page Worker's face, for a job client's `makeWorker`. It never keeps the test's process alive. */
export function mapInkThread() {
  const thread = new Worker(new URL(import.meta.url));
  const face = {
    onmessage: null,
    onerror: null,
    onmessageerror: null,
    /** Every message posted, for a test that reads what crossed. */
    posted: [],
    postMessage(message, transfer = []) {
      this.posted.push({ type: message.type, kind: message.kind, roads: message.input?.roads?.keys.length ?? 0 });
      thread.postMessage(message, transfer);
    },
    terminate: () => thread.terminate(),
  };
  thread.on('message', (data) => face.onmessage?.({ data }));
  thread.on('error', (error) => face.onerror?.(error));
  return face;
}

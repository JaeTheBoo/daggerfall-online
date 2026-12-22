// @ts-check
// The title screen's continent, built off the page's thread (introBuildWorker.js) - or, with no Worker, a factory that
// throws, or a worker that errors or dies, built on this thread instead. Either way the answer is the same arrays.
// `new Worker(new URL(...))` stays in exactly that spelling for Vite; the factory is injectable so node never
// evaluates `new Worker`.

function defaultWorkerFactory() {
  return new Worker(new URL('./introBuildWorker.js', import.meta.url), { type: 'module' });
}

/**
 * Start the build. A disposed build resolves nothing more.
 * @param {object} [options] the tests' stand-ins
 * @param {() => Worker | null} [options.factory] makes the worker
 * @param {(() => Promise<{ buildTamrielField: () => object }>) | null} [options.here] loads the build for this thread
 * @returns {{ field: Promise<any>, dispose: () => void }}
 */
export function startFieldBuild({ factory = defaultWorkerFactory, here = null } = {}) {
  let worker = null,
    disposed = false,
    settled = false,
    fellBack = false;
  let resolveField, rejectField;
  const field = new Promise((resolve, reject) => {
    resolveField = resolve;
    rejectField = reject;
  });
  const give = (built) => {
    if (disposed || settled) return;
    settled = true;
    resolveField(built);
  };
  const stop = () => {
    if (!worker) return;
    worker.onmessage = null;
    worker.onerror = null;
    try {
      worker.terminate();
    } catch {
      /* gone */
    }
    worker = null;
  };
  const onThisThread = here ?? (() => import('./introTamriel.js'));
  const fallBack = async () => {
    if (fellBack || disposed) return;
    fellBack = true;
    stop();
    try {
      const { buildTamrielField } = await onThisThread();
      if (!disposed) give(buildTamrielField());
    } catch (error) {
      if (!settled) rejectField(error);
    }
  };
  try {
    worker = factory();
  } catch {
    worker = null;
  }
  if (!worker) void fallBack();
  else {
    worker.onmessage = (event) => {
      if (event.data?.t === 'field') {
        give(event.data.field);
        stop();
      } else void fallBack();
    };
    worker.onerror = (event) => {
      event?.preventDefault?.();
      void fallBack();
    };
    worker.postMessage({ t: 'build' });
  }
  // a rejection nobody is waiting on yet must not surface as unhandled
  field.catch(() => {});
  return {
    field,
    dispose() {
      disposed = true;
      stop();
    },
  };
}

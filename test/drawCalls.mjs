// A canvas that records what is drawn on it, for the tests that compare two paints of one thing.

/** The pens a drawn call is read with. */
const PENS = ['fillStyle', 'strokeStyle', 'lineWidth', 'globalAlpha'];

/** A canvas of a size whose `calls` lists each method called: its name, its plain arguments and the pens it was called with. */
export function recordingCanvas(width, height) {
  const calls = [];
  const canvas = { width, height, calls };
  const pens = {};
  const ctx = new Proxy(pens, {
    get(target, name) {
      if (name === 'canvas') return canvas;
      if (name in target) return target[name];
      if (name === 'putImageData') return undefined; // no ImageData in node: the painters take their path arm
      if (name === 'measureText') return () => ({ width: 0 });
      return (...args) => {
        const plain = args.map((arg) => (arg === null || typeof arg !== 'object' ? arg : (arg.calls?.length ?? [...arg])));
        calls.push([name, plain, ...PENS.map((pen) => pens[pen] ?? null)]);
      };
    },
  });
  canvas.getContext = () => ctx;
  return canvas;
}

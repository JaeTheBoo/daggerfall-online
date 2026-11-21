// The film's gate as it first stands: Begin (still disabled while the score is prepared) and Skip intro over the gate's
// ground. The score never answers here, so the gate holds for the shot; the film under it stays unseen.
import { runIntro } from '/src/ui/intro/introScreen.js';

export async function mount() {
  const theme = {
    prepare: () => new Promise(() => {}),
    unlock: async () => false,
    time: () => 0,
    setLevel() {},
    start: () => false,
    context: null,
    source: null,
    disposed: false,
    dispose: async () => {},
  };
  void runIntro({ theme, onReveal: () => {}, doc: document });
  await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
}

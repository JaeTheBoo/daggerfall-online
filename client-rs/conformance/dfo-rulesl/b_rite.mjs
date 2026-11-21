// src/scenes/riteHost.js createRiteHost against the Rust (crates/dfo-rulesl rite_site): fixtures/dfo-rulesl/b_rite.json.
// The real host is driven with no renderer: an omen names the site, the pixel stands at a translation, my feet stand
// at the heart, the relay keeps the rite, and the foes' door records each spawn (career, scene point, yaw). Each case
// is the circle's heart in the scene and the faithful stood there.
const src = '../../../src/';
const { createRiteHost } = await import(`${src}scenes/riteHost.js`);
const { riteWindow } = await import(`${src}net/gate/gateRite.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(62);

for (let k = 0; k < 120; k++) {
  const day = 20000 + Math.floor(rng() * 4000);
  const px = Math.floor(rng() * 1000), py = Math.floor(rng() * 500);
  const tr = [Math.round((rng() - 0.5) * 8000) / 4, Math.round(rng() * 400) / 8, Math.round((rng() - 0.5) * 8000) / 4];
  const ground = Math.round(rng() * 300) / 4;
  const win = riteWindow(day);
  const t = win.from + 5000;
  const spawned = [];
  let heart = null;
  const host = createRiteHost({
    now: () => t,
    omen: () => ({ site: { day, px, py, near: 'Daggerfall' } }),
    pixelTranslation: (x, y, out) => {
      out[0] = tr[0]; out[1] = tr[1]; out[2] = tr[2];
      return out;
    },
    groundAt: () => ground,
    feet: () => (heart ? [heart[0], heart[1], heart[2]] : null),
    online: () => true,
    foes: {
      spawn: (career, at, o) => {
        spawned.push([career, at, o.yaw]);
        return Promise.resolve(null);
      },
      list: () => [],
      drop: () => {},
      remove: () => {},
      reclaim: () => {},
      campId: () => 1,
    },
  });
  // the first frame finds the heart; the second, my feet on it, stands the faithful
  const c = host.frame();
  heart = c ? [...c.heart] : null;
  host.frame();
  add('riteStand', [day, px, py, tr, ground], { heart, spawned });
}
console.log(`b_rite: ${write('b_rite.json')} cases`);

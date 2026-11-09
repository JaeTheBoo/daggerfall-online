// @ts-check
// Dice that every machine rolls the same for the same name. A leaf, so the page, the game server and its judge all
// read one copy (roomLoot.js's room dice, levelUpAct.js's level-up health).

/** xmur3: a 32-bit hash stream of a string (each call the next word). */
export function hashStream(/** @type {string} */ str) {
  let h = 1779033703 ^ str.length;
  for (let i = 0; i < str.length; i++) {
    h = Math.imul(h ^ str.charCodeAt(i), 3432918353);
    h = (h << 13) | (h >>> 19);
  }
  return () => {
    h = Math.imul(h ^ (h >>> 16), 2246822507);
    h = Math.imul(h ^ (h >>> 13), 3266489909);
    return (h ^= h >>> 16) >>> 0;
  };
}

/** A stream in [0, 1) that is the same on every machine for the same name - sfc32 seeded by the name's hash, warmed a
 *  dozen draws. Every caller that asks for `name` gets the same draws in the same order. */
export function seededRolls(/** @type {string} */ name) {
  const h = hashStream(String(name));
  let a = h(),
    b = h(),
    c = h(),
    d = h();
  const next = () => {
    a >>>= 0;
    b >>>= 0;
    c >>>= 0;
    d >>>= 0;
    let t = (a + b) | 0;
    a = b ^ (b >>> 9);
    b = (c + (c << 3)) | 0;
    c = (c << 21) | (c >>> 11);
    d = (d + 1) | 0;
    t = (t + d) | 0;
    c = (c + t) | 0;
    return (t >>> 0) / 4294967296;
  };
  for (let i = 0; i < 12; i++) next();
  return next;
}

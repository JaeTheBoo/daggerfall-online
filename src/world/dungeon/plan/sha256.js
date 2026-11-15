// SHA-256 (FIPS 180-4), synchronous. The browser's digest is a promise, and a dungeon's identity is needed in the middle
// of a build that must not yield: two clients with the same layout must name it the same before either draws a frame.
// A leaf with no imports, so a worker and the relay can reach it.

const ROUND = new Uint32Array([
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01,
  0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
  0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
  0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08,
  0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
  0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]);

const rotr = (x, n) => (x >>> n) | (x << (32 - n));

/** The UTF-8 bytes of a string. */
export function utf8(text) {
  return new TextEncoder().encode(String(text));
}

/** SHA-256 of bytes (a Uint8Array, or a string read as UTF-8), as 64 lowercase hex digits. */
export function sha256Hex(input) {
  const bytes = typeof input === 'string' ? utf8(input) : input;
  const bitLength = bytes.length * 8;
  const padded = new Uint8Array((((bytes.length + 9 + 63) >> 6) << 6));
  padded.set(bytes);
  padded[bytes.length] = 0x80;
  const view = new DataView(padded.buffer);
  view.setUint32(padded.length - 8, Math.floor(bitLength / 0x100000000));
  view.setUint32(padded.length - 4, bitLength >>> 0);

  const state = new Uint32Array([0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19]);
  const w = new Uint32Array(64);
  for (let off = 0; off < padded.length; off += 64) {
    for (let i = 0; i < 16; i++) w[i] = view.getUint32(off + i * 4);
    for (let i = 16; i < 64; i++) {
      const sigma0 = rotr(w[i - 15], 7) ^ rotr(w[i - 15], 18) ^ (w[i - 15] >>> 3);
      const sigma1 = rotr(w[i - 2], 17) ^ rotr(w[i - 2], 19) ^ (w[i - 2] >>> 10);
      w[i] = (w[i - 16] + sigma0 + w[i - 7] + sigma1) >>> 0;
    }
    let [varA, varB, varC, varD, varE, varF, varG, varH] = state;
    for (let i = 0; i < 64; i++) {
      const temp1 = (varH + (rotr(varE, 6) ^ rotr(varE, 11) ^ rotr(varE, 25)) + ((varE & varF) ^ (~varE & varG)) + ROUND[i] + w[i]) >>> 0;
      const temp2 = ((rotr(varA, 2) ^ rotr(varA, 13) ^ rotr(varA, 22)) + ((varA & varB) ^ (varA & varC) ^ (varB & varC))) >>> 0;
      varH = varG;
      varG = varF;
      varF = varE;
      varE = (varD + temp1) >>> 0;
      varD = varC;
      varC = varB;
      varB = varA;
      varA = (temp1 + temp2) >>> 0;
    }
    state[0] += varA;
    state[1] += varB;
    state[2] += varC;
    state[3] += varD;
    state[4] += varE;
    state[5] += varF;
    state[6] += varG;
    state[7] += varH;
  }
  return Array.from(state, (x) => x.toString(16).padStart(8, '0')).join('');
}

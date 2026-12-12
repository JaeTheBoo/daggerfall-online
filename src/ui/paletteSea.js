// @ts-check
// Which of the painting's palette entries are water, as the chargen's province map (ui/provinceMap.js) reads them. It
// stands alone so a page that reads only the painting's sea reads nothing else of the chargen.

/**
 * Which palette entries the painting uses for water. Blue-dominant by a clear margin, so a brown river bank does not
 * qualify - the test is on the PALETTE, once, not on 64,000 pixels.
 * @param {((index: number) => number[]) | null | undefined} palette
 */
export function seaIndices(palette) {
  const sea = new Uint8Array(256);
  if (!palette) return sea;
  for (let i = 0; i < 256; i++) {
    const [r, g, b] = palette(i);
    if (b > r + 8 && b > g + 8) sea[i] = 1;
  }
  return sea;
}

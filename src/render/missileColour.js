// A missile archive's own colour, read off its art (the spell missiles 375-379, the player's own ARENA2): the
// CHROMA-WEIGHTED mean of its opaque texels, normalised so the brightest channel is 1. No imports, so any host can ask.
//
// A glowing missile is a blown-out white core inside a coloured halo. The core is the brightest and most opaque thing
// in the record, so a plain mean comes out near white; a texel with no saturation says nothing about the hue, so the
// weight is alpha times chroma (max channel minus min) and the halo votes. NORMALISED, because this is a light's colour
// and a tint's direction, not its strength. A record with no chromatic texel answers its plain alpha-weighted mean (a
// white missile is white); a black or empty one answers null.

/** @param {{ colors?: ArrayLike<number> } | null | undefined} color32 @returns {[number, number, number] | null} */
export function missileColourFrom(color32) {
  const d = color32?.colors;
  if (!d || !d.length) return null;
  let r = 0,
    g = 0,
    b = 0,
    w = 0; // chroma-weighted
  let pr = 0,
    pg = 0,
    pb = 0,
    pw = 0; // plain alpha-weighted, for the greyscale fallback
  for (let i = 0; i < d.length; i += 4) {
    const a = d[i + 3];
    if (!a) continue;
    const R = d[i],
      G = d[i + 1],
      B = d[i + 2];
    pr += R * a;
    pg += G * a;
    pb += B * a;
    pw += a;
    const chroma = Math.max(R, G, B) - Math.min(R, G, B);
    if (!chroma) continue;
    const k = a * chroma;
    r += R * k;
    g += G * k;
    b += B * k;
    w += k;
  }
  if (!w) {
    r = pr;
    g = pg;
    b = pb;
    w = pw;
  }
  if (!w) return null;
  const peak = Math.max(r, g, b);
  if (peak <= 0) return null;
  return [r / peak, g / peak, b / peak];
}

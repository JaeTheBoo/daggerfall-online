// @ts-check
// The shield's sprite, one texture a look: the forge's picture where it has one, else the mod's. A forge miss is asked
// again only once `stamp` moves (the art switch, the studio's install, the attached mods): one ask, not one a second.

/**
 * @param {{ art: { key: (index: number) => string, image: (index: number) => Promise<any> },
 *   modImage: (index: number) => Promise<any>, upload: (name: string, img: any) => any, stamp: () => string }} deps
 * @returns {(index: number) => any} the texture for Shield Widget's sprite `index` now, or null while none has loaded
 */
export function createShieldTextures({ art, modImage, upload, stamp }) {
  const tex = new Map();   // each look's texture
  const shown = new Map();   // each sprite's look last asked
  const missed = new Map();   // a look the forge had none of, by the stamp it was asked under
  return function textureFor(index) {
    if (!(index >= 0)) return null;
    const key = art.key(index);
    const miss = missed.get(key);
    if (!tex.has(key) || (miss !== undefined && miss !== stamp())) {
      let standIn = null;   // the last look drawn while the new one loads
      if (!tex.has(key)) tex.set(key, (standIn = tex.get(shown.get(index)) ?? null));
      const asked = stamp();
      missed.delete(key);
      art.image(index).then(async (img) => {
        if (img) return void tex.set(key, upload(`sw:${index}${img.key ? `:${img.key}` : ''}`, img));
        missed.set(key, asked);
        const mod = await modImage(index);
        const now = tex.get(key);
        if (mod && (!now || now === standIn)) tex.set(key, upload(`sw:${index}`, mod));   // never another look's picture
      }).catch((e) => console.warn('[shield widget] texture load failed', index, e));
    }
    shown.set(index, key);
    return tex.get(key);
  };
}

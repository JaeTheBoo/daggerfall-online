// The item pictures (crates/dfo-items picture.rs, crates/dfo-ui itemicon.rs) against the JS: `inventoryItemImage` and
// its dye for every template the item law knows, in every group it may be minted in, a handful of items each (material,
// variant, dyes, an artifact's record, own world fields, a kit's metal, a gilded gun, the bright dragon), for every race
// and both genders; then each distinct picture as requestIcon's classic arm draws it (the mask stripped, ChangeDye on
// its swatch, ART_PAL.COL, index 0 the cutout) - its size, an FNV-1a hash of its RGBA, its opaque bounds and the fit
// law's answer for each slot box. Writes fixtures/assets/itemart/{choices,pictures}.json (git-ignored: the pictures
// part reads ARENA2, and is skipped without it).
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const src = '../../src/';
const law = await import(`${src}systems/item/itemLaw.js`);
const tt = await import(`${src}systems/item/itemTemplates.js`);
const { RACE_KEYS } = await import(`${src}systems/races.js`);
const { morphologyOfRace } = await import(`${src}characters/paperdoll/paperdollArt.js`);
// The homes that register a picture or a dye of their own, as the client loads them.
for (const m of ['thunderlock.js', 'pistolet.js', 'dragon/dragonMount.js', 'professions/profTemplates.js']) await import(`${src}systems/${m}`);
await import('./items/boot.mjs');

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'assets', 'itemart');
mkdirSync(out, { recursive: true });

// ---- the choices ---------------------------------------------------------------------------------------------------
const ARMOR_MATS = [0, 0x100, 0x103, 0x200, 0x201, 0x202, 0x203, 0x204, 0x205, 0x206, 0x207, 0x208, 0x209];
const who = RACE_KEYS.flatMap((race) => ['male', 'female'].map((gender) => ({ race, gender })));
function items(i, group) {
  const base = { group, templateIndex: i };
  const material =
    group === 'Weapons' ? i % 10 : group === 'Armor' ? ARMOR_MATS[i % ARMOR_MATS.length] : i % 4;
  return [
    base,
    { ...base, material, variant: i % 7 },
    { ...base, material, variant: (i * 3) % 5, dyeColor: i % 26 },
    { ...base, dye: i % 10, nativeMaterialValue: i % 10 },
    { ...base, artifact: true, playerTextureRecord: i % 40, ...(i % 2 ? { playerTextureArchive: 432 } : {}) },
    { ...base, worldTextureArchive: 200 + (i % 60), worldTextureRecord: i % 9, material: 0x100, message: 1 },
    { ...base, kitMetal: i % 11, rarity: i % 2 ? 'gilded' : 'common', dragonLook: i % 2, material: 0, message: i % 2 },
  ];
}
const num = (x) => (Number.isFinite(x) ? x : null);
const cases = [];
const pictures = new Map();
for (let i = 0; i < 4096; i++) {
  if (!law.lawTemplate(i)) continue;
  for (const group of law.templateGroups(i)) {
    for (const item of items(i, group)) {
      const want = who.map((id) => {
        const img = tt.inventoryItemImage(item, id);
        if (!img) return null;
        const r = [num(img.archive), num(img.record), num(img.dye), img.dyeTarget ?? null];
        if (Number.isInteger(img.archive) && Number.isInteger(img.record) && img.record >= 0)
          pictures.set(r.join(','), r);
        return r;
      });
      cases.push({ item, want });
    }
  }
}
const identities = who.map(({ race, gender }) => ({ race, female: gender === 'female', morphology: morphologyOfRace(race) }));
writeFileSync(join(out, 'choices.json'), JSON.stringify({ identities, cases }));

// ---- the pictures --------------------------------------------------------------------------------------------------
const arena2 = process.env.ARENA2_PATH || '/home/claude/dfdata/arena2';
if (!existsSync(arena2)) {
  console.log(`itemart: no ARENA2 at ${arena2}, pictures skipped`);
} else {
  const { TextureFile } = await import(`${src}formats/textureFile.js`);
  const { changeMask } = await import(`${src}formats/baseImageFile.js`);
  const { changeDyeBitmap } = await import(`${src}characters/dyes.js`);
  const { fitIcon, opaqueBounds, SLOT_BOX } = await import(`${src}ui/iconFit.js`);
  const { palette } = await import('./assets/_image.mjs');
  const { readArena2, fnv } = await import('./assets/_util.mjs');
  const pal = palette(arena2, 'ART_PAL.COL');
  const files = new Map();
  const file = (a) => {
    if (!files.has(a)) {
      const name = `TEXTURE.${String(a).padStart(3, '0')}`;
      let t = null;
      try {
        t = new TextureFile();
        t.load(readArena2(arena2, name), name, pal);
      } catch {
        t = null;
      }
      files.set(a, t);
    }
    return files.get(a);
  };
  const boxes = Object.values(SLOT_BOX);
  const rows = [];
  for (const [a, r, dye, target] of pictures.values()) {
    const t = file(a);
    if (!t || r >= t.recordCount) {
      rows.push({ archive: a, record: r, dye, target, missing: true });
      continue;
    }
    // requestIcon's classic arm: the mask stripped, ChangeDye on the named swatch, bitmapCanvas's cutout at index 0
    const bmp = changeDyeBitmap(changeMask(t.getDFBitmap(r, 0)), dye, target);
    const { width: w, height: h, data } = bmp;
    const rgba = new Uint8Array(w * h * 4);
    for (let p = 0; p < w * h; p++) {
      if (data[p] === 0) continue;
      const c = pal.get(data[p]);
      rgba.set([c.r, c.g, c.b, 255], p * 4);
    }
    const bounds = opaqueBounds(w, h, (x, y) => rgba[(y * w + x) * 4 + 3] > 0);
    const fits = bounds ? boxes.map((box) => fitIcon(bounds.w, bounds.h, { box, dpr: 1 })) : [];
    rows.push({ archive: a, record: r, dye, target, w, h, rgba: fnv(rgba), bounds, fits });
  }
  writeFileSync(join(out, 'pictures.json'), JSON.stringify({ boxes, rows }));
}

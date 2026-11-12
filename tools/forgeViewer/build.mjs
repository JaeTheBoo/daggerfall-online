// The forge viewer, built: the game's compositor bundled (entry.js), and the studio's strips packed into sheets the
// page reads (pack.mjs). Written to a folder outside the repo, published as one artifact; nothing here is committed
// but the tools.
//   ARENA2_PATH=... node tools/forgeViewer/build.mjs --out <dir> [--anims idle,walk] [--bodies male,female]
import { build } from 'esbuild';
import { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { packStrips, packPictures } from './pack.mjs';
import TEMPLATES from '../../src/characters/itemTemplates.json' with { type: 'json' };
import LOOKS from '../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { SLOT_RULES } from '../../src/characters/equipRules.js';
import { GARMENTS_OF_TEMPLATE } from '../../src/systems/studioArt/forgeWardrobe.js';
import { DYE_COLORS } from '../../src/characters/dyes.js';
import { GUILD_SETS } from '../../src/systems/guildSets.js';
import { fileURLToPath } from 'node:url';
import { isMain } from '../lib/isMain.mjs';

const FORGE = fileURLToPath(new URL('../../public/art/studio/forge/', import.meta.url));
const METALS = ['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric'];
/** Each armour set the forge draws, as an armour piece names it: a material's number, or a guild's own set. */
const SETS = [['Leather', { material: 0 }], ['Chain', { material: 256 }],
  ...METALS.map((m, i) => [m, { material: 512 + i }]), ...GUILD_SETS.map((g) => [g, { set: g }])];
/** The first-person weapons (Daggerfall's CIF files) and what each is drawn in. */
const FIRST_PERSON = [['WEAPON01', 'Staff'], ['WEAPON02', 'Dagger'], ['WEAPON04', 'Long blade'], ['WEAPON05', 'Mace'],
  ['WEAPON06', 'Flail'], ['WEAPON07', 'Warhammer'], ['WEAPON08', 'Battleaxe'], ['WEAPON09', 'Bow'], ['WEAPON10', 'Fists']];
const SLOT_OF = { ChestClothes: 'chest', LegsClothes: 'legs', Feet: 'feet', pair: 'cloak' };

/** What the viewer offers: every garment by sex and slot (its name, its variants' garments), the armour sets, each
 *  body's held weapons, the dyes, and each first-person weapon's records and makes, all off the game's own tables. */
function menus(anims) {
  const clothing = { male: { chest: [], legs: [], feet: [], cloak: [] }, female: { chest: [], legs: [], feet: [], cloak: [] } };
  for (const [t, variants] of Object.entries(GARMENTS_OF_TEMPLATE)) {
    const sex = Number(t) >= 182 ? 'female' : 'male';
    const rule = SLOT_RULES[sex === 'female' ? 'WomensClothing' : 'MensClothing'][t];
    const slot = SLOT_OF[rule?.slot ?? 'pair'];
    if (!slot) continue;
    clothing[sex][slot].push([Number(t), TEMPLATES[Number(t)]?.name ?? `#${t}`, variants]);
  }
  const held = /^(sword|axe|dagger|mace|flail|warhammer|battleaxe|staff)(_|$)/;
  const weapons = Object.fromEntries(['male', 'female'].map((b) => [b, Object.keys(LOOKS.bodies[b].layers)
    .filter((l) => held.test(l) && anims.some((a) => LOOKS.bodies[b].layers[l].includes(a))).sort()]));
  const dyes = Object.entries(DYE_COLORS).filter(([, v]) => v <= 9).map(([k, v]) => [k, v]);
  const fp = FIRST_PERSON.map(([code, name]) => {
    const files = readdirSync(join(FORGE, code)).filter((f) => f.endsWith('.png') && !f.endsWith('_wear.png'));
    const layered = readdirSync(join(FORGE, code)).includes('layers');
    const shots = new Set(), makes = new Set();
    for (const f of files) {
      const m = /CIF_(\d+)-(\d+)(?:_(.+))?\.png$/.exec(f);
      if (!m) continue;
      shots.add(`${m[1]}-${m[2]}`);
      makes.add(m[3] ?? '');
    }
    return { code, name, layered, shots: [...shots].sort((a, b) => a.localeCompare(b, 'en', { numeric: true })), makes: [...makes].sort() };
  });
  return { clothing, sets: SETS, weapons, dyes, races: ['breton', 'redguard', 'nord', 'darkelf', 'highelf', 'woodelf', 'khajiit', 'argonian'],
    anims, firstPerson: fp };
}

/** Every first-person picture but the wear maps, keyed by its path under the forge's folder. */
function firstPersonFiles() {
  const out = [];
  for (const [code] of FIRST_PERSON) {
    for (const sub of ['', 'layers']) {
      let names = [];
      try { names = readdirSync(join(FORGE, code, sub)); } catch { continue; }
      for (const f of names) if (f.endsWith('.png') && !f.endsWith('_wear.png')) out.push({ key: join(code, sub, f), path: join(FORGE, code, sub, f) });
    }
  }
  return out;
}

const HERE = fileURLToPath(new URL('.', import.meta.url));
const arg = (name, fallback) => {
  const i = process.argv.indexOf(`--${name}`);
  return i > 0 ? process.argv[i + 1] : fallback;
};

/** The game's own modules the viewer needs only a constant of, stood in for so the bundle stays the compositor's. */
const STUBS = {
  'item/itemInfo.js': "export const MATERIAL_NAMES = Object.freeze(['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric']);",
};

export async function bundle() {
  const out = await build({
    entryPoints: [join(HERE, 'entry.js')], bundle: true, format: 'iife', write: false, minify: true, target: 'es2022',
    loader: { '.json': 'json' },
    plugins: [{
      name: 'stubs',
      setup(b) {
        b.onLoad({ filter: /\.js$/ }, (a) => {
          const hit = Object.keys(STUBS).find((k) => a.path.endsWith(k));
          return hit ? { contents: STUBS[hit], loader: 'js' } : undefined;
        });
      },
    }],
  });
  return out.outputFiles[0].text;
}

/** The palette's 256 colours off ARENA2 (ART_PAL.COL: 8 bytes of header, then 256 RGB triples). */
function palette() {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const b = readFileSync(join(arena2, 'ART_PAL.COL'));
  return [...b.subarray(b.length - 768)];
}

if (isMain(import.meta.url)) {
  const out = arg('out');
  if (!out) throw new Error('--out <dir>');
  mkdirSync(out, { recursive: true });
  const js = await bundle();
  writeFileSync(join(out, 'forge.js'), `${js}\nForge.setPalette(${JSON.stringify(palette())});\n`);
  const anims = arg('anims', 'idle,walk').split(',');
  writeFileSync(join(out, 'menus.json'), JSON.stringify(menus(anims)));
  copyFileSync(join(HERE, 'viewer.html'), join(out, 'index.html'));
  for (const f of ['thunderlock-frames.png', 'pistol-frames.png']) copyFileSync(join(FORGE, '../../', f), join(out, f));   // the guns' first-person strips
  const sheets = await packStrips({ out, bodies: arg('bodies', 'male,female').split(','), anims });
  const fp = process.argv.includes('--no-first-person') ? { files: [], bytes: 0 } : packPictures({ out, prefix: 'fp', files: firstPersonFiles() });
  console.log(`forge.js ${(js.length / 1e6).toFixed(2)} MB; ${sheets.files.length} sheets, ${(sheets.bytes / 1e6).toFixed(1)} MB; `
    + `${fp.files.length} first-person sheets, ${(fp.bytes / 1e6).toFixed(1)} MB`);
}

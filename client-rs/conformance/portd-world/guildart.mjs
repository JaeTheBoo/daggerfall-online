// src/world/guildFurnitureArt.js against dfo_ui_cards::guild_art: each shared material's size and pixel hash, and the
// record numbers. The arms' pictures need a canvas (Node has none): they are pinned by unit tests in Rust.
import { fnv, write } from './_util.mjs';

const G = await import('../../../src/world/guildFurnitureArt.js');
write('guildart', {
  archive: G.GUILD_ART_ARCHIVE,
  rec: G.GUILD_ART_REC,
  sizes: [G.GUILD_ART_SIZE, G.GUILD_BANNER_W, G.GUILD_SHIELD_PX],
  materials: G.guildMaterialArt().map(([rec, p]) => [rec, p.width, p.height, fnv(p.colors)]),
});

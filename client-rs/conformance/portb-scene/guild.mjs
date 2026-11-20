// src/world/guildFurniture.js against dfo_scene::guild_furniture: each piece's model hashes, and the brazier's light.
import '../assets/_worldpins.mjs';
import { model, write } from './_util.mjs';

const G = await import('../../../src/world/guildFurniture.js');
write('guild', {
  builds: Object.entries(G.GUILD_FURNITURE_BUILDS).map(([k, b]) => [k, model(b())]),
  light: G.GUILD_BRAZIER_LIGHT,
});

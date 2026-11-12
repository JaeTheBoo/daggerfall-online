// @ts-check
// How far the game server's foes reach (game-server/src/levels.js, server/src/gsDungeons.js). The game server and
// the relay read the same word, `GS_REACH`, so the relay never leaves a room's foes to a server that will not run
// them. Each reach holds the ones before it: `bay` is the Bay's public dungeons, as the server ran them first;
// `dungeons` adds every other dungeon the server can build (a private instance); `indoors` adds buildings; `all`
// adds the open country and the towns. Unset, or a word it does not know, is `bay`. Pure.

/** The reaches, the narrowest first. */
export const GS_REACHES = Object.freeze(['bay', 'dungeons', 'indoors', 'all']);

/** `v` as a reach: the word itself, or `bay`. @param {unknown} v */
export const gsReachOf = (v) => {
  const word = String(v ?? '')
    .trim()
    .toLowerCase();
  return GS_REACHES.includes(word) ? word : GS_REACHES[0];
};

/** Whether the reach `reach` holds `want`. @param {unknown} reach @param {string} want */
export const gsReaches = (reach, want) => GS_REACHES.indexOf(gsReachOf(reach)) >= GS_REACHES.indexOf(want);

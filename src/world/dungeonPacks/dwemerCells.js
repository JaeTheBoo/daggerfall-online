// @ts-check
// Every Dwemer cell and entrance the game can build a dungeon from, and what each is for. A test holds this ledger to
// the pack's own files both ways, so a cell added, renamed or taken out in Dungeon Maker is written down here before it
// ships. `tools/dwemerCensus.mjs` counts how often each one stands.

/** The roles a regular dungeon takes its one Dwemer cell from: a quest cell waits for its quest. */
const LENT_ROLES = Object.freeze(['start', 'interior', 'border']);

/** What a cell is for: `start` an inner cell the player can arrive in, `interior` one the player cannot, `border` one
 *  that closes a side, `quest` one that no random dungeon lays, `entrance` the way in over the ground.
 *  @typedef {'start' | 'interior' | 'border' | 'quest' | 'entrance'} DwemerRole */
/** `isLent` says whether a regular dungeon may hold the cell, alone among Daggerfall's own.
 *  @typedef {Readonly<{ block: string, name: string, role: DwemerRole, isLent: boolean }>} DwemerCell */
/** The ledger: each cell's block, its name and its role, in the pack's order. @type {readonly DwemerCell[]} */
export const DWEMER_CELLS = Object.freeze(
  /** @type {[string, string, DwemerRole][]} */ ([
    ['NP49E001.RDB', 'Dwemer Ruin', 'start'],
    ['BP49E002.RDB', 'Dwemer Ruin Border', 'border'],
    ['WP49E003.RDB', 'Dwemer Ruin Water', 'interior'],
    ['SP49E004.RDB', 'Dwemer Ruin Quest', 'quest'],
    ['NP49E005.RDB', 'Dwemer Cave', 'start'],
    ['BP49E006.RDB', 'Dwemer Cave Border', 'border'],
    ['NP49E007.RDB', 'Dwemer Cove', 'start'],
    ['NP49E008.RDB', 'Cave Village', 'start'],
    ['NP49E009.RDB', 'Dwemer Depths', 'start'],
    ['NP49E00A.RDB', 'Dwemer Stronghold', 'start'],
    ['NP49E00B.RDB', 'Dwemer Mausoleum', 'start'],
    ['NP49E00C.RDB', 'Dwemer Chasm Bridge', 'start'],
    ['BP49E00D.RDB', 'Dwemer Border Watch', 'border'],
    ['BP49E00E.RDB', 'Dwemer Border Foundry', 'border'],
    ['BP49E00F.RDB', 'Dwemer Border Tombs', 'border'],
    ['NP49E00G.RDB', 'Dwemer Sunken Tower', 'start'],
    ['NP49E00H.RDB', 'Dwemer Flooded Halls', 'start'],
    ['NP49E00I.RDB', 'Dwemer Quiet Halls', 'start'],
    ['WP49E00J.RDB', 'Dwemer Aqueduct', 'start'],
    ['SP49E00K.RDB', 'Dwemer Orrery', 'quest'],
    ['NP49E00L.RDB', 'Dwemer Automaton Works', 'start'],
    ['NP49E00M.RDB', 'Dwemer Prison', 'start'],
    ['NP49E00N.RDB', 'Dwemer Arena', 'start'],
    ['NP49E00O.RDB', 'Dwemer Transit Station', 'start'],
    ['NP49E00P.RDB', 'Dwemer Trap Vault', 'start'],
    ['NP49E00Q.RDB', 'Dwemer Fungus Farms', 'start'],
    ['NP49E00R.RDB', 'Daedra-Held Dwemer Ruin', 'start'],
    ['NP49E00V.RDB', 'Dwemer Great Orrery', 'start'],
    ['NP49E00W.RDB', 'Dwemer Factory', 'start'],
    ['NP49E00X.RDB', 'Dwemer Caved-in Facility', 'start'],
    ['NP49E00Y.RDB', 'Dwemer Bottomless Chasm', 'start'],
    ['BP49E00Z.RDB', 'Dwemer Border Mixed Quarters', 'border'],
    ['BP49E010.RDB', 'Dwemer Border Jail', 'border'],
    ['DM49E00S.RMB', 'Dwemer Entrance', 'entrance'],
    ['DM49E00T.RMB', 'Dwemer Stronghold Entrance', 'entrance'],
    ['DM49E00U.RMB', 'Dwemer Research Facility Entrance', 'entrance'],
  ]).map(([block, name, role]) => Object.freeze({ block, name, role, isLent: LENT_ROLES.includes(role) })),
);

/** The blocks a regular dungeon may hold one of. */
export const LENT_DWEMER_BLOCKS = Object.freeze(DWEMER_CELLS.filter((cell) => cell.isLent).map((cell) => cell.block));

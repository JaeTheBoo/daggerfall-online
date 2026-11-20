# client-rs: the DFO Online client in Rust

A native desktop client drawn with wgpu (Vulkan, Metal, DirectX 12). It speaks the same wires as the JS client in
`src/`, which stays the source of truth: the relay, the game server and the account service import it.

The server decides, the client displays: this client sends intents and shows the server's answers.

## Layout

- `crates/dfo-wire`: relay, game server and account frames.
- `crates/dfo-motor`: the player motor, matched to the JS bit for bit.
- `conformance/`: Node scripts that run the JS rules and write fixtures; the Rust tests read them.

## Run

    cd client-rs
    node conformance/run-all.mjs   # writes conformance/fixtures from the JS
    cargo test

## dfo-sheet

`crates/dfo-sheet`: the character sheet rules (attributes, skills, levels, derived stats, effects as shown, the sheet
slice), matched to the JS bit for bit over generated characters by `conformance/sheet.fixture.mjs`. Its fixtures are
written by `node conformance/run-all.mjs` and stay out of git.
It also holds classic Daggerfall's random stream (`dfrandom.rs`, from `src/formats/dfRandom.js`) and the faction
ruler draws that use it; the caller owns the stream.
Every field of a save is read the way the JS reads it (`jsval.rs`): `null`, booleans, odd numbers and old negative
words. `characters-odd.json` checks such saves against the JS; `characters-odd-types.json` (strings, arrays and
objects in number fields) checks that every rule runs on them.

## dfo-magic

`crates/dfo-magic`: the magic rules the client shows and predicts - spell costs (both of DFU's formulas), the spell
maker's limits and Buy ladder, a shop's and the maker's prices, a school's potency, the cast rate and the casting
hands' frames, the ready gate, alchemy (DFU's twenty potions, a brew's spend, count and Potent chance) and the item
maker's ladder. `conformance/magic.fixture.mjs` runs the JS over generated inputs; its fixtures stay out of git.
The maker's effect list and the potion tables are the JS's own data, kept in `crates/dfo-magic/data/` and checked
against the fixture. SPELLS.STD and MAGIC.DEF are read by dfo-assets and handed in through `record::SpellFiles`.
The enchantment catalogue's costs, the item templates' points, the jeweller's recipes and the arcane paths are
embedded the same way (`enchanting-data.json`, `paths-data.json`); the port's registered templates are the caller's
(`enchant::Templates`).

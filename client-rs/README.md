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

## dfo-society

`crates/dfo-society`: the living world's people as the client shows them, matched to the JS by
`conformance/society.fixture.mjs` (fixtures written by `run-all.mjs`, kept out of git). It holds a player guild's law
and shop, the classic guilds' rank law, the party's weight in a fight, the Shared Cartography sender, the hub's
`social` picture (friends, requests, party, invites), talk's tone, knowledge and compass rules, the talk macros' walk
over TEXT.RSC tokens (read through its `TextRecords` trait), the living world's seeds, a character's regards, and the
automap's model. The servers decide joins, ranks and seats; the client checks a button and sends the intent.

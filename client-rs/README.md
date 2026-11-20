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

- `crates/dfo-quest`: the quest engine (QBN/QRC scripts, tasks, actions, clocks, journal), matched to the JS on
  every vendored quest.
- `conformance/questworld.fixture.mjs`: binds the vendored quests' Places and Persons to the real world. It needs the
  freeware game files (`sh tools/fetch-data.sh`, then `export ARENA2_PATH=/home/claude/dfdata/arena2`); without them
  it writes nothing and `tests/questworld.rs` skips.

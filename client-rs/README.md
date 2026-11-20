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
- `crates/dfo-travel`: time, travel and survival rules: the calendar, the day turn, the shared, sky and held clocks;
  map pixels and places across Tamriel; fast travel's time, fare and journey ask; the speed dials; needs, food and the
  waterskin; rest's rates and nights; foraging's baskets; the weather table and the zones' shared sky; wagons and
  horses. Held to the JS by `conformance/travel.fixture.mjs` (`fixtures/travel/cases.json`, no ARENA2 data).

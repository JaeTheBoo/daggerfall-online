//! The scene hosts the JS stands every frame beside the place (src/scenes/*Host.js), stood in the client: each is
//! made once, stepped from the client's frame in the JS hosts' order, and hands back what it shows and asks.

// shortcut: the combat hosts' answer and command doors wait for the online driver (NetWorld) that calls them;
// drop this allow when dfo-app drives a NetWorld.
#[allow(dead_code)]
pub mod combat;
pub mod dungeon;
pub mod exterior;
pub mod gs;
// shortcut: the living world's doors wait for the streamed world (src/world/stream/) to report its town pixels through
// `PixelBuilds`; drop this allow when it calls them.
#[allow(dead_code)]
pub mod living;
pub mod quest;

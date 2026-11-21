//! The scene hosts the JS stands every frame beside the place (src/scenes/*Host.js), stood in the client: each is
//! made once, stepped from the client's frame in the JS hosts' order, and hands back what it shows and asks.

// shortcut: the combat hosts' answer and command doors wait for the online driver (NetWorld) that calls them;
// drop this allow when dfo-app drives a NetWorld.
#[allow(dead_code)]
pub mod combat;
pub mod dungeon;
pub mod exterior;
// shortcut: the gathering hosts' rows (feed::GatherRows) wait for the professions' book on the online driver, and the
// stations' words for the professions pages' answers; drop this allow when a source fills the rows.
#[allow(dead_code)]
pub mod gather;
pub mod gs;
pub mod living;
pub mod quest;
// shortcut: the window hosts' doors wait for the windows' presses and the online driver's answers (feed::WindowRows);
// drop this allow when a source fills the rows and the windows call the doors.
#[allow(dead_code)]
pub mod windows;

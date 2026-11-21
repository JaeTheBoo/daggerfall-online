//! The scene hosts the JS stands every frame beside the place (src/scenes/*Host.js), stood in the client: each is
//! made once, stepped from the client's frame in the JS hosts' order, and hands back what it shows and asks.

// shortcut: the combat hosts' answer and command doors left wait for a window's press or a service's answer the
// online driver does not route to them yet (the sea's board and wrecks, the staff map, the grave and grant owes);
// drop this allow when those are routed.
pub mod arena; // pkg-dungeon-arena
pub mod broker_trade; // pkg-panels-trade
pub mod card_table; // pkg-screens
#[allow(dead_code)]
pub mod combat;
// csa: Come Sail Away's runtime, the player's own boats
pub mod csa;
pub mod dungeon;
pub mod exterior;
// hosts3-sd2
pub mod exterior2;
// shortcut: the gathering hosts' rows (feed::GatherRows) wait for the professions' book on the online driver, and the
// stations' words for the professions pages' answers; drop this allow when a source fills the rows.
#[allow(dead_code)]
pub mod gather;
pub mod gs;
pub mod interior;
pub mod ketch;
pub mod living;
pub mod magic;
// naval
pub mod naval;
// hosts3-peers
pub mod peers;
pub mod quest;
// hosts3-scenes
pub mod scenes3;
pub mod sd;
// hosts3-feeds
pub mod staff3;
// shortcut: the window hosts' doors wait for the windows' presses and the online driver's answers (feed::WindowRows);
// drop this allow when a source fills the rows and the windows call the doors.
#[allow(dead_code)]
pub mod windows;

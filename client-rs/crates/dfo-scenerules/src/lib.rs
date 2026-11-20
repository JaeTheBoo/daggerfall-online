//! The rules inside `src/scenes` and `src/ui` that no other crate ports: the pure functions of the scene hosts and
//! the windows that read records, word what the client shows, keep its timers and build the intents it sends.
//! Drawing, layout and input wiring stay with the drawing thread's crates. Modules follow the JS source folders:
//! `scenes::<folder>` for `src/scenes/<folder>/*.js` (`scenes::top` for files directly in `src/scenes`), and
//! `ui::<folder>` likewise. Each port names its JS file and function; the conformance tests in `tests/` hold every
//! case to `conformance/fixtures/scenerules/<part>.json`, written by the real JS.

pub mod js;
pub mod scenes;
pub mod ui;
pub mod world;

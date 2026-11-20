//! The dfo-ui-world windows' presses on the wire (see [`super`]).

use super::args::Args;
use super::UiRoute;

/// What the dfo-ui-world routes read beyond the press.
#[derive(Debug, Default)]
pub struct WorldBooks {}

/// The route for `screen`'s `verb`, or None when `screen` is not one of dfo-ui-world's windows.
pub fn route(screen: &str, verb: &str, a: &Args, books: &WorldBooks) -> Option<UiRoute> {
    let _ = (verb, a, books);
    match screen {
        _ => None,
    }
}

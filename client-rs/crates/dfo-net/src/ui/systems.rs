//! The dfo-ui-systems windows' presses on the wire (see [`super`]).

use super::args::Args;
use super::UiRoute;

/// What the dfo-ui-systems routes read beyond the press.
#[derive(Debug, Default)]
pub struct SystemsBooks {}

/// The route for `screen`'s `verb`, or None when `screen` is not one of dfo-ui-systems's windows.
pub fn route(screen: &str, verb: &str, a: &Args, books: &SystemsBooks) -> Option<UiRoute> {
    let _ = (verb, a, books);
    match screen {
        _ => None,
    }
}

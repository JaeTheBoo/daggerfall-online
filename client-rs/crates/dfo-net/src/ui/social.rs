//! The dfo-ui-social windows' presses on the wire (see [`super`]).

use super::args::Args;
use super::UiRoute;

/// What the dfo-ui-social routes read beyond the press.
#[derive(Debug, Default)]
pub struct SocialBooks {}

/// The route for `screen`'s `verb`, or None when `screen` is not one of dfo-ui-social's windows.
pub fn route(screen: &str, verb: &str, a: &Args, books: &SocialBooks) -> Option<UiRoute> {
    let _ = (verb, a, books);
    match screen {
        _ => None,
    }
}

//! The dfo-ui-social windows' presses on the wire (see [`super`]).

use super::args::Args;
use super::UiRoute;

/// What the dfo-ui-social routes read beyond the press.
#[derive(Debug, Default)]
pub struct SocialBooks {}

/// The route for `screen`'s `verb`, or None when `screen` is not one of dfo-ui-social's windows.
pub fn route(screen: &str, verb: &str, a: &Args, books: &SocialBooks) -> Option<UiRoute> {
    // shortcut: the dfo-ui-social presses are not routed yet, so every social screen's press is refused; route them
    // here before the social windows go online.
    let _ = (screen, verb, a, books);
    None
}

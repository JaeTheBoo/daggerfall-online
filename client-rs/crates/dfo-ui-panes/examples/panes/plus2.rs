//! Shots of the `cards` modules, each pinned as its `conformance/shots/uib/panesc-*.js` mount pins the JS.
use crate::Ctx;

type R = Result<(), Box<dyn std::error::Error>>;

pub fn shots(_ctx: &mut Ctx) -> R {
    Ok(())
}

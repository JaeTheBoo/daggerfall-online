//! Stamps the commit this client is built from as `DFO_BUILD_TAG`, the way scripts/buildTag.mjs stamps the page
//! (`git rev-parse --short=12 HEAD`): a game server deployed with a build seats only a hello of that build
//! (src/net/pageBuild.js). A tag set in the build's environment wins; a build outside git carries none.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    println!("cargo:rerun-if-env-changed=DFO_BUILD_TAG");
    for p in ["HEAD", "refs", "packed-refs"] {
        if let Some(path) = git(&["rev-parse", "--git-path", p]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    let tag = std::env::var("DFO_BUILD_TAG").ok().or_else(|| git(&["rev-parse", "--short=12", "HEAD"]));
    if let Some(tag) = tag.filter(|t| !t.is_empty()) {
        println!("cargo:rustc-env=DFO_BUILD_TAG={tag}");
    }
}

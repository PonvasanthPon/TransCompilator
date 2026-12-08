//! Adds relocatable run-paths for the vendored Link Grammar library.
//!
//! The search path itself is propagated transitively from `tc-syntax`; this
//! script ensures every test and example binary in this package also carries
//! `$ORIGIN`-relative run-path entries.

use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let vendor = manifest.join("../../vendor/link-grammar");
    let lib = vendor.join("lib");
    println!("cargo:rerun-if-changed={}", lib.display());
    // Depth one covers the packaged `bin/<tool>` layout where `vendor/` is a
    // sibling of `bin/`; deeper entries cover Cargo's target and test layouts.
    for depth in 1..=6 {
        let origin = "../".repeat(depth);
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN/{origin}vendor/link-grammar/lib");
    }
    println!(
        "cargo:rustc-link-arg=-Wl,-rpath,{}",
        lib.canonicalize().unwrap_or(lib).display()
    );
}

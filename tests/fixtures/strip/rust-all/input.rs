#!/usr/bin/env run-cargo-script
// SPDX-License-Identifier: MIT
//! Crate doc.

/// Item doc.
/** Block doc. */
fn main() {
    let a = 1; // trailing
    /* own line */
    let b = a/**/+1; /* both */ b;
    /* lead */ let c = 2;
    let s = "// not a comment";
}

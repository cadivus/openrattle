// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! A kernel for finished terms, which answers yes or no.
#![deny(unsafe_code)]

// A limit unwinds to the door (docs/kernel/judge.md). wasm32-unknown-unknown is the one target that is
// built with `panic = "abort"` unless the standard library is built from source, and a module there has
// no unwinding to reach a door with: a limit ends it as an abort ends a process, with no verdict and no
// state read half-written, and the host that embedded it starts another. `-Cpanic=unwind` together with
// `-Zbuild-std=std,panic_unwind` makes a module that catches limits instead (docs/building-for-wasm.md).
// Everywhere else the guard stays as it was.
#[cfg(all(panic = "abort", not(target_family = "wasm")))]
compile_error!("a limit unwinds to the door: antt-judge needs panic = \"unwind\"");

#[cfg(antt_lower_at_once)]
mod audit;
mod bind;
mod check;
mod close;
mod code;
mod cof;
mod conv;
mod cube;
mod data;
mod door;
mod eval;
mod force;
mod globals;
mod hash;
mod held;
mod kan;
mod level;
mod limit;
mod load;
mod machine;
mod native;
#[allow(unsafe_code)]
mod raw;
mod reads;
mod run;
mod shape;
mod subst;
mod term;
mod text;
mod value;

pub use door::{Door, Kernel};
pub use native::operations;

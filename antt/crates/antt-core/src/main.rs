// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

#![forbid(unsafe_code)]

/// The process allocator. A wasm module has neither a process nor threads to serve, and mimalloc asks the
/// system for neither, so there the allocator that comes with std serves.
#[cfg(not(target_family = "wasm"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    antt_core::run(&[])
}

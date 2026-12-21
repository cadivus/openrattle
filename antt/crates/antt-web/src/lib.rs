// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! The module a browser page loads (antt/web, docs/building-for-wasm.md): a text in, what a pass said out.
//!
//! Nothing of antt's own is touched here: [`host`] is the module's interface to the page that loaded it,
//! and the checker behind it is `antt_core::check_texts`, which takes texts and keeps no file and no
//! process. An exported symbol is `#[unsafe(no_mangle)]`, which a crate that forbids `unsafe` cannot
//! write, so this one file holds the `unsafe` and the rest of the crate forbids it.
#![deny(unsafe_code)]

#[allow(unsafe_code)]
pub mod host;

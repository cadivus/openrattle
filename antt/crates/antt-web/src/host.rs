// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! The module's host interface: the page writes a text into this module's memory, has it checked, and
//! reads what the pass said.
//!
//! A wasm module has no standard output, no files and no exit status, so its host is what prints and what
//! decides. A page does, in order: `antt_alloc` room for its text, write the text there, `antt_check` it,
//! `antt_free` the room, and read `antt_said_len` bytes at `antt_said_at` (antt/web/app.js does exactly
//! that). The checker is the `antt-core` binary's, with the kernel and the limits that it takes by default
//! on this target.

use antt_core::{Told, check_texts};
use std::sync::{Mutex, PoisonError};

/// The name a pass prints for the text that a host gave: it is a core text, and a page has no file names.
const NAME: &str = "browser.core.antt";

/// What the last pass said, kept for the host to read until the next pass replaces it.
static SAID: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// Room for `len` bytes for the host to write a text into, which stays until `antt_free` gives it back.
#[unsafe(no_mangle)]
pub extern "C" fn antt_alloc(len: usize) -> usize {
    // (the host writes in it and lends it back to `antt_check`; no Rust value holds it in between, and
    // `antt_free` is what gives the room back)
    let mut room = std::mem::ManuallyDrop::new(Vec::<u8>::with_capacity(len));
    // (address: of the host's room, which is the pointer `antt_free` takes back)
    room.as_mut_ptr().addr()
}

/// Gives back the room that one call of `antt_alloc` made.
///
/// # Safety
/// `at` and `len` are what `antt_alloc` returned for it, and this is the one give-back of them.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn antt_free(at: usize, len: usize) {
    // SAFETY: per this function's contract: a pointer that `antt_alloc` made with this capacity, given
    // back once, with nothing reaching those bytes now.
    unsafe { drop(Vec::from_raw_parts(at as *mut u8, 0, len)) };
}

/// Checks the `len` bytes at `at` — the host's text, in UTF-8 — and keeps what the pass said for
/// `antt_said_at` and `antt_said_len`.
///
/// The status it returns is [`Told::status`]: 0 passed, 1 refused, 2 called wrongly, 3 a limit was met,
/// 4 antt itself failed, and 5 the text was not UTF-8.
///
/// # Safety
/// `at` is a range the host lent this module: `len` bytes of it, readable, and untouched for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn antt_check(at: usize, len: usize) -> u8 {
    // SAFETY: per this function's contract; the bytes are the host's text and nothing in this module
    // writes them while the call runs.
    let bytes = unsafe { std::slice::from_raw_parts(at as *const u8, len) };
    let told = match std::str::from_utf8(bytes) {
        Ok(text) => check_texts(&[(NAME.to_string(), text.to_string())]),
        Err(e) => Told {
            status: 5,
            said: String::new(),
            why: Some(format!("the text is not UTF-8: {e}")),
        },
    };
    let mut said = told.said.into_bytes();
    if let Some(why) = told.why {
        said.extend_from_slice(format!("antt-core: {why}\n").as_bytes());
    }
    // (the host reads it back with the two calls below, which take it no further)
    *SAID.lock().unwrap_or_else(PoisonError::into_inner) = said;
    told.status
}

/// Where what the last pass said begins in this module's memory.
#[unsafe(no_mangle)]
pub extern "C" fn antt_said_at() -> usize {
    // (address: of the lines that `antt_check` kept, which live until the next pass replaces them)
    SAID.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ptr()
        .addr()
}

/// How many bytes of it there are: each line of it ends with a newline.
#[unsafe(no_mangle)]
pub extern "C" fn antt_said_len() -> usize {
    SAID.lock().unwrap_or_else(PoisonError::into_inner).len()
}

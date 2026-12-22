// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! The module's host interface: the page writes its texts into this module's memory, has them checked, and
//! reads what the pass said.
//!
//! A wasm module has no standard output, no files and no exit status, so its host is what prints and what
//! decides. A page does, in order: `antt_alloc` room for its texts, write them there as [`frame`] says,
//! `antt_check` them, `antt_free` the room, and read `antt_said_len` bytes at `antt_said_at` (antt/web/app.js
//! does exactly that). The checker is the `antt-core` binary's, with the kernel and the limits that it takes
//! by default on this target, and the texts are checked in the order the frame holds them — which is how a
//! core text imports: a name is in scope if an earlier text declared it.

use antt_core::check_texts;
use std::sync::{Mutex, PoisonError};

/// The status when the frame is not the one [`frame`] describes: nothing was checked.
const CALLED_WRONGLY: u8 = 2;

/// The status when one of the texts is not UTF-8: nothing was checked.
const NOT_UTF8: u8 = 5;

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

/// Checks the texts that the `len` bytes at `at` frame, in the order they are there, and keeps what the pass
/// said for `antt_said_at` and `antt_said_len`.
///
/// The status it returns is [`antt_core::Told::status`]: 0 passed, 1 refused, 2 called wrongly, 3 a limit was met,
/// 4 antt itself failed, and 5 one of the texts was not UTF-8.
///
/// # Safety
/// `at` is a range the host lent this module: `len` bytes of it, readable, and untouched for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn antt_check(at: usize, len: usize) -> u8 {
    // SAFETY: per this function's contract.
    let frame = unsafe { std::slice::from_raw_parts(at as *const u8, len) };
    let (status, said) = match inputs(frame) {
        Ok(inputs) => {
            let told = check_texts(&inputs);
            let mut said = told.said.into_bytes();
            if let Some(why) = told.why {
                said.extend_from_slice(format!("antt-core: {why}\n").as_bytes());
            }
            (told.status, said)
        }
        Err((status, why)) => (status, why.into_bytes()),
    };
    // (the host reads it back with the two calls below, which take it no further)
    *SAID.lock().unwrap_or_else(PoisonError::into_inner) = said;
    status
}

/// The texts a frame holds, in the order it holds them: a little-endian `u32` count, then for each text a
/// little-endian `u32` name length, a `u32` text length, the name's bytes and the text's, both UTF-8.
/// `Err`: the status to answer with, since a frame that is not that is not a thing to check.
fn inputs(frame: &[u8]) -> Result<Vec<(String, String)>, (u8, String)> {
    let mut rest = frame;
    let cut = |what: &str| (CALLED_WRONGLY, format!("the frame is cut short at {what}"));
    let texts = number(&mut rest).ok_or_else(|| cut("the count"))?;
    let mut inputs = Vec::new();
    for k in 0..texts {
        let where_at = || format!("input {}", k + 1);
        let (name_len, text_len) = (
            number(&mut rest).ok_or_else(|| cut(&where_at()))?,
            number(&mut rest).ok_or_else(|| cut(&where_at()))?,
        );
        let (name, after) = rest
            .split_at_checked(name_len)
            .ok_or_else(|| cut(&where_at()))?;
        let (text, after) = after
            .split_at_checked(text_len)
            .ok_or_else(|| cut(&where_at()))?;
        rest = after;
        let utf8 = |bytes: &[u8]| {
            std::str::from_utf8(bytes)
                .map(str::to_string)
                .map_err(|e| (NOT_UTF8, format!("{} is not UTF-8: {e}", where_at())))
        };
        inputs.push((utf8(name)?, utf8(text)?));
    }
    Ok(inputs)
}

/// A little-endian `u32` from the front of `rest`, which it then leaves behind.
fn number(rest: &mut &[u8]) -> Option<usize> {
    let (four, after) = rest.split_first_chunk::<4>()?;
    *rest = after;
    Some(u32::from_le_bytes(*four) as usize)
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

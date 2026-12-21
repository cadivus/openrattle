// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! How much address space a heap may take. No yes rests on it.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static HEAPS: AtomicUsize = AtomicUsize::new(0);

pub struct Share {
    pub bytes: usize,
}

impl Share {
    /// The more heaps the process has, the less the next one gets.
    pub fn take() -> Share {
        let heaps = 8 + 4 * HEAPS.fetch_add(1, Relaxed);
        // (32 TiB shared among the heaps, each at least 1 MiB and at most 128 GiB. A 32-bit target is a
        // wasm module, whose whole memory is 4 GiB and whose reservations are taken whole, so a heap asks
        // for 128 MiB there.)
        let most = usize::try_from(1u64 << 37).unwrap_or(1 << 27);
        let whole = usize::try_from((1u64 << 45) / heaps as u64).unwrap_or(most);
        Share {
            bytes: whole.clamp(1 << 20, most) >> 20 << 20,
        }
    }
}

impl Drop for Share {
    fn drop(&mut self) {
        HEAPS.fetch_sub(1, Relaxed);
    }
}

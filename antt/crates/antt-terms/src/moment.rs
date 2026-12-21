// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! A moment, and how long ago it was: the spans that a pass reports, and that nothing decides by.
//!
//! `std::time::Instant` is the clock where a process has one. A wasm module has none — `Instant::now`
//! panics there, since nothing in a module may ask the machine for the time — so a moment made there is a
//! moment with no time in it, and every span measured from it is zero. What is measured is statistics:
//! what a load spent preparing, how long an item took, what a thread was checking when a process was
//! stopped. No verdict and no schedule reads them.

use std::time::Duration;

/// A moment of the clock, or, where there is no clock, a moment from which no time has passed.
#[derive(Clone, Copy, Debug)]
pub struct Moment(Option<std::time::Instant>);

impl Moment {
    /// Right now.
    pub fn now() -> Moment {
        #[cfg(target_family = "wasm")]
        {
            Moment(None)
        }
        #[cfg(not(target_family = "wasm"))]
        {
            Moment(Some(std::time::Instant::now()))
        }
    }

    /// How long ago it was: zero where there is no clock.
    pub fn since(&self) -> Duration {
        self.0.map_or(Duration::ZERO, |it| it.elapsed())
    }
}

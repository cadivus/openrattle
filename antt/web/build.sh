#!/usr/bin/env bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
# Modified by the Open Rattle contributors, 2026.

# build.sh [CARGO ARGS…]: builds the module this page loads and puts it beside it.
#
#   web/build.sh            # a debug module, a few seconds after the first build
#   web/build.sh --release  # an optimized one, which is what a page to be shared wants
#
# The module catches a limit rather than trapping, which needs the standard library built from source:
# `-Zbuild-std=std,panic_unwind`, the `rust-src` component and a nightly toolchain (this tree pins one).
# The stack the checker may use is the module's, 16 MiB, which is what -zstack-size says here and what
# antt-core's `STACK` measures against. docs/building-for-wasm.md has the longer story.
set -euo pipefail
cd "$(dirname "$0")/.."
profile=debug
for arg in "$@"; do
  [[ $arg == --release ]] && profile=release
done
cargo build --target wasm32-unknown-unknown -p antt-web -Zbuild-std=std,panic_unwind \
  --config 'target.wasm32-unknown-unknown.rustflags=["-Cpanic=unwind","-Clink-arg=-zstack-size=16777216"]' "$@"
cp "target/wasm32-unknown-unknown/$profile/antt_web.wasm" web/antt_web.wasm
echo "web/antt_web.wasm: $(du -h web/antt_web.wasm | cut -f1); serve web/ over HTTP and open it, e.g."
echo "  python3 -m http.server -d web 8000   # then http://localhost:8000/"

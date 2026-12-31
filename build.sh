#!/usr/bin/env bash
# Bygger KANi Building Staffs: indhold, tests og pakken i release/.
#
#   ./build.sh     # -> release/kani_building_staffs-<version>-horizon_<rev>.hmod (med uses.json)
#
# Kræver cargo, python3 (med Pillow) og `cargo horizon-mod` (CARGO_HORIZON_MOD, se tools/horizon-update.sh).
# Horizon-launcheren oversætter selv Rust-koden (native-build), når pakken er installeret.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"
echo "== 1/3 indhold"
python3 tools/kbs_content.py --check
python3 -m unittest discover -s tools -p 'test_*.py'
echo "== 2/3 tests"
(cd mod && cargo test --release --quiet && cargo clippy --release --all-targets --quiet -- -D warnings)
echo "== 3/3 pakke"
python3 tools/package-mod.py
"${CARGO_HORIZON_MOD:-cargo-horizon-mod}" horizon-mod check "release/$(python3 tools/package-mod.py --name)"

#!/usr/bin/env bash
# Flyt moddets pakker til en anden Horizon-build og lav dem igen (history/udgivelse.md eller CHANGELOG).
#
#   tools/horizon-update.sh <build>            # fx nightly, nightly-2026-12-20 eller en fuld commit-sha
#   tools/horizon-update.sh <build> --no-pack  # kun pin, lås og test; ingen pakker
#
# For hver pakke (mod/ og client/, hvis de har en horizon-mod.toml):
#   1. `cargo horizon-mod update --horizon <build>`: viser, hvad der går i stykker i moddet, linje for linje, og flytter
#      `[native] horizon` i horizon-mod.toml. Værktøjet henter det signerede SDK til .horizon/sdk.
#   2. Cargo.lock følger SDK'ets lås: hver crate, moddet deler med spillet, låses til spillets version. Ellers afviser
#      launcheren bygget ("game or pinned package … moved or changed its dependency graph").
#   3. cargo test og cargo clippy.
# Til sidst pakkes alle med tools/package-mod.py (med uses.json).
#
# Værktøjet: CARGO_HORIZON_MOD (standard `cargo-horizon-mod` på PATH); systemets Rust er nok. Versionsnummeret og CHANGELOG retter du selv; scriptet ændrer kun pin, lås og pakker.
set -euo pipefail

build="${1:-}"
[ -n "$build" ] || { sed -n '2,5p' "$0"; exit 2; }
pack=1
[ "${2:-}" = "--no-pack" ] && pack=0
root="$(cd "$(dirname "$0")/.." && pwd)"
tool="${CARGO_HORIZON_MOD:-cargo-horizon-mod}"
export CARGO_HORIZON_MOD="$tool"

crates=()
for d in mod client; do
  [ -f "$root/$d/horizon-mod.toml" ] && crates+=("$d")
done

for d in "${crates[@]}"; do
  echo "== $d: pin -> $build"
  (cd "$root/$d" && "$tool" horizon-mod update --horizon "$build")
  # update fjerner .horizon/sdk; `check` henter det nye (`hooks` gør det ikke længere fra 0ee5716). Fejl i
  # checket (fx wasm32 i KC) er ligegyldige her: test og clippy nedenfor afgør det.
  (cd "$root/$d" && "$tool" horizon-mod check >/dev/null 2>&1) || true
  [ -f "$root/$d/.horizon/sdk/api/Cargo.lock" ] || { echo "$d: intet SDK i .horizon/sdk efter update" >&2; exit 1; }
  # Kommentaren lige over pinnen siger, hvilken build det er.
  sha="$(sed -n 's/^horizon = "\([0-9a-f]\{40\}\)"$/\1/p' "$root/$d/horizon-mod.toml")"
  python3 - "$root/$d/horizon-mod.toml" "$build" "${sha:0:7}" <<'EOF'
import re, sys
p, build, short = sys.argv[1:]
s = open(p).read()
label = f"Horizon {short}" if build.startswith(short) else f"Horizon {build} - {short}"
s = re.sub(r'^# [^\n]*\n(horizon = ")', lambda m: f"# {label}\n{m.group(1)}", s, count=1, flags=re.M)
open(p, "w").write(s)
EOF
  [ -L "$root/$d/.horizon" ] && { echo "$d/.horizon er et link; så laver værktøjet ingen uses.json. Gør det til en mappe." >&2; exit 1; }
  echo "== $d: Cargo.lock efter SDK'ets lås"
  python3 - "$root/$d" <<'EOF'
import subprocess, sys, tomllib
from pathlib import Path

crate = Path(sys.argv[1])

def versions(lock):
    out = {}
    for p in tomllib.loads(lock.read_text())["package"]:
        out.setdefault(p["name"], set()).add(p["version"])
    return out

def compatible(a, b):
    """Samme semver-række: samme hovedversion, eller samme 0.x."""
    a, b = a.split("."), b.split(".")
    return a[0] == b[0] and (a[0] != "0" or a[1] == b[1])

sdk = versions(crate / ".horizon/sdk/api/Cargo.lock")
for _ in range(5):  # nogle crates kræver en anden i præcis samme version (serde/serde_core); prøv igen
    ours = versions(crate / "Cargo.lock")
    todo = [(n, v, t) for n, vs in ours.items() if n in sdk for v in sorted(vs) if v not in sdk[n]
            for t in sorted(sdk[n]) if compatible(v, t)]
    if not todo:
        break
    for name, have, want in todo:
        r = subprocess.run(["cargo", "update", "-p", f"{name}@{have}", "--precise", want], cwd=crate,
                           capture_output=True, text=True)
        print(f"  {name} {have} -> {want}: {'ok' if r.returncode == 0 else 'senere'}")
ours = versions(crate / "Cargo.lock")
left = [(n, v) for n, vs in ours.items() if n in sdk for v in vs
        if v not in sdk[n] and any(compatible(v, t) for t in sdk[n])]
if left:
    sys.exit(f"Cargo.lock afviger stadig fra SDK'et: {left}")
EOF
  echo "== $d: test og clippy"
  (cd "$root/$d" && cargo test --quiet && cargo clippy --all-targets --quiet -- -D warnings)
done

if [ "$pack" = 1 ]; then
  for d in "${crates[@]}"; do
    if [ "${#crates[@]}" -gt 1 ]; then
      python3 "$root/tools/package-mod.py" "$d"
    else
      python3 "$root/tools/package-mod.py"
    fi
  done
fi
echo "Færdig. Ret versionen i horizon-mod.toml og CHANGELOG, og byg derefter i launcheren (native-build)."

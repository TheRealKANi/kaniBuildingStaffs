#!/usr/bin/env python3
"""Pak moddet som en .hmod (Horizons flade pakkeformat), som KANi Permissions' og KANi Economy's.

  python3 tools/package-mod.py     # -> release/kani_building_staffs-<version>-horizon_<rev>.hmod og .sha256
  python3 tools/package-mod.py --name     # skriv kun pakkens filnavn

Pakken har horizon-mod.toml, Cargo.toml, Cargo.lock, .rs-filer under src/, assets/, data/, LICENSE i roden og
uses.json fra `cargo horizon-mod build`. Arkivet er reproducerbart: filerne står sorteret, og alle har samme tidsstempel.
"""
import hashlib, json, os, pathlib, re, subprocess, sys, zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
MOD = ROOT / "mod"
DIST = ROOT / "release"
"""Kun den nyeste pakke pr. mod ligger her (ældre versioner slettes ved hver pakning)."""
STAMP = (2026, 1, 1, 0, 0, 0)
FROM_ROOT = [("LICENSE", "LICENSE")]


# Værktøjet `cargo horizon-mod` (history/udgivelse.md eller tools/horizon-update.sh); systemets Rust er nok.
TOOL = os.environ.get("CARGO_HORIZON_MOD", "cargo-horizon-mod")


def uses_json() -> bytes:
    """`uses.json`: hvad moddet bruger af Horizons API, med hvert punkts fingeraftryk ved den pinnede build (Horizons
    docs/modding/src/reference/sdk/04-fit.md). Kun `cargo horizon-mod build` kan lave listen, så værktøjet køres, og
    listen tages fra dens pakke. Med listen kan launcheren bruge pakken på senere Horizon-builds, så længe det, moddet
    bruger, er uændret; uden den passer pakken kun til præcis den pinnede build. `.horizon/` skal være en mappe, ikke et
    link, ellers laver værktøjet ingen liste."""
    toml = (MOD / "horizon-mod.toml").read_text()
    mod_id = re.search(r'^id\s*=\s*"([^"]+)"', toml, re.M).group(1)
    pin = re.search(r'^horizon\s*=\s*"([0-9a-f]{40})"', toml, re.M).group(1)
    subprocess.run([TOOL, "horizon-mod", "build"], cwd=MOD, check=True)
    with zipfile.ZipFile(MOD / "target" / "horizon-mod" / f"{mod_id}.hmod") as built:
        if "uses.json" not in built.namelist():
            sys.exit("cargo horizon-mod build lavede ingen uses.json (se dens note ovenfor); brug --no-uses for en pakke, der kun passer til den pinnede build")
        data = built.read("uses.json")
    made_for = json.loads(data)["made_for"]
    if made_for != pin:
        sys.exit(f"uses.json er lavet til {made_for}, men moddet er pinnet til {pin}")
    return data


def files():
    out = [n for n in ["horizon-mod.toml", "icon.png", "Cargo.toml", "Cargo.lock"] if (MOD / n).is_file()]
    out += [name for name, _ in FROM_ROOT]
    # src: Rust-koden
    src_keep = lambda p: p.suffix in (".rs", ".toml")
    for top, keep in [("src", src_keep), ("assets", None), ("data", None)]:
        for p in sorted((MOD / top).rglob("*")):
            rel = p.relative_to(MOD)
            if p.is_file() and not any(part.startswith(".") for part in rel.parts) and (keep is None or keep(p)):
                out.append(rel.as_posix())
    return out


def hmod_name() -> str:
    """Pakkens navn: mod, version og den Horizon-revision, den er bygget til, fx
    `kani_building_staffs-0.1.0-B3b-horizon_7ec3f5b4.hmod` (`[native] horizon` i horizon-mod.toml, de første 8 tegn)."""
    toml = (MOD / "horizon-mod.toml").read_text()
    version = re.search(r'^version\s*=\s*"([^"]+)"', toml, re.M).group(1)
    rev = re.search(r'^horizon\s*=\s*"([0-9a-f]{8,40})"', toml, re.M).group(1)[:8]
    return f"kani_building_staffs-{version}-horizon_{rev}.hmod"


def main():
    if [a for a in sys.argv[1:] if a != "--no-uses"] == ["--name"]:
        print(hmod_name())
        return
    subprocess.run([sys.executable, str(ROOT / "tools" / "kbs_content.py"), "--check"], check=True)
    DIST.mkdir(exist_ok=True)
    dest = DIST / hmod_name()
    for old in DIST.glob(f"{dest.name.split('-', 1)[0]}-*.hmod*"):
        if old.name not in (dest.name, f"{dest.name}.sha256"):
            old.unlink()
    names = files()
    uses = None if "--no-uses" in sys.argv else uses_json()
    with zipfile.ZipFile(dest, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for n in names:
            info = zipfile.ZipInfo(n, STAMP)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            src = next((ROOT / s for name, s in FROM_ROOT if name == n), MOD / n)
            z.writestr(info, src.read_bytes())
        if uses is not None:
            info = zipfile.ZipInfo("uses.json", STAMP)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            z.writestr(info, uses)
    sha = hashlib.sha256(dest.read_bytes()).hexdigest()
    (DIST / f"{dest.name}.sha256").write_text(f"{sha}  {dest.name}\n")
    print(f"{dest.relative_to(ROOT)}: {len(names) + (uses is not None)} filer, {dest.stat().st_size / 1e3:.0f} kB, sha256 {sha}")


if __name__ == "__main__":
    main()

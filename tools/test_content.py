"""Tests af indholdet uden spillet: generatoren er kørt, niveauerne svarer til mod/src/staff.rs, og alle items har
model, tekstur, sprog og en vej ind i spillet (opskrift eller den kreative fane)."""
import json
import pathlib
import re
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import kbs_content as kc  # noqa: E402

NS = kc.NS
A = ROOT / "mod/assets" / NS
D = ROOT / "mod/data" / NS


def rust_table(fn):
    """`Tier::X => tal`-linjerne i staff.rs' funktion `fn` (Some(n) eller None)."""
    src = (ROOT / "mod/src/staff.rs").read_text()
    body = src[src.index(f"pub fn {fn}(self)"):]
    body = body[:body.index("\n    }\n")]
    out = {}
    for name, val in re.findall(r"Tier::(\w+) => (Some\(\d+\)|None|\d+)", body):
        out[name] = None if val == "None" else int(re.sub(r"\D", "", val))
    return out


RUST_NAMES = {"Wood": "wooden", "Stone": "stone", "Iron": "iron", "Gold": "golden", "Diamond": "diamond", "Netherite": "netherite", "Creative": "creative"}


class Content(unittest.TestCase):
    def test_generated_files_are_up_to_date(self):
        gen = kc.generate()
        stale = [str(p.relative_to(ROOT)) for p, b in gen.items() if not p.is_file() or p.read_bytes() != b]
        self.assertEqual(stale, [], "kør python3 tools/kbs_content.py")

    def test_tiers_match_the_rust_core(self):
        limits, durability = rust_table("limit"), rust_table("durability")
        names = {RUST_NAMES[k]: v for k, v in limits.items()}
        self.assertEqual(names, {t[0]: t[1] for t in kc.TIERS})
        self.assertEqual({RUST_NAMES[k]: v for k, v in durability.items()}, {t[0]: t[2] for t in kc.TIERS})
        src = (ROOT / "mod/src/staff.rs").read_text()
        for rust, name in RUST_NAMES.items():
            self.assertIn(f'Tier::{rust} => "{name}"', src)

    def test_every_staff_is_complete(self):
        en = json.loads((A / "lang/en_us.json").read_text())
        da = json.loads((A / "lang/da_dk.json").read_text())
        tab = json.loads((D / "horizon/creative_tab/staffs.json").read_text())["items"]
        recipes = {json.loads(p.read_text())["result"]["id"] for p in (D / "recipe").glob("*.json")}
        for name, _l, durability, *_ in kc.TIERS:
            iid = f"{name}_staff"
            item = json.loads((D / f"horizon/item/{iid}.json").read_text())
            self.assertEqual(item["max_stack_size"], 1)
            self.assertEqual(item.get("components", {}).get("minecraft:max_damage"), durability)
            self.assertTrue((A / f"textures/item/{iid}.png").is_file())
            self.assertTrue((A / f"models/item/{iid}.json").is_file())
            self.assertIn(f"item.{NS}.{iid}", en)
            self.assertIn(f"item.{NS}.{iid}", da)
            self.assertIn(f"{NS}:{iid}", tab)
            # alle kan laves i survival undtagen den kreative
            self.assertEqual(f"{NS}:{iid}" in recipes, name != "creative", iid)
        # hver opskrift har en advancement, der lærer den, når spilleren har materialet
        for p in (D / "recipe").glob("*.json"):
            adv = json.loads((D / "advancement/recipes/tools" / p.name).read_text())
            self.assertEqual(adv["rewards"]["recipes"], [f"{NS}:{p.stem}"])
            self.assertEqual(adv["criteria"]["has_the_recipe"]["conditions"]["recipes"], f"{NS}:{p.stem}")
            recipe = json.loads(p.read_text())
            material = recipe.get("key", {}).get("M") or recipe.get("addition")
            self.assertEqual(adv["criteria"]["has_material"]["conditions"]["items"], [{"items": material}])
        self.assertEqual(set(en), set(da))

    def test_reach_matches_the_rust_core(self):
        reach = {RUST_NAMES[k]: v for k, v in rust_table("reach").items()}
        self.assertEqual(reach, kc.REACH)
        for name, *_ in kc.TIERS:
            mods = json.loads((D / f"horizon/item/{name}_staff.json").read_text())["components"]["minecraft:attribute_modifiers"]
            self.assertEqual(len(mods), 1)
            self.assertEqual(mods[0]["type"], "minecraft:block_interaction_range")
            self.assertEqual(mods[0]["amount"] + kc.VANILLA_REACH, reach[name])

    def test_the_leveling_staff_is_creative_only(self):
        iid = kc.LEVELER
        item = json.loads((D / f"horizon/item/{iid}.json").read_text())
        self.assertNotIn("minecraft:max_damage", item["components"], "intet slid")
        mods = item["components"]["minecraft:attribute_modifiers"]
        self.assertEqual(mods[0]["amount"] + kc.VANILLA_REACH, kc.LEVELER_REACH)
        src = (ROOT / "mod/src/staff.rs").read_text()
        self.assertIn(f"pub const LEVEL_REACH: u32 = {kc.LEVELER_REACH};", src)
        self.assertIn(f'"{NS}:{iid}"', (ROOT / "mod/src/lib.rs").read_text())
        tab = json.loads((D / "horizon/creative_tab/staffs.json").read_text())["items"]
        self.assertIn(f"{NS}:{iid}", tab)
        recipes = {json.loads(p.read_text())["result"]["id"] for p in (D / "recipe").glob("*.json")}
        self.assertNotIn(f"{NS}:{iid}", recipes)
        for lang in ("en_us", "da_dk"):
            self.assertIn(f"item.{NS}.{iid}", json.loads((A / f"lang/{lang}.json").read_text()))
        self.assertTrue((A / f"textures/item/{iid}.png").is_file())

    def test_netherite_survives_fire(self):
        item = json.loads((D / "horizon/item/netherite_staff.json").read_text())
        self.assertIn("minecraft:damage_resistant", item["components"])

    def test_textures_are_16x16_and_differ(self):
        from PIL import Image
        seen = set()
        for name, *_ in kc.TIERS:
            img = Image.open(A / f"textures/item/{name}_staff.png")
            self.assertEqual(img.size, (16, 16))
            seen.add(img.tobytes())
        self.assertEqual(len(seen), len(kc.TIERS), "hvert niveau har sin egen farve")


if __name__ == "__main__":
    unittest.main()

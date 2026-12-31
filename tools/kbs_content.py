#!/usr/bin/env python3
"""Laver alt indhold i KANi Building Staffs: item-definitioner, modeller, teksturer (16x16, egen pixel-art), opskrifter,
opskrifternes advancements (opskriftsbogen), den kreative fane og sprog.

  python3 tools/kbs_content.py          # skriver mod/assets/kani_building_staffs og mod/data/
  python3 tools/kbs_content.py --check  # fejler, hvis filerne ikke svarer til generatoren

Niveauernes tal står også i mod/src/staff.rs; tools/test_content.py tjekker, at de er ens.
"""
import io
import json
import pathlib
import sys

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
MOD = ROOT / "mod"
NS = "kani_building_staffs"
ASSETS = MOD / "assets" / NS
DATA = MOD / "data"

# (navn, blokke pr. klik, holdbarhed eller None, materiale i opskriften, hovedets farve, navn en, navn da)
# Rækkevidden står i REACH (blokke, mod vanillas 4,5).
TIERS = [
    ("wooden", 4, 128, "#minecraft:planks", (164, 124, 74), "Wooden Building Staff", "Byggestav af træ"),
    ("stone", 8, 256, "#minecraft:stone_tool_materials", (128, 128, 128), "Stone Building Staff", "Byggestav af sten"),
    ("iron", 16, 512, "minecraft:iron_ingot", (216, 216, 216), "Iron Building Staff", "Byggestav af jern"),
    ("golden", 24, 96, "minecraft:gold_ingot", (246, 208, 62), "Golden Building Staff", "Byggestav af guld"),
    ("diamond", 32, 1536, "minecraft:diamond", (92, 219, 213), "Diamond Building Staff", "Byggestav af diamant"),
    ("netherite", 64, 2048, None, (76, 64, 70), "Netherite Building Staff", "Byggestav af netherite"),
    ("creative", 128, None, None, (200, 80, 220), "Creative Building Staff", "Kreativ byggestav"),
]
REACH = {"wooden": 8, "stone": 12, "iron": 16, "golden": 20, "diamond": 32, "netherite": 48, "creative": 64}
VANILLA_REACH = 4.5
# Nivelleringsstaven (kun kreativ): fjerner det blottede lag i stedet for at sætte. Rækkevidde som den kreative stav.
LEVELER = "creative_leveling_staff"
LEVELER_REACH = 64
LEVELER_HEAD = (226, 70, 60)
HANDLE, HANDLE_DARK = (124, 86, 46), (88, 60, 32)
TRIM = (250, 250, 250)

files: dict[pathlib.Path, bytes] = {}


def put_json(path, obj):
    assert path not in files, f"{path} skrives to gange"
    files[path] = (json.dumps(obj, indent=1, ensure_ascii=False) + "\n").encode()


def put_png(path, img):
    buf = io.BytesIO()
    img.save(buf, "PNG", optimize=False)
    files[path] = buf.getvalue()


def shade(c, f):
    return tuple(max(0, min(255, round(v * f))) for v in c)


def staff_texture(head):
    """En skrå stav fra nederst til venstre op mod højre, med et murske-agtigt hoved (en lille vinkel med en flise)
    i niveauets farve og et lyst glimt. Egen tegning."""
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    # skaftet: diagonal fra (2,13) til (9,6), to pixel bredt med skygge
    for i in range(8):
        x, y = 2 + i, 13 - i
        px[x, y] = HANDLE + (255,)
        px[x + 1, y] = HANDLE_DARK + (255,) if i % 2 else HANDLE + (255,)
        px[x, y + 1] = HANDLE_DARK + (255,)
    # håndtagets ende
    px[1, 14] = HANDLE_DARK + (255,)
    px[2, 14] = HANDLE_DARK + (255,)
    # hovedet: en vinkel (┐) og en flise, i niveauets farve
    dark, light = shade(head, 0.7), shade(head, 1.25)
    for x in range(9, 15):
        px[x, 2] = light + (255,)
        px[x, 3] = head + (255,)
    for y in range(2, 9):
        px[14, y] = head + (255,)
        px[13, y] = dark + (255,) if y > 3 else head + (255,)
    for x in range(9, 13):
        for y in range(4, 7):
            px[x, y] = (head if (x + y) % 3 else dark) + (255,)
    px[10, 5] = TRIM + (255,)
    px[11, 4] = TRIM + (255,)
    return img


def leveler_texture():
    """Byggestavens skaft med et fladt, rødt skraber-hoved: en bred kant på tværs i stedet for vinklen. Egen tegning."""
    img = staff_texture(LEVELER_HEAD)
    px = img.load()
    for x in range(9, 15):
        for y in range(2, 9):
            px[x, y] = (0, 0, 0, 0)
    dark, light = shade(LEVELER_HEAD, 0.7), shade(LEVELER_HEAD, 1.25)
    # skraberbladet: en skrå, bred kant vinkelret på skaftet
    for i in range(7):
        x, y = 8 + i, 8 - i
        px[x, y - 2] = light + (255,)
        px[x, y - 1] = LEVELER_HEAD + (255,)
        px[x - 1, y - 1] = LEVELER_HEAD + (255,)
        px[x - 1, y] = dark + (255,)
    px[11, 4] = TRIM + (255,)
    return img


def generate():
    files.clear()
    tab = []
    en = {f"itemGroup.{NS}.staffs": "KANi Building Staffs", f"key.{NS}.undo": "Undo last staff placement"}
    da = {f"itemGroup.{NS}.staffs": "KANi Building Staffs", f"key.{NS}.undo": "Fortryd sidste placering med stav"}
    for name, _limit, durability, material, head, name_en, name_da in TIERS:
        iid = f"{name}_staff"
        full = f"{NS}:{iid}"
        tab.append(full)
        components = {
            # rækkevidden, mens staven er i en hånd (spillet måler selv, både sigtekorn og server)
            "minecraft:attribute_modifiers": [{
                "type": "minecraft:block_interaction_range",
                "id": f"{NS}:{name}_reach",
                "amount": REACH[name] - VANILLA_REACH,
                "operation": "add_value",
                "slot": "hand",
            }],
        }
        if durability is not None:
            components["minecraft:max_damage"] = durability
        if name == "netherite":
            components["minecraft:damage_resistant"] = {"types": "#minecraft:is_fire"}
        item = {"template": "minecraft:stick", "max_stack_size": 1}
        if name == "creative":
            item["rarity"] = "epic"
        if components:
            item["components"] = components
        put_json(DATA / NS / "horizon" / "item" / f"{iid}.json", item)
        put_json(ASSETS / "items" / f"{iid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{iid}"}})
        put_json(ASSETS / "models" / "item" / f"{iid}.json", {"parent": "minecraft:item/handheld", "textures": {"layer0": f"{NS}:item/{iid}"}})
        put_png(ASSETS / "textures" / "item" / f"{iid}.png", staff_texture(head))
        en[f"item.{NS}.{iid}"] = name_en
        da[f"item.{NS}.{iid}"] = name_da
        if material is not None:
            put_json(DATA / NS / "recipe" / f"{iid}.json", {
                "type": "minecraft:crafting_shaped",
                "category": "tools",
                "pattern": [" MM", " SM", "S  "],
                "key": {"M": material, "S": "minecraft:stick"},
                "result": {"id": full, "count": 1},
            })
            put_json(DATA / NS / "advancement" / "recipes" / "tools" / f"{iid}.json", unlock(iid, material))
    # nivelleringsstaven: ingen opskrift og intet slid, kun den kreative fane
    full = f"{NS}:{LEVELER}"
    tab.append(full)
    put_json(DATA / NS / "horizon" / "item" / f"{LEVELER}.json", {
        "template": "minecraft:stick",
        "max_stack_size": 1,
        "rarity": "epic",
        "components": {"minecraft:attribute_modifiers": [{
            "type": "minecraft:block_interaction_range",
            "id": f"{NS}:{LEVELER}_reach",
            "amount": LEVELER_REACH - VANILLA_REACH,
            "operation": "add_value",
            "slot": "hand",
        }]},
    })
    put_json(ASSETS / "items" / f"{LEVELER}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{LEVELER}"}})
    put_json(ASSETS / "models" / "item" / f"{LEVELER}.json", {"parent": "minecraft:item/handheld", "textures": {"layer0": f"{NS}:item/{LEVELER}"}})
    put_png(ASSETS / "textures" / "item" / f"{LEVELER}.png", leveler_texture())
    en[f"item.{NS}.{LEVELER}"] = "Creative Leveling Staff"
    da[f"item.{NS}.{LEVELER}"] = "Kreativ nivelleringsstav"
    # netherite som vanilla-værktøj: diamantstaven opgraderes i en smedebænk
    put_json(DATA / NS / "recipe" / "netherite_staff_smithing.json", {
        "type": "minecraft:smithing_transform",
        "template": "minecraft:netherite_upgrade_smithing_template",
        "base": f"{NS}:diamond_staff",
        "addition": "minecraft:netherite_ingot",
        "result": {"id": f"{NS}:netherite_staff", "count": 1},
    })
    put_json(DATA / NS / "advancement" / "recipes" / "tools" / "netherite_staff_smithing.json", unlock("netherite_staff_smithing", "minecraft:netherite_ingot"))
    put_json(DATA / NS / "horizon" / "creative_tab" / "staffs.json", {"title": f"itemGroup.{NS}.staffs", "icon": f"{NS}:diamond_staff", "items": tab})
    put_json(ASSETS / "lang" / "en_us.json", dict(sorted(en.items())))
    put_json(ASSETS / "lang" / "da_dk.json", dict(sorted(da.items())))
    return files


def unlock(recipe, material):
    """Vanillas form (data/minecraft/advancement/recipes/tools/*): opskriften kommer i opskriftsbogen, så snart
    spilleren har materialet."""
    return {
        "parent": "minecraft:recipes/root",
        "criteria": {
            "has_material": {"conditions": {"items": [{"items": material}]}, "trigger": "minecraft:inventory_changed"},
            "has_the_recipe": {"conditions": {"recipes": f"{NS}:{recipe}"}, "trigger": "minecraft:recipe_unlocked"},
        },
        "requirements": [["has_the_recipe", "has_material"]],
        "rewards": {"recipes": [f"{NS}:{recipe}"]},
    }


def main():
    gen = generate()
    if "--check" in sys.argv:
        bad = [p for p, b in gen.items() if not p.is_file() or p.read_bytes() != b]
        extra = [p for root in (ASSETS, DATA / NS) for p in root.rglob("*") if p.is_file() and p not in gen]
        for p in bad + extra:
            print(f"afviger: {p.relative_to(ROOT)}", file=sys.stderr)
        sys.exit(1 if bad or extra else 0)
    for p, b in gen.items():
        p.parent.mkdir(parents=True, exist_ok=True)
        if not p.is_file() or p.read_bytes() != b:
            p.write_bytes(b)
    print(f"{len(gen)} filer")


if __name__ == "__main__":
    main()

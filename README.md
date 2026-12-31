# KANi Building Staffs

*Dansk: [README.da.md](README.da.md)*

**Building staffs that place a whole layer at once**, for [Horizon](https://playhorizon.dev) (Minecraft 26.4.1).
Right-click a wall, floor or roof and the staff adds a layer of the same blocks in front of it, with a preview, undo
and respect for claims and zones. The whole mod is written in Rust.
![A diamond staff shows the layer it will add to a wall](docs/images/staff-preview.png)


## Features
- **Seven staffs**, from wood (4 blocks a click) to netherite (64) and a creative staff (128).
- **Exact copies:** stairs, slabs and logs keep their direction.
- **Preview** of every block before you click, and **undo** with `Ctrl+Z`.
- **Survival friendly:** blocks come from your inventory and the staff wears.
- **Creative leveling staff** that takes a hill or a forest down one layer at a time.
- **Protection:** only builds where you may build yourself, with [KANi Permissions](https://github.com/TheRealKANi/kaniPermissions).
- **Manual** in English and Danish: `/kbs manual`.

## Installing
Install **KANi Building Staffs** from the mod list in the Horizon launcher (or at
[playhorizon.dev/mods](https://playhorizon.dev/mods)). It is one package for both sides: install the same version on
the server and on every player's game, because the staffs are items.

Works with [KANi Permissions](https://github.com/TheRealKANi/kaniPermissions) (optional): staffs skip blocks in
claims and zones where you may not build. Without it everything is allowed (except spawn protection and the world
border).

## Getting started
Hold a staff and right-click a block face. The staff adds one layer in front of the connected surface of identical
blocks (same block, same direction), nearest first, up to the staff's limit. The new blocks are exact copies: stairs,
slabs and logs keep their direction.

- **Preview:** while you aim, every block the staff would place gets a cyan outline (faintly through other blocks).
- **Survival:** each block takes one from your inventory (off hand first; a double slab takes two) and costs one
  durability. In creative mode, or with the creative staff, nothing is taken and nothing wears.
- **Not copied:** chests, signs and other blocks that hold something, doors, beds and tall plants, and blocks without
  an item of their own (wall torches, crops).
- **Undo:** `Ctrl+Z` with a staff in hand (change it under Options > Controls) or `/kbs undo` removes the last
  placement and gives the blocks back. The last 3 placements within 5 minutes can be undone; blocks changed since are
  left alone. Durability is not given back.
- **Protection:** a staff only builds where you may build yourself: not at spawn, outside the world border or in
  someone else's claim or zone ([KANi Permissions](https://github.com/TheRealKANi/kaniPermissions), asked with `kp may`). Blocks that
  are not allowed are skipped, and the action bar says how many. Without KANi Permissions everything is allowed.

| Staff | Blocks per click | Reach | Durability | Recipe |
|---|---|---|---|---|
| Wooden | 4 | 8 | 128 | planks |
| Stone | 8 | 12 | 256 | cobblestone (or other stone tool materials) |
| Iron | 16 | 16 | 512 | iron ingot |
| Golden | 24 | 20 | 96 | gold ingot |
| Diamond | 32 | 32 | 1536 | diamond |
| Netherite | 64 | 48 | 2048, fireproof | smithing table: diamond staff + netherite upgrade + netherite ingot |
| Creative | 128 | 64 | unbreakable | creative tab only |

Recipe (shaped): ` MM` / ` SM` / `S  `, M = material, S = stick. The recipe book shows a staff's recipe as soon
as you pick up its material, and `/kbs manual recipes` shows them all.
![The recipes chapter of the manual](docs/images/manual-recipes.png)


### Creative Leveling Staff
![The leveling staff marks the top layer of a hill in red](docs/images/leveling-staff.jpg)

Creative tab only. Right-click a face and the exposed layer of solid blocks on that side is removed, without drops:
up to 1024 blocks per click, also across treetops that touch diagonally, so a hill or a forest comes down one layer
at a time. A red outline shows what goes. Chests and other blocks that hold things, bedrock and liquids are left
alone, and so is anything you may not break yourself. Undo puts the blocks back. Hold shift to remove only the kind of block you click (the stone among the grass).

## Commands
```
/kbs undo                    undo the last placement (also Ctrl+Z with a staff in hand)
/kbs manual [chapter]        the manual as a dialog: use, tiers, recipes, survival, undo, protection, leveling, language
/kani language dansk/english the language of all KANi mods, per player
```

## Language
Everything is in English by default. Each player can switch to Danish (and back) with `/kani language dansk/english`;
the choice is remembered per player and shared by all KANi mods.

## Documentation
The in-game manual (`/kbs manual`). The design and the development history (in Danish) are in
[`history/`](history/). Changes are listed in [`CHANGELOG.md`](CHANGELOG.md).

## Building from source
```sh
git clone https://github.com/TheRealKANi/kaniBuildingStaffs && cd kaniBuildingStaffs
./build.sh    # -> release/kani_building_staffs-<version>-horizon_<rev>.hmod
```
It needs cargo, python3 with Pillow and Horizon's `cargo horizon-mod`. Content (models, textures, recipes,
language) is made by `tools/kbs_content.py`; a new Horizon build: `tools/horizon-update.sh <sha>`.

## Credits and licence
KANi Building Staffs is MIT ([`LICENSE`](LICENSE)). The ideas come from
[Staff of Building](https://www.curseforge.com/minecraft/mc-mods/staff-of-building) by Draylar and
[Building Wands](https://www.curseforge.com/minecraft/mc-mods/building-wands); no code is taken from either, and KANi
Building Staffs is not affiliated with or endorsed by their authors. All models and textures are made for this mod.

**Vibe-coded.** The KANi mods are made by TheRealKANi together with Claude, an AI from Anthropic. TheRealKANi decides
what gets built and tests it in the game, and Claude writes most of the code. The design and every decision are in
[`history/`](history/).

## Not affiliated with Mojang
**NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

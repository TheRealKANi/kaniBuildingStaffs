# KANi Building Staffs

*English: [README.md](README.md)*

**Byggestave, der sætter et helt lag på én gang**, til [Horizon](https://playhorizon.dev) (Minecraft 26.4.1).
Højreklik på en væg, et gulv eller et tag, og staven sætter et lag af de samme blokke foran, med forhåndsvisning,
fortryd og respekt for claims og zoner. Hele moddet er skrevet i Rust.
![En diamantstav viser det lag, den vil sætte på en mur](docs/images/staff-preview.png)


## Det kan moddet
- **Syv stave**, fra træ (4 blokke pr. klik) til netherite (64) og en kreativ stav (128).
- **Præcise kopier:** trapper, halvplader og stammer vender samme vej.
- **Forhåndsvisning** af hver blok, før du klikker, og **fortryd** med `Ctrl+Z`.
- **Til survival:** blokkene kommer fra dit inventar, og staven slides.
- **Kreativ nivelleringsstav**, der tager en bakke eller en skov ned ét lag ad gangen.
- **Beskyttelse:** bygger kun, hvor du selv må bygge, med [KANi Permissions](https://github.com/TheRealKANi/kaniPermissions).
- **Manual** på dansk og engelsk: `/kbs manual`.

## Installation
Installér **KANi Building Staffs** fra modlisten i Horizon-launcheren (eller på
[playhorizon.dev/mods](https://playhorizon.dev/mods)). Det er én pakke til begge sider: installér samme version på
serveren og hos hver spiller, for stavene er items.

Passer sammen med [KANi Permissions](https://github.com/TheRealKANi/kaniPermissions) (valgfri): stavene springer
blokke over i claims og zoner, hvor du ikke må bygge. Uden den er alt tilladt (undtagen spawn-beskyttelse og
verdensgrænsen).

## Kom i gang
Hold en stav, og højreklik på en blokflade. Staven sætter ét lag foran den sammenhængende flade af ens blokke (samme
blok, samme retning), de nærmeste først, op til stavens grænse. De nye blokke er præcise kopier: trapper, halvplader
og stammer vender samme vej.

- **Forhåndsvisning:** mens du sigter, får hver blok, staven ville sætte, et cyan omrids (svagt gennem andre blokke).
- **Survival:** hver blok tager én fra dit inventar (offhånden først; en dobbelt halvplade tager to) og koster ét
  slid. I creative, eller med den kreative stav, tages intet, og intet slides.
- **Kopieres ikke:** kister, skilte og andre blokke, der rummer noget, døre, senge og høje planter, og blokke uden eget
  item (vægfakler, afgrøder).
- **Fortryd:** `Ctrl+Z` med en stav i hånden (kan ændres under Indstillinger > Styring) eller `/kbs undo` fjerner den
  sidste placering og giver blokkene tilbage. De sidste 3 placeringer inden for 5 minutter kan fortrydes; blokke, der
  er ændret siden, røres ikke. Slid gives ikke tilbage.
- **Beskyttelse:** en stav bygger kun, hvor du selv må bygge: ikke ved spawn, uden for verdensgrænsen eller i en
  andens claim eller zone ([KANi Permissions](https://github.com/TheRealKANi/kaniPermissions), spurgt med `kp may`). Blokke, der ikke
  er tilladt, springes over, og actionbaren siger hvor mange. Uden KANi Permissions er alt tilladt.

| Stav | Blokke pr. klik | Rækkevidde | Holdbarhed | Opskrift |
|---|---|---|---|---|
| Træ | 4 | 8 | 128 | planker |
| Sten | 8 | 12 | 256 | brosten (eller andre sten til værktøj) |
| Jern | 16 | 16 | 512 | jernbarre |
| Guld | 24 | 20 | 96 | guldbarre |
| Diamant | 32 | 32 | 1536 | diamant |
| Netherite | 64 | 48 | 2048, brandsikker | smedebænk: diamantstav + netherite-opgradering + netherite-barre |
| Kreativ | 128 | 64 | går ikke i stykker | kun den kreative fane |

Opskrift (formet): ` MM` / ` SM` / `S  `, M = materiale, S = pind. Opskriftsbogen viser en stavs opskrift, så
snart du samler dens materiale op, og `/kbs manual recipes` viser dem alle.
![Manualens kapitel med opskrifterne](docs/images/manual-recipes.png)


### Kreativ nivelleringsstav
![Nivelleringsstaven markerer en bakkes øverste lag med rødt](docs/images/leveling-staff.jpg)

Kun i den kreative fane. Højreklik på en flade, og det blottede lag af faste blokke på den side fjernes, uden drops:
op til 1024 blokke pr. klik, også hen over trækroner, der rører hinanden på skrå, så en bakke eller en skov kommer ned
ét lag ad gangen. Et rødt omrids viser, hvad der forsvinder. Kister og andre blokke med indhold, bedrock og væsker får
lov at blive, og det samme gør alt, du ikke selv må bryde. Fortryd sætter blokkene tilbage. Hold shift for kun at fjerne den slags blok, du klikker på (stenene mellem græsset).

## Kommandoer
```
/kbs undo                    fortryd den sidste placering (også Ctrl+Z med en stav i hånden)
/kbs manual [kapitel]        manualen som dialog: brug, niveauer, opskrifter, slid, fortryd, beskyttelse, nivellering, sprog
/kani language dansk/english sproget i alle KANi-mods, pr. spiller
```

## Sprog
Alt er på engelsk som standard. Hver spiller kan skifte til dansk (og tilbage) med `/kani language dansk/english`;
valget huskes pr. spiller og deles af alle KANi-mods.

## Dokumentation
Manualen i spillet (`/kbs manual`). Designet og udviklingshistorikken ligger i [`history/`](history/). Ændringerne
står i [`CHANGELOG.md`](CHANGELOG.md).

## Byg fra kildekoden
```sh
git clone https://github.com/TheRealKANi/kaniBuildingStaffs && cd kaniBuildingStaffs
./build.sh    # -> release/kani_building_staffs-<version>-horizon_<rev>.hmod
```
Den kræver cargo, python3 med Pillow og Horizons `cargo horizon-mod`. Indholdet (modeller, teksturer, opskrifter,
sprog) laves af `tools/kbs_content.py`; et nyt Horizon-byg: `tools/horizon-update.sh <sha>`.

## Credits og licens
KANi Building Staffs er MIT ([`LICENSE`](LICENSE)). Idéerne kommer fra
[Staff of Building](https://www.curseforge.com/minecraft/mc-mods/staff-of-building) af Draylar og
[Building Wands](https://www.curseforge.com/minecraft/mc-mods/building-wands); der er ingen kode fra nogen af dem, og
KANi Building Staffs er ikke tilknyttet eller godkendt af deres forfattere. Alle modeller og teksturer er lavet til moddet.

**Vibekodet.** KANi-modsene er lavet af TheRealKANi sammen med Claude, en AI fra Anthropic. TheRealKANi bestemmer,
hvad der bygges, og tester det i spillet, og Claude skriver det meste af koden. Designet og alle beslutninger står i
[`history/`](history/).

## Ikke tilknyttet Mojang
**NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

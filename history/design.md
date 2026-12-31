# KANi Building Staffs: design

Mod-id `kani_building_staffs`, kommando `/kbs`. Bygget mod Horizon Nightly 2026-12-13 (7ec3f5b).

## 1. Hvorfor et eget mod
Serveren skal have en byggestav. Forslagene var Building Wands (nicguzzo, GPLv3, Fabric/Forge) og Staff of Building
Reborn (MIT, kun 1.21.x). Ingen af dem findes i Horizons mod-browser, og en Java-port ville ikke spørge KANi
Permissions om lov. Derfor et eget mod i Rust med kun idéerne; ingen kode, modeller eller teksturer (Building Wands' GPL
må ikke ind i vores MIT-kode).

Én pakke (`side = "both"`): staven er et eget item, så klienten skal alligevel have moddet. Forhåndsvisningen (B2)
ligger i samme pakke; brugeren ønskede ingen separat klientpakke.

## 2. Staven
- Højreklik på en blokflade: staven sætter et lag foran den sammenhængende flade af blokke, der er **magen til** den
  klikkede (samme tilstand), og som har luft eller en erstattelig blok foran sig. De nærmeste først (bredde-først i
  planet med fire naboer), højst stavens grænse. Vejen går kun gennem brugbare blokke (`staff::plan`).
- Den nye blok får den klikkede bloks præcise tilstand (retning, akse, halvplade og trappe som originalen).
- Udelukket: blokke med blokentitet (kister, skilte: en kopi ville være tom), to-blok-ting (`part`, `half=upper|lower`:
  døre, senge, høje planter) og blokke uden et item med samme navn (vægfakler, afgrøder).

| Stav | Blokke pr. klik | Rækkevidde | Holdbarhed | Opskrift |
|---|---|---|---|---|
| træ | 4 | 8 | 128 | planker |
| sten | 8 | 12 | 256 | `#stone_tool_materials` |
| jern | 16 | 16 | 512 | jernbarre |
| guld | 24 | 20 | 96 | guldbarre |
| diamant | 32 | 32 | 1536 | diamant |
| netherite | 64 | 48 | 2048, brandsikker | smedebænk: diamantstav + netherite-skabelon + netherite-barre |
| kreativ | 128 | 64 | uendelig | ingen; kun den kreative fane |

Rækkevidden er en `block_interaction_range`-modifier på itemmet (slot `hand`, vanilla 4,5), så spillet selv
måler afstanden for sigtekorn, forhåndsvisning og server. `Tier::reach` og `REACH` i kbs_content.py testes ens.

Opskrift (egen): ` MM` / ` SM` / `S  `, M = materiale, S = pind. Hver opskrift har en advancement i vanillas form
(`advancement/recipes/tools/`), der lærer den, når spilleren har materialet; manualens kapitel `recipes` viser dem.

### Nivelleringsstaven (B3)
- `creative_leveling_staff`, kun i den kreative fane, intet slid, rækkevidde 64. Fjerner i stedet for at sætte.
- Klik på en flade: `staff::level_layer` tager de faste blokke (`staff::removable`: ikke luft/væske/planter, ikke
  blokentiteter, ikke bedrock og andre ubrydelige), der hænger sammen i planet med **otte** naboer (så laget springer
  mellem trækroner, der rører hinanden på skrå) og er blottede foran fladen. Højst 1024 pr. klik, de nærmeste først.
- Uden drops: blokkene sættes til luft med kun `CLIENTS` (ingen naboopdateringer), så planter, fakler og blade ikke
  falder af og dropper; en plante/et snelag lige foran fjernes med. Hver position: `may_interact` + `kp may … break`.
- Shift (`is_shift_key_down`, begge sider): kun blokke af samme slags (`BlockKey`) som den klikkede; laget findes
  stadig hen over alle faste blokke (`level_layer`'s `keep`), så spredte sten mellem græs kommer med (brugerens ønske).
- Fortryd gemmer de fjernede tilstande (`Action::restore`) og sætter dem tilbage, hvor der stadig er luft.

## 3. Survival, beskyttelse og fortryd
- Én blok fra inventaret pr. sat blok (en dobbelt halvplade koster to), offhånden først. Kan spilleren kun betale for
  nogle, sættes kun dem. I creative eller med den kreative stav tages intet, og staven slides ikke.
- Slid: ét pr. sat blok, i én skrivning efter klikket. Ved 0 går staven i stykker (lyd). Unbreaking virker ikke (B1).
- Hver position tjekkes med `PlayerRef::may_interact` (spawn-beskyttelse, verdensgrænse) og `kp may <spiller> place`
  (KANi Permissions' zoner og claims; samme aftale som KANi Computers' maskiner). Afviste positioner springes over, og
  actionbaren siger hvor mange. Uden KP er alt tilladt.
- Fortryd (`/kbs undo`): de sidste 3 handlinger pr. spiller, højst 5 minutter gamle, glemt ved logout. Fjerner kun
  blokke, der stadig har stavens tilstand, og som spilleren må bryde (`kp may … break`), og giver items tilbage for
  netop dem. Slid gives ikke tilbage.
- Forhåndsvisning (`preview.rs`, B2): klienten regner hvert tick `staff::plan` ud fra sigtekornet, staven i hånden,
  inventaret (`player_inventory`, kun antal) og game mode, med samme `staff::refusal` og `staff::layer_limit` som
  serveren, og tegner lagets udvendige omrids (`preview::outline`: kanter, der ikke deles af to blokke, på for- og
  bagsiden) med `submit_custom_geometry`, klippet til `usage().line_capacity` (en portion over grænsen afvises helt). Ingen payload; KP-afvisninger ses først efter
  klikket.
- Ctrl+Z (B2): en tast (`register_key_mapping`, standard Ctrl+Z, `InGame`). Klienten sender `/kbs undo` med
  `send_chat`, kun med en stav i hånden: samme kommando og samme tjek som at skrive den, ingen egen kanal.
- Manual (B2): `/kbs manual [kapitel]` som vanilla-dialog (`show_dialog`, formen fra KANi Permissions' korte
  manual), ellers i chatten. Niveauernes tal kommer fra `staff.rs`.
- Sprog: engelsk som standard, dansk med `/kani language dansk` (fælles `kani_lang`-tag for alle KANi-mods).

## 4. Faser
| Fase | Indhold |
|---|---|
| B1 | Items, indhold, kerne med tests, placering, inventar, slid, beskyttelse, fortryd, sprog |
| B2 | Forhåndsvisning (klientdelen), Ctrl+Z-tast, `/kbs manual`, README, pakning til serveren |

## Beslutninger
| Dato | Beslutning |
|---|---|
| 16. dec 2026 | Nyt mod (ikke en Java-port, ikke i KANi Permissions). Navn: KANi Building Staffs (brugerens valg). Kun Staff of Building-funktionen (forlæng en flade); niveauer, slid og blokke fra inventaret; forhåndsvisning i samme pakke. |
| 16. dec 2026 | Nivelleringsstav (brugerens idé: kreativ, fjerner lag uden drops, også over flere træer); detaljerne (1024 blokke, otte naboer, ingen naboopdateringer) valgt af Claude. |
| 16. dec 2026 | Rækkevidde pr. stav 8-64 blokke (brugerens valg: "Langt"); den kreative fane hedder "KANi Building Staffs" på begge sprog. |
| 16. dec 2026 | B1 spiltestet af brugeren (placering virker). |
| 16. dec 2026 | Manualen er en vanilla-dialog og ikke en kopi af KANi Computers/Economy's manualskærm (som planen sagde): staven har seks korte kapitler, og en dialog kræver hverken klientskærm, payload eller en kopieret manual-crate. |
| 16. dec 2026 | Blokke sættes med `set_block` (kopi af den klikkede tilstand) og ikke med `LevelRef::use_item_on_block`: den handler som en anonym aktør, som KANi Permissions ville se som en fremmed. Derfor `kp may` pr. blok. |
| 30. dec 2026 | Opskrifterne vises både i opskriftsbogen (advancements, der låser op ved materialet) og i manualen (kapitlet `recipes` med stavene som items); brugerens valg "c" af tre forslag. |

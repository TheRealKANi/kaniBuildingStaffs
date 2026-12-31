# Ændringslog

## [1.0.0] – 30. dec 2026
### Tilføjet
- Opskrifterne kommer i opskriftsbogen, så snart spilleren har materialet (advancements som vanillas værktøjer), og
  manualen har et kapitel med alle opskrifter (`/kbs manual recipes`), hvor stavene vises som items.

### Ændret
- README'erne og registerbeskrivelsen siger, at moddet er vibekodet (TheRealKANi sammen med Claude fra Anthropic; designet står i `history/`).
- Første udgave til Horizons register: version 1.0.0 for alle KANi-mods. Afhængighederne mellem KANi-mods kræver nu `>=1.0.0, <2.0.0`.
- README'erne følger KANi-modsenes fælles skabelon, med rigtigt link til KANi Permissions og links til Staff of Building og Building Wands (ikke tilknyttet).
- README'erne har skærmbilleder: forhåndsvisningen, nivelleringsstaven og manualens opskrifter.

## [1.0.0-rc.1] – 29. dec 2026
### Ændret
- Første release candidate til 1.0: versionsnummeret er nu 1.0.0-rc.1 for alle KANi-mods (semver: `rc.10` kommer efter `rc.9`, hvor `RC10` ville komme før `RC2`). Ud over det:
- KANi Permissions står som valgfri afhængighed i manifestet (`order = "none"`: ingen ændret rækkefølge).

## [0.1.0-B3c] – 28. dec 2026
### Ændret
- Bygget mod Horizon Nightly 2026-12-28 (0ee5716, Minecraft 26.4.1). Koden er uændret; ingen af de API-dele, moddet bruger, krævede rettelser. `Cargo.lock` følger SDK'ets lås, og `tools/horizon-update.sh` henter SDK'et med `check` (værktøjets `hooks` gør det ikke længere).

## [0.1.0-B3b] – 16. dec 2026
### Tilføjet
- Nivelleringsstaven med shift: fjerner kun den slags blok, der klikkes på (fx stenene mellem græsset). Laget findes
  stadig hen over alle faste blokke; forhåndsvisningen følger shift.

## [0.1.0-B3a] – 16. dec 2026
### Rettet
- Forhåndsvisningen forsvandt ved store lag (fx når man kiggede ned på en bakke): hver blok fik sin egen kasse, og
  over 1000 blokke sprængte tegnegrænsen pr. billede, så hele portionen blev afvist. Nu tegnes kun lagets udvendige
  omrids (foran og bagved), og listen klippes til den plads, der er tilbage.

## [0.1.0-B3] – ikke udgivet
### Tilføjet
- Kreativ nivelleringsstav (kun den kreative fane): højreklik på en flade fjerner det blottede lag af faste blokke uden
  drops, op til 1024 pr. klik, også hen over trækroner, der rører hinanden på skrå. Rødt omrids som forhåndsvisning.
  Springer kister o.l., bedrock, væsker og beskyttede steder over (`kp may … break`). Fortryd sætter blokkene tilbage.

## [0.1.0-B2] – ikke udgivet
### Tilføjet (B2, `history/phases/b2-plan.md`)
- Forhåndsvisning: mens du holder en stav og sigter på en blok, får hver blok, staven ville sætte, et cyan omrids
  (også svagt gennem andre blokke). Regnes på klienten med samme regler som serveren; KANi Permissions' claims kendes
  dog først ved klikket.
- Rækkevidde pr. stav: træ 8, sten 12, jern 16, guld 20, diamant 32, netherite 48, kreativ 64 blokke (vanilla 4,5),
  som `block_interaction_range`-modifier på itemmet.
- Den kreative fane hedder "KANi Building Staffs".
- Ctrl+Z med en stav i hånden fortryder den sidste placering (kan ændres under Indstillinger > Styring).
- `/kbs manual [kapitel]`: manualen som dialog på engelsk og dansk.
- README på engelsk og dansk.

## [0.1.0-B1] – spiltestet 16. dec 2026 (placering)
### Tilføjet (B1, `history/phases/b1-plan.md`)
- Syv byggestave: træ, sten, jern, guld, diamant, netherite (smedebænk) og en kreativ. Højreklik på en blokflade
  forlænger den sammenhængende flade af ens blokke med ét lag, med blokke fra inventaret (4-64 pr. klik; den kreative
  128 og gratis).
- Holdbarhed: ét slid pr. sat blok; netherite-staven brænder ikke.
- `/kbs undo` fortryder de sidste 3 handlinger (inden for 5 minutter) og giver blokkene tilbage.
- Respekterer spawn-beskyttelse, verdensgrænsen og KANi Permissions' zoner og claims (`kp may`).
- Engelsk og dansk (`/kani language`).

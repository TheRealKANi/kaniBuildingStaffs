# B1: staven på serveren

Plan godkendt 16. dec 2026 (design §1-3).

## Indhold
- Repo som KANi Economy/Permissions: `mod/` (én pakke, `side = "both"`), `tools/kbs_content.py` (items, modeller,
  teksturer, opskrifter, fane, sprog) med `tools/test_content.py`, `tools/package-mod.py`, `tools/horizon-update.sh`,
  `build.sh`.
- `mod/src/staff.rs`: ren kerne (niveauer, `plan`, pris, fortryd-log) med tests.
- `mod/src/place.rs`: klikket på serveren (afvisninger, inventar, `may_interact`, `kp may`, `set_block`, slid,
  fortryd).
- `mod/src/guard.rs` (fra KANi Computers) og `mod/src/i18n.rs` (fra KANi Permissions).

## Resultat (16. dec 2026)
- `cargo test`: 12 tests i kernen; clippy ren; Windows-tjek OK.
- `tools/test_content.py`: 5 tests; generatoren og staff.rs har samme tal.
- `cargo horizon-mod check`: godkendt, portable (uses.json, 274 API-punkter).
- Ikke spiltestet endnu (brugerens ja til native-build mangler).

## Spiltest (mangler)
- Craft en stav; forlæng en væg og et gulv; halvplader og trapper beholder retningen.
- Løb tør for blokke midt i et klik; staven slides og går i stykker; creative tager intet.
- `/kbs undo`, også efter at en af blokkene er brudt.
- Afvist i en andens claim (KP) og ved spawn; dansk/engelsk i actionbaren.

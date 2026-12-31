# B2: forhåndsvisning, Ctrl+Z, manual

Del af planen godkendt 16. dec 2026 (design §3-4).

## Indhold
- `mod/src/preview.rs`: klienten regner `staff::plan` hvert tick (sigtekorn, stav i hånden, inventarets antal, game
  mode) og tegner et omrids pr. blok med `submit_custom_geometry`. `staff::refusal` og `staff::layer_limit` flyttet
  ind i kernen, så server og klient bruger samme regler (testet).
- Ctrl+Z: `register_key_mapping` + `consume_click` i `client_tick_pre`, sender `/kbs undo` med `send_chat`.
- `mod/src/manual.rs`: `/kbs manual [kapitel]` som vanilla-dialog (seks kapitler, en og da), ellers chatten.
- `README.md`, `README.da.md`.

## Resultat (16. dec 2026)
- `cargo test`: 18 tests (kerne, forhåndsvisningens kanter, manual); clippy ren; Windows-tjek OK.
- `tools/test_content.py`: 5 tests.
- `cargo horizon-mod check`: godkendt, portable.

## Spiltest (mangler)
- Omridset følger sigtekornet, matcher det, staven sætter, og forsvinder uden stav i hånden.
- Omridset bliver mindre, når inventaret kun rækker til nogle blokke; fuldt i creative.
- Ctrl+Z med stav fortryder; uden stav sker intet; tasten står under Styring.
- `/kbs manual` åbner dialogen; knapperne går mellem kapitlerne; dansk/engelsk.

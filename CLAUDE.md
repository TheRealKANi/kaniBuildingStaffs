# Projekt: KANi Building Staffs (Horizon native mod)

Byggestave til Horizon: højreklik på en blokflade, og staven forlænger den sammenhængende flade af ens blokke med
blokke fra inventaret. Inspireret af Staff of Building og Building Wands (kun idéerne; ingen kode, modeller eller
teksturer). Uafhængig af de andre KANi-mods, men spørger KANi Permissions om lov (`kp may`), når det findes.

Design og beslutninger: history/design.md. Læs den før større ændringer.
Arbejd kun på den fase, jeg beder om. Opdater history/design.md, når en beslutning ændres.

## Regler
- 100 % Rust. Ingen JVM.
- Horizon native mods: ingen egen build.rs, ingen git-afhængigheder (kun crates.io med Cargo.lock),
  ingen #![forbid(unsafe_code)] i moddens rodcrate.
- Ingen kode, modeller eller teksturer fra andre mods (Building Wands er GPLv3, Staff of Building MIT): egen kode og
  egne teksturer.
- Sikkerhed er ikke valgfri: serveren afgør alt (beskyttelse, inventar, slid); klienten viser kun.
- Skriv tests for alt, der kan testes uden spillet.
- Forfatter i offentlige filer: TheRealKANi (aldrig rigtigt navn).
- Ved en ny Horizon: `tools/horizon-update.sh <sha>`.

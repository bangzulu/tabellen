# Läget – menyradsapp för Mac

Komplement till tabellen.fly.dev, byggt i Rust med [GPUI](https://github.com/zed-industries/gpui) 0.3
och [tray-icon](https://crates.io/crates/tray-icon) för ikonen i menyraden.

- **Triangeln i menyraden:** kontur när allt är normalt; orange med antal akuta störningar när
  något pågår i spårtrafik eller båt (eller stora bussförseningar).
- **Klick:** ruta med läget per trafikslag och buss. Klick på en rad öppnar fliken på webbsidan.
- **Högerklick:** meny (öppna sidan, uppdatera, bevaka och visa notiser, avsluta).
- **Notiser:** ny akut störning, eller ett trafikslag som slår över till stora störningar/förseningar.
  Ingen notis för det som redan pågår när appen startar. Klick på notisen öppnar fliken.

Data: `GET /api/status` (läget från landningssidan) en gång i minuten medan bevakningen är på
eller rutan är öppen. **Kostnad:** varje anrop räknas som ett besök, så tabellen-servern på Fly
stängs inte av efter 60 minuter så länge appen bevakar och datorn är vaken. Stäng av bevakningen
i menyn när den inte behövs.

## Installera

Byggs automatiskt av GitHub Actions (`.github/workflows/mac.yml`) vid ändringar i `mac/`.
Ladda ner `Laget-mac.zip` under **Releases → Läget för Mac**, packa upp och flytta Läget till Program.

Appen är ad hoc-signerad, inte signerad med ett Apple-utvecklarkonto. Första gången:
öppna Läget (macOS säger att den inte kan kontrolleras), gå till **Systeminställningar →
Integritet och säkerhet**, klicka **Öppna ändå** längst ner och bekräfta. Sedan startar den som vanligt.
Starta automatiskt: Systeminställningar → Allmänt → Inloggningsobjekt → lägg till Läget.

## Utveckla

```sh
cd mac
cargo test
cargo run                          # på Mac: ikonen dyker upp i menyraden
LAGET_STATUS_FILE=dev/exempel.json cargo run   # läget från en fil i stället för servern
bash bundle/bundle.sh              # bygg Läget.app (kräver cargo build --release först)
```

På Linux går rutan att provköra med `cargo run --features x11` (öppnas direkt, ingen menyrad).

| Fil | Innehåll |
|---|---|
| `src/main.rs` | uppstart, hämtning varje minut, notiser |
| `src/data.rs` | `/api/status`, vilka ändringar som ger notis (med tester) |
| `src/tray.rs` | ikonen och menyn i menyraden (macOS) |
| `src/ui.rs` | rutan under ikonen, SL-stil mörkt läge |
| `src/icon.rs` | triangeln ritas i koden |
| `bundle/` | Info.plist, appikon och skript som paketerar Läget.app |

# tabellen – "Läget i kollektivtrafiken"

- Egen version av SL:s sida "Senast avlästa fordonspositioner" (kitt.sl.se/fordonspositioner), byggd på öppna data från Trafiklab.
- Sidans namn: "Läget i kollektivtrafiken", utan underrubrik.
- Målgrupp bland annat trafikreportrar (t.ex. Sveriges Radio). Har en flik med bussöversikt för dem.
- Visar fordon i trafik enligt realtid jämfört med tidtabell, per flik och per linje. Markeras som för få när minst 2 färre och minst 15 % färre än planerat (`fp/overview.py`, `static/index.html`).
- Data via navet där det går (`fp/config.py`: datareleasen och navet-api).
- Hosting: Fly (`tabellen.fly.dev`). Hög tillgänglighet behövs inte, men lägsta möjliga kostnad.
- Secret: FLY_API_TOKEN. Inga Trafiklab-nycklar: data kommer från navet. (`GTFS_*_KEY` i `.env` behövs bara om man lokalt hämtar direkt från Trafiklab.)
- Oskar gör hellre inställningar i webbgränssnitt än i terminalen.
- Mac-app "Läget" i `mac/` (Rust + GPUI, menyraden): komplement, inte ersättning. Läser `/api/status`. Byggs av `.github/workflows/mac.yml` och läggs under Releases ("mac-senaste"). Ad hoc-signerad, inget Apple-utvecklarkonto.


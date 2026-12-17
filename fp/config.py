"""Inställningar och flik-/linjemappning."""
import os
from pathlib import Path

from dotenv import load_dotenv

ROOT = Path(__file__).resolve().parent.parent
load_dotenv(ROOT / ".env")

DATA_DIR = Path(os.getenv("DATA_DIR", ROOT / "data"))
DATA_DIR.mkdir(parents=True, exist_ok=True)

OPERATOR = "sl"
GTFS_STATIC_KEY = os.getenv("GTFS_STATIC_KEY", "")
GTFS_RT_KEY = os.getenv("GTFS_RT_KEY", "")

# Statisk GTFS kommer från navets datarelease (bangzulu/navet): hämtas från Trafiklab en gång per natt för alla
# prototyper, så ingen nyckel eller kvot behövs här. Sätt STATIC_URL till Trafiklab för att hämta direkt därifrån
# (GTFS_STATIC_KEY krävs då).
NAVET_URL = os.getenv("NAVET_URL", "https://github.com/bangzulu/navet/releases/latest/download")
STATIC_URL = os.getenv("STATIC_URL", f"{NAVET_URL}/gtfs.zip")
# Realtid via navet-api: navet håller Trafiklab-nyckeln och kvotvakten och delar flödena med alla prototyper.
# Sätt RT_BASE till https://opendata.samtrafiken.se/gtfs-rt/sl (och GTFS_RT_KEY) för att hämta direkt från Trafiklab.
RT_BASE = os.getenv("RT_BASE", "https://navet-api.fly.dev/v1/rt").rstrip("/")
RT_DIRECT = "samtrafiken" in RT_BASE
RT_URLS = {f: f"{RT_BASE}/{f}.pb" for f in ("TripUpdates", "VehiclePositions", "ServiceAlerts")}

RT_CACHE_SECONDS = int(os.getenv("RT_CACHE_SECONDS", "30"))
# Äldre data än RT_CACHE_SECONDS men yngre än så här visas direkt medan nytt hämtas i bakgrunden.
RT_STALE_OK_SECONDS = int(os.getenv("RT_STALE_OK_SECONDS", "300"))
# Störningsflödet ändras långsammare, så det hämtas mer sällan (sparar kvot).
ALERTS_CACHE_SECONDS = int(os.getenv("ALERTS_CACHE_SECONDS", "120"))
USE_VEHICLE_POSITIONS = os.getenv("USE_VEHICLE_POSITIONS", "false").lower() == "true"
RT_MONTHLY_BUDGET = int(os.getenv("RT_MONTHLY_BUDGET", "28000"))
MAX_DATA_AGE_SECONDS = int(os.getenv("MAX_DATA_AGE_SECONDS", "120"))
# Utveckling utan API-anrop: läs data/TripUpdates.pb och data/VehiclePositions.pb
USE_SAVED_FEEDS = os.getenv("USE_SAVED_FEEDS", "false").lower() == "true"

TIMEZONE = "Europe/Stockholm"

# Flikar i samma ordning och med samma koder som kitt.sl.se (#PT, #RB ...).
# Mappas på route_short_name. VERIFIERA mot riktig data:
#   python scripts/coverage_check.py --routes
TABS = [
    {"code": "PT", "name": "Pendeltåg", "lines": ["40", "41", "42X", "43", "43X", "44", "48"]},
    {"code": "RB", "name": "Roslagsbanan", "lines": ["27", "27S", "28", "28S", "29"]},
    {"code": "TVB", "name": "Tvärbanan", "lines": ["30", "31"]},
    {"code": "SB", "name": "Saltsjöbanan", "lines": ["25", "26"]},
    {"code": "LB", "name": "Lidingöbanan", "lines": ["21"]},
    {"code": "SpvC", "name": "Linje 7", "lines": ["7"]},
    {"code": "TB1", "name": "Gröna linjen", "lines": ["17", "18", "19"]},
    {"code": "TB2", "name": "Röda linjen", "lines": ["13", "14"]},
    {"code": "TB3", "name": "Blå linjen", "lines": ["10", "11"]},
    # Båtar: SL:s pendelbåtar (80-89) och Waxholmsbolaget (2-31). Alla båtlinjer i flödet
    # hamnar här även om de inte står i listan (Waxholmsbolaget har säsongslinjer).
    # Linjenumren krockar med spårlinjerna, så båtar känns igen på route_type, inte nummer.
    {"code": "BAT", "name": "Båt", "mode": "boat", "noun": ("båt", "båtar"),
     "lines": ["80", "80X", "82", "84", "89", "2", "3", "4", "5", "7", "8", "9", "10", "11", "12",
               "13", "14", "14X", "16", "17", "18", "19", "20", "21", "22", "23", "25", "28", "29", "30", "31"]},
]
TAB_BY_CODE = {t["code"]: t for t in TABS}
BOAT_TAB = "BAT"
LINE_TO_TAB = {line: t["code"] for t in TABS if t.get("mode") != "boat" for line in t["lines"]}


def noun(tab: str, plural: bool = False) -> str:
    """'tåg' eller 'båt'/'båtar' beroende på flik."""
    n = TAB_BY_CODE.get(tab, {}).get("noun", ("tåg", "tåg"))
    return n[1] if plural else n[0]


def is_boat_route_type(route_type: int) -> bool:
    return route_type == 4 or 1000 <= route_type <= 1299


def is_rail_route_type(route_type: int) -> bool:
    """Bara spårtrafik. Bussar och båtar (route_type 1000) har linjenummer som krockar
    med spårlinjerna, t.ex. båtlinje 10, 13 och 21. Trafiklab använder utökade typer."""
    return route_type in (0, 1, 2) or 100 <= route_type <= 199 or 400 <= route_type <= 499 or 900 <= route_type <= 999

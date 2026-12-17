"""ensure_static_zip: hämtar från navet, jämför version och behåller befintlig fil när hämtningen misslyckas."""
import io
import zipfile
from datetime import datetime

import pytest
import requests

from fp import static_gtfs as sg


def _zip(version):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as zf:
        zf.writestr("feed_info.txt", f"feed_id,feed_version\nSE-sl,{version}\n")
    return buf.getvalue()


class Resp:
    def __init__(self, status=200, body=b"", js=None):
        self.status_code, self.body, self._js = status, body, js

    def raise_for_status(self):
        if self.status_code >= 400:
            raise requests.HTTPError(f"{self.status_code} for url: x?key=hemlig", response=self)

    def json(self):
        return self._js

    def iter_content(self, n):
        yield self.body


@pytest.fixture
def miljo(tmp_path, monkeypatch):
    monkeypatch.setattr(sg, "ZIP_PATH", tmp_path / "sl.zip")
    monkeypatch.setattr(sg, "VERSION_PATH", tmp_path / "sl.version")
    monkeypatch.setattr(sg, "CHECKED_PATH", tmp_path / "sl.checked")
    monkeypatch.setattr(sg.config, "STATIC_URL", "https://navet/gtfs.zip")
    monkeypatch.setattr(sg.config, "NAVET_URL", "https://navet")

    class Klocka(datetime):
        @classmethod
        def now(cls, tz=None):
            return datetime(2026, 12, 17, 9, 0, tzinfo=sg.TZ)
    monkeypatch.setattr(sg, "datetime", Klocka)
    anrop = []

    def get(url, **kw):
        anrop.append(url)
        return svar[url]
    svar = {}
    monkeypatch.setattr(sg.requests, "get", get)
    return tmp_path, svar, anrop


def test_hamtar_ny_version(miljo):
    tmp, svar, anrop = miljo
    svar["https://navet/meta.json"] = Resp(js={"gtfs": {"version": "2026-12-17"}})
    svar["https://navet/gtfs.zip"] = Resp(body=_zip("2026-12-17"))
    sg.ensure_static_zip()
    assert sg.VERSION_PATH.read_text().strip() == "2026-12-17"
    anrop.clear()
    sg.ensure_static_zip()          # dagens version finns: inga fler anrop
    assert anrop == []


def test_behaller_fil_vid_fel(miljo):
    tmp, svar, anrop = miljo
    sg.ZIP_PATH.write_bytes(_zip("2026-12-12"))
    sg.VERSION_PATH.write_text("2026-12-12\n")
    svar["https://navet/meta.json"] = Resp(js={"gtfs": {"version": "2026-12-17"}})
    svar["https://navet/gtfs.zip"] = Resp(status=429)
    assert sg.ensure_static_zip() == sg.ZIP_PATH
    assert sg.VERSION_PATH.read_text().strip() == "2026-12-12"
    anrop.clear()
    sg.ensure_static_zip()          # kontrollerad nyss: väntar 30 min
    assert anrop == []


def test_samma_version_laddas_inte_om(miljo):
    tmp, svar, anrop = miljo
    sg.ZIP_PATH.write_bytes(_zip("2026-12-16"))
    sg.VERSION_PATH.write_text("2026-12-16\n")
    svar["https://navet/meta.json"] = Resp(js={"gtfs": {"version": "2026-12-16"}})
    sg.ensure_static_zip()
    assert anrop == ["https://navet/meta.json"]

//! Data från tabellen (`/api/status`) och logiken för notiser. Inget här beror på GPUI.

use std::collections::HashSet;
use std::time::Duration;

use serde::Deserialize;

pub const BASE_URL: &str = "https://tabellen.fly.dev";

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Status {
    #[serde(default)]
    pub generated_at: i64,
    #[serde(default)]
    pub feed_timestamp: Option<i64>,
    #[serde(default)]
    pub overview: Overview,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Overview {
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub modes: Vec<Mode>,
    #[serde(default)]
    pub bus: Option<Bus>,
    #[serde(default)]
    pub brief: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Group {
    pub name: String,
    #[serde(default)]
    pub codes: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Mode {
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub planned: i64,
    #[serde(default)]
    pub late5: i64,
    #[serde(default)]
    pub cancelled: i64,
    /// Akuta störningar (högst tre)
    #[serde(default)]
    pub alerts: Vec<Alert>,
    #[serde(default)]
    pub alert_count: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Alert {
    #[serde(default)]
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Bus {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub share5: f64,
    #[serde(default)]
    pub areas: Vec<BusArea>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct BusArea {
    pub name: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub reason: Option<String>,
}

impl Status {
    /// Trafikslagen i samma ordning som på landningssidan.
    pub fn modes_in_order(&self) -> Vec<&Mode> {
        let ov = &self.overview;
        let mut out: Vec<&Mode> = Vec::new();
        for g in &ov.groups {
            for code in &g.codes {
                if let Some(m) = ov.modes.iter().find(|m| &m.code == code) {
                    out.push(m);
                }
            }
        }
        for m in &ov.modes {
            if !out.iter().any(|o| o.code == m.code) {
                out.push(m);
            }
        }
        out
    }

    /// Antal akuta störningar i spårtrafik och båt (siffran i menyraden).
    pub fn acute_count(&self) -> i64 {
        self.overview.modes.iter().map(|m| m.alert_count).sum()
    }

    /// Något att se upp med: spårtrafik eller båt med störningar, eller stora bussförseningar.
    pub fn has_issues(&self) -> bool {
        self.overview.modes.iter().any(|m| m.status != "normal")
            || self
                .overview
                .bus
                .as_ref()
                .is_some_and(|b| b.status == "major")
    }
}

/// Hämtar `/api/status`. Körs i bakgrunden. Första anropet kan ta en stund om servern
/// sover (Fly startar den vid besök), därför den långa tidsgränsen.
pub fn fetch() -> anyhow::Result<Status> {
    // Utveckling: LAGET_STATUS_FILE=exempel.json läser läget från en fil i stället för servern.
    if let Ok(path) = std::env::var("LAGET_STATUS_FILE") {
        return Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?);
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(90)))
        .build()
        .into();
    let mut resp = agent
        .get(format!("{BASE_URL}/api/status"))
        .header(
            "User-Agent",
            concat!("Laget-mac/", env!("CARGO_PKG_VERSION")),
        )
        .call()?;
    Ok(resp.body_mut().read_json::<Status>()?)
}

pub fn rail_label(status: &str) -> &'static str {
    match status {
        "major" => "Stora störningar",
        "minor" => "Störningar",
        _ => "Normal trafik",
    }
}

pub fn bus_label(status: &str) -> &'static str {
    match status {
        "major" => "Stora förseningar",
        "minor" => "Förseningar",
        _ => "Normal trafik",
    }
}

/// En notis att visa. `tab` är fliken som öppnas när man klickar på notisen.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub key: String,
    pub tab: String,
    pub title: String,
    pub body: String,
}

/// Jämför förra och nya läget. Nya akuta störningar och trafikslag som slår över till
/// "Stora störningar" ger notiser. Första hämtningen (prev = None) ger inga notiser,
/// den lägger bara in det som redan pågår i `seen`.
pub fn notices(prev: Option<&Status>, next: &Status, seen: &mut HashSet<String>) -> Vec<Notice> {
    let mut out = Vec::new();
    for m in &next.overview.modes {
        for a in &m.alerts {
            let id = if a.id.is_empty() { &a.title } else { &a.id };
            let key = format!("{}:{}", m.code, id);
            if seen.insert(key.clone()) && prev.is_some() {
                let lines = if a.lines.is_empty() {
                    String::new()
                } else {
                    format!(" (linje {})", a.lines.join(", "))
                };
                out.push(Notice {
                    key,
                    tab: m.code.clone(),
                    title: format!("{}: {}", m.name, a.title),
                    body: format!("Ny störning{lines}."),
                });
            }
        }
        let was_major = prev
            .and_then(|p| p.overview.modes.iter().find(|o| o.code == m.code))
            .is_some_and(|o| o.status == "major");
        if prev.is_some() && m.status == "major" && !was_major {
            out.push(Notice {
                key: format!("{}:major", m.code),
                tab: m.code.clone(),
                title: format!("{}: stora störningar", m.name),
                body: format!(
                    "{} i trafik, {} minst 5 min sena, {} inställda.",
                    m.count, m.late5, m.cancelled
                ),
            });
        }
    }
    if let (Some(p), Some(b)) = (prev, next.overview.bus.as_ref()) {
        let was_major = p.overview.bus.as_ref().is_some_and(|o| o.status == "major");
        if b.status == "major" && !was_major {
            let areas: Vec<&str> = b
                .areas
                .iter()
                .filter(|a| a.status == "major")
                .map(|a| a.name.as_str())
                .collect();
            out.push(Notice {
                key: "BUS:major".into(),
                tab: "BUS".into(),
                title: "Buss: stora förseningar".into(),
                body: if areas.is_empty() {
                    format!(
                        "{} % av bussarna är minst 5 min sena.",
                        (b.share5 * 100.0).round()
                    )
                } else {
                    format!("Stora förseningar i {}.", areas.join(", "))
                },
            });
        }
    }
    // Glöm störningar som inte längre finns, så att de ger notis om de kommer tillbaka.
    let current: HashSet<String> = next
        .overview
        .modes
        .iter()
        .flat_map(|m| {
            m.alerts.iter().map(move |a| {
                format!(
                    "{}:{}",
                    m.code,
                    if a.id.is_empty() { &a.title } else { &a.id }
                )
            })
        })
        .collect();
    seen.retain(|k| current.contains(k));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(json: &str) -> Status {
        serde_json::from_str(json).unwrap()
    }

    const CALM: &str = r#"{"generated_at":1,"overview":{"groups":[{"name":"Tunnelbana","codes":["TB2"]}],
        "modes":[{"code":"TB2","name":"Röda linjen","status":"normal","count":30,"planned":28,"alerts":[],"alert_count":0}],
        "bus":{"status":"minor","count":400,"share5":0.12,"areas":[]},"brief":["Normal trafik."]}}"#;

    const ALERT: &str = r#"{"generated_at":2,"overview":{"groups":[{"name":"Tunnelbana","codes":["TB2"]}],
        "modes":[{"code":"TB2","name":"Röda linjen","status":"major","count":20,"planned":28,"late5":8,"cancelled":4,
                  "alerts":[{"id":"200","title":"Inställd delsträcka","lines":["13"]}],"alert_count":1}],
        "bus":{"status":"major","count":400,"share5":0.4,"areas":[{"name":"Huddinge","status":"major"}]},"brief":[]}}"#;

    #[test]
    fn parses_status_and_counts() {
        let s = status(ALERT);
        assert_eq!(s.acute_count(), 1);
        assert!(s.has_issues());
        assert!(!status(CALM).has_issues());
        assert_eq!(s.modes_in_order()[0].code, "TB2");
    }

    #[test]
    fn first_fetch_is_silent() {
        let mut seen = HashSet::new();
        assert!(notices(None, &status(ALERT), &mut seen).is_empty());
        assert!(seen.contains("TB2:200"));
    }

    #[test]
    fn new_alert_and_major_give_notices_once() {
        let mut seen = HashSet::new();
        let calm = status(CALM);
        let alert = status(ALERT);
        notices(None, &calm, &mut seen);
        let n = notices(Some(&calm), &alert, &mut seen);
        let keys: Vec<&str> = n.iter().map(|x| x.key.as_str()).collect();
        assert_eq!(keys, ["TB2:200", "TB2:major", "BUS:major"]);
        assert_eq!(n[0].title, "Röda linjen: Inställd delsträcka");
        assert!(notices(Some(&alert), &alert, &mut seen).is_empty());
        // Störningen försvinner och kommer tillbaka: ny notis
        notices(Some(&alert), &calm, &mut seen);
        assert_eq!(notices(Some(&calm), &alert, &mut seen).len(), 3);
    }
}

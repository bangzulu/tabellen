//! Läget – menyradsapp för Mac som komplement till tabellen.fly.dev.
//!
//! En triangel i menyraden visar läget i spårtrafik och båt (orange med antal akuta störningar
//! när något pågår). Klick på triangeln visar en ruta med läget per trafikslag; högerklick ger
//! en meny. Nya störningar ger notiser. Data hämtas från tabellens `/api/status` en gång i minuten
//! medan bevakningen är på. Det håller tabellen-servern igång (den sover annars efter 60 min).

mod data;
mod icon;
mod tray;
mod ui;

use std::collections::HashSet;
use std::time::{Duration, Instant};

use gpui::{App, AppContext, Entity, Global, SystemNotification, WindowHandle};
use gpui_platform::application;

use data::Status;

const POLL: Duration = Duration::from_secs(60);

/// Senaste läget och hämtningens tillstånd. Rutan i menyraden observerar den.
#[derive(Default)]
pub struct Store {
    pub status: Option<Status>,
    pub error: Option<String>,
    pub loading: bool,
    pub fetched: Option<Instant>,
    seen: HashSet<String>,
}

pub struct AppState {
    pub store: Entity<Store>,
    pub watching: bool,
    pub popover: Option<WindowHandle<ui::Popover>>,
    /// En ruta håller på att öppnas (öppningen är asynkron)
    pub opening: bool,
    pub last_closed: Option<Instant>,
    /// Skärmens skalfaktor, lärs in första gången rutan öppnas (för att placera den under ikonen)
    pub scale: f32,
}

impl Global for AppState {}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_app_identity("se.bangzulu.laget", "Läget");
        let store = cx.new(|_| Store::default());
        cx.set_global(AppState {
            store,
            watching: true,
            popover: None,
            opening: false,
            last_closed: None,
            scale: 2.0,
        });

        tray::install(cx);

        cx.on_system_notification_response(|resp, cx| {
            // taggen är "laget:<flik>:<nyckel>"
            let tab = resp.tag.split(':').nth(1).unwrap_or("OVR").to_string();
            cx.open_url(&format!("{}/#{}", data::BASE_URL, tab));
        });

        // Hämta direkt och sedan en gång i minuten när bevakningen är på eller rutan är öppen.
        refresh(cx);
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                cx.update(|cx| {
                    let st = cx.global::<AppState>();
                    if st.watching || st.popover.is_some() {
                        refresh(cx);
                    }
                });
            }
        })
        .detach();
    });
}

/// Startar en hämtning i bakgrunden (om ingen redan pågår).
pub fn refresh(cx: &mut App) {
    let store = cx.global::<AppState>().store.clone();
    if store.read(cx).loading {
        return;
    }
    store.update(cx, |s, cx| {
        s.loading = true;
        cx.notify();
    });
    cx.spawn(async move |cx| {
        let result = cx
            .background_executor()
            .spawn(async { data::fetch() })
            .await;
        cx.update(|cx| apply(result, cx));
    })
    .detach();
}

fn apply(result: anyhow::Result<Status>, cx: &mut App) {
    let watching = cx.global::<AppState>().watching;
    let store = cx.global::<AppState>().store.clone();
    let notices = store.update(cx, |s, cx| {
        s.loading = false;
        s.fetched = Some(Instant::now());
        let out = match result {
            Ok(next) => {
                let found = data::notices(s.status.as_ref(), &next, &mut s.seen);
                s.status = Some(next);
                s.error = None;
                found
            }
            Err(err) => {
                s.error = Some(format!("Kunde inte hämta läget: {err}"));
                Vec::new()
            }
        };
        cx.notify();
        out
    });
    if watching {
        for n in notices {
            cx.show_system_notification(SystemNotification {
                tag: format!("laget:{}:{}", n.tab, n.key).into(),
                title: n.title.into(),
                body: n.body.into(),
                actions: Vec::new(),
            });
        }
    }
    let s = store.read(cx);
    tray::show(s.status.as_ref(), s.error.is_some());
}

pub fn set_watching(on: bool, cx: &mut App) {
    cx.global_mut::<AppState>().watching = on;
    tray::set_watching(on);
    let store = cx.global::<AppState>().store.clone();
    store.update(cx, |_, cx| cx.notify());
    if on {
        refresh(cx);
    }
}

pub fn open_page(tab: Option<&str>, cx: &mut App) {
    let url = match tab {
        Some(t) => format!("{}/#{}", data::BASE_URL, t),
        None => data::BASE_URL.to_string(),
    };
    cx.open_url(&url);
}

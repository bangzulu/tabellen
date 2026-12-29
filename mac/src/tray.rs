//! Ikonen i menyraden (NSStatusItem via tray-icon) med meny. Bara på macOS; på andra
//! plattformar är funktionerna tomma så att resten av appen går att bygga och testa där.

#[cfg(target_os = "macos")]
pub use imp::*;

#[cfg(not(target_os = "macos"))]
mod stub {
    use crate::data::Status;
    use gpui::App;
    /// Utan menyrad: öppna rutan direkt (för utveckling på Linux).
    pub fn install(cx: &mut App) {
        crate::ui::toggle(None, cx);
    }
    pub fn show(_status: Option<&Status>, _error: bool) {}
    pub fn set_watching(_on: bool) {}
}
#[cfg(not(target_os = "macos"))]
pub use stub::*;

#[cfg(target_os = "macos")]
mod imp {
    use std::cell::RefCell;
    use std::sync::Arc;

    use futures::StreamExt;
    use gpui::App;
    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };

    use crate::data::Status;
    use crate::icon;
    use crate::ui::Anchor;

    const ORANGE: [u8; 3] = [242, 140, 0];
    const SIZE: u32 = 36; // 18 punkter på Retina

    struct Tray {
        icon: TrayIcon,
        watch: CheckMenuItem,
        ids: Ids,
    }

    #[derive(Clone)]
    struct Ids {
        open: MenuId,
        refresh: MenuId,
        watch: MenuId,
        quit: MenuId,
    }

    thread_local! {
        static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
    }

    enum Event {
        Click(Anchor),
        Menu(MenuId),
    }

    fn outline() -> Icon {
        Icon::from_rgba_with_scale(icon::triangle(SIZE, [0, 0, 0], Some(3.2)), SIZE, SIZE, 2.0)
            .expect("ikon")
    }

    fn filled() -> Icon {
        Icon::from_rgba_with_scale(icon::triangle(SIZE, ORANGE, None), SIZE, SIZE, 2.0)
            .expect("ikon")
    }

    pub fn install(cx: &mut App) {
        let menu = Menu::new();
        let open = MenuItem::new("Öppna Läget i kollektivtrafiken", true, None);
        let refresh = MenuItem::new("Uppdatera nu", true, None);
        let watch = CheckMenuItem::new("Bevaka och visa notiser", true, true, None);
        let quit = MenuItem::new("Avsluta Läget", true, None);
        let _ = menu.append_items(&[
            &open,
            &refresh,
            &PredefinedMenuItem::separator(),
            &watch,
            &PredefinedMenuItem::separator(),
            &quit,
        ]);
        let ids = Ids {
            open: open.id().clone(),
            refresh: refresh.id().clone(),
            watch: watch.id().clone(),
            quit: quit.id().clone(),
        };
        let tray = match TrayIconBuilder::new()
            .with_icon(outline())
            .with_icon_as_template(true)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip("Läget i kollektivtrafiken")
            .build()
        {
            Ok(t) => t,
            Err(err) => {
                eprintln!("Kunde inte skapa ikonen i menyraden: {err}");
                crate::ui::toggle(None, cx);
                return;
            }
        };
        TRAY.with(|t| {
            *t.borrow_mut() = Some(Tray {
                icon: tray,
                watch,
                ids,
            })
        });

        // Händelserna kommer från AppKit; skicka dem vidare till GPUI:s huvudtråd.
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<Event>();
        let tx_menu = tx.clone();
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            if let TrayIconEvent::Click {
                rect,
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                let _ = tx.unbounded_send(Event::Click(Anchor {
                    x: rect.position.x + rect.size.width as f64 / 2.0,
                    y: rect.position.y + rect.size.height as f64,
                }));
            }
        }));
        let handler: Arc<dyn Fn(MenuEvent) + Send + Sync + 'static> =
            Arc::new(move |e: MenuEvent| {
                let _ = tx_menu.unbounded_send(Event::Menu(e.id));
            });
        MenuEvent::set_event_handler(Some(handler));

        cx.spawn(async move |cx| {
            while let Some(ev) = rx.next().await {
                cx.update(|cx| handle(ev, cx));
            }
        })
        .detach();
    }

    fn handle(ev: Event, cx: &mut App) {
        match ev {
            Event::Click(anchor) => crate::ui::toggle(Some(anchor), cx),
            Event::Menu(id) => {
                let Some(ids) = TRAY.with(|t| t.borrow().as_ref().map(|t| t.ids.clone())) else {
                    return;
                };
                if id == ids.open {
                    crate::open_page(None, cx);
                } else if id == ids.refresh {
                    crate::refresh(cx);
                } else if id == ids.watch {
                    let on =
                        TRAY.with(|t| t.borrow().as_ref().is_some_and(|t| t.watch.is_checked()));
                    crate::set_watching(on, cx);
                } else if id == ids.quit {
                    cx.quit();
                }
            }
        }
    }

    /// Uppdatera ikonen: orange triangel med antal akuta störningar när något pågår,
    /// annars en kontur som följer menyradens färg.
    pub fn show(status: Option<&Status>, error: bool) {
        TRAY.with(|t| {
            let t = t.borrow();
            let Some(t) = t.as_ref() else { return };
            let issues = status.is_some_and(|s| s.has_issues());
            let n = status.map(|s| s.acute_count()).unwrap_or(0);
            if issues {
                let _ = t.icon.set_icon_with_as_template(Some(filled()), false);
            } else {
                let _ = t.icon.set_icon_with_as_template(Some(outline()), true);
            }
            t.icon
                .set_title(if n > 0 { Some(n.to_string()) } else { None });
            let tip = if error {
                "Läget i kollektivtrafiken – kunde inte hämta".to_string()
            } else if n > 0 {
                format!(
                    "Läget i kollektivtrafiken – {n} störning{}",
                    if n == 1 { "" } else { "ar" }
                )
            } else {
                "Läget i kollektivtrafiken".to_string()
            };
            let _ = t.icon.set_tooltip(Some(tip));
        });
    }

    pub fn set_watching(on: bool) {
        TRAY.with(|t| {
            if let Some(t) = t.borrow().as_ref() {
                t.watch.set_checked(on);
            }
        });
    }
}

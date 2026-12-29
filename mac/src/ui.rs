//! Rutan som visas under triangeln i menyraden. SL-stil, mörkt läge.

use std::time::Instant;

use gpui::{
    App, AppContext, Bounds, Context, Div, Entity, FontWeight, Hsla, IntoElement, ParentElement,
    Render, Rgba, SharedString, Stateful, Styled, Subscription, Window, WindowBackgroundAppearance,
    WindowBounds, WindowKind, WindowOptions, div, point, prelude::*, px, rgb, size,
};

use crate::data::{self, Mode, Status};
use crate::{AppState, Store};

// SL-stil, mörkt läge
const SURFACE: u32 = 0x20252c;
const BAND: u32 = 0x191d23;
const INK: u32 = 0xf1f2f3;
const MUTED: u32 = 0xb1b7be;
const RULE: u32 = 0x363c45;
const LINK: u32 = 0x92cff3;
const LATE: u32 = 0xf2b544;
const VERY_LATE: u32 = 0xff8a80;

const WIDTH: f32 = 380.0;

/// Var ikonen i menyraden sitter (fysiska pixlar, origo uppe till vänster).
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub x: f64,
    #[allow(dead_code)]
    pub y: f64,
}

fn tab_color(code: &str) -> u32 {
    match code {
        "PT" => 0xc8327a,
        "RB" => 0x7d4a9e,
        "TVB" => 0xc26a12,
        "SB" => 0x12858c,
        "LB" => 0x7a5b4e,
        "SpvC" => 0x66707a,
        "TB1" => 0x2c8a40,
        "TB2" => 0xcc2f27,
        "TB3" => 0x1f6fb2,
        "BAT" => 0x4a62b0,
        _ => 0x9fb4c8,
    }
}

fn status_color(status: &str) -> Rgba {
    match status {
        "major" => rgb(VERY_LATE),
        "minor" => rgb(LATE),
        _ => rgb(MUTED),
    }
}

/// Öppna eller stäng rutan.
pub fn toggle(anchor: Option<Anchor>, cx: &mut App) {
    let (popover, last_closed, scale, store) = {
        let st = cx.global::<AppState>();
        (st.popover, st.last_closed, st.scale, st.store.clone())
    };
    if let Some(handle) = popover {
        if handle
            .update(cx, |_, window, _| window.remove_window())
            .is_ok()
        {
            cx.global_mut::<AppState>().popover = None;
            return;
        }
    }
    // Klicket på ikonen stänger först rutan (den tappar fokus); öppna inte igen direkt.
    if last_closed.is_some_and(|t| t.elapsed().as_millis() < 400) {
        return;
    }

    let height = estimate_height(store.read(cx).status.as_ref());
    let (x, y) = match cx.primary_display() {
        Some(display) => {
            let vb = display.visible_bounds();
            let left = f32::from(vb.origin.x) + 8.0;
            let right = f32::from(vb.origin.x + vb.size.width) - WIDTH - 8.0;
            let want = anchor
                .map(|a| a.x as f32 / scale - WIDTH / 2.0)
                .unwrap_or(right);
            (
                want.clamp(left, right.max(left)),
                f32::from(vb.origin.y) + 4.0,
            )
        }
        None => (100.0, 40.0),
    };
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(x), px(y)),
            size: size(px(WIDTH), px(height)),
        })),
        titlebar: None,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        focus: true,
        show: true,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    if cx.global::<AppState>().opening {
        return;
    }
    cx.global_mut::<AppState>().opening = true;
    let task = cx.open_window(options, move |window, cx| {
        cx.new(|cx| Popover::new(store, window, cx))
    });
    cx.spawn(async move |cx| {
        let result = task.await;
        cx.update(|cx| {
            cx.global_mut::<AppState>().opening = false;
            match result {
                Ok(handle) => {
                    cx.global_mut::<AppState>().popover = Some(handle);
                    cx.activate(true);
                    crate::refresh(cx);
                }
                Err(err) => eprintln!("Kunde inte öppna rutan: {err}"),
            }
        });
    })
    .detach();
}

fn estimate_height(status: Option<&Status>) -> f32 {
    // Utan data ännu: plats för alla trafikslag, innehållet rullar om det inte räcker
    let Some(s) = status else { return 600.0 };
    let alerts: usize = s.overview.modes.iter().map(|m| m.alerts.len().min(2)).sum();
    let h = 64.0 + s.overview.modes.len() as f32 * 38.0 + alerts as f32 * 18.0 + 62.0 + 56.0;
    h.clamp(260.0, 720.0)
}

pub struct Popover {
    store: Entity<Store>,
    _subs: Vec<Subscription>,
}

impl Popover {
    fn new(store: Entity<Store>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.global_mut::<AppState>().scale = window.scale_factor();
        let subs = vec![
            cx.observe(&store, |_, _, cx| cx.notify()),
            // Stäng när man klickar någon annanstans
            cx.observe_window_activation(window, |_, window, cx| {
                if !window.is_window_active() {
                    let st = cx.global_mut::<AppState>();
                    st.popover = None;
                    st.last_closed = Some(Instant::now());
                    window.remove_window();
                }
            }),
        ];
        Self { store, _subs: subs }
    }
}

fn mark(status: &str, label: &'static str) -> Div {
    let color = status_color(status);
    let square = div().size(px(8.)).flex_none();
    let square = if status == "normal" {
        square.border_1().border_color(color)
    } else {
        square.bg(color)
    };
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .flex_none()
        .text_size(px(11.5))
        .font_weight(if status == "major" {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(if status == "normal" {
            rgb(MUTED)
        } else if status == "major" {
            rgb(VERY_LATE)
        } else {
            rgb(INK)
        })
        .child(square)
        .child(label)
}

fn link(id: &'static str, label: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(8.))
        .py(px(5.))
        .rounded(px(4.))
        .text_size(px(12.))
        .text_color(rgb(LINK))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(BAND)))
        .child(label.into())
}

fn mode_row(m: &Mode) -> Stateful<Div> {
    let code = m.code.clone();
    div()
        .id(SharedString::from(format!("mode-{}", m.code)))
        .flex()
        .flex_col()
        .gap(px(2.))
        .px(px(14.))
        .py(px(7.))
        .border_b_1()
        .border_color(rgb(RULE))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(BAND)))
        .on_click(move |_, _, cx| crate::open_page(Some(&code), cx))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .w(px(3.))
                        .h(px(14.))
                        .flex_none()
                        .bg(rgb(tab_color(&m.code))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(m.name.clone()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(11.5))
                        .text_color(rgb(MUTED))
                        .child(format!("{} ({})", m.count, m.planned)),
                )
                .child(mark(&m.status, data::rail_label(&m.status))),
        )
        .children(m.alerts.iter().take(2).map(|a| {
            let lines = if a.lines.is_empty() {
                String::new()
            } else {
                format!("{} · ", a.lines.join(", "))
            };
            div()
                .pl(px(11.))
                .text_size(px(11.5))
                .text_color(rgb(MUTED))
                .truncate()
                .child(format!("{lines}{}", a.title))
        }))
}

impl Render for Popover {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let store = self.store.read(cx);
        let status = store.status.clone();
        let error = store.error.clone();
        let loading = store.loading;
        let watching = cx.global::<AppState>().watching;

        let updated = status
            .as_ref()
            .and_then(|s| chrono::DateTime::from_timestamp(s.generated_at, 0))
            .map(|t| t.with_timezone(&chrono::Local).format("%H:%M").to_string());
        let stale = status
            .as_ref()
            .is_some_and(|s| chrono::Utc::now().timestamp() - s.generated_at > 300);

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(14.))
            .py(px(10.))
            .bg(rgb(0x0d405e))
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Läget i kollektivtrafiken"),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(if stale { rgb(VERY_LATE) } else { rgb(0xd6e6f0) })
                    .child(match (&updated, loading) {
                        (_, true) if status.is_none() => "hämtar…".to_string(),
                        (Some(t), true) => format!("{t} · uppdaterar"),
                        (Some(t), false) if stale => format!("{t} · inaktuell"),
                        (Some(t), false) => format!("uppdaterad {t}"),
                        (None, _) => String::new(),
                    }),
            );

        let body = div()
            .id("body")
            .flex()
            .flex_col()
            .flex_1()
            .overflow_y_scroll();
        let body = match &status {
            None => body.child(
                div()
                    .p(px(14.))
                    .text_size(px(12.5))
                    .text_color(rgb(MUTED))
                    .child(error.clone().unwrap_or_else(|| {
                        "Hämtar läget… Första gången kan det ta en halv minut om servern sover."
                            .into()
                    })),
            ),
            Some(s) => {
                let rows: Vec<Stateful<Div>> =
                    s.modes_in_order().into_iter().map(mode_row).collect();
                let bus = s.overview.bus.as_ref().map(|b| {
                    let areas: Vec<String> = b
                        .areas
                        .iter()
                        .filter(|a| a.status != "normal")
                        .take(4)
                        .map(|a| a.name.clone())
                        .collect();
                    div()
                        .id("mode-BUS")
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .px(px(14.))
                        .py(px(7.))
                        .cursor_pointer()
                        .hover(|st| st.bg(rgb(BAND)))
                        .on_click(|_, _, cx| crate::open_page(Some("BUS"), cx))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .w(px(3.))
                                        .h(px(14.))
                                        .flex_none()
                                        .bg(rgb(tab_color("BUS"))),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("Buss"),
                                )
                                .child(
                                    div()
                                        .flex_none()
                                        .text_size(px(11.5))
                                        .text_color(rgb(MUTED))
                                        .child(format!(
                                            "{} % minst 5 min sena",
                                            (b.share5 * 100.0).round()
                                        )),
                                )
                                .child(mark(&b.status, data::bus_label(&b.status))),
                        )
                        .when(!areas.is_empty(), |d| {
                            d.child(
                                div()
                                    .pl(px(11.))
                                    .text_size(px(11.5))
                                    .text_color(rgb(MUTED))
                                    .truncate()
                                    .child(format!("Förseningar i {}", areas.join(", "))),
                            )
                        })
                });
                body.children(rows)
                    .children(bus)
                    .when_some(error.clone(), |d, e| {
                        d.child(
                            div()
                                .px(px(14.))
                                .py(px(6.))
                                .text_size(px(11.5))
                                .text_color(rgb(VERY_LATE))
                                .child(e),
                        )
                    })
            }
        };

        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(6.))
            .py(px(6.))
            .border_t_1()
            .border_color(rgb(RULE))
            .child(link("open", "Öppna sidan").on_click(|_, _, cx| crate::open_page(None, cx)))
            .child(
                link(
                    "watch",
                    if watching {
                        "Bevakning: på"
                    } else {
                        "Bevakning: av"
                    },
                )
                .on_click(move |_, _, cx| crate::set_watching(!watching, cx)),
            );

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(SURFACE))
            .text_color(rgb(INK))
            .border_1()
            .border_color(Hsla::from(rgb(RULE)))
            .rounded(px(8.))
            .overflow_hidden()
            .child(header)
            .child(body)
            .child(footer)
    }
}

pub mod account_modal;
pub mod game_area;
pub mod history;
pub mod mini_board;
pub mod modals;
pub mod nickname_form;
pub mod online_modal;
pub mod sidebar;

use leptos::prelude::*;

/// Opened by adding ?debug to the address: shows which build loaded and what the device reports,
/// to troubleshoot layouts on phones we can't inspect directly.
#[component]
pub fn DebugInfo(mobile: bool) -> impl IntoView {
    let w = window();
    let num = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    let screen = w.screen().ok();
    let rows = vec![
        ("Build", option_env!("BUUL_BUILD_TIME").unwrap_or("dev").to_string()),
        ("Layout", if mobile { "phone" } else { "desktop" }.to_string()),
        ("Window", format!("{} × {}", num(w.inner_width()), num(w.inner_height()))),
        (
            "Screen",
            screen.map(|s| format!("{} × {}", s.width().unwrap_or(0), s.height().unwrap_or(0))).unwrap_or_default(),
        ),
        ("Pixel ratio", w.device_pixel_ratio().to_string()),
        ("Touch", crate::bridge::is_touch().to_string()),
        ("Browser", w.navigator().user_agent().unwrap_or_default()),
    ];
    view! {
        <div class="debug-info">
            {rows.into_iter().map(|(label, value)| view! { <div><strong>{label}":"</strong>" "{value}</div> }).collect_view()}
        </div>
    }
}

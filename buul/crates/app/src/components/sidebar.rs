//! The menu on the left (a drawer on phones) and the phone layout's top bar.

use crate::i18n::use_i18n;
use crate::{ModalKind, Opponent};
use buul_core::game::Mode;
use leptos::prelude::*;

/// Switches between light and dark; the label names the mode it switches to.
#[component]
pub fn ThemeButton(theme: Signal<String>, on_toggle: Callback<()>, #[prop(optional)] compact: bool) -> impl IntoView {
    let t = use_i18n();
    let dark = move || theme.get() == "dark";
    let label = move || t.t(if dark() { "nav.lightMode" } else { "nav.darkMode" });
    let icon = move || if dark() { "☀" } else { "☾" };
    if compact {
        view! {
            <button class="menu-button" on:click=move |_| on_toggle.run(()) aria-label=label title=label>
                <span aria-hidden="true">{icon}</span>
            </button>
        }
        .into_any()
    } else {
        view! {
            <button class="pill-button" on:click=move |_| on_toggle.run(())>
                <span aria-hidden="true">{icon}</span>
                {label}
            </button>
        }
        .into_any()
    }
}

#[component]
pub fn LeftSidebar(
    opponent: Signal<Opponent>,
    mode: Signal<Mode>,
    /// Picking a mode under "Play online" creates an online game; under "Play with bots", a bot game.
    on_start: Callback<(Opponent, Mode)>,
    on_join: Callback<()>,
    on_open: Callback<ModalKind>,
    theme: Signal<String>,
    on_toggle_theme: Callback<()>,
) -> impl IntoView {
    let t = use_i18n();
    let expanded = RwSignal::new(Some(Opponent::Bot));
    let section = move |id: Opponent, label: &'static str| {
        let open = move || expanded.get() == Some(id);
        view! {
            <div class="dropdown">
                <button class="pill-button dropdown-toggle" aria-expanded=move || open().to_string()
                    on:click=move |_| expanded.set(if open() { None } else { Some(id) })>
                    <span class=move || if open() { "caret caret-open" } else { "caret" } aria-hidden="true"></span>
                    {move || t.t(label)}
                </button>
                <Show when=open>
                    {Mode::ALL.into_iter().map(|m| view! {
                        <button
                            class=move || if opponent.get() == id && mode.get() == m { "mode-card mode-card-active" } else { "mode-card" }
                            on:click=move |_| on_start.run((id, m))
                        >
                            <span class="mode-name">{m.name()}</span>
                            <span class="mode-blurb">{move || t.t(&format!("modeBlurbs.{}", m.id()))}</span>
                        </button>
                    }).collect_view()}
                    {(id == Opponent::Online).then(|| view! {
                        <button class="mode-card join-card" on:click=move |_| on_join.run(())>
                            <span class="mode-name">{move || t.t("nav.joinGame")}</span>
                        </button>
                    })}
                </Show>
            </div>
        }
    };
    let open_button = move |kind: ModalKind, label: &'static str| view! {
        <button class="pill-button" on:click=move |_| on_open.run(kind)>{move || t.t(label)}</button>
    };

    view! {
        <aside class="sidebar sidebar-left">
            <header class="brand">
                <h1>"Buul"</h1>
                <p>{move || t.t("subtitle")}</p>
                <a class="main-site-link" href=move || t.t("mainSite.href")>
                    <span aria-hidden="true">"← "</span>
                    {move || t.t("mainSite.label")}
                </a>
            </header>
            <hr class="rule" />
            <nav class="menu">
                {section(Opponent::Online, "nav.playOnline")}
                {section(Opponent::Bot, "nav.playBots")}
                {open_button(ModalKind::Learn, "nav.learn")}
            </nav>
            <div class="menu menu-bottom">
                <ThemeButton theme=theme on_toggle=on_toggle_theme />
                {open_button(ModalKind::Settings, "nav.settings")}
                {open_button(ModalKind::Account, "nav.account")}
                {open_button(ModalKind::About, "nav.aboutUs")}
            </div>
        </aside>
    }
}

/// The phone layout's top bar: the game's name, the dark mode switch and a button that opens the
/// menu drawer.
#[component]
pub fn MobileBar(on_menu: Callback<()>, theme: Signal<String>, on_toggle_theme: Callback<()>) -> impl IntoView {
    let t = use_i18n();
    view! {
        <header class="mobile-bar">
            <div class="mobile-brand">
                <span class="mobile-title">"Buul"</span>
                <span class="mobile-subtitle">{move || t.t("subtitle")}</span>
            </div>
            <div class="mobile-actions">
                <ThemeButton theme=theme on_toggle=on_toggle_theme compact=true />
                <button class="menu-button" on:click=move |_| on_menu.run(()) aria-label=move || t.t("menu")>
                    <span aria-hidden="true">"☰"</span>
                </button>
            </div>
        </header>
    }
}

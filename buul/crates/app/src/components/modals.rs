//! The popups: Learn, Settings, About us and the privacy policy, and the frame they share.
//! (Account and online play have their own files.) Escape closes any popup (see lib.rs).

use super::mini_board::{Arrow, DiagramMove as M, DiagramPiece as P, MiniBoard, PieceState as S};
use crate::i18n::{use_i18n, Lang};
use buul_core::bots::BOTS;
use buul_core::colors::PIECE_COLORS;
use buul_core::game::Player::{A, B};
use leptos::prelude::*;

#[component]
pub fn Modal(
    title: Signal<String>,
    on_close: Callback<()>,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let t = use_i18n();
    view! {
        <div class="modal-backdrop" on:click=move |_| on_close.run(())>
            <div
                class=if class.is_empty() { "modal".to_string() } else { format!("modal {class}") }
                role="dialog" aria-modal="true" aria-labelledby="modal-title"
                on:click=|e| e.stop_propagation()
            >
                <h2 id="modal-title">{move || title.get()}</h2>
                {children()}
                <button class="pill-button modal-close" on:click=move |_| on_close.run(())>{move || t.t("close")}</button>
            </div>
        </div>
    }
}

#[component]
fn Figure(caption: &'static str, children: Children) -> impl IntoView {
    let t = use_i18n();
    view! {
        <figure class="learn-figure">
            {children()}
            <figcaption>{move || t.t(caption)}</figcaption>
        </figure>
    }
}

fn dice_example(marked: usize, value: u32) -> impl IntoView {
    view! {
        <div class="dice-example">
            {(0..4).map(|i| view! { <span class=if i < marked { "die die-teal die-marked" } else { "die die-teal" }></span> }).collect_view()}
            <span class="dice-example-value">"= "{value}</span>
        </div>
    }
}

/// A heading and a paragraph from the Learn text; `html` for the entries that hold markup.
fn section(title: &'static str, body: &'static str) -> impl IntoView {
    let t = use_i18n();
    view! {
        <h3>{move || t.t(title)}</h3>
        <p inner_html=move || t.t(body)></p>
    }
}

fn basics_tab() -> AnyView {
    let start: Vec<P> = (0..5).flat_map(|row| [P(A, 0, row, S::Plain), P(B, 10, row, S::Plain)]).collect();
    view! {
        {section("learn.basics.boardTitle", "learn.basics.board")}
        <Figure caption="learn.basics.startCaption"><MiniBoard rows=5 pieces=start /></Figure>
        {section("learn.basics.rollTitle", "learn.basics.roll")}
        <div class="dice-examples">
            {dice_example(1, 1)}{dice_example(2, 2)}{dice_example(3, 3)}{dice_example(4, 4)}{dice_example(0, 5)}
        </div>
        {section("learn.basics.moveTitle", "learn.basics.move")}
        <Figure caption="learn.basics.blockedCaption">
            <MiniBoard pieces=vec![P(A, 2, 0, S::Plain), P(A, 4, 2, S::Plain)] moves=vec![M(0, 2, 4, Arrow::Blocked)] />
        </Figure>
        {section("learn.basics.captureTitle", "learn.basics.capture")}
        <Figure caption="learn.basics.captureCaption">
            <MiniBoard pieces=vec![P(A, 2, 0, S::Ghost), P(A, 4, 0, S::Highlight), P(B, 4, 2, S::Captured)] moves=vec![M(0, 2, 4, Arrow::Solid)] />
        </Figure>
    }
    .into_any()
}

fn race_tab() -> AnyView {
    let t = use_i18n();
    view! {
        <p inner_html=move || t.t("learn.race.goal")></p>
        {section("learn.race.exactTitle", "learn.race.exact")}
        <Figure caption="learn.race.exactCaption">
            <MiniBoard pieces=vec![P(A, 8, 1, S::Ghost), P(A, 10, 1, S::Crowned)] moves=vec![M(1, 8, 10, Arrow::Solid)] />
        </Figure>
        {section("learn.race.overTitle", "learn.race.over")}
        <Figure caption="learn.race.overCaption">
            <MiniBoard pieces=vec![P(A, 8, 1, S::Ghost), P(A, 0, 1, S::Highlight)] moves=vec![M(1, 8, 11, Arrow::Dashed)] />
        </Figure>
        {section("learn.race.capturesTitle", "learn.race.captures")}
        <Figure caption="learn.race.capturesCaption">
            <MiniBoard
                pieces=vec![P(A, 2, 0, S::Ghost), P(A, 4, 0, S::Highlight), P(B, 4, 2, S::Ghost), P(B, 10, 2, S::Highlight)]
                moves=vec![M(0, 2, 4, Arrow::Solid), M(2, 4, 10, Arrow::Dashed)]
            />
        </Figure>
    }
    .into_any()
}

fn capture_tab() -> AnyView {
    let t = use_i18n();
    view! {
        <p inner_html=move || t.t("learn.capture.goal")></p>
        {section("learn.capture.outTitle", "learn.capture.out")}
        <Figure caption="learn.capture.outCaption">
            <MiniBoard pieces=vec![P(A, 2, 0, S::Ghost), P(A, 4, 0, S::Highlight), P(B, 4, 2, S::Captured)] moves=vec![M(0, 2, 4, Arrow::Solid)] />
        </Figure>
        {section("learn.capture.endTitle", "learn.capture.end")}
        <Figure caption="learn.capture.endCaption">
            <MiniBoard pieces=vec![P(A, 8, 1, S::Ghost), P(A, 0, 1, S::Highlight)] moves=vec![M(1, 8, 10, Arrow::Dashed)] />
        </Figure>
        {section("learn.capture.rescueTitle", "learn.capture.rescue")}
        {section("learn.capture.truceTitle", "learn.capture.truce")}
    }
    .into_any()
}

#[component]
pub fn LearnModal(on_close: Callback<()>) -> impl IntoView {
    let t = use_i18n();
    let tab = RwSignal::new("history");
    view! {
        <Modal title=Signal::derive(move || t.t("learn.title")) on_close=on_close class="modal-learn">
            <div class="tabs" role="tablist">
                {["history", "basics", "race", "capture"].into_iter().map(|id| view! {
                    <button role="tab" aria-selected=move || (tab.get() == id).to_string()
                        class=move || if tab.get() == id { "tab tab-active" } else { "tab" }
                        on:click=move |_| tab.set(id)>
                        {move || t.t(&format!("learn.tabs.{id}"))}
                    </button>
                }).collect_view()}
            </div>
            {move || match tab.get() {
                "basics" => view! { <div class="modal-body learn-body" role="tabpanel">{basics_tab()}</div> }.into_any(),
                "race" => view! { <div class="modal-body learn-body" role="tabpanel">{race_tab()}</div> }.into_any(),
                "capture" => view! { <div class="modal-body learn-body" role="tabpanel">{capture_tab()}</div> }.into_any(),
                _ => view! { <div class="modal-body learn-body" role="tabpanel" inner_html=move || t.t("learn.history")></div> }.into_any(),
            }}
        </Modal>
    }
}

#[component]
pub fn SettingsModal(
    bot_choice: Signal<String>,
    sound: RwSignal<String>,
    color: RwSignal<String>,
    on_bot_choice: Callback<String>,
    on_close: Callback<()>,
) -> impl IntoView {
    let t = use_i18n();
    let lang = t.lang;
    let segmented = move |options: Vec<(String, Signal<String>)>, current: Signal<String>, pick: Callback<String>, label: &'static str| {
        view! {
            <div class="segmented" role="radiogroup" aria-label=move || t.t(label)>
                {options.into_iter().map(|(id, text)| {
                    let on = { let id = id.clone(); move || current.get() == id };
                    let on2 = on.clone();
                    view! {
                        <button role="radio" aria-checked=move || on().to_string()
                            class=move || if on2() { "tab tab-active" } else { "tab" }
                            on:click=move |_| pick.run(id.clone())>
                            {move || text.get()}
                        </button>
                    }
                }).collect_view()}
            </div>
        }
    };
    let langs = Lang::ALL.iter().map(|l| (l.id().to_string(), Signal::derive(move || l.label().to_string()))).collect();
    let lang_id = Signal::derive(move || lang.get().id().to_string());
    let pick_lang = Callback::new(move |id: String| lang.set(Lang::from_id(&id).unwrap_or(Lang::En)));
    let sounds = vec![
        ("on".to_string(), Signal::derive(move || t.t("settingsPanel.soundOn"))),
        ("off".to_string(), Signal::derive(move || t.t("settingsPanel.soundOff"))),
    ];
    let bot_card = move |id: &'static str, name: Signal<String>, personality: Option<&'static str>, hint: Signal<String>| {
        let on = move || bot_choice.get() == id;
        view! {
            <button role="radio" aria-checked=move || on().to_string()
                class=move || if on() { "bot-card bot-card-active" } else { "bot-card" }
                on:click=move |_| on_bot_choice.run(id.to_string())>
                <span class="bot-card-name">{move || name.get()}</span>
                {personality.map(|p| view! {
                    <span class=format!("bot-tag bot-tag-{p}")>{move || t.t(&format!("personality.{p}"))}</span>
                })}
                <span class="bot-card-hint">{move || hint.get()}</span>
            </button>
        }
    };

    view! {
        <Modal title=Signal::derive(move || t.t("settingsPanel.title")) on_close=on_close class="modal-settings">
            <section class="settings-section">
                <h3>{move || t.t("settingsPanel.language")}</h3>
                {segmented(langs, lang_id, pick_lang, "settingsPanel.language")}
            </section>
            <section class="settings-section">
                <h3>{move || t.t("settingsPanel.sound")}</h3>
                {segmented(sounds, sound.into(), Callback::new(move |s| sound.set(s)), "settingsPanel.sound")}
            </section>
            <section class="settings-section">
                <h3>{move || format!("{}: {}", t.t("settingsPanel.color"), t.t(&format!("settingsPanel.colors.{}", color.get())))}</h3>
                <p class="settings-hint">{move || t.t("settingsPanel.colorHint")}</p>
                <div class="color-grid" role="radiogroup" aria-label=move || t.t("settingsPanel.color")>
                    {PIECE_COLORS.into_iter().map(|c| {
                        let name = move || t.t(&format!("settingsPanel.colors.{}", c.id));
                        view! {
                            <button role="radio" aria-checked=move || (color.get() == c.id).to_string()
                                aria-label=name title=name
                                class=move || if color.get() == c.id { "color-option color-option-active" } else { "color-option" }
                                style=format!("background: {}", c.hex)
                                on:click=move |_| color.set(c.id.to_string())
                            ></button>
                        }
                    }).collect_view()}
                </div>
            </section>
            <section class="settings-section">
                <h3>{move || t.t("settingsPanel.opponent")}</h3>
                <p class="settings-hint">{move || t.t("settingsPanel.opponentHint")}</p>
                <div class="bot-grid" role="radiogroup" aria-label=move || t.t("settingsPanel.opponent")>
                    {bot_card("random", Signal::derive(move || t.t("settingsPanel.random")), None,
                        Signal::derive(move || t.t("settingsPanel.randomHint")))}
                    {BOTS.into_iter().map(|b| {
                        let p = b.personality.id();
                        bot_card(b.id, Signal::derive(move || b.name.to_string()), Some(p),
                            Signal::derive(move || t.t(&format!("personalityHint.{p}"))))
                    }).collect_view()}
                </div>
            </section>
        </Modal>
    }
}

#[component]
pub fn InfoModal(on_close: Callback<()>, on_open_privacy: Callback<()>) -> impl IntoView {
    let t = use_i18n();
    let link = |label: &'static str, href: &'static str, text: &'static str| view! {
        <li><span>{label}</span><a href=href target="_blank" rel="noopener noreferrer">{text}</a></li>
    };
    view! {
        <Modal title=Signal::derive(move || t.t("about.title")) on_close=on_close>
            <div class="modal-body">
                <img class="about-logo" src="assets/mati-mati-logo.png" alt="Mati Mati" />
                <p inner_html=move || t.t("about.intro")></p>
                <p>{move || t.t("about.buul")}</p>
                <p>{move || t.t("about.contact")}</p>
                <ul class="about-links">
                    <li>
                        <span>{move || t.t("about.email")}</span>
                        <a href="mailto:matimati.info@gmail.com">"matimati.info@gmail.com"</a>
                    </li>
                    {link("Instagram", "https://www.instagram.com/matidemati", "@matidemati")}
                    {link("Reddit", "https://www.reddit.com/r/mati_mati", "r/mati_mati")}
                </ul>
                <button class="link-button" on:click=move |_| on_open_privacy.run(())>{move || t.t("about.privacy")}</button>
            </div>
        </Modal>
    }
}

#[component]
pub fn PrivacyModal(on_close: Callback<()>) -> impl IntoView {
    let t = use_i18n();
    view! {
        <Modal title=Signal::derive(move || t.t("privacy.title")) on_close=on_close class="modal-learn">
            <div class="modal-body learn-body" inner_html=move || t.t("privacy.body")></div>
        </Modal>
    }
}

//! The right-hand column: the game's id (or online code), the invite and leave buttons online,
//! and the list of moves.

use crate::i18n::use_i18n;
use crate::online::invite_link;
use buul_core::game::Move;
use leptos::prelude::*;
use leptos::task::spawn_local;

#[component]
pub fn MoveHistory(
    game_id: Signal<String>,
    moves: Signal<Vec<Move>>,
    /// In an online game: its code, for the invite link, and a way to leave it.
    online_code: Signal<Option<String>>,
    on_leave: Callback<()>,
) -> impl IntoView {
    let t = use_i18n();
    let list = NodeRef::<leptos::html::Ol>::new();
    let copied = RwSignal::new(false);
    let count = Memo::new(move |_| moves.with(Vec::len));
    Effect::new(move |_| {
        count.track();
        if let Some(el) = list.get() {
            let opts = web_sys::ScrollToOptions::new();
            opts.set_top(el.scroll_height() as f64);
            opts.set_behavior(web_sys::ScrollBehavior::Smooth);
            el.scroll_to_with_scroll_to_options(&opts);
        }
    });
    Effect::new(move |_| {
        online_code.track();
        copied.set(false);
    });
    let copy_invite = move |_| {
        let Some(code) = online_code.get_untracked() else { return };
        spawn_local(async move {
            if crate::bridge::copy_text(&invite_link(&code)).await {
                copied.set(true);
            }
        });
    };

    view! {
        <aside class="sidebar sidebar-right">
            <h2 class="game-id">{move || t.t("gameId")}": "{move || game_id.get()}</h2>
            <Show when=move || online_code.with(Option::is_some)>
                <div class="online-actions">
                    <button class="pill-button online-action" on:click=copy_invite>
                        {move || t.t(if copied.get() { "online.copied" } else { "online.copyLink" })}
                    </button>
                    <button class="pill-button online-action online-leave" on:click=move |_| on_leave.run(())>
                        {move || t.t("online.leave")}
                    </button>
                </div>
            </Show>
            <div class="pill-button pill-static">{move || t.t("moves")}</div>
            <hr class="rule" />
            <ol class="history" node_ref=list>
                {move || {
                    let pass = t.t("pass");
                    let moves = moves.get();
                    if moves.is_empty() {
                        return view! { <li class="history-empty">{t.t("noMoves")}</li> }.into_any();
                    }
                    moves.into_iter().map(|m| view! {
                        <li class=format!("history-item bg-{}", m.player.css())>{m.label.replace("pass", &pass)}</li>
                    }).collect_view().into_any()
                }}
            </ol>
            <hr class="rule" />
        </aside>
    }
}

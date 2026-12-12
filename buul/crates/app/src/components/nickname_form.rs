//! A nickname box that explains what's wrong as the player types (too short, odd characters,
//! offensive words) and only lets valid nicknames through.

use crate::i18n::use_i18n;
use crate::store;
use buul_core::nickname::{nickname_problem, suggest_nickname, NICKNAME_MAX};
use leptos::prelude::*;

#[component]
pub fn NicknameForm(
    initial: Signal<String>,
    submit_label: Signal<String>,
    busy: Signal<bool>,
    /// Offer a dice button that suggests a nickname (used when creating one).
    #[prop(optional)]
    suggest: bool,
    on_submit: Callback<String>,
) -> impl IntoView {
    let t = use_i18n();
    let nickname = RwSignal::new(initial.get_untracked());
    let saved = RwSignal::new(false);
    Effect::new(move |_| nickname.set(initial.get()));

    let trimmed = move || nickname.with(|n| n.trim().to_string());
    let problem = move || nickname_problem(&trimmed());
    let unchanged = move || initial.with(|i| *i == trimmed());
    let show_problem = move || problem().filter(|_| !unchanged());

    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if problem().is_some() || busy.get_untracked() {
            return;
        }
        on_submit.run(trimmed());
        saved.set(true);
    };

    view! {
        <form class="account-field" on:submit=submit>
            <label class="account-label" for="nickname">{move || t.t("account.nickname")}</label>
            <span class="account-row">
                <input
                    id="nickname"
                    prop:value=move || nickname.get()
                    maxlength=NICKNAME_MAX.to_string()
                    autocomplete="off"
                    spellcheck="false"
                    aria-invalid=move || show_problem().is_some().to_string()
                    aria-describedby="nickname-hint"
                    on:input=move |e| {
                        nickname.set(event_target_value(&e));
                        saved.set(false);
                    }
                />
                {suggest.then(|| view! {
                    <button type="button" class="pill-button dice-button"
                        on:click=move |_| nickname.set(suggest_nickname(&mut store::random))
                        title=move || t.t("account.suggest") aria-label=move || t.t("account.suggest")>
                        "🎲"
                    </button>
                })}
                <button type="submit" class="pill-button account-save"
                    disabled=move || problem().is_some() || (unchanged() && !suggest) || busy.get()>
                    {move || if saved.get() && unchanged() && !suggest { t.t("account.saved") } else { submit_label.get() }}
                </button>
            </span>
            <span id="nickname-hint" class=move || if show_problem().is_some() { "nickname-problem" } else { "settings-hint" }>
                {move || match show_problem() {
                    Some(p) => t.t(&format!("account.nicknameProblems.{}", p.id())),
                    None => t.t("account.nicknameHint"),
                }}
            </span>
        </form>
    }
}

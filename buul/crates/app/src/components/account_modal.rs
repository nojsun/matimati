//! The Account popup: sign in with Google, choose a nickname, see statistics, sign out or delete
//! the account.

use super::modals::Modal;
use super::nickname_form::NicknameForm;
use crate::account::{Account, Status};
use crate::i18n::use_i18n;
use crate::store;
use buul_core::game::Mode;
use buul_core::nickname::suggest_nickname;
use leptos::prelude::*;

#[component]
pub fn AccountModal(on_close: Callback<()>, on_open_privacy: Callback<()>) -> impl IntoView {
    let t = use_i18n();
    let account = expect_context::<Account>();
    let confirming_delete = RwSignal::new(false);
    let suggestion = suggest_nickname(&mut store::random);
    let busy: Signal<bool> = account.busy.into();
    let title = Signal::derive(move || {
        t.t(if account.status.get() == Status::NeedsNickname { "account.createTitle" } else { "account.title" })
    });
    let tr = move |key: &'static str| move || t.t(key);

    let body = move || match account.status.get() {
        Status::Loading => view! { <p>{tr("account.loading")}</p> }.into_any(),
        // Guests (signed in anonymously to play online) can sign in with Google too.
        Status::SignedOut | Status::Guest => view! {
            <p>{tr("account.intro")}</p>
            <button class="google-button" on:click=move |_| account.sign_in() disabled=move || busy.get()>
                <span class="google-mark" aria-hidden="true">"G"</span>
                {tr("account.signIn")}
            </button>
            <p class="settings-hint">{tr("account.ageNote")}</p>
        }
        .into_any(),
        Status::NeedsNickname => {
            let suggestion = suggestion.clone();
            view! {
                <p>{tr("account.createIntro")}</p>
                <NicknameForm initial=Signal::derive(move || suggestion.clone()) submit_label=Signal::derive(tr("account.create"))
                    busy=busy suggest=true on_submit=Callback::new(move |n| account.create_profile(n)) />
                <button class="link-button" on:click=move |_| account.sign_out() disabled=move || busy.get()>{tr("account.signOut")}</button>
            }
            .into_any()
        }
        Status::SignedIn if account.profile.with(Option::is_some) => {
            let nickname = Signal::derive(move || account.profile.with(|p| p.as_ref().map(|p| p.nickname.clone()).unwrap_or_default()));
            view! {
                <NicknameForm initial=nickname submit_label=Signal::derive(tr("account.save")) busy=busy
                    on_submit=Callback::new(move |n| account.rename(n)) />
                <div>
                    <h3>{tr("account.stats")}</h3>
                    <table class="stats-table">
                        <thead><tr><th>{tr("account.mode")}</th><th>{tr("account.played")}</th><th>{tr("account.won")}</th></tr></thead>
                        <tbody>
                            {Mode::ALL.into_iter().map(|m| {
                                let stats = move || account.profile.with(|p| p.as_ref().map(|p| p.stats.get(m)).unwrap_or_default());
                                view! { <tr><td>{m.name()}</td><td>{move || stats().played}</td><td>{move || stats().won}</td></tr> }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
                {move || if confirming_delete.get() {
                    view! {
                        <div class="delete-confirm">
                            <p>{tr("account.deleteConfirm")}</p>
                            <div class="account-row">
                                <button class="pill-button danger-button" on:click=move |_| account.delete_account() disabled=move || busy.get()>
                                    {tr("account.deleteYes")}
                                </button>
                                <button class="pill-button" on:click=move |_| confirming_delete.set(false)>{tr("account.cancel")}</button>
                            </div>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="account-row">
                            <button class="pill-button" on:click=move |_| account.sign_out() disabled=move || busy.get()>{tr("account.signOut")}</button>
                            <button class="pill-button danger-outline" on:click=move |_| confirming_delete.set(true)>{tr("account.deleteAccount")}</button>
                        </div>
                    }.into_any()
                }}
            }
            .into_any()
        }
        Status::SignedIn => view! {
            <p>{tr("account.profileFailed")}</p>
            <div class="account-row">
                <button class="pill-button" on:click=move |_| account.reload_profile() disabled=move || busy.get()>{tr("account.retry")}</button>
                <button class="pill-button" on:click=move |_| account.sign_out() disabled=move || busy.get()>{tr("account.signOut")}</button>
            </div>
        }
        .into_any(),
    };

    view! {
        <Modal title=title on_close=on_close class="modal-account">
            <div class="modal-body account-body">
                {body}
                {move || account.error.get().map(|e| view! {
                    <p class="account-error">
                        {t.t(&format!("account.errors.{e}"))}
                        {account.error_code.get().map(|c| view! { <span class="account-error-code">"("{c}")"</span> })}
                    </p>
                })}
                <button class="link-button" on:click=move |_| on_open_privacy.run(())>{tr("account.privacyLink")}</button>
            </div>
        </Modal>
    }
}

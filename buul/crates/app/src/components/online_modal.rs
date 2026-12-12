//! The online popup: create a game and invite a friend, or join one with its code. Players
//! without an account play as guests (signed in anonymously) under a nickname.

use super::modals::Modal;
use super::nickname_form::NicknameForm;
use crate::account::{Account, Status};
use crate::i18n::use_i18n;
use crate::online::{format_code, invite_link, online_error, Online, OnlinePlayer};
use crate::{bridge, store};
use buul_core::game::{Mode, Player};
use buul_core::nickname::suggest_nickname;
use leptos::prelude::*;
use leptos::task::spawn_local;

#[derive(Clone, Debug, PartialEq)]
pub enum OnlineIntent {
    Create(Mode),
    /// With the code from an invite link, if any.
    Join(Option<String>),
}

/// Guests' last nickname is remembered in this browser, so they don't retype it every game.
const GUEST_NAME_KEY: &str = "buul.guestName";

#[component]
pub fn OnlineModal(
    intent: OnlineIntent,
    /// Your piece colour, shared with your friend.
    color: Signal<String>,
    on_close: Callback<()>,
    on_open_account: Callback<()>,
    on_cancel_game: Callback<()>,
) -> impl IntoView {
    let t = use_i18n();
    let account = expect_context::<Account>();
    let online = expect_context::<Online>();
    let code = RwSignal::new(match &intent {
        OnlineIntent::Join(Some(c)) => c.clone(),
        _ => String::new(),
    });
    let busy = RwSignal::new(false);
    let problem = RwSignal::new(None::<String>);
    let copied = RwSignal::new(false);
    let guest_name = store::get(GUEST_NAME_KEY).unwrap_or_else(|| suggest_nickname(&mut store::random));
    let tr = move |key: &'static str| move || t.t(key);

    let create_mode = match intent {
        OnlineIntent::Create(m) => Some(m),
        OnlineIntent::Join(_) => None,
    };
    // Your open invitation is shown again if you pick its mode; another mode starts a new game.
    let waiting = Memo::new(move |_| {
        let Some(mode) = create_mode else { return false };
        online.session.with(|s| s.as_ref().is_some_and(|s| s.side == Player::A))
            && online.game.with(|g| g.as_ref().is_some_and(|g| g.status == "waiting" && g.mode == mode))
    });
    let submit_key = if create_mode.is_some() { "online.create" } else { "online.join" };
    let submit_label = Signal::derive(move || t.t(if busy.get() { "online.connecting" } else { submit_key }));

    // Creates or joins the game as `nickname`, signing in as a guest first if needed.
    let go = Callback::new(move |nickname: String| {
        let digits: String = code.get_untracked().chars().filter(char::is_ascii_digit).collect();
        if create_mode.is_none() && digits.len() != 6 {
            problem.set(Some("bad-code".into()));
            return;
        }
        busy.set(true);
        problem.set(None);
        spawn_local(async move {
            let result: Result<Option<String>, bridge::JsError> = async {
                let uid = match account.uid.get_untracked() {
                    Some(uid) => uid,
                    None => bridge::sign_in_as_guest().await?,
                };
                if account.status.get_untracked() != Status::SignedIn {
                    store::set(GUEST_NAME_KEY, &nickname);
                }
                if online.session.get_untracked().is_some() {
                    online.leave().await;
                }
                let player = OnlinePlayer { uid, nickname, color: Some(color.get_untracked()) };
                match create_mode {
                    Some(mode) => online.create(mode, &player).await.map(|_| None),
                    None => online.join(&digits, &player).await,
                }
            }
            .await;
            match result {
                Ok(p) => problem.set(p),
                Err(e) => problem.set(Some(online_error(&e.0).into())),
            }
            busy.set(false);
        });
    });

    let link = move || online.session.with(|s| s.as_ref().map(|s| invite_link(&s.code)).unwrap_or_default());
    let copy_link = move |_| {
        let l = link();
        spawn_local(async move {
            if bridge::copy_text(&l).await {
                copied.set(true);
            }
        });
    };
    let share_link = move |_| {
        let (l, text) = (link(), t.t("online.shareText"));
        spawn_local(async move { bridge::share("Buul", &text, &l).await });
    };

    let waiting_view = move || {
        view! {
            <Modal title=Signal::derive(tr("online.waitingTitle")) on_close=on_close class="modal-account">
                <div class="modal-body account-body">
                    <p>{tr("online.share")}</p>
                    <div class="online-code" aria-label=tr("online.codeLabel")>
                        {move || online.session.with(|s| s.as_ref().map(|s| format_code(&s.code)))}
                    </div>
                    <input class="online-link" prop:value=link readonly aria-label=tr("online.inviteLabel")
                        on:focus=|e| {
                            use wasm_bindgen::JsCast;
                            if let Some(i) = e.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) { i.select(); }
                        } />
                    <div class="account-row">
                        <button class="pill-button victory-primary online-primary" on:click=copy_link>
                            {move || t.t(if copied.get() { "online.copied" } else { "online.copyLink" })}
                        </button>
                        {bridge::can_share().then(|| view! {
                            <button class="pill-button" on:click=share_link>{tr("online.shareButton")}</button>
                        })}
                    </div>
                    <p class="online-waiting">{tr("online.waiting")}</p>
                    <button class="link-button" on:click=move |_| on_cancel_game.run(())>{tr("online.cancel")}</button>
                </div>
            </Modal>
        }
    };

    let title = Signal::derive(move || match create_mode {
        Some(m) => t.f("online.createTitle", &[m.name()]),
        None => t.t("online.joinTitle"),
    });
    let guest_name = Signal::derive(move || guest_name.clone());
    let form_view = move || {
        view! {
            <Modal title=title on_close=on_close class="modal-account">
                <div class="modal-body account-body">
                    {create_mode.is_none().then(|| view! {
                        <label class="account-field">
                            <span class="account-label">{tr("online.codeLabel")}</span>
                            <input class="online-code-input" prop:value=move || code.get() inputmode="numeric" autocomplete="off"
                                placeholder="123-456" maxlength="7" on:input=move |e| code.set(event_target_value(&e)) />
                        </label>
                    })}
                    {move || match account.status.get() {
                        Status::Loading => view! { <p>{tr("account.loading")}</p> }.into_any(),
                        Status::NeedsNickname => view! {
                            <p>{tr("online.needsNickname")}</p>
                            <button class="pill-button" on:click=move |_| on_open_account.run(())>{tr("online.openAccount")}</button>
                        }.into_any(),
                        Status::SignedIn => match account.profile.get() {
                            Some(p) => {
                                let nick = p.nickname.clone();
                                view! {
                                    <form class="account-field" on:submit=move |e| { e.prevent_default(); go.run(nick.clone()); }>
                                        <p>{move || t.f("online.playingAs", &[&p.nickname])}</p>
                                        <button type="submit" class="pill-button victory-primary online-primary" disabled=move || busy.get()>
                                            {move || submit_label.get()}
                                        </button>
                                    </form>
                                }.into_any()
                            }
                            None => ().into_any(),
                        },
                        Status::SignedOut | Status::Guest => view! {
                            <p>{tr("online.guestIntro")}</p>
                            <NicknameForm initial=guest_name submit_label=submit_label busy=busy.into() suggest=true on_submit=go />
                            <button class="link-button" on:click=move |_| account.sign_in() disabled=move || account.busy.get()>
                                {tr("online.orSignIn")}
                            </button>
                        }.into_any(),
                    }}
                    {move || problem.get().map(|p| view! { <p class="account-error">{t.t(&format!("online.errors.{p}"))}</p> })}
                    <p class="settings-hint">{tr("online.trust")}</p>
                </div>
            </Modal>
        }
    };

    move || if waiting.get() { waiting_view().into_any() } else { form_view().into_any() }
}

//! The player's account: signed out, a guest (signed in anonymously to play online), or signed
//! in with Google and a nickname. Firebase loads in the background once the game is on screen.

use crate::bridge;
use buul_core::game::Mode;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Loading,
    SignedOut,
    Guest,
    /// Signed in for the first time: no profile until a nickname is chosen.
    NeedsNickname,
    SignedIn,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeStats {
    pub played: u32,
    pub won: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    #[serde(default)]
    pub race: ModeStats,
    #[serde(default)]
    pub capture: ModeStats,
}

impl Stats {
    pub fn get_mut(&mut self, mode: Mode) -> &mut ModeStats {
        match mode {
            Mode::Race => &mut self.race,
            Mode::Capture => &mut self.capture,
        }
    }
    pub fn get(&self, mode: Mode) -> ModeStats {
        match mode {
            Mode::Race => self.race,
            Mode::Capture => self.capture,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub nickname: String,
    #[serde(default)]
    pub stats: Stats,
}

#[derive(Deserialize)]
struct User {
    uid: String,
    guest: bool,
}

/// Firebase error codes worth explaining to the player; anything else shows a general message.
/// `None` for the ones to ignore (the player closed the sign-in window).
fn account_error(code: &str) -> Option<&'static str> {
    match code {
        "auth/popup-closed-by-user" | "auth/cancelled-popup-request" => None,
        "auth/unauthorized-domain" => Some("unauthorized-domain"),
        "auth/popup-blocked" => Some("popup-blocked"),
        "auth/network-request-failed" | "unavailable" => Some("network"),
        _ => Some("other"),
    }
}

#[derive(Clone, Copy)]
pub struct Account {
    pub status: RwSignal<Status>,
    pub uid: RwSignal<Option<String>>,
    pub profile: RwSignal<Option<Profile>>,
    pub error: RwSignal<Option<&'static str>>,
    /// The raw Firebase error code, shown in small print to help troubleshooting.
    pub error_code: RwSignal<Option<String>>,
    pub busy: RwSignal<bool>,
}

impl Account {
    pub fn new() -> Self {
        let account = Account {
            status: RwSignal::new(Status::Loading),
            uid: RwSignal::new(None),
            profile: RwSignal::new(None),
            error: RwSignal::new(None),
            error_code: RwSignal::new(None),
            busy: RwSignal::new(false),
        };
        let on_user = Closure::<dyn FnMut(JsValue)>::new(move |user: JsValue| {
            let user: Option<User> = user.as_string().and_then(|u| serde_json::from_str(&u).ok());
            account.uid.set(user.as_ref().map(|u| u.uid.clone()));
            match user {
                None => account.signed_out(Status::SignedOut),
                Some(u) if u.guest => account.signed_out(Status::Guest),
                Some(u) => spawn_local(async move {
                    match bridge::load_profile(&u.uid).await {
                        Ok(p) => account.show_profile(p),
                        Err(e) => {
                            account.fail(&e.0);
                            account.status.set(Status::SignedIn);
                        }
                    }
                }),
            }
        });
        // Followed for the whole visit, so the listener is never stopped.
        let _ = bridge::watch_user(&on_user.into_js_value());
        account
    }

    fn signed_out(&self, status: Status) {
        self.profile.set(None);
        self.status.set(status);
    }

    fn show_profile(&self, json: Option<String>) {
        let profile = json.and_then(|p| serde_json::from_str::<Profile>(&p).ok());
        self.status.set(if profile.is_some() { Status::SignedIn } else { Status::NeedsNickname });
        self.profile.set(profile);
    }

    fn fail(&self, code: &str) {
        self.error.set(account_error(code));
        self.error_code.set(Some(code.to_string()));
    }

    /// Runs an account action, showing it as busy and keeping any error for the Account popup.
    fn run<F>(self, action: F)
    where
        F: std::future::Future<Output = Result<(), bridge::JsError>> + 'static,
    {
        self.busy.set(true);
        self.error.set(None);
        self.error_code.set(None);
        spawn_local(async move {
            if let Err(e) = action.await {
                if account_error(&e.0).is_some() {
                    self.fail(&e.0);
                }
            }
            self.busy.set(false);
        });
    }

    fn uid_now(&self) -> String {
        self.uid.get_untracked().unwrap_or_default()
    }

    pub fn sign_in(self) {
        self.run(bridge::sign_in_with_google());
    }

    pub fn sign_out(self) {
        self.run(bridge::sign_out());
    }

    pub fn reload_profile(self) {
        let uid = self.uid_now();
        self.run(async move {
            let p = bridge::load_profile(&uid).await?;
            self.show_profile(p);
            Ok(())
        });
    }

    pub fn create_profile(self, nickname: String) {
        let uid = self.uid_now();
        self.run(async move {
            bridge::create_profile(&uid, &nickname).await?;
            self.profile.set(Some(Profile { nickname, stats: Stats::default() }));
            self.status.set(Status::SignedIn);
            Ok(())
        });
    }

    pub fn rename(self, nickname: String) {
        let uid = self.uid_now();
        self.run(async move {
            bridge::save_nickname(&uid, &nickname).await?;
            self.profile.update(|p| {
                if let Some(p) = p {
                    p.nickname = nickname;
                }
            });
            Ok(())
        });
    }

    pub fn delete_account(self) {
        self.run(bridge::delete_account());
    }

    /// Counts a finished game against a bot, for signed-in players.
    pub fn record_game(self, mode: Mode, won: bool) {
        let Some(uid) = self.uid.get_untracked() else { return };
        if self.profile.get_untracked().is_none() {
            return;
        }
        self.profile.update(|p| {
            if let Some(p) = p {
                let s = p.stats.get_mut(mode);
                s.played += 1;
                s.won += u32::from(won);
            }
        });
        spawn_local(async move {
            let _ = bridge::record_game(&uid, mode.id(), won).await;
        });
    }
}

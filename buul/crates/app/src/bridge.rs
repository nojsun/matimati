//! The JavaScript side (js/bridge.js): Firebase, the shared theme and a few browser features.

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen(module = "/js/bridge.js")]
extern "C" {
    #[wasm_bindgen(js_name = watchUser)]
    pub fn watch_user(callback: &JsValue) -> js_sys::Function;
    #[wasm_bindgen(js_name = signInWithGoogle)]
    fn sign_in_with_google_js() -> js_sys::Promise;
    #[wasm_bindgen(js_name = signInAsGuest)]
    fn sign_in_as_guest_js() -> js_sys::Promise;
    #[wasm_bindgen(js_name = signOutUser)]
    fn sign_out_js() -> js_sys::Promise;
    #[wasm_bindgen(js_name = loadProfile)]
    fn load_profile_js(uid: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = createProfile)]
    fn create_profile_js(uid: &str, nickname: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = saveNickname)]
    fn save_nickname_js(uid: &str, nickname: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = recordGame)]
    fn record_game_js(uid: &str, mode: &str, won: bool) -> js_sys::Promise;
    #[wasm_bindgen(js_name = deleteAccount)]
    fn delete_account_js() -> js_sys::Promise;

    #[wasm_bindgen(js_name = cleanUpGames)]
    fn clean_up_games_js(uid: &str, keep: Option<String>, drop_waiting: bool) -> js_sys::Promise;
    #[wasm_bindgen(js_name = createGame)]
    fn create_game_js(mode: &str, player: &str, state: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = joinGame)]
    fn join_game_js(code: &str, player: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = watchGame)]
    pub fn watch_game(code: &str, on_change: &JsValue, on_error: &JsValue) -> js_sys::Function;
    #[wasm_bindgen(js_name = saveState)]
    fn save_state_js(code: &str, state: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = leaveGame)]
    fn leave_game_js(code: &str, status: &str, side: &str) -> js_sys::Promise;

    #[wasm_bindgen(js_name = toggleTheme)]
    pub fn toggle_theme() -> String;
    #[wasm_bindgen(js_name = copyText)]
    fn copy_text_js(text: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = canShare)]
    pub fn can_share() -> bool;
    #[wasm_bindgen(js_name = share)]
    fn share_js(title: &str, text: &str, url: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = isTouch)]
    pub fn is_touch() -> bool;
}

/// A failed Firebase call: its error code ("auth/popup-blocked"), or the message when it has none.
#[derive(Clone, Debug)]
pub struct JsError(pub String);

impl From<JsValue> for JsError {
    fn from(e: JsValue) -> Self {
        let code = js_sys::Reflect::get(&e, &"code".into()).ok().and_then(|c| c.as_string());
        JsError(code.unwrap_or_else(|| format!("{e:?}")))
    }
}

async fn run(p: js_sys::Promise) -> Result<JsValue, JsError> {
    JsFuture::from(p).await.map_err(|e| {
        web_sys::console::error_2(&"Buul:".into(), &e);
        JsError::from(e)
    })
}

async fn string(p: js_sys::Promise) -> Result<Option<String>, JsError> {
    Ok(run(p).await?.as_string())
}

pub async fn sign_in_with_google() -> Result<(), JsError> {
    run(sign_in_with_google_js()).await.map(drop)
}
pub async fn sign_in_as_guest() -> Result<String, JsError> {
    Ok(string(sign_in_as_guest_js()).await?.unwrap_or_default())
}
pub async fn sign_out() -> Result<(), JsError> {
    run(sign_out_js()).await.map(drop)
}
pub async fn load_profile(uid: &str) -> Result<Option<String>, JsError> {
    string(load_profile_js(uid)).await
}
pub async fn create_profile(uid: &str, nickname: &str) -> Result<(), JsError> {
    run(create_profile_js(uid, nickname)).await.map(drop)
}
pub async fn save_nickname(uid: &str, nickname: &str) -> Result<(), JsError> {
    run(save_nickname_js(uid, nickname)).await.map(drop)
}
pub async fn record_game(uid: &str, mode: &str, won: bool) -> Result<(), JsError> {
    run(record_game_js(uid, mode, won)).await.map(drop)
}
pub async fn delete_account() -> Result<(), JsError> {
    run(delete_account_js()).await.map(drop)
}
pub async fn clean_up_games(uid: &str, keep: Option<String>, drop_waiting: bool) -> Result<(), JsError> {
    run(clean_up_games_js(uid, keep, drop_waiting)).await.map(drop)
}
pub async fn create_game(mode: &str, player: &str, state: &str) -> Result<String, JsError> {
    Ok(string(create_game_js(mode, player, state)).await?.unwrap_or_default())
}
pub async fn join_game(code: &str, player: &str) -> Result<String, JsError> {
    Ok(string(join_game_js(code, player)).await?.unwrap_or_default())
}
pub async fn save_state(code: &str, state: &str) -> Result<(), JsError> {
    run(save_state_js(code, state)).await.map(drop)
}
pub async fn leave_game(code: &str, status: &str, side: &str) -> Result<(), JsError> {
    run(leave_game_js(code, status, side)).await.map(drop)
}
pub async fn copy_text(text: &str) -> bool {
    JsFuture::from(copy_text_js(text)).await.is_ok()
}
pub async fn share(title: &str, text: &str, url: &str) {
    let _ = JsFuture::from(share_js(title, text, url)).await;
}

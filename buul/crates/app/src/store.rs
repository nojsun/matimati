//! Settings remembered in this browser. Without storage (private mode, blocked cookies) they
//! still apply for the visit.

pub fn get(key: &str) -> Option<String> {
    web_sys::window()?.local_storage().ok()??.get_item(key).ok()?
}

pub fn set(key: &str, value: &str) {
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item(key, value);
    }
}

pub fn remove(key: &str) {
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.remove_item(key);
    }
}

/// A stored value if it is one of `allowed`, else `fallback`.
pub fn setting(key: &str, fallback: &str, allowed: &[&str]) -> String {
    get(key).filter(|v| allowed.contains(&v.as_str())).unwrap_or_else(|| fallback.to_string())
}

pub fn random() -> f64 {
    js_sys::Math::random()
}

pub fn search_params() -> web_sys::UrlSearchParams {
    let search = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    web_sys::UrlSearchParams::new_with_str(&search).unwrap()
}

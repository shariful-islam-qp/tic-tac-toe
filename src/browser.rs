//! Browser features that not every device supports. Calling a missing one would
//! throw and abort the running Rust code, so each is checked for first.

use js_sys::Reflect;
use leptos::prelude::window;
use wasm_bindgen::prelude::*;

// Defined in index.html.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = canInstall)]
    pub fn can_install() -> bool;

    #[wasm_bindgen(js_name = showInstallPrompt)]
    pub fn show_install_prompt();
}

fn navigator_has(feature: &str) -> bool {
    Reflect::has(&window().navigator(), &feature.into()).unwrap_or(false)
}

/// Short vibration. Does nothing where unsupported, such as on iPhones.
pub fn vibrate(milliseconds: u32) {
    if navigator_has("vibrate") {
        window().navigator().vibrate_with_duration(milliseconds);
    }
}

/// Enables offline play. Skipped in debug builds, where caching would hide changes.
pub fn register_service_worker() {
    if !cfg!(debug_assertions) && navigator_has("serviceWorker") {
        let _ = window().navigator().service_worker().register("./sw.js");
    }
}

/// iOS has no install prompt, so the player needs instructions instead.
pub fn needs_ios_install_hint() -> bool {
    is_ios() && !is_installed()
}

fn is_ios() -> bool {
    let navigator = window().navigator();
    let user_agent = navigator.user_agent().unwrap_or_default();
    // iPads identify as Macs, but Macs have no touch screen.
    let is_ipad =
        navigator.platform().is_ok_and(|p| p == "MacIntel") && navigator.max_touch_points() > 1;
    is_ipad
        || ["iPhone", "iPad", "iPod"]
            .iter()
            .any(|device| user_agent.contains(device))
}

fn is_installed() -> bool {
    let standalone_display = window()
        .match_media("(display-mode: standalone)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches());
    let ios_standalone = Reflect::get(&window().navigator(), &"standalone".into())
        .is_ok_and(|value| value.is_truthy());
    standalone_display || ios_standalone
}

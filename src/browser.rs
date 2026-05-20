use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::UrlSearchParams;
use crate::js::window as get_window;

/// Copies text to the system clipboard.
pub async fn copy_to_clipboard(text: &str) -> Result<(), String> {
    let nav = get_window().navigator();
    let clipboard = nav.clipboard();
    JsFuture::from(clipboard.write_text(text))
        .await
        .map(|_| ())
        .map_err(|_| "Failed to copy to clipboard".to_string())
}

/// Reads text from the system clipboard.
pub async fn paste_from_clipboard() -> Result<String, String> {
    let nav = get_window().navigator();
    let clipboard = nav.clipboard();
    let promise = clipboard.read_text();
    let result = JsFuture::from(promise).await
        .map_err(|_| "Failed to read from clipboard".to_string())?;
    
    result.as_string().ok_or_else(|| "Clipboard content is not text".to_string())
}

/// Gets a query parameter from the current URL.
pub fn get_query_param(key: &str) -> Option<String> {
    let location = get_window().location();
    let search = location.search().ok()?;
    let params = UrlSearchParams::new_with_str(&search).ok()?;
    params.get(key)
}

/// Updates a query parameter in the current URL without reloading the page.
pub fn set_query_param(key: &str, value: &str) -> Result<(), String> {
    let window = get_window();
    let location = window.location();
    let search = location.search().unwrap_or_default();
    let mut params = UrlSearchParams::new_with_str(&search).map_err(|_| "Invalid search string")?;
    
    params.set(key, value);
    
    let new_url = format!("{}?{}", location.pathname().unwrap_or_default(), params.to_string());
    window.history()
        .map_err(|_| "History not available".to_string())?
        .push_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&new_url))
        .map_err(|_| "Failed to update history state".to_string())
}

/// Requests notification permission and shows a notification if granted.
pub async fn notify(title: &str, _options: &str) -> Result<(), String> {
    let permission_promise = web_sys::Notification::request_permission().map_err(|_| "Permission request failed")?;
    let permission = JsFuture::from(permission_promise).await
        .map_err(|_| "Permission request failed")?;

    if permission.as_string().unwrap_or_default() == "granted" {
        web_sys::Notification::new(title)
            .map_err(|_| "Notifications not supported")?;
        Ok(())
    } else {
        Err("Notification permission denied".to_string())
    }
}

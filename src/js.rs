use wasm_bindgen::prelude::*;
use web_sys::console;

/// Logs a value to the browser console.
/// This is a wrapper around `console.log` that works with any type that implements `Debug`.
pub fn log<T: std::fmt::Debug>(val: T) {
    console::log_1(&format!("{:?}", val).into());
}

/// Logs an error to the browser console.
pub fn error<T: std::fmt::Debug>(val: T) {
    console::error_1(&format!("{:?}", val).into());
}

/// Logs a warning to the browser console.
pub fn warn<T: std::fmt::Debug>(val: T) {
    console::warn_1(&format!("{:?}", val).into());
}

/// Returns the global `window` object.
/// Panics if not running in a browser environment.
pub fn window() -> web_sys::Window {
    web_sys::window().expect("should be running in a browser")
}

/// Returns the global `document` object.
/// Panics if not running in a browser environment.
pub fn document() -> web_sys::Document {
    window().document().expect("should have a document")
}

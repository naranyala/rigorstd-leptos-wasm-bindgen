use web_sys::{Element, HtmlElement};
use wasm_bindgen::JsCast;
use crate::js::document;

/// Sets focus on the given element.
pub fn set_focus(element: &Element) {
    if let Some(html_element) = element.dyn_ref::<HtmlElement>() {
        let _ = html_element.focus();
    }
}

/// Adds a CSS class to an element.
pub fn add_class(element: &Element, class: &str) {
    let class_list = element.class_list();
    let _ = class_list.add_1(class);
}

/// Removes a CSS class from an element.
pub fn remove_class(element: &Element, class: &str) {
    let class_list = element.class_list();
    let _ = class_list.remove_1(class);
}

/// Toggles a CSS class on an element.
pub fn toggle_class(element: &Element, class: &str) {
    let class_list = element.class_list();
    let _ = class_list.toggle(class);
}

/// Scrolls the element into view.
pub fn scroll_into_view(element: &Element) {
    let _ = element.scroll_into_view();
}

/// Gets an element by its ID.
pub fn get_element_by_id(id: &str) -> Option<Element> {
    document().get_element_by_id(id)
}

/// Gets an element by its CSS selector.
pub fn query_selector(selector: &str) -> Option<Element> {
    document().query_selector(selector).ok().flatten()
}

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{Event, EventTarget, Window};
use crate::js::window as get_window;

/// A handle to a registered event listener. 
/// When dropped, the listener is automatically removed from the target.
pub struct EventListener {
    target: EventTarget,
    event_name: String,
    closure: Closure<dyn FnMut(Event)>,
}

impl EventListener {
    pub fn new<F>(target: &EventTarget, event_name: &str, mut handler: F) -> Self 
    where 
        F: FnMut(Event) + 'static 
    {
        let closure = Closure::wrap(Box::new(move |e| handler(e)) as Box<dyn FnMut(Event)>);
        target.add_event_listener_with_callback(event_name, closure.as_ref().unchecked_ref())
            .expect("Failed to add event listener");
        
        Self {
            target: target.clone(),
            event_name: event_name.to_string(),
            closure,
        }
    }

    /// Registers a listener on the global window object.
    pub fn on_window(event_name: &str, handler: impl FnMut(Event) + 'static) -> Self {
        Self::new(&get_window(), event_name, handler)
    }
}

impl Drop for EventListener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback(
            &self.event_name, 
            self.closure.as_ref().unchecked_ref()
        );
    }
}

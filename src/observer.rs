use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit};

/// A wrapper for IntersectionObserver that simplifies integration with Rust callbacks.
pub struct IntersectionObserverHandle {
    observer: IntersectionObserver,
    _closure: Closure<dyn FnMut(Vec<IntersectionObserverEntry>, IntersectionObserver)>,
}

impl IntersectionObserverHandle {
    pub fn new<F>(options: Option<&IntersectionObserverInit>, mut callback: F) -> Result<Self, String>
    where 
        F: FnMut(Vec<IntersectionObserverEntry>) + 'static 
    {
        let closure = Closure::wrap(Box::new(move |entries: Vec<IntersectionObserverEntry>, _obs: IntersectionObserver| {
            callback(entries);
        }) as Box<dyn FnMut(Vec<IntersectionObserverEntry>, IntersectionObserver)>);

        let observer = IntersectionObserver::new_with_options(
            closure.as_ref().unchecked_ref(),
            options.unwrap_or(&IntersectionObserverInit::new())
        ).map_err(|_| "Failed to create IntersectionObserver")?;

        Ok(Self {
            observer,
            _closure: closure,
        })
    }

    pub fn observe(&self, target: &Element) {
        self.observer.observe(target);
    }

    pub fn unobserve(&self, target: &Element) {
        self.observer.unobserve(target);
    }

    pub fn disconnect(&self) {
        self.observer.disconnect();
    }
}

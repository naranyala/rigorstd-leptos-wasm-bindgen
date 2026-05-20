use std::time::Duration;
use gloo_timers::callback::Timeout;
use std::rc::Rc;
use std::cell::RefCell;

/// Simple debounce implementation.
/// It takes a delay and a function to execute.
/// It returns a function that, when called, resets the timer and executes the original function after the delay.
pub fn debounce<F>(delay: Duration, f: F) -> impl FnMut() 
where 
    F: Fn() + 'static 
{
    let f = Rc::new(f);
    let timer = Rc::new(RefCell::new(None::<Timeout>));

    move || {
        let f = Rc::clone(&f);
        let timer = Rc::clone(&timer);
        
        // Cancel existing timer
        if let Some(t) = timer.borrow_mut().take() {
            t.cancel();
        }

        let timeout = Timeout::new(delay.as_millis() as u32, move || {
            f();
        });
        
        *timer.borrow_mut() = Some(timeout);
    }
}

/// Truncates a string to a maximum length and adds an ellipsis if it was truncated.
pub fn truncate(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        let mut truncated = s.chars().take(max_len).collect::<String>();
        truncated.push_str("...");
        truncated
    } else {
        s.to_string()
    }
}

/// Capitalizes the first letter of a string.
pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}

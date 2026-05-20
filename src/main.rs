use leptos::*;
use rigorstd_leptos_wasm_bindgen::prelude::*;

#[component]
fn App() -> impl IntoView {
    let (count, set_count) = create_signal(0);
    let (name, set_name) = create_signal(String::new());

    // Use storage to persist name
    create_effect(move |_| {
        if let Some(saved_name) = local_storage().get::<String>("user_name") {
            set_name.set(saved_name);
        }
    });

    let update_name = move |ev| {
        let val = event_target_value(&ev);
        set_name.set(val.clone());
        let _ = local_storage().set("user_name", &val);
    };

    view! {
        <div>
            <h1>"Frontend Stdlib Demo"</h1>
            <div>
                <input type="text" 
                       on:input=update_name 
                       prop:value=name 
                       placeholder="Enter your name" />
            </div>
            <button on:click=move |_| {
                set_count.update(|n| *n += 1);
                log("Button clicked!");
            }>
                "Increment Count"
            </button>
            <p>"Count: " {count}</p>
            <button on:click=move |_| {
                log("Focusing input...");
                if let Some(el) = query_selector("input") {
                    set_focus(&el);
                }
            }>
                "Focus Input"
            </button>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> });
}

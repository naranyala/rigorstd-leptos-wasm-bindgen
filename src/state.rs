use leptos::*;
use crate::storage::local_storage;
use serde::{de::DeserializeOwned, Serialize};

/// Creates a signal that is synchronized with LocalStorage.
/// When the signal is updated, the value is saved to storage.
/// On initialization, it attempts to load the value from storage.
pub fn create_persistent_signal<T>(key: &'static str, default: T) -> (ReadSignal<T>, WriteSignal<T>)
where 
    T: Serialize + DeserializeOwned + Clone + 'static 
{
    let initial_value = local_storage().get::<T>(key).unwrap_or(default);
    
    let (get_sig, set_sig) = create_signal(initial_value);

    create_effect(move |_| {
        let value = get_sig.get();
        let _ = local_storage().set(key, &value);
    });

    (get_sig, set_sig)
}

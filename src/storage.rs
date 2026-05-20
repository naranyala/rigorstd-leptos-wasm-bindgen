use serde::{de::DeserializeOwned, Serialize};
use web_sys::{Storage, Window};
use crate::js::window;

pub enum StorageType {
    Local,
    Session,
}

pub struct StorageManager {
    storage: Storage,
}

impl StorageManager {
    pub fn new(storage_type: StorageType) -> Self {
        let win = window();
        let storage = match storage_type {
            StorageType::Local => win.local_storage().unwrap().expect("LocalStorage not available"),
            StorageType::Session => win.session_storage().unwrap().expect("SessionStorage not available"),
        };
        Self { storage }
    }

    /// Stores a value in the browser storage.
    pub fn set<T: Serialize>(&self, key: &str, value: &T) -> Result<(), String> {
        let serialized = serde_json::to_string(value).map_err(|e| e.to_string())?;
        self.storage
            .set_item(key, &serialized)
            .map_err(|_| "Failed to set item in storage".to_string())
    }

    /// Retrieves a value from the browser storage.
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let val = self.storage.get_item(key).ok().flatten();
        val.and_then(|s| serde_json::from_str(&s).ok())
    }

    /// Removes a value from the browser storage.
    pub fn remove(&self, key: &str) -> Result<(), String> {
        self.storage
            .remove_item(key)
            .map_err(|_| "Failed to remove item from storage".to_string())
    }

    /// Clears all values from the browser storage.
    pub fn clear(&self) -> Result<(), String> {
        self.storage
            .clear()
            .map_err(|_| "Failed to clear storage".to_string())
    }
}

/// Convenience functions for LocalStorage.
pub fn local_storage() -> StorageManager {
    StorageManager::new(StorageType::Local)
}

/// Convenience functions for SessionStorage.
pub fn session_storage() -> StorageManager {
    StorageManager::new(StorageType::Session)
}

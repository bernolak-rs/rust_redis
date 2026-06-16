use bytes::Bytes;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

// Shared database state:
// - Arc lets every connection task hold a reference to the same map.
// - RwLock lets many readers or one writer access the map safely.
#[derive(Clone, Default)]
pub(crate) struct Db {
    entries: Arc<RwLock<HashMap<String, Entry>>>,
}

#[derive(Clone)]
struct Entry {
    // Redis values are bytes, not Rust strings. This keeps binary data possible.
    value: Bytes,
    // None means the key lives forever. Some(Instant) means it expires later.
    expires_at: Option<Instant>,
}

impl Db {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) async fn set(&self, key: String, value: Bytes, expires_in: Option<Duration>) {
        let entry = Entry {
            value,
            // Store absolute expiry times so reads can cheaply check staleness.
            expires_at: expires_in.map(|duration| Instant::now() + duration),
        };

        self.entries.write().await.insert(key, entry);
    }

    pub(crate) async fn get(&self, key: &str) -> Option<Bytes> {
        // Use a write lock because GET may remove an expired key.
        let mut entries = self.entries.write().await;

        if is_expired(entries.get(key)) {
            entries.remove(key);
            return None;
        }

        entries.get(key).map(|entry| entry.value.clone())
    }

    pub(crate) async fn del(&self, keys: Vec<String>) -> u64 {
        let mut deleted = 0;
        let mut entries = self.entries.write().await;

        for key in keys {
            // Expired keys behave as though they do not exist.
            if is_expired(entries.get(&key)) {
                entries.remove(&key);
            } else if entries.remove(&key).is_some() {
                deleted += 1;
            }
        }

        deleted
    }

    pub(crate) async fn exists(&self, keys: Vec<String>) -> u64 {
        let mut found = 0;
        let mut entries = self.entries.write().await;

        for key in keys {
            // Lazily clean up expired keys when commands touch them.
            if is_expired(entries.get(&key)) {
                entries.remove(&key);
            } else if entries.contains_key(&key) {
                found += 1;
            }
        }

        found
    }
}

fn is_expired(entry: Option<&Entry>) -> bool {
    // Missing entries are not "expired"; they simply do not exist.
    entry
        .and_then(|entry| entry.expires_at)
        .is_some_and(|expires_at| Instant::now() >= expires_at)
}

//! idle tracking. how long each app has been away from the focus.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(Clone, Copy)]
struct Seen {
    last_focused: Instant,
}

static SEEN: OnceLock<Mutex<HashMap<String, Seen>>> = OnceLock::new();

fn map() -> &'static Mutex<HashMap<String, Seen>> {
    SEEN.get_or_init(|| Mutex::new(HashMap::new()))
}

/// record that an app is running now, and whether it holds the focus.
pub fn note(name: &str, focused: bool) {
    let key = name.to_lowercase();
    let Ok(mut guard) = map().lock() else { return };
    let now = Instant::now();
    match guard.get_mut(&key) {
        Some(seen) => {
            if focused {
                seen.last_focused = now;
            }
        }
        None => {
            guard.insert(key, Seen { last_focused: now });
        }
    }
}

/// seconds since the app last held the focus. apps never focused count from
/// the first time Trim saw them.
pub fn idle_seconds(name: &str) -> u64 {
    let key = name.to_lowercase();
    let Ok(guard) = map().lock() else { return 0 };
    let Some(seen) = guard.get(&key) else {
        return 0;
    };
    seen.last_focused.elapsed().as_secs()
}

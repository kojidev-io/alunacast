//! Failed sign-ins per address. Without this, one noisy address could keep the
//! login queue full and lock the admin out.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

pub const MAX_FAILURES: u32 = 10;
const WINDOW: Duration = Duration::from_secs(5 * 60);
/// Bounds the memory a flood of addresses can take.
const MAX_ADDRESSES: usize = 10_000;

#[derive(Default)]
pub struct Throttle(Mutex<HashMap<String, (u32, Instant)>>);

impl Throttle {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, (u32, Instant)>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn blocked(&self, address: &str) -> bool {
        self.lock()
            .get(address)
            .is_some_and(|(n, since)| *n >= MAX_FAILURES && since.elapsed() < WINDOW)
    }

    pub fn failed(&self, address: &str) {
        let mut all = self.lock();
        if all.len() >= MAX_ADDRESSES {
            all.retain(|_, (_, since)| since.elapsed() < WINDOW);
            if all.len() >= MAX_ADDRESSES {
                all.clear();
            }
        }
        let entry = all.entry(address.to_owned()).or_insert((0, Instant::now()));
        if entry.1.elapsed() >= WINDOW {
            *entry = (0, Instant::now());
        }
        entry.0 += 1;
    }

    pub fn succeeded(&self, address: &str) {
        self.lock().remove(address);
    }
}

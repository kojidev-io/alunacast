//! Samples server load for the dashboard chart. Kept in memory only.

use std::{collections::VecDeque, sync::Mutex, time::Duration};

use serde::Serialize;
use sysinfo::System;

use crate::{App, now};

const INTERVAL: Duration = Duration::from_secs(10);
/// 30 minutes of samples.
const CAPACITY: usize = 180;

#[derive(Clone, Copy, Serialize)]
pub struct Sample {
    pub at: i64,
    /// Percent of all cores.
    pub cpu: f32,
    /// Percent of physical memory.
    pub memory: f32,
}

#[derive(Default)]
pub struct History(Mutex<VecDeque<Sample>>);

impl History {
    pub fn push(&self, sample: Sample) {
        let mut samples = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if samples.len() == CAPACITY {
            samples.pop_front();
        }
        samples.push_back(sample);
    }

    pub fn snapshot(&self) -> Vec<Sample> {
        let samples = self.0.lock().unwrap_or_else(|e| e.into_inner());
        samples.iter().copied().collect()
    }
}

pub async fn run(app: App) {
    let mut system = match System::new() {
        Ok(system) => system,
        Err(e) => return tracing::warn!("server load chart unavailable: {e}"),
    };
    // CPU usage is measured between two refreshes, so the first one only primes it.
    system.refresh_cpu_usage();
    let mut wait = Duration::from_secs(1);
    loop {
        tokio::select! {
            _ = app.shutdown.cancelled() => return,
            _ = tokio::time::sleep(wait) => {}
        }
        wait = INTERVAL;
        system.refresh_cpu_usage();
        system.refresh_memory();
        let total = system.total_memory().max(1);
        app.metrics.push(Sample {
            at: now(),
            cpu: system.global_cpu_usage(),
            memory: (system.used_memory() as f64 / total as f64 * 100.0) as f32,
        });
    }
}

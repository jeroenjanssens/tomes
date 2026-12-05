//! Process-wide environment: settings that come from the configuration and
//! the command line, made once at start-up and readable everywhere.
//!
//! All pieces are atomic, so tests that need to change the enabled set can
//! still do so with their existing `static LOCK: Mutex<()>` guards.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use crate::config::{Service, Sources};
use crate::source::StaticSource;

/// Settings read from the configuration and command line at start-up.
pub struct Env {
    /// How many days a web book is served from the cache (0: always check)
    cache_days: AtomicU64,
    /// Which services are enabled (one bool per `Service` variant)
    enabled: [AtomicBool; 15],
    /// The book embedded in this binary (dsatcl-style companions)
    built_in: OnceLock<Arc<StaticSource>>,
    /// The companion descriptor (dsatcl-style programs)
    companion: OnceLock<&'static crate::Companion>,
}

static ENV: OnceLock<Env> = OnceLock::new();

impl Default for Env {
    fn default() -> Self {
        Env {
            cache_days: AtomicU64::new(7),
            // All services on by default (overridden by set_enabled)
            enabled: std::array::from_fn(|_| AtomicBool::new(true)),
            built_in: OnceLock::new(),
            companion: OnceLock::new(),
        }
    }
}

impl Env {
    /// The global environment (defaults until the start-up setters run).
    pub fn global() -> &'static Env {
        ENV.get_or_init(Env::default)
    }

    // ---------------------------------------------------------------- cache_days

    pub fn cache_days(&self) -> u64 {
        self.cache_days.load(Ordering::Relaxed)
    }

    pub fn set_cache_days(&self, days: u64) {
        self.cache_days.store(days, Ordering::Relaxed);
    }

    // ---------------------------------------------------------------- enabled

    /// Whether `s` is enabled.
    pub fn enabled(&self, s: Service) -> bool {
        self.enabled[service_index(s)].load(Ordering::Relaxed)
    }

    /// Set all service-enabled flags from the configuration.
    pub fn set_enabled(&self, sources: &Sources) {
        for &s in Service::ALL {
            self.enabled[service_index(s)].store(sources.is_enabled(s), Ordering::Relaxed);
        }
    }

    // ---------------------------------------------------------------- built_in

    pub fn built_in(&self) -> Option<Arc<StaticSource>> {
        self.built_in.get().cloned()
    }

    pub fn init_built_in(&self, source: StaticSource) {
        let _ = self.built_in.set(Arc::new(source));
    }

    // ---------------------------------------------------------------- companion

    pub fn companion(&self) -> Option<&'static crate::Companion> {
        self.companion.get().copied()
    }

    pub fn init_companion(&self, c: &'static crate::Companion) {
        let _ = self.companion.set(c);
    }
}

/// Position of `s` in the `enabled` array (must match `Service::ALL` order)
pub(crate) fn service_index(s: Service) -> usize {
    match s {
        Service::Books => 0,
        Service::Gutenberg => 1,
        Service::StandardEbooks => 2,
        Service::Feeds => 3,
        Service::HackerNews => 4,
        Service::Lobsters => 5,
        Service::Slashdot => 6,
        Service::Wikipedia => 7,
        Service::Arxiv => 8,
        Service::Github => 9,
        Service::Devdocs => 10,
        Service::Man => 11,
        Service::Info => 12,
        Service::Tldr => 13,
        Service::Help => 14,
    }
}

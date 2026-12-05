//! The settings that the whole program reads and that don't change while it
//! runs: how long books from the web come from the cache, and the sources
//! that are on. Made once at start-up (`init`), from the configuration and
//! the command line; read with `get`. A test gets its own (`set_test_env`),
//! for its thread only, so tests don't change what other tests see.
//!
//! The built-in book (a program like dsatcl) is set once too, by `main`,
//! before the configuration is read.

use std::sync::{Arc, OnceLock};

use crate::config::{Service, Sources};
use crate::source::StaticSource;

pub struct Env {
    /// How many days a book from the web comes from the cache (0: always ask)
    pub cache_days: u64,
    /// The sources that are on, by `Service as usize`
    enabled: [bool; Service::ALL.len()],
}

impl Env {
    pub fn new(cache_days: u64, sources: &Sources) -> Env {
        let mut enabled = [true; Service::ALL.len()];
        for &s in Service::ALL {
            enabled[s as usize] = sources.is_enabled(s);
        }
        Env { cache_days, enabled }
    }

    pub fn enabled(&self, s: Service) -> bool {
        self.enabled[s as usize]
    }
}

impl Default for Env {
    fn default() -> Env {
        Env::new(7, &Sources::default())
    }
}

static ENV: OnceLock<Env> = OnceLock::new();

/// The settings, once at start-up (later calls change nothing)
pub fn init(env: Env) {
    let _ = ENV.set(env);
}

/// The settings (the defaults until `init`)
pub fn get() -> &'static Env {
    #[cfg(test)]
    if let Some(e) = TEST_ENV.with(|t| *t.borrow()) {
        return e;
    }
    ENV.get_or_init(Env::default)
}

#[cfg(test)]
thread_local! {
    static TEST_ENV: std::cell::RefCell<Option<&'static Env>> = const { std::cell::RefCell::new(None) };
}

/// These settings on this thread, until what this returns is dropped
#[cfg(test)]
pub fn set_test_env(env: Env) -> TestEnv {
    let env: &'static Env = Box::leak(Box::new(env));
    TEST_ENV.with(|t| *t.borrow_mut() = Some(env));
    TestEnv
}

#[cfg(test)]
pub struct TestEnv;

#[cfg(test)]
impl Drop for TestEnv {
    fn drop(&mut self) {
        TEST_ENV.with(|t| *t.borrow_mut() = None);
    }
}

static BUILT_IN: OnceLock<Arc<StaticSource>> = OnceLock::new();
static COMPANION: OnceLock<&'static crate::Companion> = OnceLock::new();

/// The book built into the program (set once, by `main`)
pub fn set_built_in(source: StaticSource) {
    let _ = BUILT_IN.set(Arc::new(source));
}

pub fn built_in() -> Option<Arc<StaticSource>> {
    BUILT_IN.get().cloned()
}

/// The built-in book's extras (set once, by `main`)
pub fn set_companion(c: &'static crate::Companion) {
    let _ = COMPANION.set(c);
}

pub fn companion() -> Option<&'static crate::Companion> {
    COMPANION.get().copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn services_are_in_the_order_of_all() {
        for (i, s) in Service::ALL.iter().enumerate() {
            assert_eq!(*s as usize, i, "{}", s.name());
        }
    }
}
